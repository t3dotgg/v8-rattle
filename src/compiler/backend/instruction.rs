// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction.cc, src/compiler/backend/instruction.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::algorithm::{none_of_ptr, reverse};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::optional::optional_2;
use crate::lib::ostream::{ostream, print_str, shl, shl_3};
use crate::lib::unordered_map::{UnorderedMapPairZoneAllocator, eq_hash_const_iterator};
use crate::lib::utility::{make_pair, swap_mut, swap_mut_zone_vector};
use crate::src::base::bit_field::{
    AccessModeField, AddressingModeField, ArchOpcodeField, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24,
    BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_30, BIT_FIELD_SHIFT_32, BIT_FIELD_SHIFT_36, BIT_FIELD_SHIFT_50,
    BIT_FIELD_SHIFT_8, BitField, FlagsConditionField, FlagsModeField,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::hashing::hash;
use crate::src::base::logging::{check, check_2, check_eq, check_ge, check_lt, cmp_lt_impl, unreachable, v8_fatal};
use crate::src::base::macros::{bit_cast, round_up_usize};
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::{ExternalReference, print_external_reference};
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, can_be_tagged_or_compressed_pointer, element_size_in_pointers,
    is_any_compressed, is_floating_point, print_machine_type, representation_bit,
};
use crate::src::codegen::register_base::{
    NUM_REGISTERS, RegisterBase, print_register, print_xmm_register, print_ymm_register,
};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{
    FP_ALIASING, Register, XMMRegister, YMMRegister, register_name, register_name_xmm_register,
};
use crate::src::common::globals::{AliasingKind, CreateArgumentsType, DeoptimizeKind, print_create_arguments_type};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, FlagsCondition, FlagsMode, MemoryAccessMode, has_memory_access_mode,
};
use crate::src::compiler::common_operator::{RelocatablePtrConstantInfo, RelocatablePtrConstantInfoType};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::linkage::CallDescriptorFlag;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::turboshaft::graph::{Block, CustomDataKind, Graph};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::operations::{CatchBlockBeginOp, OperationT, successor_blocks};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frames::{
    BuiltinContinuationFrameInfo, ConstructStubFrameInfo, FastConstructStubFrameInfo, UnoptimizedFrameInfo,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_regalloc_node_info;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::{CanonicalSig, ValueKind, wasm_return_type_from_signature};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ConstantMap, DeoptimizationVector, InstructionBlocks, InstructionOperandVector, Instructions, IntVector,
    ReferenceMaps, ZoneAbslFlatHashMapSourcePosition, ZoneVector,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetSourcePosition, eq_const_iterator};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// MSVC on x86 has issues with ALIGNAS(8) on InstructionOperand, but does
// align the object to 8 bytes anyway (covered by a static assert below).
// See crbug.com/v8/10796

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperand {
    pub value: usize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstructionOperandKind {
    INVALID,
    UNALLOCATED,
    CONSTANT,
    IMMEDIATE,
    PENDING,
    /// Location operand kinds.
    ALLOCATED,
}

impl InstructionOperandKind {
    pub const FIRST_LOCATION_OPERAND_KIND: Self = Self::ALLOCATED;
}

impl InstructionOperand {
    pub const INVALID_VIRTUAL_REGISTER: i32 = -1;
}

impl InstructionOperandKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ALLOCATED as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl InstructionOperand {
    #[inline]
    pub unsafe fn new() -> Self { Self::with_kind(InstructionOperandKind::INVALID) }

    #[inline]
    pub unsafe fn kind(self) -> InstructionOperandKind {
        BitField::<InstructionOperandKind, 0, 3, usize>::decode(self.value)
    }

    #[inline]
    pub unsafe fn is_invalid(self) -> bool { matches!(self.kind(), InstructionOperandKind::INVALID) }

    /// UnallocatedOperands are place-holder operands created before register
    /// allocation. They later are assigned registers and become AllocatedOperands.
    #[inline]
    pub unsafe fn is_unallocated(self) -> bool {
        // UnallocatedOperands are place-holder operands created before register
        // allocation. They later are assigned registers and become AllocatedOperands.
        matches!(self.kind(), InstructionOperandKind::UNALLOCATED)
    }

    /// Constant operands participate in register allocation. They are allocated to
    /// registers but have a special "spilling" behavior. When a ConstantOperand
    /// value must be rematerialized, it is loaded from an immediate constant
    /// rather from an unspilled slot.
    #[inline]
    pub unsafe fn is_constant(self) -> bool {
        // Constant operands participate in register allocation. They are allocated to
        // registers but have a special "spilling" behavior. When a ConstantOperand
        // value must be rematerialized, it is loaded from an immediate constant
        // rather from an unspilled slot.
        matches!(self.kind(), InstructionOperandKind::CONSTANT)
    }

    /// ImmediateOperands do not participate in register allocation and are only
    /// embedded directly in instructions, e.g. small integers and on some
    /// platforms Objects.
    #[inline]
    pub unsafe fn is_immediate(self) -> bool {
        // ImmediateOperands do not participate in register allocation and are only
        // embedded directly in instructions, e.g. small integers and on some
        // platforms Objects.
        matches!(self.kind(), InstructionOperandKind::IMMEDIATE)
    }

    /// PendingOperands are pending allocation during register allocation and
    /// shouldn't be seen elsewhere. They chain together multiple operators that
    /// will be replaced together with the same value when finalized.
    #[inline]
    pub unsafe fn is_pending(self) -> bool {
        // PendingOperands are pending allocation during register allocation and
        // shouldn't be seen elsewhere. They chain together multiple operators that
        // will be replaced together with the same value when finalized.
        matches!(self.kind(), InstructionOperandKind::PENDING)
    }

    /// AllocatedOperands are registers or stack slots that are assigned by the
    /// register allocator and are always associated with a virtual register.
    #[inline]
    pub unsafe fn is_allocated(self) -> bool {
        // AllocatedOperands are registers or stack slots that are assigned by the
        // register allocator and are always associated with a virtual register.
        matches!(self.kind(), InstructionOperandKind::ALLOCATED)
    }

    #[inline]
    pub unsafe fn make(zone: Ptr<Zone>, op: Ptr<AllocatedOperand>) -> Ptr<AllocatedOperand> { zone.make(*op) }

    #[inline]
    pub unsafe fn replace_with(dest: Ptr<Self>, src: Ptr<Self>) { *dest.m() = *src; }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        if self.is_pending() {
            // Pending operands are only equal if they are the same operand.
            return self.p() == that;
        }
        self.value == that.value
    }

    #[inline]
    pub unsafe fn compare(self, that: Self) -> bool { self.value < that.value }

    #[inline]
    pub unsafe fn equals_canonicalized(&self, that: Ptr<Self>) -> bool {
        if self.is_pending() {
            // Pending operands can't be canonicalized, so just compare for equality.
            return self.equals(that);
        }
        self.get_canonicalized_value() == that.get_canonicalized_value()
    }

    #[inline]
    // DCHECK(!is_pending());
    pub unsafe fn compare_canonicalized(&self, that: Ptr<Self>) -> bool {
        self.get_canonicalized_value() < that.get_canonicalized_value()
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { self.equals(other) }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.equals(other) }

    #[inline]
    pub unsafe fn with_kind(kind: InstructionOperandKind) -> Self {
        Self { value: BitField::<InstructionOperandKind, 0, 3, usize>::encode(kind) }
    }
}

rt::forward!(InstructionOperand as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnallocatedOperand {
    pub base: InstructionOperand,
}

rt::derives!(UnallocatedOperand, base: InstructionOperand);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BasicPolicy {
    FIXED_SLOT,
    EXTENDED_POLICY,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtendedPolicy {
    NONE,
    REGISTER_OR_SLOT,
    REGISTER_OR_SLOT_OR_CONSTANT,
    FIXED_REGISTER,
    FIXED_FP_REGISTER,
    MUST_HAVE_REGISTER,
    MUST_HAVE_SLOT,
    SAME_AS_INPUT,
}

/// Lifetime of operand inside the instruction.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnallocatedOperandLifetime {
    /// USED_AT_START operand is guaranteed to be live only at instruction start.
    /// The register allocator is free to assign the same register to some other
    /// operand used inside instruction (i.e. temporary or output).
    USED_AT_START,
    /// USED_AT_END operand is treated as live until the end of instruction.
    /// This means that register allocator will not reuse its register for any
    /// other operand inside instruction.
    USED_AT_END,
}

impl BasicPolicy {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::EXTENDED_POLICY as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ExtendedPolicy {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::SAME_AS_INPUT as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl UnallocatedOperandLifetime {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::USED_AT_END as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl UnallocatedOperand {
    #[inline]
    pub unsafe fn with_policy(policy: ExtendedPolicy, virtual_register: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.value |= BitField::<BasicPolicy, 35, 1, usize>::encode(BasicPolicy::EXTENDED_POLICY);
        this.value |= BitField::<ExtendedPolicy, 36, 3, usize>::encode(policy);
        this.value |=
            BitField::<UnallocatedOperandLifetime, 39, 1, usize>::encode(UnallocatedOperandLifetime::USED_AT_END);
        this
    }

    #[inline]
    pub unsafe fn with_input_index(virtual_register: i32, input_index: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.value |= BitField::<BasicPolicy, 35, 1, usize>::encode(BasicPolicy::EXTENDED_POLICY);
        this.value |= BitField::<ExtendedPolicy, 36, 3, usize>::encode(ExtendedPolicy::SAME_AS_INPUT);
        this.value |=
            BitField::<UnallocatedOperandLifetime, 39, 1, usize>::encode(UnallocatedOperandLifetime::USED_AT_END);
        this.value |= BitField::<i32, 50, 3, usize>::encode::<
            { BitField::<i32, 50, 3, usize>::MAX },
            { BIT_FIELD_SHIFT_50 },
        >(input_index);
        this
    }

    #[inline]
    pub unsafe fn with_policy_basic_policy(policy: BasicPolicy, index: i32, virtual_register: i32) -> Self {
        let mut this = Self::new(virtual_register);
        rt::dcheck!(matches!(policy, BasicPolicy::FIXED_SLOT));
        this.value |= BitField::<BasicPolicy, 35, 1, usize>::encode(policy);
        this.value |= (index as usize).wrapping_shl(BIT_FIELD_SHIFT_36 as u32);
        rt::dcheck!(this.fixed_slot_index() == index);
        this
    }

    #[inline]
    pub unsafe fn with_policy_and_virtual_register(policy: ExtendedPolicy, index: i32, virtual_register: i32) -> Self {
        Self::with_policy_and_lifetime_and_index(
            policy,
            index,
            UnallocatedOperandLifetime::USED_AT_END,
            virtual_register,
        )
    }

    #[inline]
    pub unsafe fn with_policy_and_lifetime_and_index(
        policy: ExtendedPolicy,
        index: i32,
        lifetime: UnallocatedOperandLifetime,
        virtual_register: i32,
    ) -> Self {
        let mut this = Self::new(virtual_register);
        rt::dcheck!(matches!(policy, ExtendedPolicy::FIXED_REGISTER | ExtendedPolicy::FIXED_FP_REGISTER));
        this.value |= BitField::<BasicPolicy, 35, 1, usize>::encode(BasicPolicy::EXTENDED_POLICY);
        this.value |= BitField::<ExtendedPolicy, 36, 3, usize>::encode(policy);
        this.value |= BitField::<UnallocatedOperandLifetime, 39, 1, usize>::encode(lifetime);
        this.value |= BitField::<i32, 41, 6, usize>::encode::<
            { BitField::<i32, 41, 6, usize>::MAX },
            { BitField::<i32, 41, 6, usize>::SHIFT },
        >(index);
        this
    }

    #[inline]
    pub unsafe fn with_policy_and_lifetime(
        policy: ExtendedPolicy,
        lifetime: UnallocatedOperandLifetime,
        virtual_register: i32,
    ) -> Self {
        let mut this = Self::new(virtual_register);
        this.value |= BitField::<BasicPolicy, 35, 1, usize>::encode(BasicPolicy::EXTENDED_POLICY);
        this.value |= BitField::<ExtendedPolicy, 36, 3, usize>::encode(policy);
        this.value |= BitField::<UnallocatedOperandLifetime, 39, 1, usize>::encode(lifetime);
        this
    }

    #[inline]
    pub unsafe fn with_slot_id(reg_id: i32, slot_id: i32, virtual_register: i32) -> Self {
        let mut this = Self::with_policy_and_virtual_register(ExtendedPolicy::FIXED_REGISTER, reg_id, virtual_register);
        this.value |= BitField::<bool, 40, 1, usize>::encode::<{ BitField::<bool, 40, 1, usize>::SHIFT }>(true);
        this.value |= BitField::<i32, 47, 3, usize>::encode::<
            { BitField::<i32, 47, 3, usize>::MAX },
            { BitField::<i32, 47, 3, usize>::SHIFT },
        >(slot_id);
        this
    }

    #[inline]
    pub unsafe fn with_other(other: Self, virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::new() };
        rt::dcheck!(InstructionOperand::INVALID_VIRTUAL_REGISTER != virtual_register);
        this.value = BitField::<u32, 3, 32, usize>::update_3(other.value, virtual_register as u32);
        this
    }

    /// Predicates for the operand policy.
    #[inline]
    pub unsafe fn has_register_or_slot_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::REGISTER_OR_SLOT)
    }

    #[inline]
    pub unsafe fn has_register_or_slot_or_constant_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT)
    }

    #[inline]
    pub unsafe fn has_fixed_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::FIXED_SLOT)
            || matches!(self.extended_policy(), ExtendedPolicy::FIXED_REGISTER)
            || matches!(self.extended_policy(), ExtendedPolicy::FIXED_FP_REGISTER)
    }

    #[inline]
    pub unsafe fn has_register_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::MUST_HAVE_REGISTER)
    }

    #[inline]
    pub unsafe fn has_slot_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::MUST_HAVE_SLOT)
    }

    #[inline]
    pub unsafe fn has_same_as_input_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::SAME_AS_INPUT)
    }

    #[inline]
    pub unsafe fn has_fixed_slot_policy(self) -> bool { matches!(self.basic_policy(), BasicPolicy::FIXED_SLOT) }

    #[inline]
    pub unsafe fn has_fixed_register_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::FIXED_REGISTER)
    }

    #[inline]
    pub unsafe fn has_fixed_fp_register_policy(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::FIXED_FP_REGISTER)
    }

    #[inline]
    pub unsafe fn has_secondary_storage(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(self.extended_policy(), ExtendedPolicy::FIXED_REGISTER)
            && BitField::<bool, 40, 1, usize>::decode::<{ BitField::<bool, 40, 1, usize>::MASK_BOOL }>(self.value)
    }

    #[inline]
    // DCHECK(has_secondary_storage());
    pub unsafe fn get_secondary_storage(self) -> i32 {
        BitField::<i32, 47, 3, usize>::decode::<
            { BitField::<i32, 47, 3, usize>::MASK_I32 },
            { BitField::<i32, 47, 3, usize>::SHIFT },
        >(self.value)
    }

    /// [basic_policy]: Distinguish between FIXED_SLOT and all other policies.
    #[inline]
    pub unsafe fn basic_policy(self) -> BasicPolicy { BitField::<BasicPolicy, 35, 1, usize>::decode(self.value) }

    /// [extended_policy]: Only for non-FIXED_SLOT. The finer-grained policy.
    #[inline]
    // DCHECK(basic_policy() == EXTENDED_POLICY);
    pub unsafe fn extended_policy(self) -> ExtendedPolicy {
        BitField::<ExtendedPolicy, 36, 3, usize>::decode(self.value)
    }

    #[inline]
    // DCHECK(has_same_as_input_policy());
    pub unsafe fn input_index(self) -> i32 {
        BitField::<i32, 50, 3, usize>::decode::<{ BitField::<i32, 50, 3, usize>::MASK_I32 }, { BIT_FIELD_SHIFT_50 }>(
            self.value,
        )
    }

    /// [fixed_slot_index]: Only for FIXED_SLOT.
    #[inline]
    // DCHECK(has_fixed_slot_policy());
    pub unsafe fn fixed_slot_index(self) -> i32 { (self.value as isize).wrapping_shr(BIT_FIELD_SHIFT_36 as u32) as i32 }

    /// [fixed_register_index]: Only for FIXED_REGISTER or FIXED_FP_REGISTER.
    #[inline]
    // DCHECK(has_fixed_register_policy() || has_fixed_fp_register_policy());
    pub unsafe fn fixed_register_index(self) -> i32 {
        BitField::<i32, 41, 6, usize>::decode::<
            { BitField::<i32, 41, 6, usize>::MASK_I32 },
            { BitField::<i32, 41, 6, usize>::SHIFT },
        >(self.value)
    }

    /// [virtual_register]: The virtual register ID for this operand.
    #[inline]
    pub unsafe fn virtual_register(self) -> i32 {
        BitField::<u32, 3, 32, usize>::decode::<{ BitField::<u32, 3, 32, usize>::MASK_U32 }, { BIT_FIELD_SHIFT_3 }>(
            self.value,
        ) as i32
    }

    /// [lifetime]: Only for non-FIXED_SLOT.
    #[inline]
    pub unsafe fn is_used_at_start(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(
                BitField::<UnallocatedOperandLifetime, 39, 1, usize>::decode(self.value),
                UnallocatedOperandLifetime::USED_AT_START
            )
    }

    #[inline]
    // DCHECK_EQ(OperandKind, op.kind());
    pub unsafe fn cast_instruction_operand(op: Ptr<InstructionOperand>) -> Self { *op.cast::<Self>() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast_mut(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }

    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::with_kind(InstructionOperandKind::UNALLOCATED) };
        this.value |= BitField::<u32, 3, 32, usize>::encode::<{ BIT_FIELD_SHIFT_3 }>(virtual_register as u32);
        this
    }
}

rt::forward!(UnallocatedOperand as maglev_regalloc_node_info::New<ExtendedPolicy>: new(policy: ExtendedPolicy, virtual_register: i32) -> Self = Self::with_policy);
rt::forward!(UnallocatedOperand as maglev_regalloc_node_info::New<i32>: new(virtual_register: i32, input_index: i32) -> Self = Self::with_input_index);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantOperand {
    pub base: InstructionOperand,
}

rt::derives!(ConstantOperand, base: InstructionOperand);

impl ConstantOperand {
    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::with_kind(InstructionOperandKind::CONSTANT) };
        this.value |= BitField::<u32, 3, 32, usize>::encode::<{ BIT_FIELD_SHIFT_3 }>(virtual_register as u32);
        this
    }

    #[inline]
    pub unsafe fn virtual_register(self) -> i32 {
        BitField::<u32, 3, 32, usize>::decode::<{ BitField::<u32, 3, 32, usize>::MASK_U32 }, { BIT_FIELD_SHIFT_3 }>(
            self.value,
        ) as i32
    }

    #[inline]
    // DCHECK_EQ(OperandKind, op.kind());
    pub unsafe fn cast_instruction_operand(op: Ptr<InstructionOperand>) -> Self { *op.cast::<Self>() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast_mut(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }
}

rt::forward!(ConstantOperand as NewWithZone<i32, false, (), (), (), false>: new(virtual_register: i32) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImmediateOperand {
    pub base: InstructionOperand,
}

rt::derives!(ImmediateOperand, base: InstructionOperand);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImmediateType {
    INLINE_INT32,
    INLINE_INT64,
    INDEXED_RPO,
    INDEXED_IMM,
}

impl ImmediateType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::INDEXED_IMM as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ImmediateOperand {
    #[inline]
    pub unsafe fn new(type_: ImmediateType, value: i32) -> Self {
        let mut this = Self { base: InstructionOperand::with_kind(InstructionOperandKind::IMMEDIATE) };
        this.value |= BitField::<ImmediateType, 3, 2, usize>::encode(type_);
        this.value |= (value as usize).wrapping_shl(BIT_FIELD_SHIFT_32 as u32);
        this
    }

    #[inline]
    pub unsafe fn type_(self) -> ImmediateType { BitField::<ImmediateType, 3, 2, usize>::decode(self.value) }

    #[inline]
    // DCHECK_EQ(INLINE_INT32, type());
    pub unsafe fn inline_int32_value(self) -> i32 {
        (self.value as isize).wrapping_shr(BIT_FIELD_SHIFT_32 as u32) as i32
    }

    #[inline]
    // DCHECK_EQ(INLINE_INT64, type());
    pub unsafe fn inline_int64_value(self) -> isize { (self.value as isize).wrapping_shr(BIT_FIELD_SHIFT_32 as u32) }

    #[inline]
    // DCHECK(type() == INDEXED_IMM || type() == INDEXED_RPO);
    pub unsafe fn indexed_value(self) -> i32 { (self.value as isize).wrapping_shr(BIT_FIELD_SHIFT_32 as u32) as i32 }

    #[inline]
    // DCHECK_EQ(OperandKind, op.kind());
    pub unsafe fn cast_instruction_operand(op: Ptr<InstructionOperand>) -> Self { *op.cast::<Self>() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast_mut(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingOperand {
    pub base: InstructionOperand,
}

rt::derives!(PendingOperand, base: InstructionOperand);
const _: () = assert!(align_of::<InstructionOperand>() >= (1i32 << PendingOperand::POINTER_SHIFT) as usize);

impl PendingOperand {
    #[inline]
    pub unsafe fn next(self) -> Ptr<Self> {
        let shifted_value = BitField::<usize, 3, 61, usize>::decode::<
            { BitField::<usize, 3, 61, usize>::MASK_USIZE },
            { BIT_FIELD_SHIFT_3 },
        >(self.value);
        Ptr::new((shifted_value << Self::POINTER_SHIFT) as *mut Self)
    }

    #[inline]
    // DCHECK_EQ(OperandKind, op.kind());
    pub unsafe fn cast(op: Ptr<InstructionOperand>) -> Self { *op.cast::<Self>() }

    /// Operands are uint64_t values and so are aligned to 8 byte boundaries,
    /// therefore we can shift off the bottom three zeros without losing data.
    pub const POINTER_SHIFT: usize = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationOperand {
    pub base: InstructionOperand,
}

rt::derives!(LocationOperand, base: InstructionOperand);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocationKind {
    REGISTER,
    STACK_SLOT,
}

impl LocationKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::STACK_SLOT as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl LocationOperand {
    #[inline]
    pub unsafe fn new(
        operand_kind: InstructionOperandKind,
        location_kind: LocationKind,
        rep: MachineRepresentation,
        index: i32,
    ) -> Self {
        let mut this = Self { base: InstructionOperand::with_kind(operand_kind) };
        rt::dcheck!(!matches!(location_kind, LocationKind::REGISTER) || index >= 0);
        // DCHECK(IsSupportedRepresentation(rep));
        this.value |= BitField::<LocationKind, 3, 1, usize>::encode(location_kind);
        this.value |= BitField::<MachineRepresentation, 4, 8, usize>::encode(rep);
        this.value |= (index as usize).wrapping_shl(BIT_FIELD_SHIFT_32 as u32);
        this
    }

    #[inline]
    // DCHECK(is_stack_slot() || is_fp_stack_slot());
    pub unsafe fn index(self) -> i32 { (self.value as isize).wrapping_shr(BIT_FIELD_SHIFT_32 as u32) as i32 }

    #[inline]
    // DCHECK(is_register() || is_fp_register());
    pub unsafe fn register_code(self) -> i32 { (self.value as isize).wrapping_shr(BIT_FIELD_SHIFT_32 as u32) as i32 }

    #[inline]
    // DCHECK(is_register());
    pub unsafe fn get_register(self) -> Register { RegisterBase::from_code(self.register_code() as i8) }

    #[inline]
    // DCHECK(is_float_register());
    pub unsafe fn get_float_register(self) -> XMMRegister { RegisterBase::from_code(self.register_code() as i8) }

    #[inline]
    pub unsafe fn get_double_register(self) -> XMMRegister {
        // On platforms where FloatRegister, DoubleRegister, and Simd128Register
        // are all the same type, it's convenient to treat everything as a
        // DoubleRegister, so be lax about type checking here.
        rt::dcheck!(InstructionOperand::is_fp_register(&self));
        RegisterBase::from_code(self.register_code() as i8)
    }

    #[inline]
    // DCHECK(is_simd128_register());
    pub unsafe fn get_simd128_register(self) -> XMMRegister { RegisterBase::from_code(self.register_code() as i8) }

    /// On x64, Simd256 and Simd128 share the identical register.
    #[inline]
    // DCHECK(is_simd256_register());
    pub unsafe fn get_simd256_register_as_simd128(self) -> XMMRegister {
        RegisterBase::from_code(self.register_code() as i8)
    }

    #[inline]
    // DCHECK(is_simd256_register());
    pub unsafe fn get_simd256_register(self) -> YMMRegister { YMMRegister::from_code(self.register_code()) }

    #[inline]
    pub unsafe fn location_kind(self) -> LocationKind { BitField::<LocationKind, 3, 1, usize>::decode(self.value) }

    #[inline]
    pub unsafe fn representation(self) -> MachineRepresentation {
        BitField::<MachineRepresentation, 4, 8, usize>::decode(self.value)
    }

    #[inline]
    // DCHECK(is_any_stack_slot());
    pub unsafe fn num_stack_slots(self) -> i32 { element_size_in_pointers(self.representation()) }

    #[inline]
    // DCHECK(op->is_any_location_operand());
    pub unsafe fn cast_mut(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }

    #[inline]
    // DCHECK(op->is_any_location_operand());
    pub unsafe fn cast(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }

    #[inline]
    // DCHECK(op.is_any_location_operand());
    pub unsafe fn cast_instruction_operand(op: Ptr<InstructionOperand>) -> Self { *op.cast::<Self>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatedOperand {
    pub base: LocationOperand,
}

rt::derives!(AllocatedOperand, base: LocationOperand);

impl AllocatedOperand {
    #[inline]
    pub unsafe fn new(kind: LocationKind, rep: MachineRepresentation, index: i32) -> Self {
        Self { base: LocationOperand::new(InstructionOperandKind::ALLOCATED, kind, rep, index) }
    }

    #[inline]
    pub unsafe fn make(zone: Ptr<Zone>, kind: LocationKind, rep: MachineRepresentation, index: i32) -> Ptr<Self> {
        InstructionOperand::make(zone, Ptr::to(&mut Self::new(kind, rep, index)))
    }

    #[inline]
    // DCHECK_EQ(OperandKind, op.kind());
    pub unsafe fn cast_instruction_operand(op: Ptr<InstructionOperand>) -> Self { *op.cast::<Self>() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }

    #[inline]
    // DCHECK_EQ(OperandKind, op->kind());
    pub unsafe fn cast_mut(op: Ptr<InstructionOperand>) -> Ptr<Self> { op.cast() }
}

impl InstructionOperand {
    #[inline]
    pub unsafe fn is_any_location_operand(self) -> bool {
        self.kind() as i32 >= InstructionOperandKind::FIRST_LOCATION_OPERAND_KIND as i32
    }

    #[inline]
    pub unsafe fn is_location_operand(&self) -> bool {
        self.is_any_location_operand() && !is_floating_point(LocationOperand::cast(self.p()).representation())
    }

    #[inline]
    pub unsafe fn is_fp_location_operand(&self) -> bool {
        self.is_any_location_operand() && is_floating_point(LocationOperand::cast(self.p()).representation())
    }

    #[inline]
    pub unsafe fn is_any_register(&self) -> bool {
        self.is_any_location_operand()
            && matches!(LocationOperand::cast(self.p()).location_kind(), LocationKind::REGISTER)
    }

    #[inline]
    pub unsafe fn is_register(&self) -> bool {
        self.is_any_register() && !is_floating_point(LocationOperand::cast(self.p()).representation())
    }

    #[inline]
    pub unsafe fn is_fp_register(&self) -> bool {
        self.is_any_register() && is_floating_point(LocationOperand::cast(self.p()).representation())
    }

    #[inline]
    pub unsafe fn is_float_register(&self) -> bool {
        self.is_any_register()
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Float32)
    }

    #[inline]
    pub unsafe fn is_double_register(&self) -> bool {
        self.is_any_register()
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Float64)
    }

    #[inline]
    pub unsafe fn is_simd128_register(&self) -> bool {
        self.is_any_register()
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Simd128)
    }

    #[inline]
    pub unsafe fn can_be_simd128_register(&self) -> bool {
        // is_simd128_register is called for multiple purposes. Use this function when
        // we need to use a simd128 register only. On x64, Simd256 and Simd128 share
        // identical register code.
        if self.is_any_register() {
            let rep = LocationOperand::cast(self.p()).representation();
            return matches!(rep, MachineRepresentation::Simd128 | MachineRepresentation::Simd256);
        }
        false
    }

    #[inline]
    pub unsafe fn is_simd256_register(&self) -> bool {
        self.is_any_register()
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Simd256)
    }

    #[inline]
    pub unsafe fn is_any_stack_slot(&self) -> bool {
        self.is_any_location_operand()
            && matches!(LocationOperand::cast(self.p()).location_kind(), LocationKind::STACK_SLOT)
    }

    #[inline]
    pub unsafe fn is_stack_slot(&self) -> bool {
        self.is_any_stack_slot() && !is_floating_point(LocationOperand::cast(self.p()).representation())
    }

    #[inline]
    pub unsafe fn is_fp_stack_slot(&self) -> bool {
        self.is_any_stack_slot() && is_floating_point(LocationOperand::cast(self.p()).representation())
    }

    #[inline]
    pub unsafe fn is_float_stack_slot(&self) -> bool {
        self.is_any_location_operand()
            && matches!(LocationOperand::cast(self.p()).location_kind(), LocationKind::STACK_SLOT)
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Float32)
    }

    #[inline]
    pub unsafe fn is_double_stack_slot(&self) -> bool {
        self.is_any_location_operand()
            && matches!(LocationOperand::cast(self.p()).location_kind(), LocationKind::STACK_SLOT)
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Float64)
    }

    #[inline]
    pub unsafe fn is_simd128_stack_slot(&self) -> bool {
        self.is_any_location_operand()
            && matches!(LocationOperand::cast(self.p()).location_kind(), LocationKind::STACK_SLOT)
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Simd128)
    }

    #[inline]
    pub unsafe fn is_simd256_stack_slot(&self) -> bool {
        self.is_any_location_operand()
            && matches!(LocationOperand::cast(self.p()).location_kind(), LocationKind::STACK_SLOT)
            && matches!(LocationOperand::cast(self.p()).representation(), MachineRepresentation::Simd256)
    }

    #[inline]
    pub unsafe fn get_canonicalized_value(&self) -> usize {
        if self.is_any_location_operand() {
            let mut canonical = MachineRepresentation::None;
            if self.is_fp_register() {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    // We treat all FP register operands the same for simple aliasing.
                    canonical = MachineRepresentation::Float64;
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if self.is_simd128_register() {
                        canonical = MachineRepresentation::Simd128;
                    } else {
                        canonical = MachineRepresentation::Float64;
                    }
                } else {
                    // We need to distinguish FP register operands of different reps when
                    // aliasing is AliasingKind::Combine (e.g. ARM).
                    rt::dcheck!(matches!(FP_ALIASING, AliasingKind::Combine));
                    canonical = LocationOperand::cast(self.p()).representation();
                }
            }
            return BitField::<InstructionOperandKind, 0, 3, usize>::update::<
                { BitField::<InstructionOperandKind, 0, 3, usize>::MASK_INSTRUCTION_OPERAND_KIND },
                0,
                0,
            >(
                BitField::<MachineRepresentation, 4, 8, usize>::update::<
                    { BitField::<MachineRepresentation, 4, 8, usize>::MASK_MACHINE_REPRESENTATION },
                    0,
                    0,
                >(self.value, canonical),
                InstructionOperandKind::ALLOCATED,
            );
        }
        self.value
    }

    #[inline]
    pub unsafe fn has_complex_aliasing(&self) -> bool {
        (matches!(FP_ALIASING, AliasingKind::Combine) && self.is_fp_register())
            || (self.is_any_stack_slot() && LocationOperand::cast_instruction_operand(self.p()).num_stack_slots() > 1)
    }

    #[inline]
    pub unsafe fn interferes_with(&self, other: Ptr<Self>) -> bool {
        if !self.has_complex_aliasing() && !other.has_complex_aliasing() {
            return self.equals_canonicalized(other);
        }
        self.interferes_with_slow(other)
    }
}

/// Returns whether a general-purpose {LocationOperand} (register or stack slot)
/// has a 32-bit representation. Note that {element_size_in_bytes} cannot be used
/// here because under pointer compression {kTagged*} and {kProtectedPointer}
/// have 4-byte on-heap size but occupy full 64-bit registers and stack slots on
/// 64-bit targets.
#[inline]
pub unsafe fn is32_bit_operand(operand: Ptr<InstructionOperand>) -> bool {
    rt::dcheck!(operand.is_location_operand());
    let rep = LocationOperand::cast_instruction_operand(operand).representation();
    matches!(rep, MachineRepresentation::Word32) || is_any_compressed(rep)
}

#[inline]
pub unsafe fn is32_bit_operand_ptr(operand: Ptr<InstructionOperand>) -> bool { is32_bit_operand(operand) }

/// Required for maps that don't care about machine type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperandModuloType {
    pub _empty: u8,
}

impl CompareOperandModuloType {
    #[inline]
    pub unsafe fn call(self, a: Ptr<InstructionOperand>, b: Ptr<InstructionOperand>) -> bool {
        a.compare_canonicalized(b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOperands {
    pub source: InstructionOperand,
    pub destination: InstructionOperand,
}

impl MoveOperands {
    #[inline]
    // DCHECK(!source.is_invalid() && !destination.is_invalid());
    pub unsafe fn new(source: InstructionOperand, destination: InstructionOperand) -> Self {
        Self { source, destination }
    }

    #[inline]
    pub unsafe fn source(&self) -> Ptr<InstructionOperand> { self.source.p() }

    #[inline]
    pub unsafe fn source_mut(&self) -> Ptr<InstructionOperand> { self.source.p() }

    #[inline]
    pub unsafe fn set_source(&self, operand: InstructionOperand) { self.m().source = operand; }

    #[inline]
    pub unsafe fn destination(&self) -> Ptr<InstructionOperand> { self.destination.p() }

    #[inline]
    pub unsafe fn destination_mut(&self) -> Ptr<InstructionOperand> { self.destination.p() }

    #[inline]
    pub unsafe fn set_destination(&self, operand: InstructionOperand) { self.m().destination = operand; }

    /// The gap resolver marks moves as "in-progress" by clearing the
    /// destination (but not the source).
    #[inline]
    pub unsafe fn is_pending(&self) -> bool { self.destination.is_invalid() && !self.source.is_invalid() }

    #[inline]
    pub unsafe fn set_pending(&self) { self.m().destination = InstructionOperand::new(); }

    /// A move is redundant if it's been eliminated or if its source and
    /// destination are the same.
    #[inline]
    // DCHECK_IMPLIES(!destination.is_invalid(), !destination.is_constant());
    pub unsafe fn is_redundant(&self) -> bool {
        self.is_eliminated() || self.source.equals_canonicalized(self.destination.p())
    }

    /// We clear both operands to indicate move that's been eliminated.
    #[inline]
    pub unsafe fn eliminate(&self) {
        self.m().destination = InstructionOperand::new();
        self.m().source = self.destination;
    }

    #[inline]
    // DCHECK_IMPLIES(source.is_invalid(), destination.is_invalid());
    pub unsafe fn is_eliminated(&self) -> bool { self.source.is_invalid() }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        if self.is_redundant() && that.is_redundant() {
            return true;
        }
        self.source.equals(that.source.p()) && self.destination.equals(that.destination.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMove {
    pub base: ZoneVector<Ptr<MoveOperands>>,
}

rt::derives!(ParallelMove, base: ZoneVector<Ptr<MoveOperands>>);

impl ParallelMove {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { base: ZoneVector::new(zone) } }

    #[inline]
    pub unsafe fn add_move(&self, from: Ptr<InstructionOperand>, to: Ptr<InstructionOperand>) -> Ptr<MoveOperands> {
        self.add_move_with_operand_allocation_zone(from, to, self.zone())
    }

    #[inline]
    pub unsafe fn add_move_with_operand_allocation_zone(
        &self,
        from: Ptr<InstructionOperand>,
        to: Ptr<InstructionOperand>,
        operand_allocation_zone: Ptr<Zone>,
    ) -> Ptr<MoveOperands> {
        if from.equals_canonicalized(to) {
            return Ptr::null();
        }
        let move_ = operand_allocation_zone.make(MoveOperands::new(*from, *to));
        if self.empty() {
            self.reserve(4);
        }
        self.push_back_copy(move_.p());
        move_
    }
}

/// TODOC(dmercadier): what is a ReferenceMap exactly, what does it contain,
/// when is it created, and what is it used for?
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReferenceMap {
    pub reference_operands: InstructionOperandVector,
    pub instruction_position: i32,
}

impl ReferenceMap {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self { reference_operands: InstructionOperandVector::new(zone), instruction_position: -1 }
    }

    #[inline]
    pub unsafe fn reference_operands(&self) -> Ptr<InstructionOperandVector> { self.reference_operands.p() }

    #[inline]
    pub unsafe fn instruction_position(&self) -> i32 { self.instruction_position }

    #[inline]
    pub unsafe fn set_instruction_position(&self, pos: i32) { self.m().instruction_position = pos; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub opcode: u32,
    pub bit_field: u32,
    pub parallel_moves: [Ptr<ParallelMove>; 2],
    pub reference_map: Ptr<ReferenceMap>,
    pub block: Ptr<InstructionBlock>,
    pub operands: [InstructionOperand; 1],
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GapPosition {
    START,
    END,
}

impl GapPosition {
    pub const FIRST_GAP_POSITION: Self = Self::START;

    pub const LAST_GAP_POSITION: Self = Self::END;
}

impl Instruction {
    #[inline]
    pub unsafe fn output_count(&self) -> usize {
        <BitField<usize, 0, 8>>::decode::<{ <BitField<usize, 0, 8>>::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>(
            self.bit_field,
        )
    }

    #[inline]
    // DCHECK_LT(i, output_count());
    pub unsafe fn output_at(&self, i: usize) -> Ptr<InstructionOperand> {
        self.operands.p().cast::<InstructionOperand>().add(i)
    }

    #[inline]
    // DCHECK_LT(i, output_count());
    pub unsafe fn output_at_mut(&self, i: usize) -> Ptr<InstructionOperand> {
        self.operands.p().cast::<InstructionOperand>().add(i)
    }

    #[inline]
    pub unsafe fn has_output(&self) -> bool { self.output_count() > 0 }

    #[inline]
    pub unsafe fn output(&self) -> Ptr<InstructionOperand> { self.output_at(0) }

    #[inline]
    pub unsafe fn output_mut(&self) -> Ptr<InstructionOperand> { self.output_at_mut(0) }

    #[inline]
    pub unsafe fn input_count(&self) -> usize {
        <BitField<usize, 8, 16>>::decode::<{ <BitField<usize, 8, 16>>::MASK_USIZE }, { BIT_FIELD_SHIFT_8 }>(
            self.bit_field,
        )
    }

    #[inline]
    // DCHECK_LT(i, InputCount());
    pub unsafe fn input_at(&self, i: usize) -> Ptr<InstructionOperand> {
        self.operands.p().cast::<InstructionOperand>().add(self.output_count().wrapping_add(i))
    }

    #[inline]
    // DCHECK_LT(i, InputCount());
    pub unsafe fn input_at_mut(&self, i: usize) -> Ptr<InstructionOperand> {
        self.operands.p().cast::<InstructionOperand>().add(self.output_count().wrapping_add(i))
    }

    #[inline]
    pub unsafe fn temp_count(&self) -> usize {
        <BitField<usize, 24, 6>>::decode::<{ <BitField<usize, 24, 6>>::MASK_USIZE }, { BIT_FIELD_SHIFT_24 }>(
            self.bit_field,
        )
    }

    #[inline]
    // DCHECK_LT(i, temp_count());
    pub unsafe fn temp_at(&self, i: usize) -> Ptr<InstructionOperand> {
        self.operands
            .p()
            .cast::<InstructionOperand>()
            .add(self.output_count().wrapping_add(self.input_count()).wrapping_add(i))
    }

    #[inline]
    // DCHECK_LT(i, temp_count());
    pub unsafe fn temp_at_mut(&self, i: usize) -> Ptr<InstructionOperand> {
        self.operands
            .p()
            .cast::<InstructionOperand>()
            .add(self.output_count().wrapping_add(self.input_count()).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn opcode(&self) -> u32 { self.opcode }

    #[inline]
    pub unsafe fn arch_opcode(&self) -> ArchOpcode { ArchOpcodeField::decode(self.opcode()) }

    #[inline]
    pub unsafe fn addressing_mode(&self) -> AddressingMode { AddressingModeField::decode(self.opcode()) }

    #[inline]
    pub unsafe fn flags_mode(&self) -> FlagsMode { FlagsModeField::decode(self.opcode()) }

    #[inline]
    pub unsafe fn flags_condition(&self) -> FlagsCondition { FlagsConditionField::decode(self.opcode()) }

    #[inline]
    pub unsafe fn shared_base(&self) -> SharedFlag {
        <BitField<SharedFlag, 29, 1>>::decode::<{ <BitField<SharedFlag, 29, 1>>::MASK_SHARED_FLAG }>(self.opcode())
    }

    #[inline]
    pub unsafe fn misc(&self) -> i32 {
        <BitField<i32, 23, 9>>::decode::<{ <BitField<i32, 23, 9>>::MASK_I32 }, { BIT_FIELD_SHIFT_23 }>(self.opcode())
    }

    #[inline]
    pub unsafe fn has_memory_access_mode(&self) -> bool { has_memory_access_mode(self.arch_opcode()) }

    #[inline]
    // DCHECK(has_memory_access_mode());
    pub unsafe fn memory_access_mode(&self) -> MemoryAccessMode { AccessModeField::decode(self.opcode()) }

    #[inline]
    pub unsafe fn make(zone: Ptr<Zone>, opcode: u32) -> Ptr<Self> {
        Self::make_with_output_count(zone, opcode, 0, Ptr::null(), 0, Ptr::null(), 0, Ptr::null())
    }

    #[inline]
    pub unsafe fn make_with_output_count(
        zone: Ptr<Zone>,
        opcode: u32,
        output_count: usize,
        outputs: Ptr<InstructionOperand>,
        input_count: usize,
        inputs: Ptr<InstructionOperand>,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) -> Ptr<Self> {
        rt::dcheck!(output_count == 0 || !outputs.is_null());
        rt::dcheck!(input_count == 0 || !inputs.is_null());
        rt::dcheck!(temp_count == 0 || !temps.is_null());
        // TODO(turbofan): Handle this gracefully. See crbug.com/582702.
        check!(
            <BitField<usize, 8, 16>>::is_valid::<{ <BitField<usize, 8, 16>>::MAX }>(input_count),
            c"InputCountField::is_valid(input_count)"
        );
        let mut total_extra_ops = output_count.wrapping_add(input_count).wrapping_add(temp_count);
        if total_extra_ops != 0 {
            total_extra_ops -= 1;
        }
        let size = round_up_usize(size_of::<Self>(), size_of::<InstructionOperand>() as isize)
            .wrapping_add(total_extra_ops.wrapping_mul(size_of::<InstructionOperand>())) as i32;
        let p = zone.allocate(size as usize).cast::<Self>();
        p.construct_with_output_count(opcode, output_count, outputs, input_count, inputs, temp_count, temps);
        p
    }

    #[inline]
    pub unsafe fn mark_as_call(&self) -> Ptr<Self> {
        self.m().bit_field = <BitField<bool, 30, 1>>::update::<
            { <BitField<bool, 30, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_30 },
        >(self.bit_field, true);
        self.p()
    }

    #[inline]
    pub unsafe fn is_call(&self) -> bool {
        <BitField<bool, 30, 1>>::decode::<{ <BitField<bool, 30, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn needs_reference_map(&self) -> bool { self.is_call() }

    #[inline]
    pub unsafe fn has_reference_map(&self) -> bool { !self.reference_map.is_null() }

    #[inline]
    pub unsafe fn clobbers_registers(&self) -> bool { self.is_call() }

    #[inline]
    pub unsafe fn clobbers_temps(&self) -> bool { self.is_call() }

    #[inline]
    pub unsafe fn reference_map(&self) -> Ptr<ReferenceMap> { self.reference_map }

    #[inline]
    pub unsafe fn set_reference_map(&self, map: Ptr<ReferenceMap>) {
        rt::dcheck!(self.needs_reference_map());
        rt::dcheck!(self.reference_map.is_null());
        self.m().reference_map = map;
    }

    #[inline]
    pub unsafe fn overwrite_with_nop(&self) {
        self.m().opcode = ArchOpcodeField::encode(ArchOpcode::ArchNop);
        self.m().bit_field = 0;
        self.m().reference_map = Ptr::null();
    }

    #[inline]
    pub unsafe fn is_nop(&self) -> bool { matches!(self.arch_opcode(), ArchOpcode::ArchNop) }

    #[inline]
    pub unsafe fn is_deoptimize_call(&self) -> bool {
        matches!(self.arch_opcode(), ArchOpcode::ArchDeoptimize)
            || matches!(FlagsModeField::decode(self.opcode()), FlagsMode::Flags_deoptimize)
    }

    #[inline]
    pub unsafe fn is_trap(&self) -> bool { matches!(FlagsModeField::decode(self.opcode()), FlagsMode::Flags_trap) }

    #[inline]
    pub unsafe fn is_conditional_trap(&self) -> bool {
        matches!(FlagsModeField::decode(self.opcode()), FlagsMode::Flags_conditional_trap)
    }

    #[inline]
    pub unsafe fn is_jump(&self) -> bool { matches!(self.arch_opcode(), ArchOpcode::ArchJmp) }

    #[inline]
    pub unsafe fn is_ret(&self) -> bool { matches!(self.arch_opcode(), ArchOpcode::ArchRet) }

    #[inline]
    pub unsafe fn is_tail_call(&self) -> bool {
        self.arch_opcode() as i32 <= ArchOpcode::ArchTailCallWasmIndirect as i32
    }

    #[inline]
    // DCHECK(IsCallWithDescriptorFlags());
    // DCHECK(MiscField::is_valid(flag));
    pub unsafe fn has_call_descriptor_flag(&self, flag: CallDescriptorFlag) -> bool {
        (<BitField<i32, 23, 9>>::decode::<{ <BitField<i32, 23, 9>>::MASK_I32 }, { BIT_FIELD_SHIFT_23 }>(self.opcode())
            & flag as i32)
            != 0
    }

    #[inline]
    pub unsafe fn wasm_signature_hash_input_index(&self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        match self.arch_opcode() {
            ArchOpcode::ArchCallWasmFunctionIndirect => self
                .input_count()
                .wrapping_sub(1)
                .wrapping_sub(self.has_call_descriptor_flag(CallDescriptorFlag::HasExceptionHandler) as usize)
                .wrapping_sub(
                    (3 * self.has_call_descriptor_flag(CallDescriptorFlag::HAS_EFFECT_HANDLER) as i32) as usize,
                ),
            ArchOpcode::ArchTailCallWasmIndirect => self.input_count().wrapping_sub(3),
            _ => unreachable!(),
        }
    }

    /// For call instructions, computes the index of the CodeEntrypointTag input.
    #[inline]
    pub unsafe fn code_enrypoint_tag_input_index(&self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        match self.arch_opcode() {
            ArchOpcode::ArchCallCodeObject => self
                .input_count()
                .wrapping_sub(1)
                .wrapping_sub(self.has_call_descriptor_flag(CallDescriptorFlag::HasExceptionHandler) as usize)
                .wrapping_sub(
                    (3 * self.has_call_descriptor_flag(CallDescriptorFlag::HAS_EFFECT_HANDLER) as i32) as usize,
                ),
            ArchOpcode::ArchTailCallCodeObject => self.input_count().wrapping_sub(3),
            _ => unreachable!(),
        }
    }

    /// For JS call instructions, computes the index of the expected parameter
    /// count input.
    #[inline]
    pub unsafe fn js_call_expected_parameter_count_input_index(&self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        self.input_count()
            .wrapping_sub(1)
            .wrapping_sub(self.has_call_descriptor_flag(CallDescriptorFlag::HasExceptionHandler) as usize)
            .wrapping_sub((3 * self.has_call_descriptor_flag(CallDescriptorFlag::HAS_EFFECT_HANDLER) as i32) as usize)
    }
}

impl GapPosition {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LAST_GAP_POSITION as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Instruction {
    #[inline]
    pub unsafe fn get_or_create_parallel_move(&self, pos: GapPosition, zone: Ptr<Zone>) -> Ptr<ParallelMove> {
        if (*self.parallel_moves.p().cast::<Ptr<ParallelMove>>().offset(pos as isize)).is_null() {
            *self.parallel_moves.p().cast::<Ptr<ParallelMove>>().offset(pos as isize).m() =
                zone.make(ParallelMove::new(zone));
        }
        *self.parallel_moves.p().cast::<Ptr<ParallelMove>>().offset(pos as isize)
    }

    #[inline]
    pub unsafe fn get_parallel_move_mut(&self, pos: GapPosition) -> Ptr<ParallelMove> {
        *self.parallel_moves.p().cast::<Ptr<ParallelMove>>().offset(pos as isize)
    }

    #[inline]
    pub unsafe fn get_parallel_move(&self, pos: GapPosition) -> Ptr<ParallelMove> {
        *self.parallel_moves.p().cast::<Ptr<ParallelMove>>().offset(pos as isize)
    }

    #[inline]
    pub unsafe fn parallel_moves(&self) -> Ptr<Ptr<ParallelMove>> { self.parallel_moves[0].p() }

    #[inline]
    pub unsafe fn parallel_moves_mut(&self) -> Ptr<Ptr<ParallelMove>> { self.parallel_moves[0].p() }

    /// The block_id may be invalidated in JumpThreading. It is only important for
    /// register allocation, to avoid searching for blocks from instruction
    /// indexes.
    #[inline]
    pub unsafe fn block(&self) -> Ptr<InstructionBlock> { self.block }

    #[inline]
    pub unsafe fn set_block(&self, block: Ptr<InstructionBlock>) {
        rt::dcheck!(!block.is_null());
        self.m().block = block;
    }

    pub const MAX_OUTPUT_COUNT: usize = <BitField<usize, 0, 8>>::MAX as usize;

    pub const MAX_INPUT_COUNT: usize = <BitField<usize, 8, 16>>::MAX as usize;

    pub const MAX_TEMP_COUNT: usize = <BitField<usize, 24, 6>>::MAX as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RpoNumber {
    pub index: i32,
}

impl RpoNumber {
    pub const INVALID_RPO_NUMBER: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self { Self { index: Self::INVALID_RPO_NUMBER } }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn to_int(self) -> i32 { self.index }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn to_size(self) -> usize { self.index as usize }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.index >= 0 }

    #[inline]
    pub unsafe fn from_int(index: i32) -> Self { Self::with_index(index) }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::with_index(Self::INVALID_RPO_NUMBER) }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn is_next(self, other: Self) -> bool { other.index == self.index.wrapping_add(1) }

    #[inline]
    // DCHECK(is_valid());
    pub unsafe fn next(self) -> Self { Self::with_index(self.index.wrapping_add(1)) }

    /// Comparison operators.
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.index == other.index }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.index != other.index }

    #[inline]
    pub unsafe fn gt(self, other: Self) -> bool { self.index > other.index }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.index < other.index }

    #[inline]
    pub unsafe fn le(self, other: Self) -> bool { self.index <= other.index }

    #[inline]
    pub unsafe fn ge(self, other: Self) -> bool { self.index >= other.index }

    #[inline]
    pub unsafe fn with_index(index: i32) -> Self { Self { index } }
}

rt::forward!(RpoNumber as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Constant {
    pub type_: ConstantType,
    pub rmode: RelocInfoMode,
    pub value: isize,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstantType {
    Int32,
    Int64,
    Float32,
    Float64,
    ExternalReference,
    CompressedHeapObject,
    HeapObject,
    RpoNumber,
}

impl Constant {
    #[inline]
    pub unsafe fn new(v: isize) -> Self { Self { type_: ConstantType::Int64, rmode: RelocInfoMode::NO_INFO, value: v } }

    #[inline]
    pub unsafe fn from_f32(v: f32) -> Self {
        Self { type_: ConstantType::Float32, rmode: RelocInfoMode::NO_INFO, value: bit_cast::<i32, _>(v.p()) as isize }
    }

    #[inline]
    pub unsafe fn from_float32(v: Float32) -> Self {
        Self { type_: ConstantType::Float32, rmode: RelocInfoMode::NO_INFO, value: v.get_bits() as isize }
    }

    #[inline]
    pub unsafe fn from_f64(v: f64) -> Self {
        Self { type_: ConstantType::Float64, rmode: RelocInfoMode::NO_INFO, value: bit_cast(v.p()) }
    }

    #[inline]
    pub unsafe fn from_float64(v: Float64) -> Self {
        Self { type_: ConstantType::Float64, rmode: RelocInfoMode::NO_INFO, value: v.get_bits() as isize }
    }

    #[inline]
    pub unsafe fn from_external_reference(ref_: ExternalReference) -> Self {
        Self {
            type_: ConstantType::ExternalReference,
            rmode: RelocInfoMode::NO_INFO,
            value: bit_cast(Ptr::to(&mut ref_.raw())),
        }
    }

    #[inline]
    pub unsafe fn with_obj(obj: Handle_2<HeapObject>, is_compressed: bool) -> Self {
        Self {
            type_: if is_compressed { ConstantType::CompressedHeapObject } else { ConstantType::HeapObject },
            rmode: RelocInfoMode::NO_INFO,
            value: bit_cast(obj.p()),
        }
    }

    #[inline]
    pub unsafe fn from_rpo_number(rpo: RpoNumber) -> Self {
        Self { type_: ConstantType::RpoNumber, rmode: RelocInfoMode::NO_INFO, value: rpo.to_int() as isize }
    }

    #[inline]
    pub unsafe fn type_(self) -> ConstantType { self.type_ }

    #[inline]
    pub unsafe fn rmode(self) -> RelocInfoMode { self.rmode }

    #[inline]
    pub unsafe fn fits_in_int32(self) -> bool {
        if matches!(self.type_(), ConstantType::Int32) {
            return true;
        }
        rt::dcheck!(matches!(self.type_(), ConstantType::Int64));
        self.value >= i32::MIN as isize && self.value <= i32::MAX as isize
    }

    #[inline]
    pub unsafe fn to_int32(self) -> i32 {
        rt::dcheck!(self.fits_in_int32());
        let value = self.value as i32;
        rt::dcheck!(self.value == value as isize);
        value
    }

    #[inline]
    pub unsafe fn to_int64(self) -> isize {
        if matches!(self.type_(), ConstantType::Int32) {
            return self.to_int32() as isize;
        }
        rt::dcheck!(matches!(self.type_(), ConstantType::Int64));
        self.value
    }

    #[inline]
    pub unsafe fn to_float32(self) -> f32 {
        // TODO(ahaas): We should remove this function. If value has the bit
        // representation of a signalling NaN, then returning it as float can cause
        // the signalling bit to flip, and value is returned as a quiet NaN.
        rt::dcheck!(matches!(self.type_(), ConstantType::Float32));
        bit_cast(Ptr::to(&mut (self.value as i32)))
    }

    /// TODO(ahaas): All callers of to_float32() should call this function instead
    /// to preserve signaling NaNs.
    #[inline]
    // DCHECK_EQ(kFloat32, type());
    pub unsafe fn to_float32_safe(self) -> Float32 { Float32::from_bits(self.value as u32) }

    #[inline]
    // DCHECK_EQ(kFloat64, type());
    pub unsafe fn to_float64(&self) -> Double { Double::from_usize(bit_cast::<usize, _>(self.value.p())) }

    #[inline]
    // DCHECK_EQ(kExternalReference, type());
    pub unsafe fn to_external_reference(self) -> ExternalReference {
        ExternalReference::from_raw_address(self.value as usize)
    }

    #[inline]
    // DCHECK_EQ(RpoNumber, type());
    pub unsafe fn to_rpo_number(self) -> RpoNumber { RpoNumber::from_int(self.value as i32) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StateValueKind {
    ArgumentsElements,
    ArgumentsLength,
    RestLength,
    Plain,
    OptimizedOut,
    NestedObject,
    Duplicate,
    StringConcat,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueDescriptor {
    pub kind: StateValueKind,
    pub type_: MachineType,
    pub offset: i32,
    pub id: usize,
}

impl StateValueDescriptor {
    #[inline(always)]
    pub unsafe fn args_type(&self) -> Ptr<CreateArgumentsType> {
        Ptr::new(&raw const self.id as *mut CreateArgumentsType)
    }
}

impl StateValueDescriptor {
    #[inline]
    pub unsafe fn arguments_elements(type_: CreateArgumentsType) -> Self {
        let descr = Self::new(StateValueKind::ArgumentsElements, MachineType::AnyTagged());
        *descr.args_type().m() = type_;
        descr
    }

    #[inline]
    pub unsafe fn arguments_length() -> Self { Self::new(StateValueKind::ArgumentsLength, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn rest_length() -> Self { Self::new(StateValueKind::RestLength, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn plain(type_: MachineType) -> Self { Self::new(StateValueKind::Plain, type_) }

    /// A 32-bit integer that is {offset} more than the operand.
    #[inline]
    pub unsafe fn plain_with_offset(type_: MachineType, offset: i32) -> Self {
        let mut descr = Self::new(StateValueKind::Plain, type_);
        descr.offset = offset;
        descr
    }

    #[inline]
    pub unsafe fn optimized_out() -> Self { Self::new(StateValueKind::OptimizedOut, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn recursive(id: usize) -> Self {
        let mut descr = Self::new(StateValueKind::NestedObject, MachineType::AnyTagged());
        descr.id = id;
        descr
    }

    #[inline]
    pub unsafe fn duplicate(id: usize) -> Self {
        let mut descr = Self::new(StateValueKind::Duplicate, MachineType::AnyTagged());
        descr.id = id;
        descr
    }

    #[inline]
    pub unsafe fn string_concat(id: usize) -> Self {
        let mut descr = Self::new(StateValueKind::StringConcat, MachineType::AnyTagged());
        descr.id = id;
        descr
    }

    #[inline]
    pub unsafe fn is_arguments_elements(self) -> bool { matches!(self.kind, StateValueKind::ArgumentsElements) }

    #[inline]
    pub unsafe fn is_arguments_length(self) -> bool { matches!(self.kind, StateValueKind::ArgumentsLength) }

    #[inline]
    pub unsafe fn is_rest_length(self) -> bool { matches!(self.kind, StateValueKind::RestLength) }

    #[inline]
    pub unsafe fn is_plain(self) -> bool { matches!(self.kind, StateValueKind::Plain) }

    #[inline]
    pub unsafe fn is_nested_object(self) -> bool { matches!(self.kind, StateValueKind::NestedObject) }

    #[inline]
    pub unsafe fn is_nested(self) -> bool {
        matches!(self.kind, StateValueKind::NestedObject | StateValueKind::StringConcat)
    }

    #[inline]
    pub unsafe fn is_duplicate(self) -> bool { matches!(self.kind, StateValueKind::Duplicate) }

    #[inline]
    pub unsafe fn is_string_concat(self) -> bool { matches!(self.kind, StateValueKind::StringConcat) }

    #[inline]
    pub unsafe fn type_(self) -> MachineType { self.type_ }

    #[inline]
    // DCHECK(is_plain());
    pub unsafe fn offset(self) -> i32 { self.offset }

    #[inline]
    // DCHECK(kind == StateValueKind::Duplicate || kind == StateValueKind::NestedObject || kind ==
    //     StateValueKind::StringConcat);
    pub unsafe fn id(self) -> usize { self.id }

    #[inline]
    // DCHECK(kind == StateValueKind::ArgumentsElements);
    pub unsafe fn arguments_type(self) -> CreateArgumentsType { *self.args_type() }

    #[inline]
    pub unsafe fn new(kind: StateValueKind, type_: MachineType) -> Self { Self { kind, type_, offset: 0, id: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueList {
    pub fields: ZoneVector<StateValueDescriptor>,
    pub nested: ZoneVector<Ptr<StateValueList>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueListValue {
    pub desc: Ptr<StateValueDescriptor>,
    pub nested: Ptr<StateValueList>,
}

impl StateValueListValue {
    #[inline]
    pub unsafe fn new(desc: Ptr<StateValueDescriptor>, nested: Ptr<StateValueList>) -> Self { Self { desc, nested } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueListIterator {
    pub field_iterator: Ptr<StateValueDescriptor>,
    pub nested_iterator: Ptr<Ptr<StateValueList>>,
}

impl StateValueListIterator {
    /// Bare minimum of operators needed for range iteration.
    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.field_iterator != other.field_iterator }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        if self.field_iterator.is_nested() {
            self.m().nested_iterator = self.nested_iterator.add(1);
        }
        self.m().field_iterator = self.field_iterator.add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn deref(&self) -> StateValueListValue {
        let desc = self.field_iterator;
        let nested: Ptr<StateValueList> = if desc.is_nested() { *self.nested_iterator } else { Ptr::null() };
        StateValueListValue::new(desc, nested)
    }

    #[inline]
    pub unsafe fn new(it: Ptr<StateValueDescriptor>, nested: Ptr<Ptr<StateValueList>>) -> Self {
        Self { field_iterator: it, nested_iterator: nested }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueListSlice {
    pub start_position: Ptr<StateValueDescriptor>,
    pub fields_count: usize,
}

impl StateValueList {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { fields: ZoneVector::new(zone), nested: ZoneVector::new(zone) } }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.fields.size() }

    #[inline]
    pub unsafe fn reserve_size(&self, size: usize) { self.fields.reserve(size); }

    #[inline]
    pub unsafe fn push_recursive_field(&self, zone: Ptr<Zone>, id: usize) -> Ptr<Self> {
        self.fields.push_back(Ptr::to(&mut StateValueDescriptor::recursive(id)));
        let nested = zone.make(Self::new(zone));
        self.nested.push_back_copy(nested.p());
        nested
    }

    #[inline]
    pub unsafe fn push_string_concat(&self, zone: Ptr<Zone>, id: usize) -> Ptr<Self> {
        self.fields.push_back(Ptr::to(&mut StateValueDescriptor::string_concat(id)));
        let nested = zone.make(Self::new(zone));
        self.nested.push_back_copy(nested.p());
        nested
    }

    #[inline]
    pub unsafe fn push_arguments_elements(&self, type_: CreateArgumentsType) {
        self.fields.push_back(Ptr::to(&mut StateValueDescriptor::arguments_elements(type_)));
    }

    #[inline]
    pub unsafe fn push_arguments_length(&self) {
        self.fields.push_back(Ptr::to(&mut StateValueDescriptor::arguments_length()));
    }

    #[inline]
    pub unsafe fn push_rest_length(&self) { self.fields.push_back(Ptr::to(&mut StateValueDescriptor::rest_length())); }

    #[inline]
    pub unsafe fn push_duplicate(&self, id: usize) {
        self.fields.push_back(Ptr::to(&mut StateValueDescriptor::duplicate(id)));
    }

    #[inline]
    pub unsafe fn push_plain(&self, type_: MachineType) {
        self.fields.push_back(Ptr::to(&mut StateValueDescriptor::plain(type_)));
    }

    #[inline]
    pub unsafe fn push_plain_with_offset(&self, type_: MachineType, offset: i32) {
        self.fields.push_back(Ptr::to(&mut StateValueDescriptor::plain_with_offset(type_, offset)));
    }

    #[inline]
    pub unsafe fn push_optimized_out(&self, num: usize) {
        self.fields.insert_ptr(self.fields.end_mut(), num, Ptr::to(&mut StateValueDescriptor::optimized_out()));
    }

    #[inline]
    pub unsafe fn begin(&self) -> StateValueListIterator {
        StateValueListIterator::new(self.fields.begin_mut(), self.nested.begin_mut())
    }

    #[inline]
    pub unsafe fn end(&self) -> StateValueListIterator {
        StateValueListIterator::new(self.fields.end_mut(), self.nested.end_mut())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateDescriptor {
    pub type_: FrameStateType,
    pub bailout_id: BytecodeOffset,
    pub frame_state_combine: OutputFrameStateCombine,
    pub parameters_count: u16,
    pub max_arguments: u16,
    pub locals_count: usize,
    pub stack_count: usize,
    pub total_conservative_frame_size_in_bytes: usize,
    pub values: StateValueList,
    pub shared_info: MaybeHandle<SharedFunctionInfo>,
    pub bytecode_array: MaybeHandle<BytecodeArray>,
    pub outer_state: Ptr<FrameStateDescriptor>,
    pub wasm_function_index: u32,
}

impl FrameStateDescriptor {
    #[inline]
    pub unsafe fn type_(&self) -> FrameStateType { self.type_ }

    #[inline]
    pub unsafe fn bailout_id(&self) -> BytecodeOffset { self.bailout_id }

    #[inline]
    pub unsafe fn state_combine(&self) -> OutputFrameStateCombine { self.frame_state_combine }

    #[inline]
    pub unsafe fn parameters_count(&self) -> u16 { self.parameters_count }

    #[inline]
    pub unsafe fn max_arguments(&self) -> u16 { self.max_arguments }

    #[inline]
    pub unsafe fn locals_count(&self) -> usize { self.locals_count }

    #[inline]
    pub unsafe fn stack_count(&self) -> usize { self.stack_count }

    #[inline]
    pub unsafe fn shared_info(&self) -> MaybeHandle<SharedFunctionInfo> { self.shared_info }

    #[inline]
    pub unsafe fn bytecode_array(&self) -> MaybeHandle<BytecodeArray> { self.bytecode_array }

    #[inline]
    pub unsafe fn outer_state(&self) -> Ptr<Self> { self.outer_state }

    #[inline]
    pub unsafe fn has_closure(&self) -> bool {
        !matches!(self.type_, FrameStateType::LiftoffFunction | FrameStateType::ConstructInvokeStub)
    }

    #[inline]
    pub unsafe fn has_context(&self) -> bool {
        // TODO(mliedtke): Should we skip the context for the FrameState of
        // inlined wasm functions?
        // V8_ENABLE_WEBASSEMBLY
        FrameStateFunctionInfo::is_js_function_type(self.type_)
            || matches!(
                self.type_,
                FrameStateType::BuiltinContinuation
                    | FrameStateType::JSToWasmBuiltinContinuation
                    | FrameStateType::WasmInlinedIntoJS
                    | FrameStateType::ConstructCreateStub
                    | FrameStateType::ConstructInvokeStub
            )
    }

    /// Returns an overapproximation of the unoptimized stack frame size in bytes,
    /// as later produced by the deoptimizer. Considers both this and the chain of
    /// outer states.
    #[inline]
    pub unsafe fn total_conservative_frame_size_in_bytes(&self) -> usize { self.total_conservative_frame_size_in_bytes }

    #[inline]
    // DCHECK(wasm_function_index != std::numeric_limits<uint32_t>::max());
    pub unsafe fn get_wasm_function_index(&self) -> u32 { self.wasm_function_index }

    #[inline]
    pub unsafe fn get_state_value_descriptors(&self) -> Ptr<StateValueList> { self.values.p() }

    pub const IMPOSSIBLE_VALUE: i32 = 0xdead;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmFrameStateDescriptor {
    pub type_: FrameStateType,
    pub bailout_id: BytecodeOffset,
    pub frame_state_combine: OutputFrameStateCombine,
    pub parameters_count: u16,
    pub max_arguments: u16,
    pub locals_count: usize,
    pub stack_count: usize,
    pub total_conservative_frame_size_in_bytes: usize,
    pub values: StateValueList,
    pub shared_info: MaybeHandle<SharedFunctionInfo>,
    pub bytecode_array: MaybeHandle<BytecodeArray>,
    pub outer_state: Ptr<FrameStateDescriptor>,
    pub wasm_function_index: u32,
    pub return_kind: optional_2<ValueKind>,
}

impl JSToWasmFrameStateDescriptor {
    #[inline]
    pub unsafe fn return_kind(&self) -> optional_2<ValueKind> { self.return_kind }
}

rt::derives!(JSToWasmFrameStateDescriptor as FrameStateDescriptor);

/// A deoptimization entry is a pair of the reason why we deoptimize and the
/// frame state descriptor that we have to go back to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationEntry {
    pub descriptor: Ptr<FrameStateDescriptor>,
    pub kind: DeoptimizeKind,
    pub reason: DeoptimizeReason,
    pub feedback: FeedbackSource,
}

impl DeoptimizationEntry {
    #[inline]
    pub unsafe fn new(
        descriptor: Ptr<FrameStateDescriptor>,
        kind: DeoptimizeKind,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
    ) -> Self {
        let this = Self { descriptor, kind, reason, feedback };
        this
    }

    #[inline]
    pub unsafe fn descriptor(&self) -> Ptr<FrameStateDescriptor> { self.descriptor }

    #[inline]
    pub unsafe fn kind(&self) -> DeoptimizeKind { self.kind }

    #[inline]
    pub unsafe fn reason(&self) -> DeoptimizeReason { self.reason }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiInstruction {
    pub virtual_register: i32,
    pub output: InstructionOperand,
    pub operands: IntVector,
}

impl PhiInstruction {
    #[inline]
    pub unsafe fn virtual_register(&self) -> i32 { self.virtual_register }

    #[inline]
    pub unsafe fn operands(&self) -> Ptr<IntVector> { self.operands.p() }

    /// TODO(dcarney): this has no real business being here, since it's internal to
    /// the register allocator, but putting it here was convenient.
    #[inline]
    pub unsafe fn output(&self) -> Ptr<InstructionOperand> { self.output.p() }

    #[inline]
    pub unsafe fn output_mut(&self) -> Ptr<InstructionOperand> { self.output.p() }
}

/// Analogue of BasicBlock for Instructions instead of Nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBlock {
    pub successors: ZoneVector<RpoNumber>,
    pub predecessors: ZoneVector<RpoNumber>,
    pub phis: ZoneVector<Ptr<PhiInstruction>>,
    /// Assembly order number.
    pub ao_number: RpoNumber,
    pub rpo_number: RpoNumber,
    pub loop_header: RpoNumber,
    pub loop_end: RpoNumber,
    pub pgo_execution_count: usize,
    pub dominator: RpoNumber,
    /// start index of arch-specific code.
    pub code_start: i32,
    /// end index of arch-specific code.
    pub code_end: i32,
    pub bits_132: u8,
    pub bits_133: u8,
}

impl InstructionBlock {
    /// Block contains deferred code.
    #[inline(always)]
    pub unsafe fn deferred(&self) -> bool { rt::bits_get(&raw const self.bits_132, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_deferred(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 0, 1, value as u8)
    }

    /// Block is a handler entry point.
    #[inline(always)]
    pub unsafe fn handler(&self) -> bool { rt::bits_get(&raw const self.bits_132, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_handler(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 1, 1, value as u8)
    }

    /// Block is a table switch target, implying an
    ///  indirect jump.
    #[inline(always)]
    pub unsafe fn table_switch_target(&self) -> bool { rt::bits_get(&raw const self.bits_132, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_table_switch_target_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 2, 1, value as u8)
    }

    /// insert switch target alignment before
    /// this block
    #[inline(always)]
    pub unsafe fn align_switch_targets(&self) -> bool { rt::bits_get(&raw const self.bits_132, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_switch_targets_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 3, 1, value as u8)
    }

    /// insert branch target alignment before
    /// this block
    #[inline(always)]
    pub unsafe fn align_branch_targets(&self) -> bool { rt::bits_get(&raw const self.bits_132, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_branch_targets_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 4, 1, value as u8)
    }

    /// insert loop header alignment before this
    /// block
    #[inline(always)]
    pub unsafe fn align_loop_headers(&self) -> bool { rt::bits_get(&raw const self.bits_132, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_loop_headers_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 5, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn needs_frame_bit(&self) -> bool { rt::bits_get(&raw const self.bits_132, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_needs_frame(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 6, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn must_construct_frame_bit(&self) -> bool { rt::bits_get(&raw const self.bits_132, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_must_construct_frame(&self, value: bool) {
        rt::bits_set((&raw const self.bits_132).cast_mut(), 7, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn must_deconstruct_frame_bit(&self) -> bool { rt::bits_get(&raw const self.bits_133, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_must_deconstruct_frame(&self, value: bool) {
        rt::bits_set((&raw const self.bits_133).cast_mut(), 0, 1, value as u8)
    }

    /// Just for cleaner code comments.
    #[inline(always)]
    pub unsafe fn omitted_by_jump_threading_bit(&self) -> bool { rt::bits_get(&raw const self.bits_133, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_omitted_by_jump_threading_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits_133).cast_mut(), 1, 1, value as u8)
    }
}

impl InstructionBlock {
    /// Instruction indexes (used by the register allocator).
    #[inline]
    // DCHECK_LE(0, code_start);
    // DCHECK_LT(0, code_end);
    // DCHECK_GE(code_end, code_start);
    pub unsafe fn first_instruction_index(&self) -> i32 { self.code_start }

    #[inline]
    // DCHECK_LE(0, code_start);
    // DCHECK_LT(0, code_end);
    // DCHECK_GE(code_end, code_start);
    pub unsafe fn last_instruction_index(&self) -> i32 { self.code_end.wrapping_sub(1) }

    #[inline]
    pub unsafe fn code_start(&self) -> i32 { self.code_start }

    #[inline]
    pub unsafe fn set_code_start(&self, start: i32) { self.m().code_start = start; }

    #[inline]
    pub unsafe fn code_end(&self) -> i32 { self.code_end }

    #[inline]
    pub unsafe fn set_code_end(&self, end: i32) { self.m().code_end = end; }

    #[inline]
    pub unsafe fn is_deferred(&self) -> bool { self.deferred() }

    #[inline]
    pub unsafe fn is_handler(&self) -> bool { self.handler() }

    #[inline]
    pub unsafe fn mark_handler(&self) { self.set_handler(true); }

    #[inline]
    pub unsafe fn unmark_handler(&self) { self.set_handler(false); }

    #[inline]
    pub unsafe fn ao_number(&self) -> RpoNumber { self.ao_number }

    #[inline]
    pub unsafe fn rpo_number(&self) -> RpoNumber { self.rpo_number }

    #[inline]
    pub unsafe fn loop_header(&self) -> RpoNumber { self.loop_header }

    #[inline]
    // DCHECK(is_loop_header());
    pub unsafe fn loop_end(&self) -> RpoNumber { self.loop_end }

    #[inline]
    pub unsafe fn is_loop_header(&self) -> bool { self.loop_end.is_valid() }

    #[inline]
    pub unsafe fn is_table_switch_target(&self) -> bool { self.table_switch_target() }

    #[inline]
    pub unsafe fn should_align_switch_target(&self) -> bool { self.align_switch_targets() }

    #[inline]
    pub unsafe fn should_align_branch_target(&self) -> bool { self.align_branch_targets() }

    #[inline]
    pub unsafe fn should_align_loop_header(&self) -> bool { self.align_loop_headers() }

    #[inline]
    pub unsafe fn is_loop_header_in_assembly_order(&self) -> bool { self.align_loop_headers() }

    #[inline]
    pub unsafe fn omitted_by_jump_threading(&self) -> bool { self.omitted_by_jump_threading_bit() }

    #[inline]
    pub unsafe fn set_omitted_by_jump_threading(&self) { self.set_omitted_by_jump_threading_bits(true); }

    #[inline]
    pub unsafe fn predecessors_mut(&self) -> Ptr<ZoneVector<RpoNumber>> { self.predecessors.p() }

    #[inline]
    pub unsafe fn predecessors(&self) -> Ptr<ZoneVector<RpoNumber>> { self.predecessors.p() }

    #[inline]
    pub unsafe fn predecessor_count(&self) -> usize { self.predecessors.size() }

    #[inline]
    pub unsafe fn successors_mut(&self) -> Ptr<ZoneVector<RpoNumber>> { self.successors.p() }

    #[inline]
    pub unsafe fn successors(&self) -> Ptr<ZoneVector<RpoNumber>> { self.successors.p() }

    #[inline]
    pub unsafe fn successor_count(&self) -> usize { self.successors.size() }

    #[inline]
    pub unsafe fn dominator(&self) -> RpoNumber { self.dominator }

    #[inline]
    pub unsafe fn set_dominator(&self, dominator: RpoNumber) { self.m().dominator = dominator; }

    #[inline]
    pub unsafe fn phis(&self) -> Ptr<ZoneVector<Ptr<PhiInstruction>>> { self.phis.p() }

    #[inline]
    pub unsafe fn phi_at(&self, i: usize) -> Ptr<PhiInstruction> { *self.phis.index(i) }

    #[inline]
    pub unsafe fn add_phi(&self, phi: Ptr<PhiInstruction>) { self.phis.push_back_copy(phi.p()); }

    #[inline]
    pub unsafe fn set_ao_number(&self, ao_number: RpoNumber) { self.m().ao_number = ao_number; }

    #[inline]
    pub unsafe fn set_align_switch_targets(&self, val: bool) { self.set_align_switch_targets_bits(val); }

    #[inline]
    pub unsafe fn set_align_branch_targets(&self, val: bool) { self.set_align_branch_targets_bits(val); }

    #[inline]
    pub unsafe fn set_align_loop_headers(&self, val: bool) { self.set_align_loop_headers_bits(val); }

    #[inline]
    pub unsafe fn set_table_switch_target(&self, val: bool) { self.set_table_switch_target_bits(val); }

    #[inline]
    pub unsafe fn set_pgo_execution_count(&self, count: usize) { self.m().pgo_execution_count = count; }

    #[inline]
    pub unsafe fn pgo_execution_count(&self) -> usize { self.pgo_execution_count }

    #[inline]
    pub unsafe fn set_rpo_number(&self, rpo_number: RpoNumber) { self.m().rpo_number = rpo_number; }

    #[inline]
    pub unsafe fn set_loop_header(&self, head: RpoNumber) { self.m().loop_header = head; }

    #[inline]
    pub unsafe fn set_loop_end(&self, end: RpoNumber) { self.m().loop_end = end; }

    #[inline]
    pub unsafe fn needs_frame(&self) -> bool { self.needs_frame_bit() }

    #[inline]
    pub unsafe fn mark_needs_frame(&self) { self.set_needs_frame(true); }

    #[inline]
    pub unsafe fn must_construct_frame(&self) -> bool { self.must_construct_frame_bit() }

    #[inline]
    pub unsafe fn mark_must_construct_frame(&self) { self.set_must_construct_frame(true); }

    #[inline]
    pub unsafe fn must_deconstruct_frame(&self) -> bool { self.must_deconstruct_frame_bit() }

    #[inline]
    pub unsafe fn mark_must_deconstruct_frame(&self) { self.set_must_deconstruct_frame(true); }

    #[inline]
    pub unsafe fn clear_must_deconstruct_frame(&self) { self.set_must_deconstruct_frame(false); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintableInstructionBlock {
    pub block: Ptr<InstructionBlock>,
    pub code: Ptr<InstructionSequence>,
}

/// Represents architecture-specific generated code before, during, and after
/// register allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequence {
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub instruction_blocks: Ptr<InstructionBlocks>,
    pub ao_blocks: Ptr<InstructionBlocks>,
    pub source_positions: ZoneAbslFlatHashMapSourcePosition,
    pub constants: ConstantMap,
    pub immediates: ZoneVector<Constant>,
    pub rpo_immediates: ZoneVector<RpoNumber>,
    pub instructions: Instructions,
    pub instruction_permutation: Instructions,
    pub next_virtual_register: i32,
    pub reference_maps: ReferenceMaps,
    pub representations: ZoneVector<MachineRepresentation>,
    pub representation_mask: i32,
    pub deoptimization_entries: DeoptimizationVector,
    /// Used at construction time
    pub current_block: Ptr<InstructionBlock>,
}

impl InstructionSequence {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.constants.destroy();
        self.source_positions.destroy();
    }

    #[inline]
    pub unsafe fn virtual_register_count(&self) -> i32 { self.next_virtual_register }

    #[inline]
    pub unsafe fn instruction_blocks(&self) -> Ptr<InstructionBlocks> { self.instruction_blocks }

    #[inline]
    pub unsafe fn ao_blocks(&self) -> Ptr<InstructionBlocks> { self.ao_blocks }

    #[inline]
    pub unsafe fn instruction_block_count(&self) -> i32 { self.instruction_blocks.size() as i32 }

    #[inline]
    pub unsafe fn instruction_block_at_mut(&self, rpo_number: RpoNumber) -> Ptr<InstructionBlock> {
        *self.instruction_blocks.at_mut(rpo_number.to_size())
    }

    #[inline]
    pub unsafe fn last_loop_instruction_index(&self, block: Ptr<InstructionBlock>) -> i32 {
        (*self.instruction_blocks.at_mut(block.loop_end().to_size().wrapping_sub(1))).last_instruction_index()
    }

    #[inline]
    pub unsafe fn instruction_block_at(&self, rpo_number: RpoNumber) -> Ptr<InstructionBlock> {
        *self.instruction_blocks.at_mut(rpo_number.to_size())
    }

    #[inline]
    pub unsafe fn get_instruction_block(&self, instruction_index: i32) -> Ptr<InstructionBlock> {
        (*self.instructions().index(instruction_index as usize)).block()
    }

    #[inline]
    pub unsafe fn default_representation() -> MachineRepresentation { MachineType::PointerRepresentation() }

    #[inline]
    pub unsafe fn is_reference(&self, virtual_register: i32) -> bool {
        can_be_tagged_or_compressed_pointer(self.get_representation(virtual_register))
    }

    #[inline]
    pub unsafe fn is_fp(&self, virtual_register: i32) -> bool {
        is_floating_point(self.get_representation(virtual_register))
    }

    #[inline]
    pub unsafe fn representation_mask(&self) -> i32 { self.representation_mask }

    #[inline]
    pub unsafe fn has_fp_virtual_registers(&self) -> bool {
        let fp_rep_mask: i32 = 2031616;
        (self.representation_mask() & fp_rep_mask) != 0
    }

    #[inline]
    pub unsafe fn has_simd128_virtual_registers(&self) -> bool {
        let simd128_rep_mask: i32 = 524288;
        (self.representation_mask() & simd128_rep_mask) != 0
    }

    #[inline]
    pub unsafe fn has_simd256_virtual_registers(&self) -> bool {
        let simd256_rep_mask: i32 = 1048576;
        (self.representation_mask() & simd256_rep_mask) != 0
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<Ptr<Instruction>> { self.instructions.begin() }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<Ptr<Instruction>> { self.instructions.end() }

    #[inline]
    pub unsafe fn instructions(&self) -> Ptr<Instructions> { self.instructions.p() }

    #[inline]
    pub unsafe fn last_instruction_index(&self) -> i32 { (self.instructions().size() as i32).wrapping_sub(1) }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_GT(instructions.size(), index);
    pub unsafe fn instruction_at(&self, index: i32) -> Ptr<Instruction> { *self.instructions.index(index as usize) }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn reference_maps(&self) -> Ptr<ReferenceMaps> { self.reference_maps.p() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn add_constant(&self, mut virtual_register: i32, mut constant: Constant) {
        // TODO(titzer): allow RPO numbers as constants?
        rt::dcheck!(!matches!(constant.type_(), ConstantType::RpoNumber));
        rt::dcheck!(virtual_register >= 0 && virtual_register < self.next_virtual_register);
        // DCHECK(constants.find(virtual_register) == constants.end());
        <UnorderedMapPairZoneAllocator<i32, Constant, hash<i32>>>::emplace(
            &self.constants,
            virtual_register.p(),
            constant.p(),
        );
    }

    #[inline]
    pub unsafe fn get_constant(&self, virtual_register: i32) -> Constant {
        let it = <UnorderedMapPairZoneAllocator<i32, Constant, hash<i32>>>::find(&self.constants, virtual_register.p());
        // DCHECK(it != constants.end());
        // DCHECK_EQ(virtual_register, it->first);
        it.second
    }

    #[inline]
    pub unsafe fn rpo_immediates(&self) -> Ptr<ZoneVector<RpoNumber>> { self.rpo_immediates.p() }

    #[inline]
    pub unsafe fn add_immediate(&self, constant: Ptr<Constant>) -> ImmediateOperand {
        if RelocInfo::is_no_info(constant.rmode()) {
            if matches!(constant.type_(), ConstantType::RpoNumber) {
                // Ideally we would inline RPO numbers into the operand, however jump-
                // threading modifies RPO values and so we indirect through a vector
                // of rpo_immediates to enable rewriting. We keep this separate from the
                // immediates vector so that we don't repeatedly push the same rpo
                // number.
                let rpo_number = constant.to_rpo_number();
                // DCHECK(!rpo_immediates().at(rpo_number.to_size()).is_valid() || rpo_immediates().at(rpo_number.to_size()) ==
                //     rpo_number);
                *self.rpo_immediates().index_mut(rpo_number.to_size()).m() = rpo_number;
                return ImmediateOperand::new(ImmediateType::INDEXED_RPO, rpo_number.to_int());
            } else if matches!(constant.type_(), ConstantType::Int32) {
                return ImmediateOperand::new(ImmediateType::INLINE_INT32, constant.to_int32());
            } else if matches!(constant.type_(), ConstantType::Int64) && constant.fits_in_int32() {
                return ImmediateOperand::new(ImmediateType::INLINE_INT64, constant.to_int32());
            }
        }
        let index = self.immediates.size() as i32;
        self.immediates.push_back_copy(constant);
        ImmediateOperand::new(ImmediateType::INDEXED_IMM, index)
    }

    #[inline]
    pub unsafe fn get_immediate(&self, op: Ptr<ImmediateOperand>) -> Constant {
        match op.type_() {
            ImmediateType::INLINE_INT32 => {
                rt::local!(v = Constant::construct(op.inline_int32_value()));
                *v
            }
            ImmediateType::INLINE_INT64 => Constant::new(op.inline_int64_value()),
            ImmediateType::INDEXED_RPO => {
                let index = op.indexed_value();
                rt::dcheck!(0 <= index);
                // DCHECK_GT(rpo_immediates.size(), index);
                Constant::from_rpo_number(*self.rpo_immediates.index(index as usize))
            }
            ImmediateType::INDEXED_IMM => {
                let index = op.indexed_value();
                rt::dcheck!(0 <= index);
                // DCHECK_GT(immediates.size(), index);
                *self.immediates.index(index as usize)
            }
        }
    }

    #[inline]
    pub unsafe fn get_deoptimization_entry_count(&self) -> i32 { self.deoptimization_entries.size() as i32 }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn increase_rpo_for_testing(&self, rpo_count: usize) {
        // DCHECK_GE(rpo_count, rpo_immediates().size());
        self.rpo_immediates().resize(rpo_count);
    }

    /// TODO(yolanda): Some of the CHECKs below may be switched to DCHECK. We will
    /// update it after we get some coverage.
    #[inline]
    pub unsafe fn reorder_blocks(&self, permutation: Vector<i32>) {
        check_eq!(
            permutation.size(),
            self.instruction_blocks.size(),
            c"permutation.size() == instruction_blocks_->size()"
        );
        let mut block_permutation =
            self.zone().make(InstructionBlocks::with_size_and_def(permutation.size(), Ptr::null(), self.zone()));
        swap_mut(self.instruction_blocks.p(), block_permutation.p());
        self.instruction_permutation.resize_usize(self.instructions.size());
        swap_mut_zone_vector(self.instruction_permutation.p(), self.instructions.p());
        let mut cur_start: i32 = 0;
        for i in 0..permutation.size() {
            check_ge!(*permutation.index(i), 0, c"permutation[i] >= 0");
            check_lt!(
                *permutation.index(i),
                self.instruction_blocks.size() as i32,
                c"permutation[i] < static_cast<int32_t>(instruction_blocks_->size())"
            );
            *self.instruction_blocks.at_mut(i).m() = *block_permutation.at_mut(*permutation.index(i) as usize);
            let cur_block = *self.instruction_blocks.at_mut(i);
            cur_block.set_rpo_number(RpoNumber::from_int(i as i32));
            let rpo = *self.rpo_immediates().at_mut(*permutation.index(i) as usize);
            if rpo.is_valid() {
                check!(rpo.to_int() == *permutation.index(i), c"rpo.ToInt() == permutation[i]");
                let fw = cur_block.rpo_number();
                if fw.ne(rpo) {
                    *self.rpo_immediates().at_mut(rpo.to_size()).m() = fw;
                }
            }
            let mut cur_end = cur_start;
            let mut j = cur_block.code_start();
            while j < cur_block.code_end() {
                check!(
                    j < self.instruction_permutation.size() as i32,
                    c"j < static_cast<int>(instruction_permutation_.size())"
                );
                let instr = *self.instruction_permutation.at_mut(j as usize);
                check_2!(instr, c"instr");
                check!(cur_end < self.instructions.size() as i32, c"cur_end < static_cast<int>(instructions_.size())");
                *self.instructions.at_mut(cur_end as usize).m() = instr;
                let ref_map = instr.reference_map();
                if !ref_map.is_null() {
                    ref_map.set_instruction_position(cur_end);
                }
                j += 1;
                cur_end = cur_end.wrapping_add(1);
            }
            cur_block.set_code_start(cur_start);
            cur_block.set_code_end(cur_end);
            cur_start = cur_end;
        }
        for i in 0..permutation.size() {
            // Map loop_head, loop_end, dominator, predecessors, successors.
            let cur_block = *self.instruction_blocks.at_mut(i);
            if cur_block.loop_header().is_valid() {
                let old_number = cur_block.loop_header().to_int();
                cur_block.set_loop_header((*block_permutation.at_mut(old_number as usize)).rpo_number());
            }
            if cur_block.is_loop_header() {
                let old_number = cur_block.loop_end().to_int();
                // Ensure the backedge block is always behind the LoopHeader and update
                // the loop end for later Loop Rotation.
                check_ge!(old_number, 1, c"old_number >= 1");
                let backedge_block_new_number =
                    (*block_permutation.at_mut(old_number.wrapping_sub(1) as usize)).rpo_number().to_int();
                let _cmp = cmp_lt_impl(i, backedge_block_new_number);
                rt::check!(_cmp, v8_fatal, c"i < backedge_block_new_number");
                cur_block.set_loop_end(RpoNumber::from_int(backedge_block_new_number.wrapping_add(1)));
            }
            if cur_block.dominator().is_valid() {
                let old_number = cur_block.dominator().to_int();
                cur_block.set_dominator((*block_permutation.at_mut(old_number as usize)).rpo_number());
            }
            let range = cur_block.successors_mut();
            for succ in rt::each(range.begin_mut(), range.end_mut()) {
                let old_number = succ.to_int();
                *succ.m() = (*block_permutation.at_mut(old_number as usize)).rpo_number();
            }
            let range_2 = cur_block.predecessors_mut();
            for pred in rt::each(range_2.begin_mut(), range_2.end_mut()) {
                let old_number = pred.to_int();
                *pred.m() = (*block_permutation.at_mut(old_number as usize)).rpo_number();
            }
        }
        // jump-threading will update assembly order using ao_blocks. Need to
        // reorder the ao_blocks too.
        self.recompute_assembly_order_for_testing();
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for InstructionSequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSequence) { InstructionSequence::destroy(&*this) }
}

pub const CONDITIONAL_TRAP_END_OFFSET_OF_CONDITION: usize = 3;

pub const BRANCH_END_OFFSET_OF_FALSE_BLOCK: usize = 1;

pub const BRANCH_END_OFFSET_OF_TRUE_BLOCK: usize = 2;

pub const CONDITIONAL_BRANCH_END_OFFSET_OF_CONDITION: usize = 4;

pub static GET_REG_CONFIG: rt::Global<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Global::new(Some(RegisterConfiguration::default_plain));

pub unsafe fn commute_flags_condition(condition: FlagsCondition) -> FlagsCondition {
    match condition {
        FlagsCondition::SignedLessThan => FlagsCondition::SignedGreaterThan,
        FlagsCondition::SignedGreaterThanOrEqual => FlagsCondition::SignedLessThanOrEqual,
        FlagsCondition::SignedLessThanOrEqual => FlagsCondition::SignedGreaterThanOrEqual,
        FlagsCondition::SignedGreaterThan => FlagsCondition::SignedLessThan,
        FlagsCondition::UnsignedLessThan => FlagsCondition::UnsignedGreaterThan,
        FlagsCondition::UnsignedGreaterThanOrEqual => FlagsCondition::UnsignedLessThanOrEqual,
        FlagsCondition::UnsignedLessThanOrEqual => FlagsCondition::UnsignedGreaterThanOrEqual,
        FlagsCondition::UnsignedGreaterThan => FlagsCondition::UnsignedLessThan,
        FlagsCondition::FloatLessThanOrUnordered => FlagsCondition::FloatGreaterThanOrUnordered,
        FlagsCondition::FloatGreaterThanOrEqual => FlagsCondition::FloatLessThanOrEqual,
        FlagsCondition::FloatLessThanOrEqual => FlagsCondition::FloatGreaterThanOrEqual,
        FlagsCondition::FloatGreaterThanOrUnordered => FlagsCondition::FloatLessThanOrUnordered,
        FlagsCondition::FloatLessThan => FlagsCondition::FloatGreaterThan,
        FlagsCondition::FloatGreaterThanOrEqualOrUnordered => FlagsCondition::FloatLessThanOrEqualOrUnordered,
        FlagsCondition::FloatLessThanOrEqualOrUnordered => FlagsCondition::FloatGreaterThanOrEqualOrUnordered,
        FlagsCondition::FloatGreaterThan => FlagsCondition::FloatLessThan,
        FlagsCondition::PositiveOrZero | FlagsCondition::Negative => unreachable!(),
        FlagsCondition::Equal
        | FlagsCondition::NotEqual
        | FlagsCondition::Overflow
        | FlagsCondition::NotOverflow
        | FlagsCondition::UnorderedEqual
        | FlagsCondition::UnorderedNotEqual
        | FlagsCondition::IsNaN
        | FlagsCondition::IsNotNaN => condition,
    }
}

impl InstructionOperand {
    pub unsafe fn interferes_with_slow(&self, other: Ptr<Self>) -> bool {
        rt::dcheck!(self.has_complex_aliasing() || other.has_complex_aliasing());
        if matches!(FP_ALIASING, AliasingKind::Combine) && self.is_fp_register() && other.is_fp_register() {
            let loc = LocationOperand::cast(self.p());
            let other_loc = LocationOperand::cast_instruction_operand(other);
            let rep = loc.representation();
            let other_rep = other_loc.representation();
            if rep == other_rep {
                return self.equals_canonicalized(other);
            }
            // FP register-register interference.
            return (*rt::known(*GET_REG_CONFIG.p())()).are_aliases(
                rep,
                loc.register_code(),
                other_rep,
                other_loc.register_code(),
            );
        }
        if self.is_any_stack_slot() && other.is_any_stack_slot() {
            // Complex multi-slot operand interference:
            // - slots of different FP reps can alias because the gap resolver may break
            //   a move into 2 or 4 equivalent smaller moves,
            // - stack layout can be rearranged for tail calls.
            let loc = LocationOperand::cast(self.p());
            let other_loc = LocationOperand::cast_instruction_operand(other);
            let index_hi = loc.index();
            let index_lo = index_hi.wrapping_sub(loc.num_stack_slots()).wrapping_add(1);
            let other_index_hi = other_loc.index();
            let other_index_lo = other_index_hi.wrapping_sub(other_loc.num_stack_slots()).wrapping_add(1);
            return other_index_hi >= index_lo && index_hi >= other_index_lo;
        }
        false
    }
}

impl LocationOperand {
    /// Return true if the locations can be moved to one another.
    pub unsafe fn is_compatible(&self, op: Ptr<Self>) -> bool {
        if self.is_register() || self.is_stack_slot() {
            op.is_register() || op.is_stack_slot()
        } else if !matches!(FP_ALIASING, AliasingKind::Combine) {
            // A backend may choose to generate the same instruction sequence regardless
            // of the FP representation. As a result, we can relax the compatibility and
            // allow a Double to be moved in a Float for example. However, this is only
            // allowed if registers do not overlap.
            (self.is_fp_register() || self.is_fp_stack_slot()) && (op.is_fp_register() || op.is_fp_stack_slot())
        } else if self.is_float_register() || self.is_float_stack_slot() {
            op.is_float_register() || op.is_float_stack_slot()
        } else if self.is_double_register() || self.is_double_stack_slot() {
            op.is_double_register() || op.is_double_stack_slot()
        } else {
            (self.is_simd128_register() || self.is_simd128_stack_slot())
                && (op.is_simd128_register() || op.is_simd128_stack_slot())
        }
    }
}

impl InstructionOperand {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(&self) {
        rt::object!(t = StdoutStream::construct());
        shl_3(t, self.p()).cast::<ostream>().shl(Some(endl_plain));
    }
}

pub unsafe fn print_instruction_operand(os: Ptr<ostream>, op: Ptr<InstructionOperand>) -> Ptr<ostream> {
    match op.kind() {
        InstructionOperandKind::UNALLOCATED => {
            let unalloc = UnallocatedOperand::cast(op);
            print_str(os, c"v".p()).shl_i32(unalloc.virtual_register());
            if matches!(unalloc.basic_policy(), BasicPolicy::FIXED_SLOT) {
                return print_str(print_str(os, c"(=".p()).shl_i32(unalloc.fixed_slot_index()), c"S)".p());
            }
            match unalloc.extended_policy() {
                ExtendedPolicy::NONE => os,
                ExtendedPolicy::FIXED_REGISTER => print_str(
                    print_register(
                        print_str(os, c"(=".p()),
                        RegisterBase::from_code(unalloc.fixed_register_index() as i8),
                    ),
                    c")".p(),
                ),
                ExtendedPolicy::FIXED_FP_REGISTER => print_str(
                    print_str(
                        print_str(os, c"(=".p()),
                        if unalloc.is_simd128_register() {
                            register_name_xmm_register(RegisterBase::from_code(unalloc.fixed_register_index() as i8))
                        } else {
                            register_name_xmm_register(RegisterBase::from_code(unalloc.fixed_register_index() as i8))
                        },
                    ),
                    c")".p(),
                ),
                ExtendedPolicy::MUST_HAVE_REGISTER => print_str(os, c"(R)".p()),
                ExtendedPolicy::MUST_HAVE_SLOT => print_str(os, c"(S)".p()),
                ExtendedPolicy::SAME_AS_INPUT => {
                    print_str(print_str(os, c"(".p()).shl_i32(unalloc.input_index()), c")".p())
                }
                ExtendedPolicy::REGISTER_OR_SLOT => print_str(os, c"(-)".p()),
                ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => print_str(os, c"(*)".p()),
            }
        }
        InstructionOperandKind::CONSTANT => print_str(
            print_str(os, c"[constant:v".p()).shl_i32(ConstantOperand::cast_instruction_operand(op).virtual_register()),
            c"]".p(),
        ),
        InstructionOperandKind::IMMEDIATE => {
            let imm = ImmediateOperand::cast_instruction_operand(op);
            match imm.type_() {
                ImmediateType::INLINE_INT32 => print_str(os, c"#".p()).shl_i32(imm.inline_int32_value()),
                ImmediateType::INLINE_INT64 => print_str(os, c"#".p()).shl_isize(imm.inline_int64_value()),
                ImmediateType::INDEXED_RPO => {
                    print_str(print_str(os, c"[rpo_immediate:".p()).shl_i32(imm.indexed_value()), c"]".p())
                }
                ImmediateType::INDEXED_IMM => {
                    print_str(print_str(os, c"[immediate:".p()).shl_i32(imm.indexed_value()), c"]".p())
                }
            }
        }
        InstructionOperandKind::PENDING => {
            print_str(print_str(os, c"[pending: ".p()).shl_void(PendingOperand::cast(op).next().cast()), c"]".p())
        }
        InstructionOperandKind::ALLOCATED => {
            let allocated = LocationOperand::cast_instruction_operand(op);
            if op.is_stack_slot() {
                print_str(os, c"[stack:".p()).shl_i32(allocated.index());
            } else if op.is_fp_stack_slot() {
                print_str(os, c"[fp_stack:".p()).shl_i32(allocated.index());
            } else if op.is_register() {
                let name: Ptr<i8> = if allocated.register_code() < NUM_REGISTERS as i32 {
                    register_name(RegisterBase::from_code(allocated.register_code() as i8))
                } else {
                    RegisterBase::<Register>::get_special_register_name(allocated.register_code())
                };
                print_str(print_str(print_str(os, c"[".p()), name), c"|R".p());
            } else if op.is_double_register() {
                print_str(
                    print_xmm_register(
                        print_str(os, c"[".p()),
                        RegisterBase::from_code(allocated.register_code() as i8),
                    ),
                    c"|R".p(),
                );
            } else if op.is_float_register() {
                print_str(
                    print_xmm_register(
                        print_str(os, c"[".p()),
                        RegisterBase::from_code(allocated.register_code() as i8),
                    ),
                    c"|R".p(),
                );
            } else if op.is_simd256_register() {
                print_str(
                    print_ymm_register(print_str(os, c"[".p()), YMMRegister::from_code(allocated.register_code())),
                    c"|R".p(),
                );
            } else {
                rt::dcheck!(op.is_simd128_register());
                print_str(
                    print_xmm_register(
                        print_str(os, c"[".p()),
                        RegisterBase::from_code(allocated.register_code() as i8),
                    ),
                    c"|R".p(),
                );
            }
            match allocated.representation() {
                MachineRepresentation::None => {
                    print_str(os, c"|-".p());
                }
                MachineRepresentation::Bit => {
                    print_str(os, c"|b".p());
                }
                MachineRepresentation::Word8 => {
                    print_str(os, c"|w8".p());
                }
                MachineRepresentation::Word16 => {
                    print_str(os, c"|w16".p());
                }
                MachineRepresentation::Word32 => {
                    print_str(os, c"|w32".p());
                }
                MachineRepresentation::Word64 => {
                    print_str(os, c"|w64".p());
                }
                MachineRepresentation::Float16 => {
                    print_str(os, c"|f16".p());
                }
                MachineRepresentation::Float32 => {
                    print_str(os, c"|f32".p());
                }
                MachineRepresentation::Float64 => {
                    print_str(os, c"|f64".p());
                }
                MachineRepresentation::Simd128 => {
                    print_str(os, c"|s128".p());
                }
                MachineRepresentation::Simd256 => {
                    print_str(os, c"|s256".p());
                }
                MachineRepresentation::TaggedSigned => {
                    print_str(os, c"|ts".p());
                }
                MachineRepresentation::TaggedPointer => {
                    print_str(os, c"|tp".p());
                }
                MachineRepresentation::Tagged => {
                    print_str(os, c"|t".p());
                }
                MachineRepresentation::CompressedPointer => {
                    print_str(os, c"|cp".p());
                }
                MachineRepresentation::Compressed => {
                    print_str(os, c"|c".p());
                }
                MachineRepresentation::ProtectedPointer => {
                    print_str(os, c"|pp".p());
                }
                MachineRepresentation::TrustedPointer => {
                    print_str(os, c"|ip".p());
                }
                MachineRepresentation::SandboxedPointer => {
                    print_str(os, c"|sb".p());
                }
                MachineRepresentation::MapWord | MachineRepresentation::Float16RawBits => {
                    unreachable!();
                }
            }
            print_str(os, c"]".p())
        }
        InstructionOperandKind::INVALID => print_str(os, c"(x)".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<InstructionOperand>>: op_shl(os: Self, op: Ptr<InstructionOperand>) -> Self = print_instruction_operand);

impl MoveOperands {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(&self) {
        rt::object!(t = StdoutStream::construct());
        shl_3(shl::<_, 4>(shl_3(t, self.destination()), Ptr::new(rt::literal(b" = \0"))), self.source())
            .cast::<ostream>()
            .shl(Some(endl_plain));
    }
}

pub unsafe fn print_move_operands(os: Ptr<ostream>, mo: Ptr<MoveOperands>) -> Ptr<ostream> {
    print_instruction_operand(os, mo.destination());
    if !mo.source().equals(mo.destination()) {
        print_instruction_operand(print_str(os, c" = ".p()), mo.source());
    }
    os
}

impl ParallelMove {
    pub unsafe fn is_redundant(&self) -> bool {
        for move_ in rt::values(self.begin(), self.end()) {
            if !move_.is_redundant() {
                return false;
            }
        }
        true
    }

    /// Prepare this ParallelMove to insert move as if it happened in a subsequent
    /// ParallelMove.  move->source() may be changed.  Any MoveOperands added to
    /// to_eliminate must be Eliminated.
    pub unsafe fn prepare_insert_after(
        &self,
        move_: Ptr<MoveOperands>,
        to_eliminate: Ptr<ZoneVector<Ptr<MoveOperands>>>,
    ) {
        if move_.is_redundant() {
            return;
        }
        let no_aliasing = !move_.destination_mut().has_complex_aliasing();
        let mut replacement: Ptr<MoveOperands> = Ptr::null();
        let mut eliminated: Ptr<MoveOperands> = Ptr::null();
        for curr in rt::values(self.begin(), self.end()) {
            if curr.is_eliminated() {
                continue;
            }
            if curr.destination_mut().equals_canonicalized(move_.source_mut()) {
                // We must replace move's source with curr's destination in order to
                // insert it into this ParallelMove.
                rt::dcheck!(replacement.is_null());
                replacement = curr;
                if no_aliasing && !eliminated.is_null() {
                    break;
                }
            }
            // Not `else if`: a multi-slot stack operand can both match `move`'s source
            // and interfere with `move`'s destination if `move` shifts it by a partial
            // width (e.g., `[fp_stack:2|s128] = [fp_stack:1|s128]` overlaps on slot 1).
            if curr.destination_mut().interferes_with(move_.destination_mut()) {
                // We can eliminate curr, since move overwrites at least a part of its
                // destination, implying its value is no longer live.
                eliminated = curr;
                to_eliminate.push_back_copy(curr.p());
                if no_aliasing && !replacement.is_null() {
                    break;
                }
            }
        }
        if !replacement.is_null() {
            move_.set_source(*replacement.source_mut());
        }
    }

    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        if self.size() != that.size() {
            return false;
        }
        for i in 0..self.size() {
            if !(*self.index(i)).equals(*that.index(i)) {
                return false;
            }
        }
        true
    }

    /// Eliminate all the MoveOperands in this ParallelMove.
    pub unsafe fn eliminate(&self) {
        for move_ in rt::values(self.begin_mut(), self.end_mut()) {
            move_.eliminate();
        }
    }
}

impl Instruction {
    pub unsafe fn construct(&self, opcode: u32) {
        self.m().opcode = opcode;
        self.m().bit_field =
            <BitField<usize, 0, 8>>::encode::<{ <BitField<usize, 0, 8>>::MAX }, { BIT_FIELD_SHIFT_0 }>(0)
                | <BitField<usize, 8, 16>>::encode::<{ <BitField<usize, 8, 16>>::MAX }, { BIT_FIELD_SHIFT_8 }>(0)
                | <BitField<usize, 24, 6>>::encode::<{ <BitField<usize, 24, 6>>::MAX }, { BIT_FIELD_SHIFT_24 }>(0)
                | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(false);
        self.m().reference_map = Ptr::null();
        self.m().block = Ptr::null();
        rt::construct_array(self.operands.p().cast::<InstructionOperand>(), rt::len(self.operands.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        self.m().parallel_moves[0] = Ptr::null();
        self.m().parallel_moves[1] = Ptr::null();
        // PendingOperands are required to be 8 byte aligned.
        const { assert!(offset_of!(Self, operands) % 8 == 0) };
    }

    pub unsafe fn construct_with_output_count(
        &self,
        opcode: u32,
        output_count: usize,
        outputs: Ptr<InstructionOperand>,
        input_count: usize,
        inputs: Ptr<InstructionOperand>,
        temp_count: usize,
        temps: Ptr<InstructionOperand>,
    ) {
        self.m().opcode = opcode;
        self.m().bit_field =
            <BitField<usize, 0, 8>>::encode::<{ <BitField<usize, 0, 8>>::MAX }, { BIT_FIELD_SHIFT_0 }>(output_count)
                | <BitField<usize, 8, 16>>::encode::<{ <BitField<usize, 8, 16>>::MAX }, { BIT_FIELD_SHIFT_8 }>(
                    input_count,
                )
                | <BitField<usize, 24, 6>>::encode::<{ <BitField<usize, 24, 6>>::MAX }, { BIT_FIELD_SHIFT_24 }>(
                    temp_count,
                )
                | <BitField<bool, 30, 1>>::encode::<{ BIT_FIELD_SHIFT_30 }>(false);
        self.m().reference_map = Ptr::null();
        self.m().block = Ptr::null();
        rt::construct_array(self.operands.p().cast::<InstructionOperand>(), rt::len(self.operands.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        self.m().parallel_moves[0] = Ptr::null();
        self.m().parallel_moves[1] = Ptr::null();
        let mut offset: usize = 0;
        for i in 0..output_count {
            rt::dcheck!(!outputs.add(i).is_invalid());
            *self.operands.p().cast::<InstructionOperand>().add(offset).m() = *outputs.add(i);
            offset = offset.wrapping_add(1);
        }
        for i in 0..input_count {
            rt::dcheck!(!inputs.add(i).is_invalid());
            *self.operands.p().cast::<InstructionOperand>().add(offset).m() = *inputs.add(i);
            offset = offset.wrapping_add(1);
        }
        for i in 0..temp_count {
            rt::dcheck!(!temps.add(i).is_invalid());
            *self.operands.p().cast::<InstructionOperand>().add(offset).m() = *temps.add(i);
            offset = offset.wrapping_add(1);
        }
    }

    pub unsafe fn are_moves_redundant(&self) -> bool {
        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
        while i <= GapPosition::LAST_GAP_POSITION as i32 {
            if !(*self.parallel_moves.p().cast::<Ptr<ParallelMove>>().offset(i as isize)).is_null()
                && !(*self.parallel_moves.p().cast::<Ptr<ParallelMove>>().offset(i as isize)).is_redundant()
            {
                return false;
            }
            i += 1;
        }
        true
    }

    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(&self) {
        rt::object!(t = StdoutStream::construct());
        shl_3(t, self.p()).cast::<ostream>().shl(Some(endl_plain));
    }
}

pub unsafe fn print_parallel_move(os: Ptr<ostream>, pm: Ptr<ParallelMove>) -> Ptr<ostream> {
    let mut delimiter = Ptr::new(rt::EMPTY.as_ptr());
    for move_ in rt::values(pm.begin(), pm.end()) {
        if move_.is_eliminated() {
            continue;
        }
        print_move_operands(print_str(os, delimiter), move_);
        delimiter = c"; ".p();
    }
    os
}

impl ReferenceMap {
    pub unsafe fn record_reference(&self, op: Ptr<AllocatedOperand>) {
        // Do not record arguments as pointers.
        if op.is_stack_slot() && LocationOperand::cast_instruction_operand(op.base.base.p()).index() < 0 {
            return;
        }
        rt::dcheck!(!InstructionOperand::is_fp_register(&*op) && !InstructionOperand::is_fp_stack_slot(&*op));
        self.reference_operands.push_back_copy(op.base.base.p());
    }
}

pub unsafe fn print_reference_map(os: Ptr<ostream>, pm: Ptr<ReferenceMap>) -> Ptr<ostream> {
    print_str(os, c"{".p());
    let mut separator = Ptr::new(rt::EMPTY.as_ptr());
    for op in rt::each(pm.reference_operands.begin(), pm.reference_operands.end()) {
        print_instruction_operand(print_str(os, separator), op);
        separator = c";".p();
    }
    print_str(os, c"}".p())
}

pub unsafe fn print_arch_opcode(os: Ptr<ostream>, ao: Ptr<ArchOpcode>) -> Ptr<ostream> {
    match *ao {
        ArchOpcode::ArchTailCallCodeObject => print_str(os, c"ArchTailCallCodeObject".p()),
        ArchOpcode::ArchTailCallAddress => print_str(os, c"ArchTailCallAddress".p()),
        ArchOpcode::ArchTailCallWasm => print_str(os, c"ArchTailCallWasm".p()),
        ArchOpcode::ArchTailCallWasmIndirect => print_str(os, c"ArchTailCallWasmIndirect".p()),
        ArchOpcode::ArchCallCodeObject => print_str(os, c"ArchCallCodeObject".p()),
        ArchOpcode::ArchCallJSFunction => print_str(os, c"ArchCallJSFunction".p()),
        ArchOpcode::ArchCallWasmFunction => print_str(os, c"ArchCallWasmFunction".p()),
        ArchOpcode::ArchCallWasmFunctionIndirect => print_str(os, c"ArchCallWasmFunctionIndirect".p()),
        ArchOpcode::ArchCallCFunction => print_str(os, c"ArchCallCFunction".p()),
        ArchOpcode::ArchCallBuiltinPointer => print_str(os, c"ArchCallBuiltinPointer".p()),
        ArchOpcode::ArchPrepareCallCFunction => print_str(os, c"ArchPrepareCallCFunction".p()),
        ArchOpcode::ArchSaveCallerRegisters => print_str(os, c"ArchSaveCallerRegisters".p()),
        ArchOpcode::ArchRestoreCallerRegisters => print_str(os, c"ArchRestoreCallerRegisters".p()),
        ArchOpcode::ArchPrepareTailCall => print_str(os, c"ArchPrepareTailCall".p()),
        ArchOpcode::ArchJmp => print_str(os, c"ArchJmp".p()),
        ArchOpcode::ArchBinarySearchSwitch => print_str(os, c"ArchBinarySearchSwitch".p()),
        ArchOpcode::ArchTableSwitch => print_str(os, c"ArchTableSwitch".p()),
        ArchOpcode::ArchNop => print_str(os, c"ArchNop".p()),
        ArchOpcode::ArchPause => print_str(os, c"ArchPause".p()),
        ArchOpcode::ArchAbortCSADcheck => print_str(os, c"ArchAbortCSADcheck".p()),
        ArchOpcode::ArchDebugBreak => print_str(os, c"ArchDebugBreak".p()),
        ArchOpcode::ArchComment => print_str(os, c"ArchComment".p()),
        ArchOpcode::ArchDeoptimize => print_str(os, c"ArchDeoptimize".p()),
        ArchOpcode::ArchTrap => print_str(os, c"ArchTrap".p()),
        ArchOpcode::ArchRet => print_str(os, c"ArchRet".p()),
        ArchOpcode::ArchFramePointer => print_str(os, c"ArchFramePointer".p()),
        ArchOpcode::ArchRootPointer => print_str(os, c"ArchRootPointer".p()),
        ArchOpcode::ArchStackPointer => print_str(os, c"ArchStackPointer".p()),
        ArchOpcode::ArchSetStackPointer => print_str(os, c"ArchSetStackPointer".p()),
        ArchOpcode::ArchParentFramePointer => print_str(os, c"ArchParentFramePointer".p()),
        ArchOpcode::ArchTruncateDoubleToI => print_str(os, c"ArchTruncateDoubleToI".p()),
        ArchOpcode::ArchStackSlot => print_str(os, c"ArchStackSlot".p()),
        ArchOpcode::ArchStackPointerGreaterThan => print_str(os, c"ArchStackPointerGreaterThan".p()),
        ArchOpcode::ArchStackCheckOffset => print_str(os, c"ArchStackCheckOffset".p()),
        ArchOpcode::Ieee754Float64Acos => print_str(os, c"Ieee754Float64Acos".p()),
        ArchOpcode::Ieee754Float64Acosh => print_str(os, c"Ieee754Float64Acosh".p()),
        ArchOpcode::Ieee754Float64Asin => print_str(os, c"Ieee754Float64Asin".p()),
        ArchOpcode::Ieee754Float64Asinh => print_str(os, c"Ieee754Float64Asinh".p()),
        ArchOpcode::Ieee754Float64Atan => print_str(os, c"Ieee754Float64Atan".p()),
        ArchOpcode::Ieee754Float64Atanh => print_str(os, c"Ieee754Float64Atanh".p()),
        ArchOpcode::Ieee754Float64Atan2 => print_str(os, c"Ieee754Float64Atan2".p()),
        ArchOpcode::Ieee754Float64Cbrt => print_str(os, c"Ieee754Float64Cbrt".p()),
        ArchOpcode::Ieee754Float64Cos => print_str(os, c"Ieee754Float64Cos".p()),
        ArchOpcode::Ieee754Float64Cosh => print_str(os, c"Ieee754Float64Cosh".p()),
        ArchOpcode::Ieee754Float64Exp => print_str(os, c"Ieee754Float64Exp".p()),
        ArchOpcode::Ieee754Float64Expm1 => print_str(os, c"Ieee754Float64Expm1".p()),
        ArchOpcode::Ieee754Float64Log => print_str(os, c"Ieee754Float64Log".p()),
        ArchOpcode::Ieee754Float64Log1p => print_str(os, c"Ieee754Float64Log1p".p()),
        ArchOpcode::Ieee754Float64Log10 => print_str(os, c"Ieee754Float64Log10".p()),
        ArchOpcode::Ieee754Float64Log2 => print_str(os, c"Ieee754Float64Log2".p()),
        ArchOpcode::Ieee754Float64Pow => print_str(os, c"Ieee754Float64Pow".p()),
        ArchOpcode::Ieee754Float64Sin => print_str(os, c"Ieee754Float64Sin".p()),
        ArchOpcode::Ieee754Float64Sinh => print_str(os, c"Ieee754Float64Sinh".p()),
        ArchOpcode::Ieee754Float64Tan => print_str(os, c"Ieee754Float64Tan".p()),
        ArchOpcode::Ieee754Float64Tanh => print_str(os, c"Ieee754Float64Tanh".p()),
        ArchOpcode::AtomicExchangeInt8 => print_str(os, c"AtomicExchangeInt8".p()),
        ArchOpcode::AtomicExchangeUint8 => print_str(os, c"AtomicExchangeUint8".p()),
        ArchOpcode::AtomicExchangeInt16 => print_str(os, c"AtomicExchangeInt16".p()),
        ArchOpcode::AtomicExchangeUint16 => print_str(os, c"AtomicExchangeUint16".p()),
        ArchOpcode::AtomicExchangeWord32 => print_str(os, c"AtomicExchangeWord32".p()),
        ArchOpcode::AtomicExchangeWithWriteBarrier => print_str(os, c"AtomicExchangeWithWriteBarrier".p()),
        ArchOpcode::AtomicCompareExchangeInt8 => print_str(os, c"AtomicCompareExchangeInt8".p()),
        ArchOpcode::AtomicCompareExchangeUint8 => print_str(os, c"AtomicCompareExchangeUint8".p()),
        ArchOpcode::AtomicCompareExchangeInt16 => print_str(os, c"AtomicCompareExchangeInt16".p()),
        ArchOpcode::AtomicCompareExchangeUint16 => print_str(os, c"AtomicCompareExchangeUint16".p()),
        ArchOpcode::AtomicCompareExchangeWord32 => print_str(os, c"AtomicCompareExchangeWord32".p()),
        ArchOpcode::AtomicCompareExchangeWithWriteBarrier => {
            print_str(os, c"AtomicCompareExchangeWithWriteBarrier".p())
        }
        ArchOpcode::AtomicAddInt8 => print_str(os, c"AtomicAddInt8".p()),
        ArchOpcode::AtomicAddUint8 => print_str(os, c"AtomicAddUint8".p()),
        ArchOpcode::AtomicAddInt16 => print_str(os, c"AtomicAddInt16".p()),
        ArchOpcode::AtomicAddUint16 => print_str(os, c"AtomicAddUint16".p()),
        ArchOpcode::AtomicAddWord32 => print_str(os, c"AtomicAddWord32".p()),
        ArchOpcode::AtomicSubInt8 => print_str(os, c"AtomicSubInt8".p()),
        ArchOpcode::AtomicSubUint8 => print_str(os, c"AtomicSubUint8".p()),
        ArchOpcode::AtomicSubInt16 => print_str(os, c"AtomicSubInt16".p()),
        ArchOpcode::AtomicSubUint16 => print_str(os, c"AtomicSubUint16".p()),
        ArchOpcode::AtomicSubWord32 => print_str(os, c"AtomicSubWord32".p()),
        ArchOpcode::AtomicAndInt8 => print_str(os, c"AtomicAndInt8".p()),
        ArchOpcode::AtomicAndUint8 => print_str(os, c"AtomicAndUint8".p()),
        ArchOpcode::AtomicAndInt16 => print_str(os, c"AtomicAndInt16".p()),
        ArchOpcode::AtomicAndUint16 => print_str(os, c"AtomicAndUint16".p()),
        ArchOpcode::AtomicAndWord32 => print_str(os, c"AtomicAndWord32".p()),
        ArchOpcode::AtomicOrInt8 => print_str(os, c"AtomicOrInt8".p()),
        ArchOpcode::AtomicOrUint8 => print_str(os, c"AtomicOrUint8".p()),
        ArchOpcode::AtomicOrInt16 => print_str(os, c"AtomicOrInt16".p()),
        ArchOpcode::AtomicOrUint16 => print_str(os, c"AtomicOrUint16".p()),
        ArchOpcode::AtomicOrWord32 => print_str(os, c"AtomicOrWord32".p()),
        ArchOpcode::AtomicXorInt8 => print_str(os, c"AtomicXorInt8".p()),
        ArchOpcode::AtomicXorUint8 => print_str(os, c"AtomicXorUint8".p()),
        ArchOpcode::AtomicXorInt16 => print_str(os, c"AtomicXorInt16".p()),
        ArchOpcode::AtomicXorUint16 => print_str(os, c"AtomicXorUint16".p()),
        ArchOpcode::AtomicXorWord32 => print_str(os, c"AtomicXorWord32".p()),
        ArchOpcode::ArchStoreWithWriteBarrier => print_str(os, c"ArchStoreWithWriteBarrier".p()),
        ArchOpcode::ArchAtomicStoreWithWriteBarrier => print_str(os, c"ArchAtomicStoreWithWriteBarrier".p()),
        ArchOpcode::ArchStoreTrustedWithWriteBarrier => print_str(os, c"ArchStoreTrustedWithWriteBarrier".p()),
        ArchOpcode::ArchStoreSkippedWriteBarrier => print_str(os, c"ArchStoreSkippedWriteBarrier".p()),
        ArchOpcode::ArchAtomicStoreSkippedWriteBarrier => print_str(os, c"ArchAtomicStoreSkippedWriteBarrier".p()),
        ArchOpcode::ArchStoreTrustedSkippedWriteBarrier => print_str(os, c"ArchStoreTrustedSkippedWriteBarrier".p()),
        ArchOpcode::AtomicLoadInt8 => print_str(os, c"AtomicLoadInt8".p()),
        ArchOpcode::AtomicLoadUint8 => print_str(os, c"AtomicLoadUint8".p()),
        ArchOpcode::AtomicLoadInt16 => print_str(os, c"AtomicLoadInt16".p()),
        ArchOpcode::AtomicLoadUint16 => print_str(os, c"AtomicLoadUint16".p()),
        ArchOpcode::AtomicLoadWord32 => print_str(os, c"AtomicLoadWord32".p()),
        ArchOpcode::AtomicStoreWord8 => print_str(os, c"AtomicStoreWord8".p()),
        ArchOpcode::AtomicStoreWord16 => print_str(os, c"AtomicStoreWord16".p()),
        ArchOpcode::AtomicStoreWord32 => print_str(os, c"AtomicStoreWord32".p()),
        ArchOpcode::ArchLoadTrustedPointer => print_str(os, c"ArchLoadTrustedPointer".p()),
        ArchOpcode::X64F64x2PromoteLowF32x4 => print_str(os, c"X64F64x2PromoteLowF32x4".p()),
        ArchOpcode::X64Movb => print_str(os, c"X64Movb".p()),
        ArchOpcode::X64Movdqu => print_str(os, c"X64Movdqu".p()),
        ArchOpcode::X64Movl => print_str(os, c"X64Movl".p()),
        ArchOpcode::X64Movq => print_str(os, c"X64Movq".p()),
        ArchOpcode::X64Movsd => print_str(os, c"X64Movsd".p()),
        ArchOpcode::X64Movss => print_str(os, c"X64Movss".p()),
        ArchOpcode::X64Movsh => print_str(os, c"X64Movsh".p()),
        ArchOpcode::X64Movsxbl => print_str(os, c"X64Movsxbl".p()),
        ArchOpcode::X64Movsxbq => print_str(os, c"X64Movsxbq".p()),
        ArchOpcode::X64Movsxlq => print_str(os, c"X64Movsxlq".p()),
        ArchOpcode::X64Movsxwl => print_str(os, c"X64Movsxwl".p()),
        ArchOpcode::X64Movsxwq => print_str(os, c"X64Movsxwq".p()),
        ArchOpcode::X64Movw => print_str(os, c"X64Movw".p()),
        ArchOpcode::X64Movzxbl => print_str(os, c"X64Movzxbl".p()),
        ArchOpcode::X64Movzxbq => print_str(os, c"X64Movzxbq".p()),
        ArchOpcode::X64Movzxwl => print_str(os, c"X64Movzxwl".p()),
        ArchOpcode::X64Movzxwq => print_str(os, c"X64Movzxwq".p()),
        ArchOpcode::X64Pextrb => print_str(os, c"X64Pextrb".p()),
        ArchOpcode::X64Pextrw => print_str(os, c"X64Pextrw".p()),
        ArchOpcode::X64Pinsrb => print_str(os, c"X64Pinsrb".p()),
        ArchOpcode::X64Pinsrd => print_str(os, c"X64Pinsrd".p()),
        ArchOpcode::X64Pinsrq => print_str(os, c"X64Pinsrq".p()),
        ArchOpcode::X64Pinsrw => print_str(os, c"X64Pinsrw".p()),
        ArchOpcode::X64S128Load16Splat => print_str(os, c"X64S128Load16Splat".p()),
        ArchOpcode::X64S128Load16x4S => print_str(os, c"X64S128Load16x4S".p()),
        ArchOpcode::X64S128Load16x4U => print_str(os, c"X64S128Load16x4U".p()),
        ArchOpcode::X64S128Load32Splat => print_str(os, c"X64S128Load32Splat".p()),
        ArchOpcode::X64S128Load32x2S => print_str(os, c"X64S128Load32x2S".p()),
        ArchOpcode::X64S128Load32x2U => print_str(os, c"X64S128Load32x2U".p()),
        ArchOpcode::X64S128Load64Splat => print_str(os, c"X64S128Load64Splat".p()),
        ArchOpcode::X64S128Load8Splat => print_str(os, c"X64S128Load8Splat".p()),
        ArchOpcode::X64S128Load8x8S => print_str(os, c"X64S128Load8x8S".p()),
        ArchOpcode::X64S128Load8x8U => print_str(os, c"X64S128Load8x8U".p()),
        ArchOpcode::X64S128Store32Lane => print_str(os, c"X64S128Store32Lane".p()),
        ArchOpcode::X64S128Store64Lane => print_str(os, c"X64S128Store64Lane".p()),
        ArchOpcode::X64Word64AtomicStoreWord64 => print_str(os, c"X64Word64AtomicStoreWord64".p()),
        ArchOpcode::X64Word64AtomicAddUint64 => print_str(os, c"X64Word64AtomicAddUint64".p()),
        ArchOpcode::X64Word64AtomicSubUint64 => print_str(os, c"X64Word64AtomicSubUint64".p()),
        ArchOpcode::X64Word64AtomicAndUint64 => print_str(os, c"X64Word64AtomicAndUint64".p()),
        ArchOpcode::X64Word64AtomicOrUint64 => print_str(os, c"X64Word64AtomicOrUint64".p()),
        ArchOpcode::X64Word64AtomicXorUint64 => print_str(os, c"X64Word64AtomicXorUint64".p()),
        ArchOpcode::X64Word64AtomicExchangeUint64 => print_str(os, c"X64Word64AtomicExchangeUint64".p()),
        ArchOpcode::X64Word64AtomicCompareExchangeUint64 => print_str(os, c"X64Word64AtomicCompareExchangeUint64".p()),
        ArchOpcode::X64Movdqu256 => print_str(os, c"X64Movdqu256".p()),
        ArchOpcode::X64MovqDecompressTaggedSigned => print_str(os, c"X64MovqDecompressTaggedSigned".p()),
        ArchOpcode::X64MovqDecompressTagged => print_str(os, c"X64MovqDecompressTagged".p()),
        ArchOpcode::X64MovqCompressTagged => print_str(os, c"X64MovqCompressTagged".p()),
        ArchOpcode::X64MovqDecompressProtected => print_str(os, c"X64MovqDecompressProtected".p()),
        ArchOpcode::X64S256Load8Splat => print_str(os, c"X64S256Load8Splat".p()),
        ArchOpcode::X64S256Load16Splat => print_str(os, c"X64S256Load16Splat".p()),
        ArchOpcode::X64S256Load32Splat => print_str(os, c"X64S256Load32Splat".p()),
        ArchOpcode::X64S256Load64Splat => print_str(os, c"X64S256Load64Splat".p()),
        ArchOpcode::X64S256Load8x16S => print_str(os, c"X64S256Load8x16S".p()),
        ArchOpcode::X64S256Load8x16U => print_str(os, c"X64S256Load8x16U".p()),
        ArchOpcode::X64S256Load8x8U => print_str(os, c"X64S256Load8x8U".p()),
        ArchOpcode::X64S256Load16x8S => print_str(os, c"X64S256Load16x8S".p()),
        ArchOpcode::X64S256Load16x8U => print_str(os, c"X64S256Load16x8U".p()),
        ArchOpcode::X64S256Load32x4S => print_str(os, c"X64S256Load32x4S".p()),
        ArchOpcode::X64S256Load32x4U => print_str(os, c"X64S256Load32x4U".p()),
        ArchOpcode::SSEFloat32Add => print_str(os, c"SSEFloat32Add".p()),
        ArchOpcode::SSEFloat32Sub => print_str(os, c"SSEFloat32Sub".p()),
        ArchOpcode::SSEFloat32Mul => print_str(os, c"SSEFloat32Mul".p()),
        ArchOpcode::SSEFloat32Div => print_str(os, c"SSEFloat32Div".p()),
        ArchOpcode::SSEFloat64Add => print_str(os, c"SSEFloat64Add".p()),
        ArchOpcode::SSEFloat64Sub => print_str(os, c"SSEFloat64Sub".p()),
        ArchOpcode::SSEFloat64Mul => print_str(os, c"SSEFloat64Mul".p()),
        ArchOpcode::SSEFloat64Div => print_str(os, c"SSEFloat64Div".p()),
        ArchOpcode::AVXFloat32Add => print_str(os, c"AVXFloat32Add".p()),
        ArchOpcode::AVXFloat32Sub => print_str(os, c"AVXFloat32Sub".p()),
        ArchOpcode::AVXFloat32Mul => print_str(os, c"AVXFloat32Mul".p()),
        ArchOpcode::AVXFloat32Div => print_str(os, c"AVXFloat32Div".p()),
        ArchOpcode::AVXFloat64Add => print_str(os, c"AVXFloat64Add".p()),
        ArchOpcode::AVXFloat64Sub => print_str(os, c"AVXFloat64Sub".p()),
        ArchOpcode::AVXFloat64Mul => print_str(os, c"AVXFloat64Mul".p()),
        ArchOpcode::AVXFloat64Div => print_str(os, c"AVXFloat64Div".p()),
        ArchOpcode::X64Add => print_str(os, c"X64Add".p()),
        ArchOpcode::X64Add64_3 => print_str(os, c"X64Add64_3".p()),
        ArchOpcode::X64Add128 => print_str(os, c"X64Add128".p()),
        ArchOpcode::X64Add32 => print_str(os, c"X64Add32".p()),
        ArchOpcode::X64Sub128 => print_str(os, c"X64Sub128".p()),
        ArchOpcode::X64And => print_str(os, c"X64And".p()),
        ArchOpcode::X64And32 => print_str(os, c"X64And32".p()),
        ArchOpcode::X64Cmp => print_str(os, c"X64Cmp".p()),
        ArchOpcode::X64Cmp32 => print_str(os, c"X64Cmp32".p()),
        ArchOpcode::X64Cmp16 => print_str(os, c"X64Cmp16".p()),
        ArchOpcode::X64Cmp8 => print_str(os, c"X64Cmp8".p()),
        ArchOpcode::X64Cmp32Any => print_str(os, c"X64Cmp32Any".p()),
        ArchOpcode::X64Test => print_str(os, c"X64Test".p()),
        ArchOpcode::X64Test32 => print_str(os, c"X64Test32".p()),
        ArchOpcode::X64Test16 => print_str(os, c"X64Test16".p()),
        ArchOpcode::X64Test8 => print_str(os, c"X64Test8".p()),
        ArchOpcode::X64Or => print_str(os, c"X64Or".p()),
        ArchOpcode::X64Or32 => print_str(os, c"X64Or32".p()),
        ArchOpcode::X64Xor => print_str(os, c"X64Xor".p()),
        ArchOpcode::X64Xor32 => print_str(os, c"X64Xor32".p()),
        ArchOpcode::X64Sub => print_str(os, c"X64Sub".p()),
        ArchOpcode::X64Sub32 => print_str(os, c"X64Sub32".p()),
        ArchOpcode::X64Imul => print_str(os, c"X64Imul".p()),
        ArchOpcode::X64ImulWide => print_str(os, c"X64ImulWide".p()),
        ArchOpcode::X64UmulWide => print_str(os, c"X64UmulWide".p()),
        ArchOpcode::X64Imul32 => print_str(os, c"X64Imul32".p()),
        ArchOpcode::X64ImulHigh32 => print_str(os, c"X64ImulHigh32".p()),
        ArchOpcode::X64UmulHigh32 => print_str(os, c"X64UmulHigh32".p()),
        ArchOpcode::X64Idiv => print_str(os, c"X64Idiv".p()),
        ArchOpcode::X64Idiv32 => print_str(os, c"X64Idiv32".p()),
        ArchOpcode::X64Udiv => print_str(os, c"X64Udiv".p()),
        ArchOpcode::X64Udiv32 => print_str(os, c"X64Udiv32".p()),
        ArchOpcode::X64Not => print_str(os, c"X64Not".p()),
        ArchOpcode::X64Not32 => print_str(os, c"X64Not32".p()),
        ArchOpcode::X64Neg => print_str(os, c"X64Neg".p()),
        ArchOpcode::X64Neg32 => print_str(os, c"X64Neg32".p()),
        ArchOpcode::X64Shl => print_str(os, c"X64Shl".p()),
        ArchOpcode::X64Shl32 => print_str(os, c"X64Shl32".p()),
        ArchOpcode::X64Shr => print_str(os, c"X64Shr".p()),
        ArchOpcode::X64Shr32 => print_str(os, c"X64Shr32".p()),
        ArchOpcode::X64Sar => print_str(os, c"X64Sar".p()),
        ArchOpcode::X64Sar32 => print_str(os, c"X64Sar32".p()),
        ArchOpcode::X64Rol => print_str(os, c"X64Rol".p()),
        ArchOpcode::X64Rol32 => print_str(os, c"X64Rol32".p()),
        ArchOpcode::X64Ror => print_str(os, c"X64Ror".p()),
        ArchOpcode::X64Ror32 => print_str(os, c"X64Ror32".p()),
        ArchOpcode::X64Lzcnt => print_str(os, c"X64Lzcnt".p()),
        ArchOpcode::X64Lzcnt32 => print_str(os, c"X64Lzcnt32".p()),
        ArchOpcode::X64Tzcnt => print_str(os, c"X64Tzcnt".p()),
        ArchOpcode::X64Tzcnt32 => print_str(os, c"X64Tzcnt32".p()),
        ArchOpcode::X64Popcnt => print_str(os, c"X64Popcnt".p()),
        ArchOpcode::X64Popcnt32 => print_str(os, c"X64Popcnt32".p()),
        ArchOpcode::X64Bswap => print_str(os, c"X64Bswap".p()),
        ArchOpcode::X64Bswap32 => print_str(os, c"X64Bswap32".p()),
        ArchOpcode::X64MFence => print_str(os, c"X64MFence".p()),
        ArchOpcode::X64LFence => print_str(os, c"X64LFence".p()),
        ArchOpcode::SSEFloat32Cmp => print_str(os, c"SSEFloat32Cmp".p()),
        ArchOpcode::SSEFloat32Sqrt => print_str(os, c"SSEFloat32Sqrt".p()),
        ArchOpcode::SSEFloat32ToFloat64 => print_str(os, c"SSEFloat32ToFloat64".p()),
        ArchOpcode::SSEFloat32ToInt32 => print_str(os, c"SSEFloat32ToInt32".p()),
        ArchOpcode::SSEFloat32ToUint32 => print_str(os, c"SSEFloat32ToUint32".p()),
        ArchOpcode::SSEFloat32Round => print_str(os, c"SSEFloat32Round".p()),
        ArchOpcode::SSEFloat64Cmp => print_str(os, c"SSEFloat64Cmp".p()),
        ArchOpcode::SSEFloat64Mod => print_str(os, c"SSEFloat64Mod".p()),
        ArchOpcode::SSEFloat64Sqrt => print_str(os, c"SSEFloat64Sqrt".p()),
        ArchOpcode::SSEFloat64Round => print_str(os, c"SSEFloat64Round".p()),
        ArchOpcode::SSEFloat32Max => print_str(os, c"SSEFloat32Max".p()),
        ArchOpcode::SSEFloat64Max => print_str(os, c"SSEFloat64Max".p()),
        ArchOpcode::SSEFloat32Min => print_str(os, c"SSEFloat32Min".p()),
        ArchOpcode::SSEFloat64Min => print_str(os, c"SSEFloat64Min".p()),
        ArchOpcode::SSEFloat64ToFloat32 => print_str(os, c"SSEFloat64ToFloat32".p()),
        ArchOpcode::SSEFloat64ToFloat16RawBits => print_str(os, c"SSEFloat64ToFloat16RawBits".p()),
        ArchOpcode::SSEFloat16RawBitsToFloat64 => print_str(os, c"SSEFloat16RawBitsToFloat64".p()),
        ArchOpcode::SSEFloat64ToInt32 => print_str(os, c"SSEFloat64ToInt32".p()),
        ArchOpcode::SSEFloat64ToUint32 => print_str(os, c"SSEFloat64ToUint32".p()),
        ArchOpcode::SSEFloat32ToInt64 => print_str(os, c"SSEFloat32ToInt64".p()),
        ArchOpcode::SSEFloat64ToInt64 => print_str(os, c"SSEFloat64ToInt64".p()),
        ArchOpcode::SSEFloat32ToUint64 => print_str(os, c"SSEFloat32ToUint64".p()),
        ArchOpcode::SSEFloat64ToUint64 => print_str(os, c"SSEFloat64ToUint64".p()),
        ArchOpcode::SSEInt32ToFloat64 => print_str(os, c"SSEInt32ToFloat64".p()),
        ArchOpcode::SSEInt32ToFloat32 => print_str(os, c"SSEInt32ToFloat32".p()),
        ArchOpcode::SSEInt64ToFloat32 => print_str(os, c"SSEInt64ToFloat32".p()),
        ArchOpcode::SSEInt64ToFloat64 => print_str(os, c"SSEInt64ToFloat64".p()),
        ArchOpcode::SSEUint64ToFloat32 => print_str(os, c"SSEUint64ToFloat32".p()),
        ArchOpcode::SSEUint64ToFloat64 => print_str(os, c"SSEUint64ToFloat64".p()),
        ArchOpcode::SSEUint32ToFloat64 => print_str(os, c"SSEUint32ToFloat64".p()),
        ArchOpcode::SSEUint32ToFloat32 => print_str(os, c"SSEUint32ToFloat32".p()),
        ArchOpcode::SSEFloat64ExtractLowWord32 => print_str(os, c"SSEFloat64ExtractLowWord32".p()),
        ArchOpcode::SSEFloat64ExtractHighWord32 => print_str(os, c"SSEFloat64ExtractHighWord32".p()),
        ArchOpcode::SSEFloat64InsertLowWord32 => print_str(os, c"SSEFloat64InsertLowWord32".p()),
        ArchOpcode::SSEFloat64InsertHighWord32 => print_str(os, c"SSEFloat64InsertHighWord32".p()),
        ArchOpcode::SSEFloat64LoadLowWord32 => print_str(os, c"SSEFloat64LoadLowWord32".p()),
        ArchOpcode::SSEFloat64SilenceNaN => print_str(os, c"SSEFloat64SilenceNaN".p()),
        ArchOpcode::AVXFloat32Cmp => print_str(os, c"AVXFloat32Cmp".p()),
        ArchOpcode::AVXFloat64Cmp => print_str(os, c"AVXFloat64Cmp".p()),
        ArchOpcode::X64Float64Abs => print_str(os, c"X64Float64Abs".p()),
        ArchOpcode::X64Float64Neg => print_str(os, c"X64Float64Neg".p()),
        ArchOpcode::X64Float32Abs => print_str(os, c"X64Float32Abs".p()),
        ArchOpcode::X64Float32Neg => print_str(os, c"X64Float32Neg".p()),
        ArchOpcode::X64MovqStoreTrustedPointer => print_str(os, c"X64MovqStoreTrustedPointer".p()),
        ArchOpcode::X64MovqEncodeSandboxedPointer => print_str(os, c"X64MovqEncodeSandboxedPointer".p()),
        ArchOpcode::X64MovqDecodeSandboxedPointer => print_str(os, c"X64MovqDecodeSandboxedPointer".p()),
        ArchOpcode::X64BitcastFI => print_str(os, c"X64BitcastFI".p()),
        ArchOpcode::X64BitcastDL => print_str(os, c"X64BitcastDL".p()),
        ArchOpcode::X64BitcastIF => print_str(os, c"X64BitcastIF".p()),
        ArchOpcode::X64BitcastLD => print_str(os, c"X64BitcastLD".p()),
        ArchOpcode::X64Lea32 => print_str(os, c"X64Lea32".p()),
        ArchOpcode::X64Lea => print_str(os, c"X64Lea".p()),
        ArchOpcode::X64Dec32 => print_str(os, c"X64Dec32".p()),
        ArchOpcode::X64Inc32 => print_str(os, c"X64Inc32".p()),
        ArchOpcode::X64Push => print_str(os, c"X64Push".p()),
        ArchOpcode::X64Poke => print_str(os, c"X64Poke".p()),
        ArchOpcode::X64Peek => print_str(os, c"X64Peek".p()),
        ArchOpcode::X64Cvttps2dq => print_str(os, c"X64Cvttps2dq".p()),
        ArchOpcode::X64Cvttpd2dq => print_str(os, c"X64Cvttpd2dq".p()),
        ArchOpcode::X64I32x4TruncF64x2UZero => print_str(os, c"X64I32x4TruncF64x2UZero".p()),
        ArchOpcode::X64I32x4TruncF32x4U => print_str(os, c"X64I32x4TruncF32x4U".p()),
        ArchOpcode::X64I32x8TruncF32x8U => print_str(os, c"X64I32x8TruncF32x8U".p()),
        ArchOpcode::X64FSplat => print_str(os, c"X64FSplat".p()),
        ArchOpcode::X64FExtractLane => print_str(os, c"X64FExtractLane".p()),
        ArchOpcode::X64FReplaceLane => print_str(os, c"X64FReplaceLane".p()),
        ArchOpcode::X64FAbs => print_str(os, c"X64FAbs".p()),
        ArchOpcode::X64FNeg => print_str(os, c"X64FNeg".p()),
        ArchOpcode::X64FSqrt => print_str(os, c"X64FSqrt".p()),
        ArchOpcode::X64FAdd => print_str(os, c"X64FAdd".p()),
        ArchOpcode::X64FSub => print_str(os, c"X64FSub".p()),
        ArchOpcode::X64FMul => print_str(os, c"X64FMul".p()),
        ArchOpcode::X64FDiv => print_str(os, c"X64FDiv".p()),
        ArchOpcode::X64FMin => print_str(os, c"X64FMin".p()),
        ArchOpcode::X64FMax => print_str(os, c"X64FMax".p()),
        ArchOpcode::X64FEq => print_str(os, c"X64FEq".p()),
        ArchOpcode::X64FNe => print_str(os, c"X64FNe".p()),
        ArchOpcode::X64FLt => print_str(os, c"X64FLt".p()),
        ArchOpcode::X64FLe => print_str(os, c"X64FLe".p()),
        ArchOpcode::X64F64x2Qfma => print_str(os, c"X64F64x2Qfma".p()),
        ArchOpcode::X64F64x2Qfms => print_str(os, c"X64F64x2Qfms".p()),
        ArchOpcode::X64Minpd => print_str(os, c"X64Minpd".p()),
        ArchOpcode::X64Maxpd => print_str(os, c"X64Maxpd".p()),
        ArchOpcode::X64F64x2Round => print_str(os, c"X64F64x2Round".p()),
        ArchOpcode::X64F64x2ConvertLowI32x4S => print_str(os, c"X64F64x2ConvertLowI32x4S".p()),
        ArchOpcode::X64F64x2ConvertLowI32x4U => print_str(os, c"X64F64x2ConvertLowI32x4U".p()),
        ArchOpcode::X64F32x4SConvertI32x4 => print_str(os, c"X64F32x4SConvertI32x4".p()),
        ArchOpcode::X64F32x8SConvertI32x8 => print_str(os, c"X64F32x8SConvertI32x8".p()),
        ArchOpcode::X64F32x4UConvertI32x4 => print_str(os, c"X64F32x4UConvertI32x4".p()),
        ArchOpcode::X64F32x8UConvertI32x8 => print_str(os, c"X64F32x8UConvertI32x8".p()),
        ArchOpcode::X64F32x4Qfma => print_str(os, c"X64F32x4Qfma".p()),
        ArchOpcode::X64F32x4Qfms => print_str(os, c"X64F32x4Qfms".p()),
        ArchOpcode::X64Minps => print_str(os, c"X64Minps".p()),
        ArchOpcode::X64Maxps => print_str(os, c"X64Maxps".p()),
        ArchOpcode::X64F32x4Round => print_str(os, c"X64F32x4Round".p()),
        ArchOpcode::X64F32x4DemoteF64x2Zero => print_str(os, c"X64F32x4DemoteF64x2Zero".p()),
        ArchOpcode::X64F16x8Round => print_str(os, c"X64F16x8Round".p()),
        ArchOpcode::X64I16x8SConvertF16x8 => print_str(os, c"X64I16x8SConvertF16x8".p()),
        ArchOpcode::X64I16x8UConvertF16x8 => print_str(os, c"X64I16x8UConvertF16x8".p()),
        ArchOpcode::X64F16x8SConvertI16x8 => print_str(os, c"X64F16x8SConvertI16x8".p()),
        ArchOpcode::X64F16x8UConvertI16x8 => print_str(os, c"X64F16x8UConvertI16x8".p()),
        ArchOpcode::X64F16x8DemoteF32x4Zero => print_str(os, c"X64F16x8DemoteF32x4Zero".p()),
        ArchOpcode::X64F16x8DemoteF64x2Zero => print_str(os, c"X64F16x8DemoteF64x2Zero".p()),
        ArchOpcode::X64F32x4PromoteLowF16x8 => print_str(os, c"X64F32x4PromoteLowF16x8".p()),
        ArchOpcode::X64F16x8Qfma => print_str(os, c"X64F16x8Qfma".p()),
        ArchOpcode::X64F16x8Qfms => print_str(os, c"X64F16x8Qfms".p()),
        ArchOpcode::X64Minph => print_str(os, c"X64Minph".p()),
        ArchOpcode::X64Maxph => print_str(os, c"X64Maxph".p()),
        ArchOpcode::X64ISplat => print_str(os, c"X64ISplat".p()),
        ArchOpcode::X64IExtractLane => print_str(os, c"X64IExtractLane".p()),
        ArchOpcode::X64IAbs => print_str(os, c"X64IAbs".p()),
        ArchOpcode::X64INeg => print_str(os, c"X64INeg".p()),
        ArchOpcode::X64IBitMask => print_str(os, c"X64IBitMask".p()),
        ArchOpcode::X64IShl => print_str(os, c"X64IShl".p()),
        ArchOpcode::X64IShrS => print_str(os, c"X64IShrS".p()),
        ArchOpcode::X64IAdd => print_str(os, c"X64IAdd".p()),
        ArchOpcode::X64ISub => print_str(os, c"X64ISub".p()),
        ArchOpcode::X64IMul => print_str(os, c"X64IMul".p()),
        ArchOpcode::X64IEq => print_str(os, c"X64IEq".p()),
        ArchOpcode::X64IGtS => print_str(os, c"X64IGtS".p()),
        ArchOpcode::X64IGeS => print_str(os, c"X64IGeS".p()),
        ArchOpcode::X64INe => print_str(os, c"X64INe".p()),
        ArchOpcode::X64IShrU => print_str(os, c"X64IShrU".p()),
        ArchOpcode::X64I64x2ExtMulLowI32x4S => print_str(os, c"X64I64x2ExtMulLowI32x4S".p()),
        ArchOpcode::X64I64x2ExtMulHighI32x4S => print_str(os, c"X64I64x2ExtMulHighI32x4S".p()),
        ArchOpcode::X64I64x2ExtMulLowI32x4U => print_str(os, c"X64I64x2ExtMulLowI32x4U".p()),
        ArchOpcode::X64I64x2ExtMulHighI32x4U => print_str(os, c"X64I64x2ExtMulHighI32x4U".p()),
        ArchOpcode::X64I64x2ExtMulEvenI32x4S => print_str(os, c"X64I64x2ExtMulEvenI32x4S".p()),
        ArchOpcode::X64I64x2ExtMulEvenI32x4U => print_str(os, c"X64I64x2ExtMulEvenI32x4U".p()),
        ArchOpcode::X64I64x2SConvertI32x4Low => print_str(os, c"X64I64x2SConvertI32x4Low".p()),
        ArchOpcode::X64I64x2SConvertI32x4High => print_str(os, c"X64I64x2SConvertI32x4High".p()),
        ArchOpcode::X64I64x4SConvertI32x4 => print_str(os, c"X64I64x4SConvertI32x4".p()),
        ArchOpcode::X64I64x2UConvertI32x4Low => print_str(os, c"X64I64x2UConvertI32x4Low".p()),
        ArchOpcode::X64I64x2UConvertI32x4High => print_str(os, c"X64I64x2UConvertI32x4High".p()),
        ArchOpcode::X64I64x4UConvertI32x4 => print_str(os, c"X64I64x4UConvertI32x4".p()),
        ArchOpcode::X64I32x4SConvertF32x4 => print_str(os, c"X64I32x4SConvertF32x4".p()),
        ArchOpcode::X64I32x8SConvertF32x8 => print_str(os, c"X64I32x8SConvertF32x8".p()),
        ArchOpcode::X64I32x4SConvertI16x8Low => print_str(os, c"X64I32x4SConvertI16x8Low".p()),
        ArchOpcode::X64I32x4SConvertI16x8High => print_str(os, c"X64I32x4SConvertI16x8High".p()),
        ArchOpcode::X64I32x8SConvertI16x8 => print_str(os, c"X64I32x8SConvertI16x8".p()),
        ArchOpcode::X64IMinS => print_str(os, c"X64IMinS".p()),
        ArchOpcode::X64IMaxS => print_str(os, c"X64IMaxS".p()),
        ArchOpcode::X64I32x4UConvertF32x4 => print_str(os, c"X64I32x4UConvertF32x4".p()),
        ArchOpcode::X64I32x8UConvertF32x8 => print_str(os, c"X64I32x8UConvertF32x8".p()),
        ArchOpcode::X64I32x4UConvertI16x8Low => print_str(os, c"X64I32x4UConvertI16x8Low".p()),
        ArchOpcode::X64I32x4UConvertI16x8High => print_str(os, c"X64I32x4UConvertI16x8High".p()),
        ArchOpcode::X64I32x8UConvertI16x8 => print_str(os, c"X64I32x8UConvertI16x8".p()),
        ArchOpcode::X64IMinU => print_str(os, c"X64IMinU".p()),
        ArchOpcode::X64IMaxU => print_str(os, c"X64IMaxU".p()),
        ArchOpcode::X64IGtU => print_str(os, c"X64IGtU".p()),
        ArchOpcode::X64IGeU => print_str(os, c"X64IGeU".p()),
        ArchOpcode::X64I32x4DotI16x8S => print_str(os, c"X64I32x4DotI16x8S".p()),
        ArchOpcode::X64I32x8DotI16x16S => print_str(os, c"X64I32x8DotI16x16S".p()),
        ArchOpcode::X64I32x4DotI8x16I7x16AddS => print_str(os, c"X64I32x4DotI8x16I7x16AddS".p()),
        ArchOpcode::X64I32x4ExtMulLowI16x8S => print_str(os, c"X64I32x4ExtMulLowI16x8S".p()),
        ArchOpcode::X64I32x4ExtMulHighI16x8S => print_str(os, c"X64I32x4ExtMulHighI16x8S".p()),
        ArchOpcode::X64I32x4ExtMulLowI16x8U => print_str(os, c"X64I32x4ExtMulLowI16x8U".p()),
        ArchOpcode::X64I32x4ExtMulHighI16x8U => print_str(os, c"X64I32x4ExtMulHighI16x8U".p()),
        ArchOpcode::X64I32x4ExtAddPairwiseI16x8S => print_str(os, c"X64I32x4ExtAddPairwiseI16x8S".p()),
        ArchOpcode::X64I32x8ExtAddPairwiseI16x16S => print_str(os, c"X64I32x8ExtAddPairwiseI16x16S".p()),
        ArchOpcode::X64I32x4ExtAddPairwiseI16x8U => print_str(os, c"X64I32x4ExtAddPairwiseI16x8U".p()),
        ArchOpcode::X64I32x8ExtAddPairwiseI16x16U => print_str(os, c"X64I32x8ExtAddPairwiseI16x16U".p()),
        ArchOpcode::X64I32x4TruncSatF64x2SZero => print_str(os, c"X64I32x4TruncSatF64x2SZero".p()),
        ArchOpcode::X64I32x4TruncSatF64x2UZero => print_str(os, c"X64I32x4TruncSatF64x2UZero".p()),
        ArchOpcode::X64I32X4ShiftZeroExtendI8x16 => print_str(os, c"X64I32X4ShiftZeroExtendI8x16".p()),
        ArchOpcode::X64IExtractLaneS => print_str(os, c"X64IExtractLaneS".p()),
        ArchOpcode::X64I16x8SConvertI8x16Low => print_str(os, c"X64I16x8SConvertI8x16Low".p()),
        ArchOpcode::X64I16x8SConvertI8x16High => print_str(os, c"X64I16x8SConvertI8x16High".p()),
        ArchOpcode::X64I16x16SConvertI8x16 => print_str(os, c"X64I16x16SConvertI8x16".p()),
        ArchOpcode::X64I16x8SConvertI32x4 => print_str(os, c"X64I16x8SConvertI32x4".p()),
        ArchOpcode::X64I16x16SConvertI32x8 => print_str(os, c"X64I16x16SConvertI32x8".p()),
        ArchOpcode::X64IAddSatS => print_str(os, c"X64IAddSatS".p()),
        ArchOpcode::X64ISubSatS => print_str(os, c"X64ISubSatS".p()),
        ArchOpcode::X64I16x8UConvertI8x16Low => print_str(os, c"X64I16x8UConvertI8x16Low".p()),
        ArchOpcode::X64I16x8UConvertI8x16High => print_str(os, c"X64I16x8UConvertI8x16High".p()),
        ArchOpcode::X64I16x16UConvertI8x16 => print_str(os, c"X64I16x16UConvertI8x16".p()),
        ArchOpcode::X64I16x8UConvertI32x4 => print_str(os, c"X64I16x8UConvertI32x4".p()),
        ArchOpcode::X64I16x16UConvertI32x8 => print_str(os, c"X64I16x16UConvertI32x8".p()),
        ArchOpcode::X64IAddSatU => print_str(os, c"X64IAddSatU".p()),
        ArchOpcode::X64ISubSatU => print_str(os, c"X64ISubSatU".p()),
        ArchOpcode::X64IRoundingAverageU => print_str(os, c"X64IRoundingAverageU".p()),
        ArchOpcode::X64I16x8ExtMulLowI8x16S => print_str(os, c"X64I16x8ExtMulLowI8x16S".p()),
        ArchOpcode::X64I16x8ExtMulHighI8x16S => print_str(os, c"X64I16x8ExtMulHighI8x16S".p()),
        ArchOpcode::X64I16x8ExtMulLowI8x16U => print_str(os, c"X64I16x8ExtMulLowI8x16U".p()),
        ArchOpcode::X64I16x8ExtMulHighI8x16U => print_str(os, c"X64I16x8ExtMulHighI8x16U".p()),
        ArchOpcode::X64I16x8ExtAddPairwiseI8x16S => print_str(os, c"X64I16x8ExtAddPairwiseI8x16S".p()),
        ArchOpcode::X64I16x16ExtAddPairwiseI8x32S => print_str(os, c"X64I16x16ExtAddPairwiseI8x32S".p()),
        ArchOpcode::X64I16x8ExtAddPairwiseI8x16U => print_str(os, c"X64I16x8ExtAddPairwiseI8x16U".p()),
        ArchOpcode::X64I16x16ExtAddPairwiseI8x32U => print_str(os, c"X64I16x16ExtAddPairwiseI8x32U".p()),
        ArchOpcode::X64I16x8Q15MulRSatS => print_str(os, c"X64I16x8Q15MulRSatS".p()),
        ArchOpcode::X64I16x8RelaxedQ15MulRS => print_str(os, c"X64I16x8RelaxedQ15MulRS".p()),
        ArchOpcode::X64I16x8DotI8x16I7x16S => print_str(os, c"X64I16x8DotI8x16I7x16S".p()),
        ArchOpcode::X64I8x16SConvertI16x8 => print_str(os, c"X64I8x16SConvertI16x8".p()),
        ArchOpcode::X64I8x32SConvertI16x16 => print_str(os, c"X64I8x32SConvertI16x16".p()),
        ArchOpcode::X64I8x16UConvertI16x8 => print_str(os, c"X64I8x16UConvertI16x8".p()),
        ArchOpcode::X64I8x32UConvertI16x16 => print_str(os, c"X64I8x32UConvertI16x16".p()),
        ArchOpcode::X64S128Const => print_str(os, c"X64S128Const".p()),
        ArchOpcode::X64S256Const => print_str(os, c"X64S256Const".p()),
        ArchOpcode::X64SZero => print_str(os, c"X64SZero".p()),
        ArchOpcode::X64SAllOnes => print_str(os, c"X64SAllOnes".p()),
        ArchOpcode::X64SNot => print_str(os, c"X64SNot".p()),
        ArchOpcode::X64SAnd => print_str(os, c"X64SAnd".p()),
        ArchOpcode::X64SOr => print_str(os, c"X64SOr".p()),
        ArchOpcode::X64SXor => print_str(os, c"X64SXor".p()),
        ArchOpcode::X64SSelect => print_str(os, c"X64SSelect".p()),
        ArchOpcode::X64SAndNot => print_str(os, c"X64SAndNot".p()),
        ArchOpcode::X64I8x16Swizzle => print_str(os, c"X64I8x16Swizzle".p()),
        ArchOpcode::X64I8x16Shuffle => print_str(os, c"X64I8x16Shuffle".p()),
        ArchOpcode::X64Vpshufd => print_str(os, c"X64Vpshufd".p()),
        ArchOpcode::X64Vpermq => print_str(os, c"X64Vpermq".p()),
        ArchOpcode::X64I8x16Popcnt => print_str(os, c"X64I8x16Popcnt".p()),
        ArchOpcode::X64Shufps => print_str(os, c"X64Shufps".p()),
        ArchOpcode::X64S32x4Rotate => print_str(os, c"X64S32x4Rotate".p()),
        ArchOpcode::X64S32x4Swizzle => print_str(os, c"X64S32x4Swizzle".p()),
        ArchOpcode::X64S32x4Shuffle => print_str(os, c"X64S32x4Shuffle".p()),
        ArchOpcode::X64Vpshufb => print_str(os, c"X64Vpshufb".p()),
        ArchOpcode::X64S16x8Blend => print_str(os, c"X64S16x8Blend".p()),
        ArchOpcode::X64S16x8HalfShuffle1 => print_str(os, c"X64S16x8HalfShuffle1".p()),
        ArchOpcode::X64S16x8HalfShuffle2 => print_str(os, c"X64S16x8HalfShuffle2".p()),
        ArchOpcode::X64S8x16Alignr => print_str(os, c"X64S8x16Alignr".p()),
        ArchOpcode::X64S16x8Dup => print_str(os, c"X64S16x8Dup".p()),
        ArchOpcode::X64S8x16Dup => print_str(os, c"X64S8x16Dup".p()),
        ArchOpcode::X64S16x8UnzipHigh => print_str(os, c"X64S16x8UnzipHigh".p()),
        ArchOpcode::X64S16x8UnzipLow => print_str(os, c"X64S16x8UnzipLow".p()),
        ArchOpcode::X64S8x16UnzipHigh => print_str(os, c"X64S8x16UnzipHigh".p()),
        ArchOpcode::X64S8x16UnzipLow => print_str(os, c"X64S8x16UnzipLow".p()),
        ArchOpcode::X64S64x2UnpackHigh => print_str(os, c"X64S64x2UnpackHigh".p()),
        ArchOpcode::X64S32x4UnpackHigh => print_str(os, c"X64S32x4UnpackHigh".p()),
        ArchOpcode::X64S16x8UnpackHigh => print_str(os, c"X64S16x8UnpackHigh".p()),
        ArchOpcode::X64S8x16UnpackHigh => print_str(os, c"X64S8x16UnpackHigh".p()),
        ArchOpcode::X64S32x8UnpackHigh => print_str(os, c"X64S32x8UnpackHigh".p()),
        ArchOpcode::X64S64x2UnpackLow => print_str(os, c"X64S64x2UnpackLow".p()),
        ArchOpcode::X64S32x4UnpackLow => print_str(os, c"X64S32x4UnpackLow".p()),
        ArchOpcode::X64S16x8UnpackLow => print_str(os, c"X64S16x8UnpackLow".p()),
        ArchOpcode::X64S8x16UnpackLow => print_str(os, c"X64S8x16UnpackLow".p()),
        ArchOpcode::X64S32x8UnpackLow => print_str(os, c"X64S32x8UnpackLow".p()),
        ArchOpcode::X64S8x16TransposeLow => print_str(os, c"X64S8x16TransposeLow".p()),
        ArchOpcode::X64S8x16TransposeHigh => print_str(os, c"X64S8x16TransposeHigh".p()),
        ArchOpcode::X64S8x8Reverse => print_str(os, c"X64S8x8Reverse".p()),
        ArchOpcode::X64S8x4Reverse => print_str(os, c"X64S8x4Reverse".p()),
        ArchOpcode::X64S8x2Reverse => print_str(os, c"X64S8x2Reverse".p()),
        ArchOpcode::X64V128AnyTrue => print_str(os, c"X64V128AnyTrue".p()),
        ArchOpcode::X64IAllTrue => print_str(os, c"X64IAllTrue".p()),
        ArchOpcode::X64Blendvpd => print_str(os, c"X64Blendvpd".p()),
        ArchOpcode::X64Blendvps => print_str(os, c"X64Blendvps".p()),
        ArchOpcode::X64Pblendvb => print_str(os, c"X64Pblendvb".p()),
        ArchOpcode::X64I64x4ExtMulI32x4S => print_str(os, c"X64I64x4ExtMulI32x4S".p()),
        ArchOpcode::X64I64x4ExtMulI32x4U => print_str(os, c"X64I64x4ExtMulI32x4U".p()),
        ArchOpcode::X64I64x4MulEvenI32x8S => print_str(os, c"X64I64x4MulEvenI32x8S".p()),
        ArchOpcode::X64I64x4MulEvenI32x8U => print_str(os, c"X64I64x4MulEvenI32x8U".p()),
        ArchOpcode::X64I32x8ExtMulI16x8S => print_str(os, c"X64I32x8ExtMulI16x8S".p()),
        ArchOpcode::X64I32x8ExtMulI16x8U => print_str(os, c"X64I32x8ExtMulI16x8U".p()),
        ArchOpcode::X64I16x16ExtMulI8x16S => print_str(os, c"X64I16x16ExtMulI8x16S".p()),
        ArchOpcode::X64I16x16ExtMulI8x16U => print_str(os, c"X64I16x16ExtMulI8x16U".p()),
        ArchOpcode::X64TraceInstruction => print_str(os, c"X64TraceInstruction".p()),
        ArchOpcode::X64F32x8Pmin => print_str(os, c"X64F32x8Pmin".p()),
        ArchOpcode::X64F32x8Pmax => print_str(os, c"X64F32x8Pmax".p()),
        ArchOpcode::X64F64x4Pmin => print_str(os, c"X64F64x4Pmin".p()),
        ArchOpcode::X64F64x4Pmax => print_str(os, c"X64F64x4Pmax".p()),
        ArchOpcode::X64ExtractF128 => print_str(os, c"X64ExtractF128".p()),
        ArchOpcode::X64F32x8Qfma => print_str(os, c"X64F32x8Qfma".p()),
        ArchOpcode::X64F32x8Qfms => print_str(os, c"X64F32x8Qfms".p()),
        ArchOpcode::X64F64x4Qfma => print_str(os, c"X64F64x4Qfma".p()),
        ArchOpcode::X64F64x4Qfms => print_str(os, c"X64F64x4Qfms".p()),
        ArchOpcode::X64InsertI128 => print_str(os, c"X64InsertI128".p()),
        ArchOpcode::X64I32x8DotI8x32I7x32AddS => print_str(os, c"X64I32x8DotI8x32I7x32AddS".p()),
        ArchOpcode::X64I16x16DotI8x32I7x32S => print_str(os, c"X64I16x16DotI8x32I7x32S".p()),
        ArchOpcode::X64F32x8Round => print_str(os, c"X64F32x8Round".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<ArchOpcode>>: op_shl(os: Self, ao: Ptr<ArchOpcode>) -> Self = print_arch_opcode);

pub unsafe fn print_addressing_mode(os: Ptr<ostream>, am: Ptr<AddressingMode>) -> Ptr<ostream> {
    match *am {
        AddressingMode::Mode_None => os,
        AddressingMode::Mode_MR => print_str(os, c"MR".p()),
        AddressingMode::Mode_MRI => print_str(os, c"MRI".p()),
        AddressingMode::Mode_MR1 => print_str(os, c"MR1".p()),
        AddressingMode::Mode_MR2 => print_str(os, c"MR2".p()),
        AddressingMode::Mode_MR4 => print_str(os, c"MR4".p()),
        AddressingMode::Mode_MR8 => print_str(os, c"MR8".p()),
        AddressingMode::Mode_MR1I => print_str(os, c"MR1I".p()),
        AddressingMode::Mode_MR2I => print_str(os, c"MR2I".p()),
        AddressingMode::Mode_MR4I => print_str(os, c"MR4I".p()),
        AddressingMode::Mode_MR8I => print_str(os, c"MR8I".p()),
        AddressingMode::Mode_M1 => print_str(os, c"M1".p()),
        AddressingMode::Mode_M2 => print_str(os, c"M2".p()),
        AddressingMode::Mode_M4 => print_str(os, c"M4".p()),
        AddressingMode::Mode_M8 => print_str(os, c"M8".p()),
        AddressingMode::Mode_M1I => print_str(os, c"M1I".p()),
        AddressingMode::Mode_M2I => print_str(os, c"M2I".p()),
        AddressingMode::Mode_M4I => print_str(os, c"M4I".p()),
        AddressingMode::Mode_M8I => print_str(os, c"M8I".p()),
        AddressingMode::Mode_Root => print_str(os, c"Root".p()),
        AddressingMode::Mode_MCR => print_str(os, c"MCR".p()),
        AddressingMode::Mode_MCRI => print_str(os, c"MCRI".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<AddressingMode>>: op_shl(os: Self, am: Ptr<AddressingMode>) -> Self = print_addressing_mode);

pub unsafe fn print_flags_mode(os: Ptr<ostream>, fm: Ptr<FlagsMode>) -> Ptr<ostream> {
    match *fm {
        FlagsMode::Flags_none => os,
        FlagsMode::Flags_branch => print_str(os, c"branch".p()),
        FlagsMode::Flags_deoptimize => print_str(os, c"deoptimize".p()),
        FlagsMode::Flags_set => print_str(os, c"set".p()),
        FlagsMode::Flags_trap => print_str(os, c"trap".p()),
        FlagsMode::Flags_select => print_str(os, c"select".p()),
        FlagsMode::Flags_conditional_trap => print_str(os, c"conditional trap".p()),
        FlagsMode::Flags_conditional_branch => print_str(os, c"conditional branch".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<FlagsMode>>: op_shl(os: Self, fm: Ptr<FlagsMode>) -> Self = print_flags_mode);

pub unsafe fn print_flags_condition(os: Ptr<ostream>, fc: Ptr<FlagsCondition>) -> Ptr<ostream> {
    match *fc {
        FlagsCondition::Equal => print_str(os, c"equal".p()),
        FlagsCondition::NotEqual => print_str(os, c"not equal".p()),
        FlagsCondition::SignedLessThan => print_str(os, c"signed less than".p()),
        FlagsCondition::SignedGreaterThanOrEqual => print_str(os, c"signed greater than or equal".p()),
        FlagsCondition::SignedLessThanOrEqual => print_str(os, c"signed less than or equal".p()),
        FlagsCondition::SignedGreaterThan => print_str(os, c"signed greater than".p()),
        FlagsCondition::UnsignedLessThan => print_str(os, c"unsigned less than".p()),
        FlagsCondition::UnsignedGreaterThanOrEqual => print_str(os, c"unsigned greater than or equal".p()),
        FlagsCondition::UnsignedLessThanOrEqual => print_str(os, c"unsigned less than or equal".p()),
        FlagsCondition::UnsignedGreaterThan => print_str(os, c"unsigned greater than".p()),
        FlagsCondition::FloatLessThanOrUnordered => print_str(os, c"less than or unordered (FP)".p()),
        FlagsCondition::FloatGreaterThanOrEqual => print_str(os, c"greater than or equal (FP)".p()),
        FlagsCondition::FloatLessThanOrEqual => print_str(os, c"less than or equal (FP)".p()),
        FlagsCondition::FloatGreaterThanOrUnordered => print_str(os, c"greater than or unordered (FP)".p()),
        FlagsCondition::FloatLessThan => print_str(os, c"less than (FP)".p()),
        FlagsCondition::FloatGreaterThanOrEqualOrUnordered => {
            print_str(os, c"greater than, equal or unordered (FP)".p())
        }
        FlagsCondition::FloatLessThanOrEqualOrUnordered => print_str(os, c"less than, equal or unordered (FP)".p()),
        FlagsCondition::FloatGreaterThan => print_str(os, c"greater than (FP)".p()),
        FlagsCondition::UnorderedEqual => print_str(os, c"unordered equal".p()),
        FlagsCondition::UnorderedNotEqual => print_str(os, c"unordered not equal".p()),
        FlagsCondition::Overflow => print_str(os, c"overflow".p()),
        FlagsCondition::NotOverflow => print_str(os, c"not overflow".p()),
        FlagsCondition::PositiveOrZero => print_str(os, c"positive or zero".p()),
        FlagsCondition::Negative => print_str(os, c"negative".p()),
        FlagsCondition::IsNaN => print_str(os, c"is nan".p()),
        FlagsCondition::IsNotNaN => print_str(os, c"is not nan".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<FlagsCondition>>: op_shl(os: Self, fc: Ptr<FlagsCondition>) -> Self = print_flags_condition);

pub unsafe fn print_instruction(os: Ptr<ostream>, instr: Ptr<Instruction>) -> Ptr<ostream> {
    print_str(os, c"gap ".p());
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        print_str(os, c"(".p());
        if !(*instr.parallel_moves().offset(i as isize)).is_null() {
            print_parallel_move(os, *instr.parallel_moves().offset(i as isize));
        }
        print_str(os, c") ".p());
        i += 1;
    }
    print_str(os, c"\n          ".p());
    if instr.output_count() == 1 {
        print_str(print_instruction_operand(os, instr.output_at(0)), c" = ".p());
    } else if instr.output_count() > 1 {
        print_instruction_operand(print_str(os, c"(".p()), instr.output_at(0));
        let mut i: usize = 1;
        while i < instr.output_count() {
            print_instruction_operand(print_str(os, c", ".p()), instr.output_at(i));
            i += 1;
        }
        print_str(os, c") = ".p());
    }
    print_arch_opcode(os, Ptr::to(&mut ArchOpcodeField::decode(instr.opcode())));
    let am = AddressingModeField::decode(instr.opcode());
    if !matches!(am, AddressingMode::Mode_None) {
        print_addressing_mode(print_str(os, c" : ".p()), Ptr::to(&mut AddressingModeField::decode(instr.opcode())));
    }
    let fm = FlagsModeField::decode(instr.opcode());
    if !matches!(fm, FlagsMode::Flags_none) {
        print_flags_condition(
            print_str(print_flags_mode(print_str(os, c" && ".p()), fm.p()), c" if ".p()),
            Ptr::to(&mut FlagsConditionField::decode(instr.opcode())),
        );
    }
    let mut i: usize = 0;
    while i < instr.input_count() {
        print_instruction_operand(print_str(os, c" ".p()), instr.input_at(i));
        i += 1;
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Instruction>>: op_shl(os: Self, instr: Ptr<Instruction>) -> Self = print_instruction);

impl Constant {
    pub unsafe fn construct(&self, v: i32) {
        self.m().type_ = ConstantType::Int32;
        self.m().rmode = RelocInfoMode::NO_INFO;
        self.m().value = v as isize;
    }

    pub unsafe fn construct_from_relocatable_ptr_constant_info(&self, info: RelocatablePtrConstantInfo) {
        self.m().rmode = RelocInfoMode::NO_INFO;
        if matches!(info.type_(), RelocatablePtrConstantInfoType::Int32) {
            self.m().type_ = ConstantType::Int32;
        } else if matches!(info.type_(), RelocatablePtrConstantInfoType::Int64) {
            self.m().type_ = ConstantType::Int64;
        } else {
            unreachable!();
        }
        self.m().value = info.value();
        self.m().rmode = info.rmode();
    }

    pub unsafe fn to_heap_object(&self) -> Handle_2<HeapObject> {
        rt::dcheck!(
            matches!(self.type_(), ConstantType::HeapObject)
                || matches!(self.type_(), ConstantType::CompressedHeapObject)
        );
        let value = Handle_2::<HeapObject>::with_location(Ptr::new(self.value as usize as *mut usize));
        value
    }

    pub unsafe fn to_code(&self) -> Handle_2<Code> {
        rt::dcheck!(matches!(self.type_(), ConstantType::HeapObject));
        let value = Handle_2::<Code>::with_location(Ptr::new(self.value as usize as *mut usize));
        // DCHECK(IsCode(*value));
        value
    }
}

pub unsafe fn print_constant(os: Ptr<ostream>, constant: Ptr<Constant>) -> Ptr<ostream> {
    match constant.type_() {
        ConstantType::Int32 => os.shl_i32(constant.to_int32()),
        ConstantType::Int64 => print_str(os.shl_isize(constant.to_int64()), c"l".p()),
        ConstantType::Float32 => print_str(os.shl_f32(constant.to_float32()), c"f".p()),
        ConstantType::Float64 => os.shl_f64(constant.to_float64().value()),
        ConstantType::ExternalReference => print_external_reference(os, constant.to_external_reference()),
        // Fall through.
        ConstantType::HeapObject | ConstantType::CompressedHeapObject => {
            print_brief(os, Ptr::to(&mut Brief::new(constant.to_heap_object().deref_heap_object().base)))
        }
        ConstantType::RpoNumber => print_str(os, c"RPO".p()).shl_i32(constant.to_rpo_number().to_int()),
    }
}

impl PhiInstruction {
    pub unsafe fn construct(&self, zone: Ptr<Zone>, virtual_register: i32, input_count: usize) {
        self.m().virtual_register = virtual_register;
        self.m().output = UnallocatedOperand::with_policy(ExtendedPolicy::NONE, virtual_register).base;
        self.m().operands =
            IntVector::with_size_and_def(input_count, InstructionOperand::INVALID_VIRTUAL_REGISTER, zone);
    }

    pub unsafe fn set_input(&self, offset: usize, virtual_register: i32) {
        // DCHECK_EQ(InstructionOperand::INVALID_VIRTUAL_REGISTER, operands[offset]);
        *self.operands.index_mut(offset).m() = virtual_register;
    }

    pub unsafe fn rename_input(&self, offset: usize, virtual_register: i32) {
        // DCHECK_NE(InstructionOperand::INVALID_VIRTUAL_REGISTER, operands[offset]);
        *self.operands.index_mut(offset).m() = virtual_register;
    }
}

impl InstructionBlock {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        rpo_number: RpoNumber,
        loop_header: RpoNumber,
        loop_end: RpoNumber,
        dominator: RpoNumber,
        deferred: bool,
        handler: bool,
    ) {
        self.m().successors = ZoneVector::<RpoNumber>::new(zone);
        self.m().predecessors = ZoneVector::<RpoNumber>::new(zone);
        self.m().phis = ZoneVector::<Ptr<PhiInstruction>>::new(zone);
        self.m().ao_number = RpoNumber::invalid();
        self.m().rpo_number = rpo_number;
        self.m().loop_header = loop_header;
        self.m().loop_end = loop_end;
        self.m().pgo_execution_count = 0;
        self.m().dominator = dominator;
        self.m().code_end = -1;
        self.m().bits_132 = 0;
        self.set_deferred(deferred);
        self.set_handler(handler);
        self.set_needs_frame(!V8_FLAGS.turbo_elide_frames.to_value());
        self.set_must_construct_frame(false);
        self.m().bits_133 = 0;
    }

    pub unsafe fn predecessor_index_of(&self, rpo_number: RpoNumber) -> usize {
        let mut j: usize = 0;
        let mut i = self.predecessors.begin();
        while i != self.predecessors.end() {
            if (*i).eq(rpo_number) {
                break;
            }
            i = i.add(1);
            j = j.wrapping_add(1);
        }
        j
    }
}

pub unsafe fn get_rpo(block: Ptr<BasicBlock>) -> RpoNumber {
    if block.is_null() {
        return RpoNumber::invalid();
    }
    RpoNumber::from_int(block.rpo_number())
}

pub unsafe fn get_rpo_block(block: Ptr<Block>) -> RpoNumber {
    if block.is_null() {
        return RpoNumber::invalid();
    }
    RpoNumber::from_int(block.index().id() as i32)
}

pub unsafe fn get_loop_end_rpo(block: Ptr<BasicBlock>) -> RpoNumber {
    if !block.is_loop_header() {
        return RpoNumber::invalid();
    }
    RpoNumber::from_int(block.loop_end().rpo_number())
}

pub unsafe fn get_loop_end_rpo_block(block: Ptr<Block>) -> RpoNumber {
    if !block.is_loop() {
        return RpoNumber::invalid();
    }
    // In Turbofan, the `block->loop_end()` refers to the first after (outside)
    // the loop. In the relevant use cases, we retrieve the backedge block by
    // subtracting one from the rpo_number, so for Turboshaft we "fake" this by
    // adding 1 to the backedge block's rpo_number.
    RpoNumber::from_int(get_rpo_block(block.last_predecessor()).to_int().wrapping_add(1))
}

pub unsafe fn instruction_block_for(zone: Ptr<Zone>, block: Ptr<BasicBlock>) -> Ptr<InstructionBlock> {
    let is_handler = !block.empty() && matches!((*block.front()).opcode(), IrOpcodeValue::IfException);
    let instr_block = zone.make_instruction_block(
        zone,
        get_rpo(block),
        get_rpo(block.loop_header()),
        get_loop_end_rpo(block),
        get_rpo(block.dominator()),
        block.deferred(),
        is_handler,
    );
    // Map successors and predecessors
    instr_block.successors_mut().reserve(block.successor_count());
    let range = block.successors();
    for successor in rt::values(range.begin(), range.end()) {
        instr_block.successors_mut().push_back(Ptr::to(&mut get_rpo(successor)));
    }
    instr_block.predecessors_mut().reserve(block.predecessor_count());
    let range_2 = block.predecessors();
    for predecessor in rt::values(range_2.begin(), range_2.end()) {
        instr_block.predecessors_mut().push_back(Ptr::to(&mut get_rpo(predecessor)));
    }
    instr_block
}

pub unsafe fn instruction_block_for_graph(
    zone: Ptr<Zone>,
    graph: Ptr<Graph>,
    block: Ptr<Block>,
    loop_header: Ptr<Block>,
) -> Ptr<InstructionBlock> {
    let is_handler = block.first_operation(graph).is::<{ OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>();
    let deferred = block.get_custom_data(CustomDataKind::DeferredInSchedule) != 0;
    let instr_block = zone.make_instruction_block(
        zone,
        get_rpo_block(block),
        get_rpo_block(loop_header),
        get_loop_end_rpo_block(block),
        get_rpo_block(block.get_dominator()),
        deferred,
        is_handler,
    );
    // Map successors and predecessors.
    rt::object!(SmallVector<Ptr<Block>, 4>, mut succs = successor_blocks(block.last_operation(graph)));
    instr_block.successors_mut().reserve(succs.size());
    for at_1 in rt::each(succs.begin_mut(), succs.end_mut()) {
        let successor = *at_1;
        instr_block.successors_mut().push_back(Ptr::to(&mut get_rpo_block(successor)));
    }
    instr_block.predecessors_mut().reserve(block.predecessor_count() as usize);
    let mut predecessor = block.last_predecessor();
    while !predecessor.is_null() {
        instr_block.predecessors_mut().push_back(Ptr::to(&mut get_rpo_block(predecessor)));
        predecessor = predecessor.neighboring_predecessor();
    }
    reverse(instr_block.predecessors_mut().begin_mut(), instr_block.predecessors_mut().end_mut());
    instr_block.set_pgo_execution_count(block.pgo_execution_count());
    instr_block
}

pub unsafe fn print_printable_instruction_block(
    os: Ptr<ostream>,
    printable_block: Ptr<PrintableInstructionBlock>,
) -> Ptr<ostream> {
    let block = printable_block.block;
    let code = printable_block.code;
    print_rpo_number(print_str(os, c"B".p()), Ptr::to(&mut block.rpo_number()));
    if block.ao_number().is_valid() {
        print_rpo_number(print_str(os, c": AO#".p()), Ptr::to(&mut block.ao_number()));
    } else {
        print_str(os, c": AO#?".p());
    }
    if block.is_deferred() {
        print_str(os, c" (deferred)".p());
    }
    if !block.needs_frame() {
        print_str(os, c" (no frame)".p());
    }
    if block.must_construct_frame() {
        print_str(os, c" (construct frame)".p());
    }
    if block.must_deconstruct_frame() {
        print_str(os, c" (deconstruct frame)".p());
    }
    if block.is_loop_header() {
        print_str(
            print_rpo_number(
                print_str(
                    print_rpo_number(print_str(os, c" loop blocks: [".p()), Ptr::to(&mut block.rpo_number())),
                    c", ".p(),
                ),
                Ptr::to(&mut block.loop_end()),
            ),
            c")".p(),
        );
    }
    print_str(
        print_str(
            print_str(print_str(os, c"  instructions: [".p()).shl_i32(block.code_start()), c", ".p())
                .shl_i32(block.code_end()),
            c")".p(),
        )
        .shl(Some(endl_plain)),
        c" predecessors:".p(),
    );
    let range = block.predecessors();
    for pred in rt::values(range.begin(), range.end()) {
        print_str(os, c" B".p()).shl_i32(pred.to_int());
    }
    os.shl(Some(endl_plain));
    let range_2 = block.phis();
    for at_2 in rt::each(range_2.begin(), range_2.end()) {
        let phi = *at_2;
        print_str(print_instruction_operand(print_str(os, c"     phi: ".p()), phi.output()), c" =".p());
        let range_3 = phi.operands();
        for input in rt::values(range_3.begin(), range_3.end()) {
            print_str(os, c" v".p()).shl_i32(input);
        }
        os.shl(Some(endl_plain));
    }
    let mut j = block.first_instruction_index();
    while j <= block.last_instruction_index() {
        print_instruction(
            print_str(print___iom_t6(print_str(os, c"   ".p()), setw(5)).shl_i32(j), c": ".p()),
            code.instruction_at(j),
        )
        .shl(Some(endl_plain));
        j = j.wrapping_add(1);
    }
    print_str(os, c" successors:".p());
    let range_3 = block.successors();
    for succ in rt::values(range_3.begin(), range_3.end()) {
        print_str(os, c" B".p()).shl_i32(succ.to_int());
    }
    os.shl(Some(endl_plain));
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<PrintableInstructionBlock>>: op_shl(os: Self, printable_block: Ptr<PrintableInstructionBlock>) -> Self = print_printable_instruction_block);

impl InstructionSequence {
    pub unsafe fn instruction_blocks_for(zone: Ptr<Zone>, schedule: Ptr<Schedule>) -> Ptr<InstructionBlocks> {
        let blocks = zone.allocate_array::<InstructionBlocks>(1);
        rt::new_at(
            blocks,
            InstructionBlocks::with_size_and_def(schedule.rpo_order().size() as i32 as usize, Ptr::null(), zone),
        );
        let mut rpo_number: usize = 0;
        let mut it = schedule.rpo_order().begin();
        while it != schedule.rpo_order().end() {
            // DCHECK(!(*blocks)[rpo_number]);
            rt::dcheck!(get_rpo(*it).to_size() == rpo_number);
            *blocks.index_mut(rpo_number).m() = instruction_block_for(zone, *it);
            it = it.add(1);
            rpo_number = rpo_number.wrapping_add(1);
        }
        blocks
    }

    pub unsafe fn instruction_blocks_for_graph(zone: Ptr<Zone>, graph: Ptr<Graph>) -> Ptr<InstructionBlocks> {
        let blocks = zone.allocate_array::<InstructionBlocks>(1);
        rt::new_at(
            blocks,
            InstructionBlocks::with_size_and_def(graph.block_count() as i32 as usize, Ptr::null(), zone),
        );
        let mut rpo_number: usize = 0;
        // TODO(dmercadier): currently, the LoopFinder is just used to compute loop
        // headers. Since it's somewhat expensive to compute this, we should also use
        // the LoopFinder to compute the special RPO (we would only need to run the
        // LoopFinder once to compute both the special RPO and the loop headers).
        rt::object!(loop_finder = LoopFinder::construct(zone, graph, EnumSet::<ConfigFlags, i8>::new()));
        let range = graph.blocks();
        let begin = range.begin_2();
        let end = range.end_2();
        while !begin.eq(end) {
            let block = begin.deref();
            // DCHECK(!(*blocks)[rpo_number]);
            rt::dcheck!(RpoNumber::from_int(block.index().id() as i32).to_size() == rpo_number);
            *blocks.index_mut(rpo_number).m() =
                instruction_block_for_graph(zone, graph, block, loop_finder.get_loop_header(block));
            rpo_number = rpo_number.wrapping_add(1);
            begin.inc();
        }
        blocks
    }

    pub unsafe fn validate_edge_split_form(&self) {
        // Validate blocks are in edge-split form: no block with multiple successors
        // has an edge to a block (== a successor) with more than one predecessors.
        let range = self.instruction_blocks();
        for at_1 in rt::each(range.begin(), range.end()) {
            let block = *at_1;
            if block.successor_count() > 1 {
                let range_2 = block.successors();
                for successor_id in rt::each(range_2.begin(), range_2.end()) {
                    let successor = self.instruction_block_at(*successor_id);
                    // Expect precisely one predecessor: "block".
                    check!(
                        successor.predecessor_count() == 1
                            && (*successor.predecessors().index(0)).eq(block.rpo_number()),
                        c"successor->PredecessorCount() == 1 && successor->predecessors()[0] == block->rpo_number()"
                    );
                }
            }
        }
    }

    pub unsafe fn validate_deferred_block_exit_paths(&self) {
        // A deferred block with more than one successor must have all its successors
        // deferred.
        let range = self.instruction_blocks();
        for at_1 in rt::each(range.begin(), range.end()) {
            let block = *at_1;
            if !block.is_deferred() || block.successor_count() <= 1 {
                continue;
            }
            let range_2 = block.successors();
            for successor_id in rt::values(range_2.begin(), range_2.end()) {
                check!(
                    self.instruction_block_at(successor_id).is_deferred(),
                    c"InstructionBlockAt(successor_id)->IsDeferred()"
                );
            }
        }
    }

    pub unsafe fn validate_deferred_block_entry_paths(&self) {
        // If a deferred block has multiple predecessors, they have to
        // all be deferred. Otherwise, we can run into a situation where a range
        // that spills only in deferred blocks inserts its spill in the block, but
        // other ranges need moves inserted by resolve_control_flow in the predecessors,
        // which may clobber the register of this range.
        let range = self.instruction_blocks();
        for at_1 in rt::each(range.begin(), range.end()) {
            let block = *at_1;
            if !block.is_deferred() || block.predecessor_count() <= 1 {
                continue;
            }
            let range_2 = block.predecessors();
            for predecessor_id in rt::values(range_2.begin(), range_2.end()) {
                check!(
                    self.instruction_block_at(predecessor_id).is_deferred(),
                    c"InstructionBlockAt(predecessor_id)->IsDeferred()"
                );
            }
        }
    }

    pub unsafe fn validate_ssa(&self) {
        // TODO(mtrofin): We could use a local zone here instead.
        rt::local!(definitions = BitVector::construct_with_length(self.virtual_register_count(), self.zone()));
        for at_1 in rt::each(self.begin(), self.end()) {
            let instruction = *at_1;
            let mut i: usize = 0;
            while i < instruction.output_count() {
                let output = instruction.output_at(i);
                let vreg: i32 = if output.is_constant() {
                    ConstantOperand::cast(output).virtual_register()
                } else {
                    UnallocatedOperand::cast(output).virtual_register()
                };
                check!(!definitions.contains(vreg), c"!definitions.Contains(vreg)");
                (*definitions).add(vreg);
                i += 1;
            }
        }
    }

    /// Puts the deferred blocks last and may rotate loops.
    pub unsafe fn compute_assembly_order(&self) {
        let mut ao: i32 = 0;
        let invalid = RpoNumber::invalid();
        self.m().ao_blocks = self.zone().allocate_array::<InstructionBlocks>(1);
        rt::new_at(self.ao_blocks, InstructionBlocks::new(self.zone()));
        self.ao_blocks.reserve(self.instruction_blocks.size());
        // Place non-deferred blocks.
        for block in rt::values(self.instruction_blocks.begin_mut(), self.instruction_blocks.end_mut()) {
            rt::dcheck!(!block.is_null());
            if block.is_deferred() {
                // skip deferred blocks.
                continue;
            }
            if block.ao_number().ne(invalid) {
                // loop rotated.
                continue;
            }
            if block.is_loop_header() {
                let mut header_align = true;
                if V8_FLAGS.turbo_loop_rotation.to_value() {
                    // Perform loop rotation for non-deferred loops.
                    let loop_end = *self.instruction_blocks.at_mut(block.loop_end().to_size().wrapping_sub(1));
                    // Ignore deferred loop ends
                    // ends with goto
                    // not a degenerate infinite loop
                    if !loop_end.is_deferred() && loop_end.successor_count() == 1 && loop_end != block {
                        // If the last block has an unconditional jump back to the header,
                        // then move it to be in front of the header in the assembly order.
                        // DCHECK_EQ(block->rpo_number(), loop_end->successors()[0]);
                        loop_end.set_ao_number(RpoNumber::from_int(ao));
                        ao = ao.wrapping_add(1);
                        self.ao_blocks.push_back_copy(loop_end.p());
                        // This block will be the new machine-level loop header, so align
                        // this block instead of the loop header block.
                        loop_end.set_align_loop_headers(true);
                        header_align = false;
                    }
                }
                block.set_align_loop_headers(header_align);
            }
            if block.loop_header().is_valid() {
                if block.is_table_switch_target() {
                    block.set_align_switch_targets(true);
                } else {
                    // If this block has no fallthrough predecessors then it can only be
                    // accessed via a jump.
                    let ao_pred_block = (*self.ao_blocks.back_mut()).rpo_number();
                    if none_of_ptr(
                        block.predecessors_mut().begin_mut(),
                        block.predecessors_mut().end_mut(),
                        move |pred: RpoNumber| pred.eq(ao_pred_block),
                    ) {
                        block.set_align_branch_targets(true);
                    }
                }
            }
            block.set_ao_number(RpoNumber::from_int(ao));
            ao = ao.wrapping_add(1);
            self.ao_blocks.push_back_copy(block.p());
        }
        // Add all leftover (deferred) blocks.
        for block in rt::values(self.instruction_blocks.begin_mut(), self.instruction_blocks.end_mut()) {
            if block.ao_number().eq(invalid) {
                block.set_ao_number(RpoNumber::from_int(ao));
                ao = ao.wrapping_add(1);
                self.ao_blocks.push_back_copy(block.p());
            }
        }
        // DCHECK_EQ(instruction_blocks->size(), ao);
    }

    pub unsafe fn recompute_assembly_order_for_testing(&self) {
        let invalid = RpoNumber::invalid();
        for block in rt::values(self.instruction_blocks.begin_mut(), self.instruction_blocks.end_mut()) {
            block.set_ao_number(invalid);
        }
        self.compute_assembly_order();
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        instruction_zone: Ptr<Zone>,
        instruction_blocks: Ptr<InstructionBlocks>,
    ) {
        self.m().isolate = isolate;
        self.m().zone = instruction_zone;
        self.m().instruction_blocks = instruction_blocks;
        self.m().ao_blocks = Ptr::null();
        self.source_positions.construct(self.zone(), instruction_blocks.size().wrapping_mul(2));
        self.constants.construct(self.zone(), 256);
        self.m().immediates = ZoneVector::<Constant>::new(self.zone());
        self.m().rpo_immediates = ZoneVector::<RpoNumber>::with_size(instruction_blocks.size(), self.zone());
        self.m().instructions = Instructions::new(self.zone());
        self.m().instruction_permutation = Instructions::new(self.zone());
        self.m().next_virtual_register = 0;
        self.m().reference_maps = ReferenceMaps::new(self.zone());
        self.m().representations = ZoneVector::<MachineRepresentation>::new(self.zone());
        self.m().representation_mask = 0;
        self.m().deoptimization_entries = DeoptimizationVector::new(self.zone());
        self.m().current_block = Ptr::null();
        self.compute_assembly_order();
    }

    pub unsafe fn next_virtual_register(&self) -> i32 {
        let virtual_register = self.next_virtual_register;
        self.m().next_virtual_register = virtual_register.wrapping_add(1);
        let _cmp = virtual_register != InstructionOperand::INVALID_VIRTUAL_REGISTER;
        rt::check!(_cmp, v8_fatal, c"virtual_register != InstructionOperand::kInvalidVirtualRegister");
        virtual_register
    }

    pub unsafe fn get_block_start(&self, rpo: RpoNumber) -> Ptr<Instruction> {
        let block = self.instruction_block_at(rpo);
        self.instruction_at(block.code_start())
    }

    pub unsafe fn start_block(&self, rpo: RpoNumber) {
        rt::dcheck!(self.current_block.is_null());
        self.m().current_block = self.instruction_block_at_mut(rpo);
        let code_start = self.instructions.size() as i32;
        self.current_block.set_code_start(code_start);
    }

    pub unsafe fn end_block(&self, rpo: RpoNumber) {
        let end = self.instructions.size() as i32;
        rt::dcheck!(self.current_block.rpo_number().eq(rpo));
        check!(
            self.current_block.code_start() >= 0 && self.current_block.code_start() < end,
            c"current_block_->code_start() >= 0 && current_block_->code_start() < end"
        );
        self.current_block.set_code_end(end);
        self.m().current_block = Ptr::null();
    }

    pub unsafe fn end_block_with_terminator(&self, rpo: RpoNumber, terminator: Ptr<Instruction>) {
        self.add_instruction(terminator);
        self.end_block(rpo);
    }

    /// Used by the instruction selector while adding instructions.
    pub unsafe fn add_instruction(&self, instr: Ptr<Instruction>) -> i32 {
        rt::dcheck!(!self.current_block.is_null());
        let index = self.instructions.size() as i32;
        instr.set_block(self.current_block);
        self.instructions.push_back_copy(instr.p());
        if instr.needs_reference_map() {
            rt::dcheck!(instr.reference_map().is_null());
            let reference_map = self.zone().make(ReferenceMap::new(self.zone()));
            reference_map.set_instruction_position(index);
            instr.set_reference_map(reference_map);
            self.reference_maps.push_back_copy(reference_map.p());
        }
        index
    }
}

pub unsafe fn filter_representation(rep: MachineRepresentation) -> MachineRepresentation {
    match rep {
        MachineRepresentation::Bit | MachineRepresentation::Word8 | MachineRepresentation::Word16 => {
            InstructionSequence::default_representation()
        }
        MachineRepresentation::Float16 => MachineRepresentation::Float32,
        MachineRepresentation::Word32
        | MachineRepresentation::Word64
        | MachineRepresentation::TaggedSigned
        | MachineRepresentation::TaggedPointer
        | MachineRepresentation::Tagged
        | MachineRepresentation::Float32
        | MachineRepresentation::Float64
        | MachineRepresentation::Simd128
        | MachineRepresentation::Simd256
        | MachineRepresentation::CompressedPointer
        | MachineRepresentation::Compressed
        | MachineRepresentation::ProtectedPointer
        | MachineRepresentation::SandboxedPointer => rep,
        MachineRepresentation::None
        | MachineRepresentation::MapWord
        | MachineRepresentation::TrustedPointer
        | MachineRepresentation::Float16RawBits => unreachable!(),
    }
}

impl InstructionSequence {
    pub unsafe fn get_representation(&self, virtual_register: i32) -> MachineRepresentation {
        rt::dcheck!(0 <= virtual_register);
        rt::dcheck!(virtual_register < self.virtual_register_count());
        if virtual_register >= self.representations.size() as i32 {
            return Self::default_representation();
        }
        *self.representations.index(virtual_register as usize)
    }

    pub unsafe fn mark_as_representation(&self, mut rep: MachineRepresentation, virtual_register: i32) {
        rt::dcheck!(0 <= virtual_register);
        rt::dcheck!(virtual_register < self.virtual_register_count());
        if virtual_register >= self.representations.size() as i32 {
            self.representations.resize_with_value(
                self.virtual_register_count() as usize,
                Ptr::to(&mut Self::default_representation()),
            );
        }
        rep = filter_representation(rep);
        // DCHECK_IMPLIES(representations[virtual_register] != rep, representations[virtual_register] ==
        //     default_representation());
        *self.representations.index_mut(virtual_register as usize).m() = rep;
        self.m().representation_mask |= representation_bit(rep);
    }

    pub unsafe fn add_deoptimization_entry(
        &self,
        descriptor: Ptr<FrameStateDescriptor>,
        kind: DeoptimizeKind,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: Ptr<FeedbackSource>,
    ) -> i32 {
        let deoptimization_id = self.deoptimization_entries.size() as i32;
        self.deoptimization_entries
            .push_back(Ptr::to(&mut DeoptimizationEntry::new(descriptor, kind, reason, node_id, *feedback)));
        deoptimization_id
    }

    pub unsafe fn get_deoptimization_entry(&self, state_id: i32) -> Ptr<DeoptimizationEntry> {
        self.deoptimization_entries.index_mut(state_id as usize)
    }

    pub unsafe fn input_rpo(&self, instr: Ptr<Instruction>, index: usize) -> RpoNumber {
        let operand = instr.input_at_mut(index);
        let constant: Constant = if operand.is_immediate() {
            self.get_immediate(ImmediateOperand::cast_mut(operand))
        } else {
            self.get_constant(ConstantOperand::cast_mut(operand).virtual_register())
        };
        constant.to_rpo_number()
    }

    pub unsafe fn get_source_position(&self, instr: Ptr<Instruction>, result: Ptr<SourcePosition>) -> bool {
        let it = RawHashSetSourcePosition::find::<Ptr<Instruction>, map_slot_type<Ptr<Instruction>, SourcePosition>>(
            &self.source_positions,
            instr.p(),
        );
        if eq_const_iterator(
            it.p(),
            Ptr::to(&mut RawHashSetSourcePosition::end::<map_slot_type<Ptr<Instruction>, SourcePosition>>(
                &self.source_positions,
            )),
        ) {
            return false;
        }
        *result.m() = it.arrow().second;
        true
    }

    pub unsafe fn set_source_position(&self, instr: Ptr<Instruction>, value: SourcePosition) {
        RawHashSetSourcePosition::insert_move::<map_slot_type<Ptr<Instruction>, SourcePosition>>(
            &self.source_positions,
            Ptr::to(
                &mut make_pair::<Ptr<Ptr<Instruction>>, Ptr<SourcePosition>, _, _, Ptr<Instruction>, SourcePosition>(
                    instr, value,
                ),
            ),
        );
    }

    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(&self) {
        rt::object!(t = StdoutStream::construct());
        shl_3(t, self.p()).cast::<ostream>().shl(Some(endl_plain));
    }

    pub unsafe fn print_block(&self, block_id: i32) {
        let rpo = RpoNumber::from_int(block_id);
        let block = self.instruction_block_at(rpo);
        check!(block.rpo_number().eq(rpo), c"block->rpo_number() == rpo");
        rt::object!(t = StdoutStream::construct());
        shl_3::<_, Ptr<PrintableInstructionBlock>>(
            t,
            Ptr::to(&mut PrintableInstructionBlock { block, code: self.p() }),
        )
        .cast::<ostream>()
        .shl(Some(endl_plain));
    }
}

pub static REGISTER_CONFIGURATION_FOR_TESTING: rt::Global<Ptr<RegisterConfiguration>> = rt::Global::new(Ptr::null());

impl InstructionSequence {
    pub unsafe fn register_configuration_for_testing_plain() -> *const RegisterConfiguration {
        Self::register_configuration_for_testing().raw()
    }

    // DCHECK_NOT_NULL(registerConfigurationForTesting_);
    pub unsafe fn register_configuration_for_testing() -> Ptr<RegisterConfiguration> {
        *REGISTER_CONFIGURATION_FOR_TESTING.p()
    }

    pub unsafe fn set_register_configuration_for_testing(reg_config: Ptr<RegisterConfiguration>) {
        *REGISTER_CONFIGURATION_FOR_TESTING.p().m() = reg_config;
        *GET_REG_CONFIG.p().m() = Some(Self::register_configuration_for_testing_plain);
    }
}

pub unsafe fn get_conservative_frame_size_in_bytes(
    type_: FrameStateType,
    parameters_count: usize,
    locals_count: usize,
    bailout_id: BytecodeOffset,
    wasm_liftoff_frame_size: u32,
) -> usize {
    match type_ {
        FrameStateType::UnoptimizedFunction => {
            let info = UnoptimizedFrameInfo::conservative(parameters_count as i32, locals_count as i32);
            info.frame_size_in_bytes() as usize
        }
        FrameStateType::InlinedExtraArguments => {
            // The inlined extra arguments frame state is only used in the deoptimizer
            // and does not occupy any extra space in the stack.
            // Check out the design doc:
            // https://docs.google.com/document/d/150wGaUREaZI6YWqOQFD5l2mWQXaPbbZjcAIJLOFrzMs/edit
            // We just need to account for the additional parameters we might push
            // here.
            UnoptimizedFrameInfo::get_stack_size_for_additional_arguments(parameters_count as i32) as usize
        }
        FrameStateType::WasmInlinedIntoJS | FrameStateType::ConstructCreateStub => {
            let info = ConstructStubFrameInfo::conservative(parameters_count as i32);
            info.frame_size_in_bytes() as usize
        }
        FrameStateType::ConstructInvokeStub => {
            FastConstructStubFrameInfo::conservative().frame_size_in_bytes() as usize
        }
        FrameStateType::BuiltinContinuation
        | FrameStateType::JSToWasmBuiltinContinuation
        | FrameStateType::JavaScriptBuiltinContinuation
        | FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
            let config = RegisterConfiguration::default();
            let info = BuiltinContinuationFrameInfo::conservative(
                parameters_count as i32,
                Ptr::to(&mut Builtins::CallInterfaceDescriptorFor(Builtins::GetBuiltinFromBytecodeOffset(bailout_id))),
                config,
            );
            info.frame_size_in_bytes() as usize
        }
        FrameStateType::LiftoffFunction => wasm_liftoff_frame_size as usize,
    }
}

pub unsafe fn get_total_conservative_frame_size_in_bytes(
    type_: FrameStateType,
    parameters_count: usize,
    locals_count: usize,
    bailout_id: BytecodeOffset,
    wasm_liftoff_frame_size: u32,
    outer_state: Ptr<FrameStateDescriptor>,
) -> usize {
    let outer_total_conservative_frame_size_in_bytes: usize =
        if outer_state.is_null() { 0 } else { outer_state.total_conservative_frame_size_in_bytes() };
    get_conservative_frame_size_in_bytes(type_, parameters_count, locals_count, bailout_id, wasm_liftoff_frame_size)
        .wrapping_add(outer_total_conservative_frame_size_in_bytes)
}

impl FrameStateDescriptor {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        max_arguments: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        bytecode_array: MaybeHandle<BytecodeArray>,
        outer_state: Ptr<Self>,
        wasm_liftoff_frame_size: u32,
        wasm_function_index: u32,
    ) {
        self.m().type_ = type_;
        self.m().bailout_id = bailout_id;
        self.m().frame_state_combine = state_combine;
        self.m().parameters_count = parameters_count;
        self.m().max_arguments = max_arguments;
        self.m().locals_count = locals_count;
        self.m().stack_count = stack_count;
        self.m().total_conservative_frame_size_in_bytes = get_total_conservative_frame_size_in_bytes(
            type_,
            parameters_count as usize,
            locals_count,
            bailout_id,
            wasm_liftoff_frame_size,
            outer_state,
        );
        self.m().values = StateValueList::new(zone);
        self.m().shared_info = shared_info;
        self.m().bytecode_array = bytecode_array;
        self.m().outer_state = outer_state;
        self.m().wasm_function_index = wasm_function_index;
    }

    /// The frame height on the stack, in number of slots, as serialized into a
    /// Translation and later used by the deoptimizer. Does *not* include
    /// information from the chain of outer states. Unlike |GetSize| this does not
    /// always include parameters, locals, and stack slots; instead, the returned
    /// slot kinds depend on the frame type.
    pub unsafe fn get_height(&self) -> usize {
        match self.type_() {
            FrameStateType::UnoptimizedFunction => {
                // The accumulator is *not* included.
                self.locals_count()
            }
            FrameStateType::BuiltinContinuation
            | FrameStateType::JSToWasmBuiltinContinuation
            | FrameStateType::WasmInlinedIntoJS => {
                // Custom, non-JS calling convention (that does not have a notion of
                // a receiver or context).
                self.parameters_count() as usize
            }
            FrameStateType::InlinedExtraArguments
            | FrameStateType::ConstructCreateStub
            | FrameStateType::ConstructInvokeStub
            | FrameStateType::JavaScriptBuiltinContinuation
            | FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
                // JS linkage. The parameters count
                // - includes the receiver (input 1 in create_artificial_frame_state, and
                //   passed as part of stack parameters to
                //   create_java_script_builtin_continuation_frame_state), and
                // - does *not* include the context.
                self.parameters_count() as usize
            }
            FrameStateType::LiftoffFunction => self.locals_count().wrapping_add(self.parameters_count() as usize),
        }
    }

    pub unsafe fn get_size(&self) -> usize {
        ((if self.has_closure() { 1 } else { 0 } + self.parameters_count() as i32) as usize)
            .wrapping_add(self.locals_count())
            .wrapping_add(self.stack_count())
            .wrapping_add(if self.has_context() { 1i32 } else { 0i32 } as usize)
    }

    pub unsafe fn get_total_size(&self) -> usize {
        let mut total_size: usize = 0;
        let mut iter = self.p();
        while !iter.is_null() {
            total_size = total_size.wrapping_add(iter.get_size());
            iter = iter.outer_state;
        }
        total_size
    }

    pub unsafe fn get_frame_count(&self) -> usize {
        let mut count: usize = 0;
        let mut iter = self.p();
        while !iter.is_null() {
            count = count.wrapping_add(1);
            iter = iter.outer_state;
        }
        count
    }

    pub unsafe fn get_js_frame_count(&self) -> usize {
        let mut count: usize = 0;
        let mut iter = self.p();
        while !iter.is_null() {
            if FrameStateFunctionInfo::is_js_function_type(iter.type_) {
                count = count.wrapping_add(1);
            }
            iter = iter.outer_state;
        }
        count
    }
}

impl JSToWasmFrameStateDescriptor {
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        outer_state: Ptr<FrameStateDescriptor>,
        wasm_signature: Ptr<CanonicalSig>,
    ) {
        FrameStateDescriptor::construct(
            self,
            zone,
            type_,
            bailout_id,
            state_combine,
            parameters_count,
            0,
            locals_count,
            stack_count,
            shared_info,
            MaybeHandle::new(),
            outer_state,
            u32::MAX,
            u32::MAX,
        );
        self.m().return_kind = wasm_return_type_from_signature(wasm_signature);
    }
}

pub unsafe fn print_rpo_number(os: Ptr<ostream>, rpo: Ptr<RpoNumber>) -> Ptr<ostream> { os.shl_usize(rpo.to_size()) }

pub unsafe fn print_instruction_sequence(os: Ptr<ostream>, code: Ptr<InstructionSequence>) -> Ptr<ostream> {
    let mut i: usize = 0;
    while i < code.immediates.size() {
        let constant = *code.immediates.index(i);
        print_str(
            print_constant(print_str(print_str(os, c"IMM#".p()).shl_usize(i), c": ".p()), constant.p()),
            c"\n".p(),
        );
        i += 1;
    }
    let mut n: i32 = 0;
    let it = <UnorderedMapPairZoneAllocator<i32, Constant, hash<i32>>>::begin(&code.constants);
    while !eq_hash_const_iterator(it, <UnorderedMapPairZoneAllocator<i32, Constant, hash<i32>>>::end(&code.constants)) {
        print_str(
            print_constant(
                print_str(print_str(print_str(os, c"CST#".p()).shl_i32(n), c": v".p()).shl_i32(it.first), c" = ".p()),
                it.second.p(),
            ),
            c"\n".p(),
        );
        n = n.wrapping_add(1);
        it.inc();
    }
    let mut i: i32 = 0;
    while i < code.instruction_block_count() {
        let block = code.instruction_block_at(RpoNumber::from_int(i));
        print_printable_instruction_block(os, Ptr::to(&mut PrintableInstructionBlock { block, code }));
        i += 1;
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<InstructionSequence>>: op_shl(os: Self, code: Ptr<InstructionSequence>) -> Self = print_instruction_sequence);

pub unsafe fn print_state_value_kind(os: Ptr<ostream>, kind: StateValueKind) -> Ptr<ostream> {
    match kind {
        StateValueKind::ArgumentsElements => print_str(os, c"ArgumentsElements".p()),
        StateValueKind::ArgumentsLength => print_str(os, c"ArgumentsLength".p()),
        StateValueKind::RestLength => print_str(os, c"RestLength".p()),
        StateValueKind::Plain => print_str(os, c"Plain".p()),
        StateValueKind::OptimizedOut => print_str(os, c"OptimizedOut".p()),
        StateValueKind::NestedObject => print_str(os, c"NestedObject".p()),
        StateValueKind::Duplicate => print_str(os, c"Duplicate".p()),
        StateValueKind::StringConcat => print_str(os, c"StringConcat".p()),
    }
}

impl StateValueDescriptor {
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        print_machine_type(
            print_str(print_state_value_kind(print_str(os, c"kind=".p()), self.kind), c", type=".p()),
            self.type_,
        );
        if matches!(self.kind, StateValueKind::Duplicate | StateValueKind::NestedObject) {
            print_str(os, c", id=".p()).shl_usize(self.id);
        } else if matches!(self.kind, StateValueKind::ArgumentsElements) {
            print_create_arguments_type(print_str(os, c", args_type=".p()), *self.args_type());
        }
    }
}
