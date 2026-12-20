// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction.cc, src/compiler/backend/instruction.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::fast::scope;
use crate::lib::algorithm::reverse;
use crate::lib::hash_table::{HashNodeConstant, __hash_const_iterator};
use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str, shl, shl_4};
use crate::lib::unordered_map::{UnorderedMapConstant, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::{make_pair, pair, swap_ref, swap_ref_6};
use crate::opaque::SharedFlagTag;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_24, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_30,
    BIT_FIELD_SHIFT_32, BIT_FIELD_SHIFT_36, BIT_FIELD_SHIFT_50, BIT_FIELD_SHIFT_8, BitFieldAddressingMode,
    BitFieldArchOpcode, BitFieldBasicPolicy, BitFieldBool30, BitFieldBool40, BitFieldExtendedPolicy,
    BitFieldFlagsCondition, BitFieldFlagsMode, BitFieldI32_23_9, BitFieldI32_41, BitFieldI32_47, BitFieldI32_50,
    BitFieldImmediateType, BitFieldInstructionOperandKind, BitFieldLocationKind, BitFieldMachineRepresentation4,
    BitFieldMemoryAccessMode, BitFieldSharedFlag29, BitFieldU32_3_32, BitFieldUnallocatedOperandLifetime,
    BitFieldUsize16_8, BitFieldUsize6, BitFieldUsize61, BitFieldUsize8,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::DerefPtrIterator;
use crate::src::base::logging::{check, check_2, check_eq_3, check_ge, check_lt, unreachable, v8_fatal};
use crate::src::base::macros::{bit_cast, round_up_usize};
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::{ExternalReference, print_external_reference};
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, can_be_tagged_or_compressed_pointer, element_size_in_pointers,
    is_any_compressed, is_floating_point, print_machine_type, representation_bit,
};
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase, print_register};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode};
use crate::src::codegen::signature::Eq;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{
    FP_ALIASING, Register, XMMRegister, YMMRegister, register_name, register_name_xmm_register,
};
use crate::src::common::globals::{
    AliasingKind, CreateArgumentsType, DeoptimizeKind, HeapObjectReferenceType, print_create_arguments_type,
};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, FlagsCondition, FlagsMode, MemoryAccessMode, has_memory_access_mode,
};
use crate::src::compiler::common_operator::{RelocatablePtrConstantInfo, RelocatablePtrConstantInfoType};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::linkage::CallDescriptorFlag;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::turboshaft::graph::{Block, CustomDataKind, Graph, RandomAccessStackDominatorNode};
use crate::src::compiler::turboshaft::loop_finder::{ConfigFlags, LoopFinder};
use crate::src::compiler::turboshaft::operations::{CatchBlockBeginOp, Operation, OperationT, successor_blocks};
use crate::src::copies::base::logging::{cmp_lt_impl_usize, cmp_ne_impl_i32};
use crate::src::copies::lib::algorithm::none_of;
use crate::src::copies::lib::ostream::endl;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frames::{
    BuiltinContinuationFrameInfo, ConstructStubFrameInfo, FastConstructStubFrameInfo, UnoptimizedFrameInfo,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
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
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapSourcePosition, ZoneUnorderedMapConstant, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetConstIteratorInstruction, RawHashSetInstruction, eq_const_iterator,
};
use rt::offset_of;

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
    pub const fn kind(number: u32) -> Self {
        if !matches!(number, 0..=5) {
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
        BitFieldInstructionOperandKind::decode_instruction_operand_kind(self.value)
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
    pub unsafe fn make(zone: *mut Zone, op: *const AllocatedOperand) -> *mut AllocatedOperand {
        Zone::make::<AllocatedOperand>(zone, *op)
    }

    #[inline]
    pub unsafe fn replace_with(dest: *mut Self, src: *const Self) { *dest = *src; }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        if (*this).is_pending() {
            // Pending operands are only equal if they are the same operand.
            return this == that;
        }
        (*this).value == (*that).value
    }

    #[inline]
    pub unsafe fn compare(self, that: Self) -> bool { self.value < that.value }

    #[inline]
    pub unsafe fn equals_canonicalized(this: *const Self, that: *const Self) -> bool {
        if (*this).is_pending() {
            // Pending operands can't be canonicalized, so just compare for equality.
            return Self::equals(this, that);
        }
        Self::get_canonicalized_value(this) == Self::get_canonicalized_value(that)
    }

    #[inline]
    pub unsafe fn compare_canonicalized(this: *const Self, that: *const Self) -> bool {
        Self::get_canonicalized_value(this) < Self::get_canonicalized_value(that)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool { Self::equals(this, other) }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::equals(this, other) }

    #[inline]
    pub unsafe fn with_kind(kind: InstructionOperandKind) -> Self {
        Self { value: BitFieldInstructionOperandKind::encode_instruction_operand_kind(kind) }
    }
}

impl scope::New for InstructionOperand {
    #[inline(always)]
    unsafe fn new() -> Self { InstructionOperand::new() }
}

impl Eq for InstructionOperand {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { InstructionOperand::eq(this, other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnallocatedOperand {
    pub base: InstructionOperand,
}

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
    pub const fn basic_policy(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ExtendedPolicy {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn extended_policy(number: u32) -> Self {
        if !matches!(number, 0..=7) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl UnallocatedOperandLifetime {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn lifetime(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl UnallocatedOperand {
    #[inline]
    pub unsafe fn with_policy(policy: ExtendedPolicy, virtual_register: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value |= BitFieldBasicPolicy::encode_basic_policy(BasicPolicy::EXTENDED_POLICY);
        this.base.value |= BitFieldExtendedPolicy::encode_extended_policy(policy);
        this.base.value |= BitFieldUnallocatedOperandLifetime::encode_unallocated_operand_lifetime(
            UnallocatedOperandLifetime::USED_AT_END,
        );
        this
    }

    #[inline]
    pub unsafe fn with_input_index(virtual_register: i32, input_index: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value |= BitFieldBasicPolicy::encode_basic_policy(BasicPolicy::EXTENDED_POLICY);
        this.base.value |= BitFieldExtendedPolicy::encode_extended_policy(ExtendedPolicy::SAME_AS_INPUT);
        this.base.value |= BitFieldUnallocatedOperandLifetime::encode_unallocated_operand_lifetime(
            UnallocatedOperandLifetime::USED_AT_END,
        );
        this.base.value |= BitFieldI32_50::encode_i32_2::<{ BitFieldI32_50::MAX }, { BIT_FIELD_SHIFT_50 }>(input_index);
        this
    }

    #[inline]
    pub unsafe fn with_policy_basic_policy(policy: BasicPolicy, index: i32, virtual_register: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value |= BitFieldBasicPolicy::encode_basic_policy(policy);
        this.base.value |= (index as usize) << BIT_FIELD_SHIFT_36;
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
        this.base.value |= BitFieldBasicPolicy::encode_basic_policy(BasicPolicy::EXTENDED_POLICY);
        this.base.value |= BitFieldExtendedPolicy::encode_extended_policy(policy);
        this.base.value |= BitFieldUnallocatedOperandLifetime::encode_unallocated_operand_lifetime(lifetime);
        this.base.value |= BitFieldI32_41::encode_i32_2::<{ BitFieldI32_41::MAX }, { BitFieldI32_41::SHIFT }>(index);
        this
    }

    #[inline]
    pub unsafe fn with_policy_and_lifetime(
        policy: ExtendedPolicy,
        lifetime: UnallocatedOperandLifetime,
        virtual_register: i32,
    ) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value |= BitFieldBasicPolicy::encode_basic_policy(BasicPolicy::EXTENDED_POLICY);
        this.base.value |= BitFieldExtendedPolicy::encode_extended_policy(policy);
        this.base.value |= BitFieldUnallocatedOperandLifetime::encode_unallocated_operand_lifetime(lifetime);
        this
    }

    #[inline]
    pub unsafe fn with_slot_id(reg_id: i32, slot_id: i32, virtual_register: i32) -> Self {
        let mut this = Self::with_policy_and_virtual_register(ExtendedPolicy::FIXED_REGISTER, reg_id, virtual_register);
        this.base.value |= BitFieldBool40::encode_bool_2::<{ BitFieldBool40::SHIFT }>(true);
        this.base.value |= BitFieldI32_47::encode_i32_2::<{ BitFieldI32_47::MAX }, { BitFieldI32_47::SHIFT }>(slot_id);
        this
    }

    #[inline]
    pub unsafe fn with_other(other: Self, virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::new() };
        this.base.value = BitFieldU32_3_32::update_u32_3(other.base.value, virtual_register as u32);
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
            && BitFieldBool40::decode_usize::<{ BitFieldBool40::MASK_BOOL }>(self.base.value)
    }

    #[inline]
    pub unsafe fn get_secondary_storage(self) -> i32 {
        BitFieldI32_47::decode_usize_2::<{ BitFieldI32_47::MASK_I32 }, { BitFieldI32_47::SHIFT }>(self.base.value)
    }

    /// [basic_policy]: Distinguish between FIXED_SLOT and all other policies.
    #[inline]
    pub unsafe fn basic_policy(self) -> BasicPolicy { BitFieldBasicPolicy::decode_basic_policy(self.base.value) }

    /// [extended_policy]: Only for non-FIXED_SLOT. The finer-grained policy.
    #[inline]
    pub unsafe fn extended_policy(self) -> ExtendedPolicy {
        BitFieldExtendedPolicy::decode_extended_policy(self.base.value)
    }

    #[inline]
    pub unsafe fn input_index(self) -> i32 {
        BitFieldI32_50::decode_usize_2::<{ BitFieldI32_50::MASK_I32 }, { BIT_FIELD_SHIFT_50 }>(self.base.value)
    }

    /// [fixed_slot_index]: Only for FIXED_SLOT.
    #[inline]
    pub unsafe fn fixed_slot_index(self) -> i32 { (self.base.value as isize >> BIT_FIELD_SHIFT_36) as i32 }

    /// [fixed_register_index]: Only for FIXED_REGISTER or FIXED_FP_REGISTER.
    #[inline]
    pub unsafe fn fixed_register_index(self) -> i32 {
        BitFieldI32_41::decode_usize_2::<{ BitFieldI32_41::MASK_I32 }, { BitFieldI32_41::SHIFT }>(self.base.value)
    }

    /// [virtual_register]: The virtual register ID for this operand.
    #[inline]
    pub unsafe fn virtual_register(self) -> i32 {
        BitFieldU32_3_32::decode_usize_4::<{ BitFieldU32_3_32::MASK_U32 }, { BIT_FIELD_SHIFT_3 }>(self.base.value)
            as i32
    }

    /// [lifetime]: Only for non-FIXED_SLOT.
    #[inline]
    pub unsafe fn is_used_at_start(self) -> bool {
        matches!(self.basic_policy(), BasicPolicy::EXTENDED_POLICY)
            && matches!(
                BitFieldUnallocatedOperandLifetime::decode_unallocated_operand_lifetime(self.base.value),
                UnallocatedOperandLifetime::USED_AT_START
            )
    }

    #[inline]
    pub unsafe fn cast_instruction_operand(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn cast_2(op: *const InstructionOperand) -> *const Self { op as *const Self }

    #[inline]
    pub unsafe fn cast(op: *mut InstructionOperand) -> *mut Self { op as *mut Self }

    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::with_kind(InstructionOperandKind::UNALLOCATED) };
        this.base.value |= BitFieldU32_3_32::encode_2::<{ BIT_FIELD_SHIFT_3 }>(virtual_register as u32);
        this
    }
}

pub trait New<T>: Sized {
    unsafe fn new(policy: T, virtual_register: i32) -> UnallocatedOperand;
}

impl New<ExtendedPolicy> for UnallocatedOperand {
    #[inline(always)]
    unsafe fn new(policy: ExtendedPolicy, virtual_register: i32) -> Self {
        UnallocatedOperand::with_policy(policy, virtual_register)
    }
}

impl New<i32> for UnallocatedOperand {
    #[inline(always)]
    unsafe fn new(virtual_register: i32, input_index: i32) -> Self {
        UnallocatedOperand::with_input_index(virtual_register, input_index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantOperand {
    pub base: InstructionOperand,
}

impl ConstantOperand {
    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::with_kind(InstructionOperandKind::CONSTANT) };
        this.base.value |= BitFieldU32_3_32::encode_2::<{ BIT_FIELD_SHIFT_3 }>(virtual_register as u32);
        this
    }

    #[inline]
    pub unsafe fn virtual_register(self) -> i32 {
        BitFieldU32_3_32::decode_usize_4::<{ BitFieldU32_3_32::MASK_U32 }, { BIT_FIELD_SHIFT_3 }>(self.base.value)
            as i32
    }

    #[inline]
    pub unsafe fn cast_instruction_operand(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn cast_2(op: *const InstructionOperand) -> *const Self { op as *const Self }

    #[inline]
    pub unsafe fn cast(op: *mut InstructionOperand) -> *mut Self { op as *mut Self }
}

impl modules_fuzztest::New<i32, false, (), (), (), false> for ConstantOperand {
    #[inline(always)]
    unsafe fn new(virtual_register: i32) -> Self { ConstantOperand::new(virtual_register) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImmediateOperand {
    pub base: InstructionOperand,
}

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
    pub const fn immediate_type(number: u32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ImmediateOperand {
    #[inline]
    pub unsafe fn new(type_: ImmediateType, value: i32) -> Self {
        let mut this = Self { base: InstructionOperand::with_kind(InstructionOperandKind::IMMEDIATE) };
        this.base.value |= BitFieldImmediateType::encode_immediate_type(type_);
        this.base.value |= (value as usize) << BIT_FIELD_SHIFT_32;
        this
    }

    #[inline]
    pub unsafe fn type_(self) -> ImmediateType { BitFieldImmediateType::decode_immediate_type(self.base.value) }

    #[inline]
    pub unsafe fn inline_int32_value(self) -> i32 { (self.base.value as isize >> BIT_FIELD_SHIFT_32) as i32 }

    #[inline]
    pub unsafe fn inline_int64_value(self) -> isize { self.base.value as isize >> BIT_FIELD_SHIFT_32 }

    #[inline]
    pub unsafe fn indexed_value(self) -> i32 { (self.base.value as isize >> BIT_FIELD_SHIFT_32) as i32 }

    #[inline]
    pub unsafe fn cast_instruction_operand(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn cast_2(op: *const InstructionOperand) -> *const Self { op as *const Self }

    #[inline]
    pub unsafe fn cast(op: *mut InstructionOperand) -> *mut Self { op as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingOperand {
    pub base: InstructionOperand,
}
const _: () = assert!(align_of::<InstructionOperand>() >= (1i32 << PendingOperand::POINTER_SHIFT) as usize);

impl PendingOperand {
    #[inline]
    pub unsafe fn next(self) -> *mut Self {
        let shifted_value =
            BitFieldUsize61::decode_usize_5::<{ BitFieldUsize61::MASK_USIZE }, { BIT_FIELD_SHIFT_3 }>(self.base.value);
        (shifted_value << Self::POINTER_SHIFT) as *mut Self
    }

    #[inline]
    pub unsafe fn cast(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    /// Operands are uint64_t values and so are aligned to 8 byte boundaries,
    /// therefore we can shift off the bottom three zeros without losing data.
    pub const POINTER_SHIFT: usize = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationOperand {
    pub base: InstructionOperand,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LocationKind {
    REGISTER,
    STACK_SLOT,
}

impl LocationKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn location_kind(number: u32) -> Self {
        if !matches!(number, 0..=1) {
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
        this.base.value |= BitFieldLocationKind::encode_location_kind(location_kind);
        this.base.value |= BitFieldMachineRepresentation4::encode_machine_representation(rep);
        this.base.value |= (index as usize) << BIT_FIELD_SHIFT_32;
        this
    }

    #[inline]
    pub unsafe fn index(self) -> i32 { (self.base.value as isize >> BIT_FIELD_SHIFT_32) as i32 }

    #[inline]
    pub unsafe fn register_code(self) -> i32 { (self.base.value as isize >> BIT_FIELD_SHIFT_32) as i32 }

    #[inline]
    pub unsafe fn get_register(self) -> Register { RegisterBase::<Register>::from_code(self.register_code() as i8) }

    #[inline]
    pub unsafe fn get_float_register(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::from_code(self.register_code() as i8)
    }

    #[inline]
    pub unsafe fn get_double_register(self) -> XMMRegister {
        // On platforms where FloatRegister, DoubleRegister, and Simd128Register
        // are all the same type, it's convenient to treat everything as a
        // DoubleRegister, so be lax about type checking here.
        RegisterBase::<XMMRegister>::from_code(self.register_code() as i8)
    }

    #[inline]
    pub unsafe fn get_simd128_register(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::from_code(self.register_code() as i8)
    }

    /// On x64, Simd256 and Simd128 share the identical register.
    #[inline]
    pub unsafe fn get_simd256_register_as_simd128(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::from_code(self.register_code() as i8)
    }

    #[inline]
    pub unsafe fn get_simd256_register(self) -> YMMRegister { YMMRegister::from_code(self.register_code()) }

    #[inline]
    pub unsafe fn location_kind(self) -> LocationKind { BitFieldLocationKind::decode_location_kind(self.base.value) }

    #[inline]
    pub unsafe fn representation(self) -> MachineRepresentation {
        BitFieldMachineRepresentation4::decode_machine_representation(self.base.value)
    }

    #[inline]
    pub unsafe fn num_stack_slots(self) -> i32 { element_size_in_pointers(self.representation()) }

    #[inline]
    pub unsafe fn cast(op: *mut InstructionOperand) -> *mut Self { op as *mut Self }

    #[inline]
    pub unsafe fn cast_2(op: *const InstructionOperand) -> *const Self { op as *const Self }

    #[inline]
    pub unsafe fn cast_instruction_operand(op: *const InstructionOperand) -> Self { *(op as *const Self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatedOperand {
    pub base: LocationOperand,
}

impl AllocatedOperand {
    #[inline]
    pub unsafe fn new(kind: LocationKind, rep: MachineRepresentation, index: i32) -> Self {
        Self { base: LocationOperand::new(InstructionOperandKind::ALLOCATED, kind, rep, index) }
    }

    #[inline]
    pub unsafe fn make(zone: *mut Zone, kind: LocationKind, rep: MachineRepresentation, index: i32) -> *mut Self {
        InstructionOperand::make(zone, &Self::new(kind, rep, index))
    }

    #[inline]
    pub unsafe fn cast_instruction_operand(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn cast_2(op: *const InstructionOperand) -> *const Self { op as *const Self }

    #[inline]
    pub unsafe fn cast(op: *mut InstructionOperand) -> *mut Self { op as *mut Self }
}

impl InstructionOperand {
    #[inline]
    pub unsafe fn is_any_location_operand(self) -> bool {
        self.kind() as i32 >= InstructionOperandKind::FIRST_LOCATION_OPERAND_KIND as i32
    }

    #[inline]
    pub unsafe fn is_location_operand(this: *const Self) -> bool {
        (*this).is_any_location_operand() && !is_floating_point((*LocationOperand::cast_2(this)).representation())
    }

    #[inline]
    pub unsafe fn is_fp_location_operand(this: *const Self) -> bool {
        (*this).is_any_location_operand() && is_floating_point((*LocationOperand::cast_2(this)).representation())
    }

    #[inline]
    pub unsafe fn is_any_register(this: *const Self) -> bool {
        (*this).is_any_location_operand()
            && matches!((*LocationOperand::cast_2(this)).location_kind(), LocationKind::REGISTER)
    }

    #[inline]
    pub unsafe fn is_register(this: *const Self) -> bool {
        Self::is_any_register(this) && !is_floating_point((*LocationOperand::cast_2(this)).representation())
    }

    #[inline]
    pub unsafe fn is_fp_register(this: *const Self) -> bool {
        Self::is_any_register(this) && is_floating_point((*LocationOperand::cast_2(this)).representation())
    }

    #[inline]
    pub unsafe fn is_float_register(this: *const Self) -> bool {
        Self::is_any_register(this)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Float32)
    }

    #[inline]
    pub unsafe fn is_double_register(this: *const Self) -> bool {
        Self::is_any_register(this)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Float64)
    }

    #[inline]
    pub unsafe fn is_simd128_register(this: *const Self) -> bool {
        Self::is_any_register(this)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Simd128)
    }

    #[inline]
    pub unsafe fn can_be_simd128_register(this: *const Self) -> bool {
        // is_simd128_register is called for multiple purposes. Use this function when
        // we need to use a simd128 register only. On x64, Simd256 and Simd128 share
        // identical register code.
        if Self::is_any_register(this) {
            let rep = (*LocationOperand::cast_2(this)).representation();
            return matches!(rep, MachineRepresentation::Simd128 | MachineRepresentation::Simd256);
        }
        false
    }

    #[inline]
    pub unsafe fn is_simd256_register(this: *const Self) -> bool {
        Self::is_any_register(this)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Simd256)
    }

    #[inline]
    pub unsafe fn is_any_stack_slot(this: *const Self) -> bool {
        (*this).is_any_location_operand()
            && matches!((*LocationOperand::cast_2(this)).location_kind(), LocationKind::STACK_SLOT)
    }

    #[inline]
    pub unsafe fn is_stack_slot(this: *const Self) -> bool {
        Self::is_any_stack_slot(this) && !is_floating_point((*LocationOperand::cast_2(this)).representation())
    }

    #[inline]
    pub unsafe fn is_fp_stack_slot(this: *const Self) -> bool {
        Self::is_any_stack_slot(this) && is_floating_point((*LocationOperand::cast_2(this)).representation())
    }

    #[inline]
    pub unsafe fn is_float_stack_slot(this: *const Self) -> bool {
        (*this).is_any_location_operand()
            && matches!((*LocationOperand::cast_2(this)).location_kind(), LocationKind::STACK_SLOT)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Float32)
    }

    #[inline]
    pub unsafe fn is_double_stack_slot(this: *const Self) -> bool {
        (*this).is_any_location_operand()
            && matches!((*LocationOperand::cast_2(this)).location_kind(), LocationKind::STACK_SLOT)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Float64)
    }

    #[inline]
    pub unsafe fn is_simd128_stack_slot(this: *const Self) -> bool {
        (*this).is_any_location_operand()
            && matches!((*LocationOperand::cast_2(this)).location_kind(), LocationKind::STACK_SLOT)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Simd128)
    }

    #[inline]
    pub unsafe fn is_simd256_stack_slot(this: *const Self) -> bool {
        (*this).is_any_location_operand()
            && matches!((*LocationOperand::cast_2(this)).location_kind(), LocationKind::STACK_SLOT)
            && matches!((*LocationOperand::cast_2(this)).representation(), MachineRepresentation::Simd256)
    }

    #[inline]
    pub unsafe fn get_canonicalized_value(this: *const Self) -> usize {
        if (*this).is_any_location_operand() {
            let mut canonical = MachineRepresentation::None;
            if Self::is_fp_register(this) {
                if matches!(FP_ALIASING, AliasingKind::Overlap) {
                    // We treat all FP register operands the same for simple aliasing.
                    canonical = MachineRepresentation::Float64;
                } else if matches!(FP_ALIASING, AliasingKind::Independent) {
                    if Self::is_simd128_register(this) {
                        canonical = MachineRepresentation::Simd128;
                    } else {
                        canonical = MachineRepresentation::Float64;
                    }
                } else {
                    // We need to distinguish FP register operands of different reps when
                    // aliasing is AliasingKind::Combine (e.g. ARM).
                    canonical = (*LocationOperand::cast_2(this)).representation();
                }
            }
            return BitFieldInstructionOperandKind::update_usize::<
                { BitFieldInstructionOperandKind::MASK_INSTRUCTION_OPERAND_KIND },
                0,
                0,
            >(
                BitFieldMachineRepresentation4::update_usize::<
                    { BitFieldMachineRepresentation4::MASK_MACHINE_REPRESENTATION },
                    0,
                    0,
                >((*this).value, canonical),
                InstructionOperandKind::ALLOCATED,
            );
        }
        (*this).value
    }

    #[inline]
    pub unsafe fn has_complex_aliasing(this: *const Self) -> bool {
        (matches!(FP_ALIASING, AliasingKind::Combine) && Self::is_fp_register(this))
            || (Self::is_any_stack_slot(this) && LocationOperand::cast_instruction_operand(this).num_stack_slots() > 1)
    }

    #[inline]
    pub unsafe fn interferes_with(this: *const Self, other: *const Self) -> bool {
        if !Self::has_complex_aliasing(this) && !Self::has_complex_aliasing(other) {
            return Self::equals_canonicalized(this, other);
        }
        Self::interferes_with_slow(this, other)
    }
}

/// Returns whether a general-purpose {LocationOperand} (register or stack slot)
/// has a 32-bit representation. Note that {element_size_in_bytes} cannot be used
/// here because under pointer compression {kTagged*} and {kProtectedPointer}
/// have 4-byte on-heap size but occupy full 64-bit registers and stack slots on
/// 64-bit targets.
#[inline]
pub unsafe fn is32_bit_operand(operand: *const InstructionOperand) -> bool {
    let rep = LocationOperand::cast_instruction_operand(operand).representation();
    matches!(rep, MachineRepresentation::Word32) || is_any_compressed(rep)
}

#[inline]
pub unsafe fn is32_bit_operand_ptr(operand: *const InstructionOperand) -> bool { is32_bit_operand(operand) }

/// Required for maps that don't care about machine type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperandModuloType {
    pub _empty: u8,
}

impl CompareOperandModuloType {
    #[inline]
    pub unsafe fn call(self, a: *const InstructionOperand, b: *const InstructionOperand) -> bool {
        InstructionOperand::compare_canonicalized(a, b)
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
    pub unsafe fn new(source: InstructionOperand, destination: InstructionOperand) -> Self {
        Self { source, destination }
    }

    #[inline]
    pub unsafe fn source(this: *const Self) -> *const InstructionOperand { &raw const (*this).source }

    #[inline]
    pub unsafe fn source_mut(this: *mut Self) -> *mut InstructionOperand { &raw mut (*this).source }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, operand: InstructionOperand) { (*this).source = operand; }

    #[inline]
    pub unsafe fn destination(this: *const Self) -> *const InstructionOperand { &raw const (*this).destination }

    #[inline]
    pub unsafe fn destination_mut(this: *mut Self) -> *mut InstructionOperand { &raw mut (*this).destination }

    #[inline]
    pub unsafe fn set_destination(this: *mut Self, operand: InstructionOperand) { (*this).destination = operand; }

    /// The gap resolver marks moves as "in-progress" by clearing the
    /// destination (but not the source).
    #[inline]
    pub unsafe fn is_pending(this: *const Self) -> bool {
        (*this).destination.is_invalid() && !(*this).source.is_invalid()
    }

    #[inline]
    pub unsafe fn set_pending(this: *mut Self) { (*this).destination = InstructionOperand::new(); }

    /// A move is redundant if it's been eliminated or if its source and
    /// destination are the same.
    #[inline]
    pub unsafe fn is_redundant(this: *const Self) -> bool {
        Self::is_eliminated(this)
            || InstructionOperand::equals_canonicalized(&raw const (*this).source, &raw const (*this).destination)
    }

    /// We clear both operands to indicate move that's been eliminated.
    #[inline]
    pub unsafe fn eliminate(this: *mut Self) {
        (*this).destination = InstructionOperand::new();
        (*this).source = (*this).destination;
    }

    #[inline]
    pub unsafe fn is_eliminated(this: *const Self) -> bool { (*this).source.is_invalid() }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        if Self::is_redundant(this) && Self::is_redundant(that) {
            return true;
        }
        InstructionOperand::equals(&raw const (*this).source, &raw const (*that).source)
            && InstructionOperand::equals(&raw const (*this).destination, &raw const (*that).destination)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMove {
    pub base: ZoneVector<*mut MoveOperands>,
}

impl ParallelMove {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { base: ZoneVector::<*mut MoveOperands>::new(zone) } }

    #[inline]
    pub unsafe fn add_move(
        this: *mut Self,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
    ) -> *mut MoveOperands {
        Self::add_move_with_operand_allocation_zone(
            this,
            from,
            to,
            ZoneVector::<*mut MoveOperands>::zone(this as *const ZoneVector<*mut MoveOperands>),
        )
    }

    #[inline]
    pub unsafe fn add_move_with_operand_allocation_zone(
        this: *mut Self,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
        operand_allocation_zone: *mut Zone,
    ) -> *mut MoveOperands {
        if InstructionOperand::equals_canonicalized(from, to) {
            return std::ptr::null_mut::<MoveOperands>();
        }
        let move_ = Zone::make::<MoveOperands>(operand_allocation_zone, MoveOperands::new(*from, *to));
        if ZoneVector::<*mut MoveOperands>::empty(this as *const ZoneVector<*mut MoveOperands>) {
            ZoneVector::<*mut MoveOperands>::reserve(this as *mut ZoneVector<*mut MoveOperands>, 4);
        }
        ZoneVector::<*mut MoveOperands>::push_back(this as *mut ZoneVector<*mut MoveOperands>, &raw const move_);
        move_
    }
}

/// TODOC(dmercadier): what is a ReferenceMap exactly, what does it contain,
/// when is it created, and what is it used for?
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReferenceMap {
    pub reference_operands: ZoneVector<InstructionOperand>,
    pub instruction_position: i32,
}

impl ReferenceMap {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { reference_operands: ZoneVector::<InstructionOperand>::new(zone), instruction_position: -1 }
    }

    #[inline]
    pub unsafe fn reference_operands(this: *const Self) -> *const ZoneVector<InstructionOperand> {
        &raw const (*this).reference_operands
    }

    #[inline]
    pub unsafe fn instruction_position(this: *const Self) -> i32 { (*this).instruction_position }

    #[inline]
    pub unsafe fn set_instruction_position(this: *mut Self, pos: i32) { (*this).instruction_position = pos; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub opcode: u32,
    pub bit_field: u32,
    pub parallel_moves: [*mut ParallelMove; 2],
    pub reference_map: *mut ReferenceMap,
    pub block: *mut InstructionBlock,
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
    pub unsafe fn output_count(this: *const Self) -> usize {
        BitFieldUsize8::decode_u32_4::<{ BitFieldUsize8::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn output_at(this: *const Self, i: usize) -> *const InstructionOperand {
        (&raw const (*this).operands as *const InstructionOperand).add(i)
    }

    #[inline]
    pub unsafe fn output_at_mut(this: *mut Self, i: usize) -> *mut InstructionOperand {
        (&raw mut (*this).operands as *mut InstructionOperand).add(i)
    }

    #[inline]
    pub unsafe fn has_output(this: *const Self) -> bool { Self::output_count(this) > 0 }

    #[inline]
    pub unsafe fn output(this: *const Self) -> *const InstructionOperand { Self::output_at(this, 0) }

    #[inline]
    pub unsafe fn output_mut(this: *mut Self) -> *mut InstructionOperand { Self::output_at_mut(this, 0) }

    #[inline]
    pub unsafe fn input_count(this: *const Self) -> usize {
        BitFieldUsize16_8::decode_u32_4::<{ BitFieldUsize16_8::MASK_USIZE }, { BIT_FIELD_SHIFT_8 }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn input_at(this: *const Self, i: usize) -> *const InstructionOperand {
        (&raw const (*this).operands as *const InstructionOperand).add(Self::output_count(this).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn input_at_mut(this: *mut Self, i: usize) -> *mut InstructionOperand {
        (&raw mut (*this).operands as *mut InstructionOperand).add(Self::output_count(this).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn temp_count(this: *const Self) -> usize {
        BitFieldUsize6::decode_u32_4::<{ BitFieldUsize6::MASK_USIZE }, { BIT_FIELD_SHIFT_24 }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn temp_at(this: *const Self, i: usize) -> *const InstructionOperand {
        (&raw const (*this).operands as *const InstructionOperand)
            .add(Self::output_count(this).wrapping_add(Self::input_count(this)).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn temp_at_mut(this: *mut Self, i: usize) -> *mut InstructionOperand {
        (&raw mut (*this).operands as *mut InstructionOperand)
            .add(Self::output_count(this).wrapping_add(Self::input_count(this)).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn opcode(this: *const Self) -> u32 { (*this).opcode }

    #[inline]
    pub unsafe fn arch_opcode(this: *const Self) -> ArchOpcode {
        BitFieldArchOpcode::decode_arch_opcode(Self::opcode(this))
    }

    #[inline]
    pub unsafe fn addressing_mode(this: *const Self) -> AddressingMode {
        BitFieldAddressingMode::decode_addressing_mode(Self::opcode(this))
    }

    #[inline]
    pub unsafe fn flags_mode(this: *const Self) -> FlagsMode {
        BitFieldFlagsMode::decode_flags_mode(Self::opcode(this))
    }

    #[inline]
    pub unsafe fn flags_condition(this: *const Self) -> FlagsCondition {
        BitFieldFlagsCondition::decode_flags_condition(Self::opcode(this))
    }

    #[inline]
    pub unsafe fn shared_base(this: *const Self) -> StrongAlias<SharedFlagTag, bool> {
        BitFieldSharedFlag29::decode_u32_7::<{ BitFieldSharedFlag29::MASK_SHARED_FLAG }>(Self::opcode(this))
    }

    #[inline]
    pub unsafe fn misc(this: *const Self) -> i32 {
        BitFieldI32_23_9::decode_u32::<{ BitFieldI32_23_9::MASK_I32 }, { BIT_FIELD_SHIFT_23 }>(Self::opcode(this))
    }

    #[inline]
    pub unsafe fn has_memory_access_mode(this: *const Self) -> bool { has_memory_access_mode(Self::arch_opcode(this)) }

    #[inline]
    pub unsafe fn memory_access_mode(this: *const Self) -> MemoryAccessMode {
        BitFieldMemoryAccessMode::decode_memory_access_mode(Self::opcode(this))
    }

    #[inline]
    pub unsafe fn make(zone: *mut Zone, opcode: u32) -> *mut Self {
        Self::make_with_output_count(
            zone,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        )
    }

    #[inline]
    pub unsafe fn make_with_output_count(
        zone: *mut Zone,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Self {
        // TODO(turbofan): Handle this gracefully. See crbug.com/582702.
        check!(
            BitFieldUsize16_8::is_valid_usize::<{ BitFieldUsize16_8::MAX }>(input_count),
            c"InputCountField::is_valid(input_count)"
        );
        let mut total_extra_ops = output_count.wrapping_add(input_count).wrapping_add(temp_count);
        if total_extra_ops != 0 {
            total_extra_ops -= 1;
        }
        let size = round_up_usize(size_of::<Self>(), size_of::<InstructionOperand>() as isize)
            .wrapping_add(total_extra_ops.wrapping_mul(size_of::<InstructionOperand>())) as i32;
        let p = Zone::allocate(zone, size as usize) as *mut Self;
        Self::construct_with_output_count(p, opcode, output_count, outputs, input_count, inputs, temp_count, temps);
        p
    }

    #[inline]
    pub unsafe fn mark_as_call(this: *mut Self) -> *mut Self {
        (*this).bit_field =
            BitFieldBool30::update::<{ BitFieldBool30::MASK_BOOL }, { BIT_FIELD_SHIFT_30 }, 0>((*this).bit_field, true);
        this
    }

    #[inline]
    pub unsafe fn is_call(this: *const Self) -> bool {
        BitFieldBool30::decode::<{ BitFieldBool30::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn needs_reference_map(this: *const Self) -> bool { Self::is_call(this) }

    #[inline]
    pub unsafe fn has_reference_map(this: *const Self) -> bool { !(*this).reference_map.is_null() }

    #[inline]
    pub unsafe fn clobbers_registers(this: *const Self) -> bool { Self::is_call(this) }

    #[inline]
    pub unsafe fn clobbers_temps(this: *const Self) -> bool { Self::is_call(this) }

    #[inline]
    pub unsafe fn clobbers_double_registers(this: *const Self) -> bool { Self::is_call(this) }

    #[inline]
    pub unsafe fn reference_map(this: *const Self) -> *mut ReferenceMap { (*this).reference_map }

    #[inline]
    pub unsafe fn set_reference_map(this: *mut Self, map: *mut ReferenceMap) { (*this).reference_map = map; }

    #[inline]
    pub unsafe fn overwrite_with_nop(this: *mut Self) {
        (*this).opcode = BitFieldArchOpcode::encode_arch_opcode(ArchOpcode::ArchNop);
        (*this).bit_field = 0;
        (*this).reference_map = std::ptr::null_mut::<ReferenceMap>();
    }

    #[inline]
    pub unsafe fn is_nop(this: *const Self) -> bool { matches!(Self::arch_opcode(this), ArchOpcode::ArchNop) }

    #[inline]
    pub unsafe fn is_deoptimize_call(this: *const Self) -> bool {
        matches!(Self::arch_opcode(this), ArchOpcode::ArchDeoptimize)
            || matches!(BitFieldFlagsMode::decode_flags_mode(Self::opcode(this)), FlagsMode::Flags_deoptimize)
    }

    #[inline]
    pub unsafe fn is_trap(this: *const Self) -> bool {
        matches!(BitFieldFlagsMode::decode_flags_mode(Self::opcode(this)), FlagsMode::Flags_trap)
    }

    #[inline]
    pub unsafe fn is_conditional_trap(this: *const Self) -> bool {
        matches!(BitFieldFlagsMode::decode_flags_mode(Self::opcode(this)), FlagsMode::Flags_conditional_trap)
    }

    #[inline]
    pub unsafe fn is_jump(this: *const Self) -> bool { matches!(Self::arch_opcode(this), ArchOpcode::ArchJmp) }

    #[inline]
    pub unsafe fn is_ret(this: *const Self) -> bool { matches!(Self::arch_opcode(this), ArchOpcode::ArchRet) }

    #[inline]
    pub unsafe fn is_tail_call(this: *const Self) -> bool {
        Self::arch_opcode(this) as i32 <= ArchOpcode::ArchTailCallWasmIndirect as i32
    }

    #[inline]
    pub unsafe fn has_call_descriptor_flag(this: *const Self, flag: CallDescriptorFlag) -> bool {
        (BitFieldI32_23_9::decode_u32::<{ BitFieldI32_23_9::MASK_I32 }, { BIT_FIELD_SHIFT_23 }>(Self::opcode(this))
            & flag as i32)
            != 0
    }

    #[inline]
    pub unsafe fn wasm_signature_hash_input_index(this: *const Self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        match Self::arch_opcode(this) {
            ArchOpcode::ArchCallWasmFunctionIndirect => Self::input_count(this)
                .wrapping_sub(1)
                .wrapping_sub(Self::has_call_descriptor_flag(this, CallDescriptorFlag::HasExceptionHandler) as usize)
                .wrapping_sub(
                    (3 * Self::has_call_descriptor_flag(this, CallDescriptorFlag::HasEffectHandler) as i32) as usize,
                ),
            ArchOpcode::ArchTailCallWasmIndirect => Self::input_count(this).wrapping_sub(3),
            _ => unreachable!(),
        }
    }

    /// For call instructions, computes the index of the CodeEntrypointTag input.
    #[inline]
    pub unsafe fn code_enrypoint_tag_input_index(this: *const Self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        match Self::arch_opcode(this) {
            ArchOpcode::ArchCallCodeObject => Self::input_count(this)
                .wrapping_sub(1)
                .wrapping_sub(Self::has_call_descriptor_flag(this, CallDescriptorFlag::HasExceptionHandler) as usize)
                .wrapping_sub(
                    (3 * Self::has_call_descriptor_flag(this, CallDescriptorFlag::HasEffectHandler) as i32) as usize,
                ),
            ArchOpcode::ArchTailCallCodeObject => Self::input_count(this).wrapping_sub(3),
            _ => unreachable!(),
        }
    }

    /// For JS call instructions, computes the index of the expected parameter
    /// count input.
    #[inline]
    pub unsafe fn js_call_expected_parameter_count_input_index(this: *const Self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        Self::input_count(this)
            .wrapping_sub(1)
            .wrapping_sub(Self::has_call_descriptor_flag(this, CallDescriptorFlag::HasExceptionHandler) as usize)
            .wrapping_sub(
                (3 * Self::has_call_descriptor_flag(this, CallDescriptorFlag::HasEffectHandler) as i32) as usize,
            )
    }
}

impl GapPosition {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn gap_position(number: u32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Instruction {
    #[inline]
    pub unsafe fn get_or_create_parallel_move(this: *mut Self, pos: GapPosition, zone: *mut Zone) -> *mut ParallelMove {
        if (*(&raw mut (*this).parallel_moves as *mut *mut ParallelMove).offset(pos as isize)).is_null() {
            *(&raw mut (*this).parallel_moves as *mut *mut ParallelMove).offset(pos as isize) =
                Zone::make::<ParallelMove>(zone, ParallelMove::new(zone));
        }
        *(&raw mut (*this).parallel_moves as *mut *mut ParallelMove).offset(pos as isize)
    }

    #[inline]
    pub unsafe fn get_parallel_move(this: *mut Self, pos: GapPosition) -> *mut ParallelMove {
        *(&raw mut (*this).parallel_moves as *mut *mut ParallelMove).offset(pos as isize)
    }

    #[inline]
    pub unsafe fn get_parallel_move_const(this: *const Self, pos: GapPosition) -> *const ParallelMove {
        *(&raw const (*this).parallel_moves as *const *mut ParallelMove).offset(pos as isize)
    }

    #[inline]
    pub unsafe fn parallel_moves(this: *const Self) -> *const *mut ParallelMove { &raw const (*this).parallel_moves[0] }

    #[inline]
    pub unsafe fn parallel_moves_mut(this: *mut Self) -> *mut *mut ParallelMove { &raw mut (*this).parallel_moves[0] }

    /// The block_id may be invalidated in JumpThreading. It is only important for
    /// register allocation, to avoid searching for blocks from instruction
    /// indexes.
    #[inline]
    pub unsafe fn block(this: *const Self) -> *mut InstructionBlock { (*this).block }

    #[inline]
    pub unsafe fn set_block(this: *mut Self, block: *mut InstructionBlock) { (*this).block = block; }

    pub const MAX_OUTPUT_COUNT: usize = BitFieldUsize8::MAX as usize;

    pub const MAX_INPUT_COUNT: usize = BitFieldUsize16_8::MAX as usize;

    pub const MAX_TEMP_COUNT: usize = BitFieldUsize6::MAX as usize;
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
    pub unsafe fn to_int(self) -> i32 { self.index }

    #[inline]
    pub unsafe fn to_size(self) -> usize { self.index as usize }

    #[inline]
    pub unsafe fn is_valid(self) -> bool { self.index >= 0 }

    #[inline]
    pub unsafe fn from_int(index: i32) -> Self { Self::with_index(index) }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::with_index(Self::INVALID_RPO_NUMBER) }

    #[inline]
    pub unsafe fn is_next(self, other: Self) -> bool { other.index == self.index.wrapping_add(1) }

    #[inline]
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

impl scope::New for RpoNumber {
    #[inline(always)]
    unsafe fn new() -> Self { RpoNumber::new() }
}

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
        Self {
            type_: ConstantType::Float32,
            rmode: RelocInfoMode::NO_INFO,
            value: bit_cast::<f32, i32>(&raw const v) as isize,
        }
    }

    #[inline]
    pub unsafe fn from_float32(v: Float32) -> Self {
        Self { type_: ConstantType::Float32, rmode: RelocInfoMode::NO_INFO, value: v.get_bits() as isize }
    }

    #[inline]
    pub unsafe fn from_f64(v: f64) -> Self {
        Self {
            type_: ConstantType::Float64,
            rmode: RelocInfoMode::NO_INFO,
            value: bit_cast::<f64, isize>(&raw const v),
        }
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
            value: bit_cast::<usize, isize>(&ref_.raw()),
        }
    }

    #[inline]
    pub unsafe fn with_obj(obj: Handle<HeapObject>, is_compressed: bool) -> Self {
        Self {
            type_: if is_compressed { ConstantType::CompressedHeapObject } else { ConstantType::HeapObject },
            rmode: RelocInfoMode::NO_INFO,
            value: bit_cast::<Handle<HeapObject>, isize>(&raw const obj),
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
        self.value >= i32::MIN as isize && self.value <= i32::MAX as isize
    }

    #[inline]
    pub unsafe fn to_int32(self) -> i32 {
        let value = self.value as i32;
        value
    }

    #[inline]
    pub unsafe fn to_int64(self) -> isize {
        if matches!(self.type_(), ConstantType::Int32) {
            return self.to_int32() as isize;
        }
        self.value
    }

    #[inline]
    pub unsafe fn to_float32(self) -> f32 {
        // TODO(ahaas): We should remove this function. If value has the bit
        // representation of a signalling NaN, then returning it as float can cause
        // the signalling bit to flip, and value is returned as a quiet NaN.
        bit_cast::<i32, f32>(&(self.value as i32))
    }

    /// TODO(ahaas): All callers of to_float32() should call this function instead
    /// to preserve signaling NaNs.
    #[inline]
    pub unsafe fn to_float32_safe(self) -> Float32 { Float32::from_bits(self.value as u32) }

    #[inline]
    pub unsafe fn to_float64(this: *const Self) -> Double {
        Double::from_usize(bit_cast::<isize, usize>(&raw const (*this).value))
    }

    #[inline]
    pub unsafe fn to_external_reference(self) -> ExternalReference {
        ExternalReference::from_raw_address(self.value as usize)
    }

    #[inline]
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
    pub id: usize,
}

impl StateValueDescriptor {
    #[inline(always)]
    pub unsafe fn args_type(&self) -> *mut CreateArgumentsType { &raw const self.id as *mut CreateArgumentsType }
}

impl StateValueDescriptor {
    #[inline]
    pub unsafe fn arguments_elements(type_: CreateArgumentsType) -> Self {
        let mut descr = Self::new(StateValueKind::ArgumentsElements, MachineType::AnyTagged());
        *descr.args_type() = type_;
        descr
    }

    #[inline]
    pub unsafe fn arguments_length() -> Self { Self::new(StateValueKind::ArgumentsLength, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn rest_length() -> Self { Self::new(StateValueKind::RestLength, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn plain(type_: MachineType) -> Self { Self::new(StateValueKind::Plain, type_) }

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
    pub unsafe fn id(self) -> usize { self.id }

    #[inline]
    pub unsafe fn arguments_type(mut self) -> CreateArgumentsType { *self.args_type() }

    #[inline]
    pub unsafe fn new(kind: StateValueKind, type_: MachineType) -> Self { Self { kind, type_, id: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueList {
    pub fields: ZoneVector<StateValueDescriptor>,
    pub nested: ZoneVector<*mut StateValueList>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueListValue {
    pub desc: *mut StateValueDescriptor,
    pub nested: *mut StateValueList,
}

impl StateValueListValue {
    #[inline]
    pub unsafe fn new(desc: *mut StateValueDescriptor, nested: *mut StateValueList) -> Self { Self { desc, nested } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueListIterator {
    pub field_iterator: *mut StateValueDescriptor,
    pub nested_iterator: *mut *mut StateValueList,
}

impl StateValueListIterator {
    /// Bare minimum of operators needed for range iteration.
    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.field_iterator != other.field_iterator }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        if (*(*this).field_iterator).is_nested() {
            (*this).nested_iterator = (*this).nested_iterator.add(1);
        }
        (*this).field_iterator = (*this).field_iterator.add(1);
        this
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> StateValueListValue {
        let desc = (*this).field_iterator;
        let nested: *mut StateValueList =
            if (*desc).is_nested() { *(*this).nested_iterator } else { std::ptr::null_mut::<StateValueList>() };
        StateValueListValue::new(desc, nested)
    }

    #[inline]
    pub unsafe fn new(it: *mut StateValueDescriptor, nested: *mut *mut StateValueList) -> Self {
        Self { field_iterator: it, nested_iterator: nested }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueListSlice {
    pub start_position: *mut StateValueDescriptor,
    pub fields_count: usize,
}

impl StateValueList {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { fields: ZoneVector::<StateValueDescriptor>::new(zone), nested: ZoneVector::<*mut Self>::new(zone) }
    }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { ZoneVector::<StateValueDescriptor>::size(&raw const (*this).fields) }

    #[inline]
    pub unsafe fn reserve_size(this: *mut Self, size: usize) {
        ZoneVector::<StateValueDescriptor>::reserve(&raw mut (*this).fields, size);
    }

    #[inline]
    pub unsafe fn push_recursive_field(this: *mut Self, zone: *mut Zone, id: usize) -> *mut Self {
        ZoneVector::<StateValueDescriptor>::push_back_move(
            &raw mut (*this).fields,
            &mut StateValueDescriptor::recursive(id),
        );
        let nested = Zone::make::<Self>(zone, Self::new(zone));
        ZoneVector::<*mut Self>::push_back(&raw mut (*this).nested, &raw const nested);
        nested
    }

    #[inline]
    pub unsafe fn push_string_concat(this: *mut Self, zone: *mut Zone, id: usize) -> *mut Self {
        ZoneVector::<StateValueDescriptor>::push_back_move(
            &raw mut (*this).fields,
            &mut StateValueDescriptor::string_concat(id),
        );
        let nested = Zone::make::<Self>(zone, Self::new(zone));
        ZoneVector::<*mut Self>::push_back(&raw mut (*this).nested, &raw const nested);
        nested
    }

    #[inline]
    pub unsafe fn push_arguments_elements(this: *mut Self, type_: CreateArgumentsType) {
        ZoneVector::<StateValueDescriptor>::push_back_move(
            &raw mut (*this).fields,
            &mut StateValueDescriptor::arguments_elements(type_),
        );
    }

    #[inline]
    pub unsafe fn push_arguments_length(this: *mut Self) {
        ZoneVector::<StateValueDescriptor>::push_back_move(
            &raw mut (*this).fields,
            &mut StateValueDescriptor::arguments_length(),
        );
    }

    #[inline]
    pub unsafe fn push_rest_length(this: *mut Self) {
        ZoneVector::<StateValueDescriptor>::push_back_move(
            &raw mut (*this).fields,
            &mut StateValueDescriptor::rest_length(),
        );
    }

    #[inline]
    pub unsafe fn push_duplicate(this: *mut Self, id: usize) {
        ZoneVector::<StateValueDescriptor>::push_back_move(
            &raw mut (*this).fields,
            &mut StateValueDescriptor::duplicate(id),
        );
    }

    #[inline]
    pub unsafe fn push_plain(this: *mut Self, type_: MachineType) {
        ZoneVector::<StateValueDescriptor>::push_back_move(
            &raw mut (*this).fields,
            &mut StateValueDescriptor::plain(type_),
        );
    }

    #[inline]
    pub unsafe fn push_optimized_out(this: *mut Self, num: usize) {
        ZoneVector::<StateValueDescriptor>::insert_ptr_3(
            &raw mut (*this).fields,
            ZoneVector::<StateValueDescriptor>::end(&raw mut (*this).fields),
            num,
            &StateValueDescriptor::optimized_out(),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> StateValueListIterator {
        StateValueListIterator::new(
            ZoneVector::<StateValueDescriptor>::begin(&raw mut (*this).fields),
            ZoneVector::<*mut Self>::begin(&raw mut (*this).nested),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> StateValueListIterator {
        StateValueListIterator::new(
            ZoneVector::<StateValueDescriptor>::end(&raw mut (*this).fields),
            ZoneVector::<*mut Self>::end(&raw mut (*this).nested),
        )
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
    pub outer_state: *mut FrameStateDescriptor,
    pub wasm_function_index: u32,
}

impl FrameStateDescriptor {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> FrameStateType { (*this).type_ }

    #[inline]
    pub unsafe fn bailout_id(this: *const Self) -> BytecodeOffset { (*this).bailout_id }

    #[inline]
    pub unsafe fn state_combine(this: *const Self) -> OutputFrameStateCombine { (*this).frame_state_combine }

    #[inline]
    pub unsafe fn parameters_count(this: *const Self) -> u16 { (*this).parameters_count }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments }

    #[inline]
    pub unsafe fn locals_count(this: *const Self) -> usize { (*this).locals_count }

    #[inline]
    pub unsafe fn stack_count(this: *const Self) -> usize { (*this).stack_count }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> MaybeHandle<SharedFunctionInfo> { (*this).shared_info }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> MaybeHandle<BytecodeArray> { (*this).bytecode_array }

    #[inline]
    pub unsafe fn outer_state(this: *const Self) -> *mut Self { (*this).outer_state }

    #[inline]
    pub unsafe fn has_closure(this: *const Self) -> bool {
        !matches!((*this).type_, FrameStateType::LiftoffFunction | FrameStateType::ConstructInvokeStub)
    }

    #[inline]
    pub unsafe fn has_context(this: *const Self) -> bool {
        // TODO(mliedtke): Should we skip the context for the FrameState of
        // inlined wasm functions?
        // V8_ENABLE_WEBASSEMBLY
        FrameStateFunctionInfo::is_js_function_type((*this).type_)
            || matches!(
                (*this).type_,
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
    pub unsafe fn total_conservative_frame_size_in_bytes(this: *const Self) -> usize {
        (*this).total_conservative_frame_size_in_bytes
    }

    #[inline]
    pub unsafe fn get_wasm_function_index(this: *const Self) -> u32 { (*this).wasm_function_index }

    #[inline]
    pub unsafe fn get_state_value_descriptors(this: *mut Self) -> *mut StateValueList { &raw mut (*this).values }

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
    pub outer_state: *mut FrameStateDescriptor,
    pub wasm_function_index: u32,
    pub return_kind: optional<ValueKind>,
}

impl JSToWasmFrameStateDescriptor {
    #[inline]
    pub unsafe fn return_kind(this: *const Self) -> optional<ValueKind> { (*this).return_kind }
}

/// A deoptimization entry is a pair of the reason why we deoptimize and the
/// frame state descriptor that we have to go back to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationEntry {
    pub descriptor: *mut FrameStateDescriptor,
    pub kind: DeoptimizeKind,
    pub reason: DeoptimizeReason,
    pub feedback: FeedbackSource,
}

impl DeoptimizationEntry {
    #[inline]
    pub unsafe fn new(
        descriptor: *mut FrameStateDescriptor,
        kind: DeoptimizeKind,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
    ) -> Self {
        let this = Self { descriptor, kind, reason, feedback };
        this
    }

    #[inline]
    pub unsafe fn descriptor(this: *const Self) -> *mut FrameStateDescriptor { (*this).descriptor }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> DeoptimizeKind { (*this).kind }

    #[inline]
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiInstruction {
    pub virtual_register: i32,
    pub output: InstructionOperand,
    pub operands: ZoneVector<i32>,
}

impl PhiInstruction {
    #[inline]
    pub unsafe fn virtual_register(this: *const Self) -> i32 { (*this).virtual_register }

    #[inline]
    pub unsafe fn operands(this: *const Self) -> *const ZoneVector<i32> { &raw const (*this).operands }

    /// TODO(dcarney): this has no real business being here, since it's internal to
    /// the register allocator, but putting it here was convenient.
    #[inline]
    pub unsafe fn output(this: *const Self) -> *const InstructionOperand { &raw const (*this).output }

    #[inline]
    pub unsafe fn output_mut(this: *mut Self) -> *mut InstructionOperand { &raw mut (*this).output }
}

/// Analogue of BasicBlock for Instructions instead of Nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBlock {
    pub successors: ZoneVector<RpoNumber>,
    pub predecessors: ZoneVector<RpoNumber>,
    pub phis: ZoneVector<*mut PhiInstruction>,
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
    pub unsafe fn set_deferred(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_132, 0, 1, value as u8) }

    /// Block is a handler entry point.
    #[inline(always)]
    pub unsafe fn handler(&self) -> bool { rt::bits_get(&raw const self.bits_132, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_handler(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_132, 1, 1, value as u8) }

    /// Block is a table switch target, implying an
    ///  indirect jump.
    #[inline(always)]
    pub unsafe fn table_switch_target(&self) -> bool { rt::bits_get(&raw const self.bits_132, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_table_switch_target_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 2, 1, value as u8)
    }

    /// insert switch target alignment before
    /// this block
    #[inline(always)]
    pub unsafe fn align_switch_targets(&self) -> bool { rt::bits_get(&raw const self.bits_132, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_switch_targets_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 3, 1, value as u8)
    }

    /// insert branch target alignment before
    /// this block
    #[inline(always)]
    pub unsafe fn align_branch_targets(&self) -> bool { rt::bits_get(&raw const self.bits_132, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_branch_targets_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 4, 1, value as u8)
    }

    /// insert loop header alignment before this
    /// block
    #[inline(always)]
    pub unsafe fn align_loop_headers(&self) -> bool { rt::bits_get(&raw const self.bits_132, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_loop_headers_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 5, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn needs_frame_bit(&self) -> bool { rt::bits_get(&raw const self.bits_132, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_needs_frame(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_132, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn must_construct_frame_bit(&self) -> bool { rt::bits_get(&raw const self.bits_132, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_must_construct_frame(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 7, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn must_deconstruct_frame_bit(&self) -> bool { rt::bits_get(&raw const self.bits_133, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_must_deconstruct_frame(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_133, 0, 1, value as u8)
    }

    /// Just for cleaner code comments.
    #[inline(always)]
    pub unsafe fn omitted_by_jump_threading_bit(&self) -> bool { rt::bits_get(&raw const self.bits_133, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_omitted_by_jump_threading_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_133, 1, 1, value as u8)
    }
}

impl InstructionBlock {
    /// Instruction indexes (used by the register allocator).
    #[inline]
    pub unsafe fn first_instruction_index(this: *const Self) -> i32 { (*this).code_start }

    #[inline]
    pub unsafe fn last_instruction_index(this: *const Self) -> i32 { (*this).code_end.wrapping_sub(1) }

    #[inline]
    pub unsafe fn code_start(this: *const Self) -> i32 { (*this).code_start }

    #[inline]
    pub unsafe fn set_code_start(this: *mut Self, start: i32) { (*this).code_start = start; }

    #[inline]
    pub unsafe fn code_end(this: *const Self) -> i32 { (*this).code_end }

    #[inline]
    pub unsafe fn set_code_end(this: *mut Self, end: i32) { (*this).code_end = end; }

    #[inline]
    pub unsafe fn is_deferred(this: *const Self) -> bool { (*this).deferred() }

    #[inline]
    pub unsafe fn is_handler(this: *const Self) -> bool { (*this).handler() }

    #[inline]
    pub unsafe fn mark_handler(this: *mut Self) { (*this).set_handler(true); }

    #[inline]
    pub unsafe fn unmark_handler(this: *mut Self) { (*this).set_handler(false); }

    #[inline]
    pub unsafe fn ao_number(this: *const Self) -> RpoNumber { (*this).ao_number }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self) -> RpoNumber { (*this).rpo_number }

    #[inline]
    pub unsafe fn loop_header(this: *const Self) -> RpoNumber { (*this).loop_header }

    #[inline]
    pub unsafe fn loop_end(this: *const Self) -> RpoNumber { (*this).loop_end }

    #[inline]
    pub unsafe fn is_loop_header(this: *const Self) -> bool { (*this).loop_end.is_valid() }

    #[inline]
    pub unsafe fn is_table_switch_target(this: *const Self) -> bool { (*this).table_switch_target() }

    #[inline]
    pub unsafe fn should_align_switch_target(this: *const Self) -> bool { (*this).align_switch_targets() }

    #[inline]
    pub unsafe fn should_align_branch_target(this: *const Self) -> bool { (*this).align_branch_targets() }

    #[inline]
    pub unsafe fn should_align_loop_header(this: *const Self) -> bool { (*this).align_loop_headers() }

    #[inline]
    pub unsafe fn is_loop_header_in_assembly_order(this: *const Self) -> bool { (*this).align_loop_headers() }

    #[inline]
    pub unsafe fn omitted_by_jump_threading(this: *const Self) -> bool { (*this).omitted_by_jump_threading_bit() }

    #[inline]
    pub unsafe fn set_omitted_by_jump_threading(this: *mut Self) { (*this).set_omitted_by_jump_threading_bits(true); }

    #[inline]
    pub unsafe fn predecessors(this: *mut Self) -> *mut ZoneVector<RpoNumber> { &raw mut (*this).predecessors }

    #[inline]
    pub unsafe fn predecessors_const(this: *const Self) -> *const ZoneVector<RpoNumber> {
        &raw const (*this).predecessors
    }

    #[inline]
    pub unsafe fn predecessor_count(this: *const Self) -> usize {
        ZoneVector::<RpoNumber>::size(&raw const (*this).predecessors)
    }

    #[inline]
    pub unsafe fn successors(this: *mut Self) -> *mut ZoneVector<RpoNumber> { &raw mut (*this).successors }

    #[inline]
    pub unsafe fn successors_const(this: *const Self) -> *const ZoneVector<RpoNumber> { &raw const (*this).successors }

    #[inline]
    pub unsafe fn successor_count(this: *const Self) -> usize {
        ZoneVector::<RpoNumber>::size(&raw const (*this).successors)
    }

    #[inline]
    pub unsafe fn dominator(this: *const Self) -> RpoNumber { (*this).dominator }

    #[inline]
    pub unsafe fn set_dominator(this: *mut Self, dominator: RpoNumber) { (*this).dominator = dominator; }

    #[inline]
    pub unsafe fn phis(this: *const Self) -> *const ZoneVector<*mut PhiInstruction> { &raw const (*this).phis }

    #[inline]
    pub unsafe fn phi_at(this: *const Self, i: usize) -> *mut PhiInstruction {
        *ZoneVector::<*mut PhiInstruction>::index_const(&raw const (*this).phis, i)
    }

    #[inline]
    pub unsafe fn add_phi(this: *mut Self, phi: *mut PhiInstruction) {
        ZoneVector::<*mut PhiInstruction>::push_back(&raw mut (*this).phis, &raw const phi);
    }

    #[inline]
    pub unsafe fn set_ao_number(this: *mut Self, ao_number: RpoNumber) { (*this).ao_number = ao_number; }

    #[inline]
    pub unsafe fn set_align_switch_targets(this: *mut Self, val: bool) { (*this).set_align_switch_targets_bits(val); }

    #[inline]
    pub unsafe fn set_align_branch_targets(this: *mut Self, val: bool) { (*this).set_align_branch_targets_bits(val); }

    #[inline]
    pub unsafe fn set_align_loop_headers(this: *mut Self, val: bool) { (*this).set_align_loop_headers_bits(val); }

    #[inline]
    pub unsafe fn set_table_switch_target(this: *mut Self, val: bool) { (*this).set_table_switch_target_bits(val); }

    #[inline]
    pub unsafe fn set_pgo_execution_count(this: *mut Self, count: usize) { (*this).pgo_execution_count = count; }

    #[inline]
    pub unsafe fn pgo_execution_count(this: *const Self) -> usize { (*this).pgo_execution_count }

    #[inline]
    pub unsafe fn set_rpo_number(this: *mut Self, rpo_number: RpoNumber) { (*this).rpo_number = rpo_number; }

    #[inline]
    pub unsafe fn set_loop_header(this: *mut Self, head: RpoNumber) { (*this).loop_header = head; }

    #[inline]
    pub unsafe fn set_loop_end(this: *mut Self, end: RpoNumber) { (*this).loop_end = end; }

    #[inline]
    pub unsafe fn needs_frame(this: *const Self) -> bool { (*this).needs_frame_bit() }

    #[inline]
    pub unsafe fn mark_needs_frame(this: *mut Self) { (*this).set_needs_frame(true); }

    #[inline]
    pub unsafe fn must_construct_frame(this: *const Self) -> bool { (*this).must_construct_frame_bit() }

    #[inline]
    pub unsafe fn mark_must_construct_frame(this: *mut Self) { (*this).set_must_construct_frame(true); }

    #[inline]
    pub unsafe fn must_deconstruct_frame(this: *const Self) -> bool { (*this).must_deconstruct_frame_bit() }

    #[inline]
    pub unsafe fn mark_must_deconstruct_frame(this: *mut Self) { (*this).set_must_deconstruct_frame(true); }

    #[inline]
    pub unsafe fn clear_must_deconstruct_frame(this: *mut Self) { (*this).set_must_deconstruct_frame(false); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintableInstructionBlock {
    pub block: *const InstructionBlock,
    pub code: *const InstructionSequence,
}

/// Represents architecture-specific generated code before, during, and after
/// register allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequence {
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub instruction_blocks: *mut ZoneVector<*mut InstructionBlock>,
    pub ao_blocks: *mut ZoneVector<*mut InstructionBlock>,
    pub source_positions: ZoneAbslFlatHashMapSourcePosition,
    pub constants: ZoneUnorderedMapConstant,
    pub immediates: ZoneVector<Constant>,
    pub rpo_immediates: ZoneVector<RpoNumber>,
    pub instructions: ZoneVector<*mut Instruction>,
    pub instruction_permutation: ZoneVector<*mut Instruction>,
    pub next_virtual_register: i32,
    pub reference_maps: ZoneVector<*mut ReferenceMap>,
    pub representations: ZoneVector<MachineRepresentation>,
    pub representation_mask: i32,
    pub deoptimization_entries: ZoneVector<DeoptimizationEntry>,
    /// Used at construction time
    pub current_block: *mut InstructionBlock,
}

impl InstructionSequence {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneUnorderedMapConstant::destroy(&raw mut (*this).constants);
        ZoneAbslFlatHashMapSourcePosition::destroy(&raw mut (*this).source_positions);
    }

    #[inline]
    pub unsafe fn virtual_register_count(this: *const Self) -> i32 { (*this).next_virtual_register }

    #[inline]
    pub unsafe fn instruction_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> {
        (*this).instruction_blocks
    }

    #[inline]
    pub unsafe fn ao_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> { (*this).ao_blocks }

    #[inline]
    pub unsafe fn instruction_block_count(this: *const Self) -> i32 {
        ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks) as i32
    }

    #[inline]
    pub unsafe fn instruction_block_at(this: *mut Self, rpo_number: RpoNumber) -> *mut InstructionBlock {
        *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks, rpo_number.to_size())
    }

    #[inline]
    pub unsafe fn last_loop_instruction_index(this: *mut Self, block: *const InstructionBlock) -> i32 {
        InstructionBlock::last_instruction_index(*ZoneVector::<*mut InstructionBlock>::at(
            (*this).instruction_blocks,
            InstructionBlock::loop_end(block).to_size().wrapping_sub(1),
        ))
    }

    #[inline]
    pub unsafe fn instruction_block_at_const(this: *const Self, rpo_number: RpoNumber) -> *const InstructionBlock {
        *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks, rpo_number.to_size())
    }

    #[inline]
    pub unsafe fn get_instruction_block(this: *const Self, instruction_index: i32) -> *mut InstructionBlock {
        Instruction::block(*ZoneVector::<*mut Instruction>::index_const(
            Self::instructions(this),
            instruction_index as usize,
        ))
    }

    #[inline]
    pub unsafe fn default_representation() -> MachineRepresentation { MachineType::PointerRepresentation() }

    #[inline]
    pub unsafe fn is_reference(this: *const Self, virtual_register: i32) -> bool {
        can_be_tagged_or_compressed_pointer(Self::get_representation(this, virtual_register))
    }

    #[inline]
    pub unsafe fn is_fp(this: *const Self, virtual_register: i32) -> bool {
        is_floating_point(Self::get_representation(this, virtual_register))
    }

    #[inline]
    pub unsafe fn representation_mask(this: *const Self) -> i32 { (*this).representation_mask }

    #[inline]
    pub unsafe fn has_fp_virtual_registers(this: *const Self) -> bool {
        let fp_rep_mask: i32 = 2031616;
        (Self::representation_mask(this) & fp_rep_mask) != 0
    }

    #[inline]
    pub unsafe fn has_simd128_virtual_registers(this: *const Self) -> bool {
        let simd128_rep_mask: i32 = 524288;
        (Self::representation_mask(this) & simd128_rep_mask) != 0
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut Instruction {
        ZoneVector::<*mut Instruction>::begin_const(&raw const (*this).instructions)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut Instruction {
        ZoneVector::<*mut Instruction>::end_const(&raw const (*this).instructions)
    }

    #[inline]
    pub unsafe fn instructions(this: *const Self) -> *const ZoneVector<*mut Instruction> {
        &raw const (*this).instructions
    }

    #[inline]
    pub unsafe fn last_instruction_index(this: *const Self) -> i32 {
        (ZoneVector::<*mut Instruction>::size(Self::instructions(this)) as i32).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn instruction_at(this: *const Self, index: i32) -> *mut Instruction {
        *ZoneVector::<*mut Instruction>::index_const(&raw const (*this).instructions, index as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn reference_maps(this: *const Self) -> *const ZoneVector<*mut ReferenceMap> {
        &raw const (*this).reference_maps
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn add_constant(this: *mut Self, mut virtual_register: i32, mut constant: Constant) {
        // TODO(titzer): allow RPO numbers as constants?
        UnorderedMapConstant::emplace::<*mut i32, *mut Constant>(
            &raw mut (*this).constants.base,
            &raw mut virtual_register,
            &raw mut constant,
        );
    }

    #[inline]
    pub unsafe fn get_constant(this: *const Self, virtual_register: i32) -> Constant {
        let it = UnorderedMapConstant::find_const(&raw const (*this).constants.base, &raw const virtual_register);
        (*it.arrow()).second
    }

    #[inline]
    pub unsafe fn rpo_immediates(this: *mut Self) -> *mut ZoneVector<RpoNumber> { &raw mut (*this).rpo_immediates }

    #[inline]
    pub unsafe fn add_immediate(this: *mut Self, constant: *const Constant) -> ImmediateOperand {
        if RelocInfo::is_no_info((*constant).rmode()) {
            if matches!((*constant).type_(), ConstantType::RpoNumber) {
                // Ideally we would inline RPO numbers into the operand, however jump-
                // threading modifies RPO values and so we indirect through a vector
                // of rpo_immediates to enable rewriting. We keep this separate from the
                // immediates vector so that we don't repeatedly push the same rpo
                // number.
                let rpo_number = (*constant).to_rpo_number();
                *ZoneVector::<RpoNumber>::index(Self::rpo_immediates(this), rpo_number.to_size()) = rpo_number;
                return ImmediateOperand::new(ImmediateType::INDEXED_RPO, rpo_number.to_int());
            } else if matches!((*constant).type_(), ConstantType::Int32) {
                return ImmediateOperand::new(ImmediateType::INLINE_INT32, (*constant).to_int32());
            } else if matches!((*constant).type_(), ConstantType::Int64) && (*constant).fits_in_int32() {
                return ImmediateOperand::new(ImmediateType::INLINE_INT64, (*constant).to_int32());
            }
        }
        let index = ZoneVector::<Constant>::size(&raw const (*this).immediates) as i32;
        ZoneVector::<Constant>::push_back(&raw mut (*this).immediates, constant);
        ImmediateOperand::new(ImmediateType::INDEXED_IMM, index)
    }

    #[inline]
    pub unsafe fn get_immediate(this: *const Self, op: *const ImmediateOperand) -> Constant {
        match (*op).type_() {
            ImmediateType::INLINE_INT32 => {
                rt::local!(v = Constant::construct((*op).inline_int32_value()));
                *v
            }
            ImmediateType::INLINE_INT64 => Constant::new((*op).inline_int64_value()),
            ImmediateType::INDEXED_RPO => {
                let index = (*op).indexed_value();
                Constant::from_rpo_number(*ZoneVector::<RpoNumber>::index_const(
                    &raw const (*this).rpo_immediates,
                    index as usize,
                ))
            }
            ImmediateType::INDEXED_IMM => {
                let index = (*op).indexed_value();
                *ZoneVector::<Constant>::index_const(&raw const (*this).immediates, index as usize)
            }
        }
    }

    #[inline]
    pub unsafe fn get_deoptimization_entry_count(this: *const Self) -> i32 {
        ZoneVector::<DeoptimizationEntry>::size(&raw const (*this).deoptimization_entries) as i32
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn increase_rpo_for_testing(this: *mut Self, rpo_count: usize) {
        ZoneVector::<RpoNumber>::resize_usize_3(Self::rpo_immediates(this), rpo_count);
    }

    /// TODO(yolanda): Some of the CHECKs below may be switched to DCHECK. We will
    /// update it after we get some coverage.
    #[inline]
    pub unsafe fn reorder_blocks(this: *mut Self, permutation: Vector<i32>) {
        check_eq_3!(
            permutation.size(),
            ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks),
            c"permutation.size() == instruction_blocks_->size()"
        );
        let mut block_permutation = Zone::make::<ZoneVector<*mut InstructionBlock>>(
            Self::zone(this),
            ZoneVector::<*mut InstructionBlock>::with_size_and_def(
                permutation.size(),
                std::ptr::null_mut::<InstructionBlock>(),
                Self::zone(this),
            ),
        );
        swap_ref::<*mut ZoneVector<*mut InstructionBlock>>(
            &raw mut (*this).instruction_blocks,
            &raw mut block_permutation,
        );
        ZoneVector::<*mut Instruction>::resize(
            &raw mut (*this).instruction_permutation,
            ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions),
        );
        swap_ref_6::<ZoneVector<*mut Instruction>>(
            &raw mut (*this).instruction_permutation,
            &raw mut (*this).instructions,
        );
        let mut cur_start: i32 = 0;
        for i in 0..permutation.size() {
            check_ge!(*permutation.index(i), 0, c"permutation[i] >= 0");
            check_lt!(
                *permutation.index(i),
                ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks) as i32,
                c"permutation[i] < static_cast<int32_t>(instruction_blocks_->size())"
            );
            *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks, i) =
                *ZoneVector::<*mut InstructionBlock>::at(block_permutation, *permutation.index(i) as usize);
            let cur_block = *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks, i);
            InstructionBlock::set_rpo_number(cur_block, RpoNumber::from_int(i as i32));
            let rpo = *ZoneVector::<RpoNumber>::at(Self::rpo_immediates(this), *permutation.index(i) as usize);
            if rpo.is_valid() {
                check!(rpo.to_int() == *permutation.index(i), c"rpo.ToInt() == permutation[i]");
                let fw = InstructionBlock::rpo_number(cur_block);
                if fw.ne(rpo) {
                    *ZoneVector::<RpoNumber>::at(Self::rpo_immediates(this), rpo.to_size()) = fw;
                }
            }
            let mut cur_end = cur_start;
            let mut j = InstructionBlock::code_start(cur_block);
            while j < InstructionBlock::code_end(cur_block) {
                check!(
                    j < ZoneVector::<*mut Instruction>::size(&raw const (*this).instruction_permutation) as i32,
                    c"j < static_cast<int>(instruction_permutation_.size())"
                );
                let instr = *ZoneVector::<*mut Instruction>::at(&raw mut (*this).instruction_permutation, j as usize);
                check_2!(instr, c"instr");
                check!(
                    cur_end < ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions) as i32,
                    c"cur_end < static_cast<int>(instructions_.size())"
                );
                *ZoneVector::<*mut Instruction>::at(&raw mut (*this).instructions, cur_end as usize) = instr;
                let ref_map = Instruction::reference_map(instr);
                if !ref_map.is_null() {
                    ReferenceMap::set_instruction_position(ref_map, cur_end);
                }
                j += 1;
                cur_end = cur_end.wrapping_add(1);
            }
            InstructionBlock::set_code_start(cur_block, cur_start);
            InstructionBlock::set_code_end(cur_block, cur_end);
            cur_start = cur_end;
        }
        for i in 0..permutation.size() {
            // Map loop_head, loop_end, dominator, predecessors, successors.
            let cur_block = *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks, i);
            if InstructionBlock::loop_header(cur_block).is_valid() {
                let old_number = InstructionBlock::loop_header(cur_block).to_int();
                InstructionBlock::set_loop_header(
                    cur_block,
                    InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                        block_permutation,
                        old_number as usize,
                    )),
                );
            }
            if InstructionBlock::is_loop_header(cur_block) {
                let old_number = InstructionBlock::loop_end(cur_block).to_int();
                // Ensure the backedge block is always behind the LoopHeader and update
                // the loop end for later Loop Rotation.
                check_ge!(old_number, 1, c"old_number >= 1");
                let backedge_block_new_number = InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                    block_permutation,
                    old_number.wrapping_sub(1) as usize,
                ))
                .to_int();
                let _cmp = cmp_lt_impl_usize(i, backedge_block_new_number);
                rt::check!(_cmp, v8_fatal, c"i < backedge_block_new_number");
                InstructionBlock::set_loop_end(
                    cur_block,
                    RpoNumber::from_int(backedge_block_new_number.wrapping_add(1)),
                );
            }
            if InstructionBlock::dominator(cur_block).is_valid() {
                let old_number = InstructionBlock::dominator(cur_block).to_int();
                InstructionBlock::set_dominator(
                    cur_block,
                    InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                        block_permutation,
                        old_number as usize,
                    )),
                );
            }
            let range = InstructionBlock::successors(cur_block);
            for succ in rt::each(ZoneVector::<RpoNumber>::begin(range), ZoneVector::<RpoNumber>::end(range)) {
                let old_number = (*succ).to_int();
                *succ = InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                    block_permutation,
                    old_number as usize,
                ));
            }
            let range_2 = InstructionBlock::predecessors(cur_block);
            for pred in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
                let old_number = (*pred).to_int();
                *pred = InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                    block_permutation,
                    old_number as usize,
                ));
            }
        }
        // jump-threading will update assembly order using ao_blocks. Need to
        // reorder the ao_blocks too.
        Self::recompute_assembly_order_for_testing(this);
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for InstructionSequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSequence) { InstructionSequence::destroy(this) }
}

pub const CONDITIONAL_TRAP_END_OFFSET_OF_CONDITION: usize = 3;

pub const BRANCH_END_OFFSET_OF_FALSE_BLOCK: usize = 1;

pub const BRANCH_END_OFFSET_OF_TRUE_BLOCK: usize = 2;

pub const CONDITIONAL_BRANCH_END_OFFSET_OF_CONDITION: usize = 4;

pub static GET_REG_CONFIG: rt::Global<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Global::new(Some(RegisterConfiguration::default));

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
    pub unsafe fn interferes_with_slow(this: *const Self, other: *const Self) -> bool {
        if matches!(FP_ALIASING, AliasingKind::Combine) && Self::is_fp_register(this) && Self::is_fp_register(other) {
            let loc = LocationOperand::cast_2(this);
            let other_loc = LocationOperand::cast_instruction_operand(other);
            let rep = (*loc).representation();
            let other_rep = other_loc.representation();
            if rep == other_rep {
                return Self::equals_canonicalized(this, other);
            }
            // FP register-register interference.
            return RegisterConfiguration::are_aliases(
                rt::known(*GET_REG_CONFIG.p())(),
                rep,
                (*loc).register_code(),
                other_rep,
                other_loc.register_code(),
            );
        }
        if Self::is_any_stack_slot(this) && Self::is_any_stack_slot(other) {
            // Complex multi-slot operand interference:
            // - slots of different FP reps can alias because the gap resolver may break
            //   a move into 2 or 4 equivalent smaller moves,
            // - stack layout can be rearranged for tail calls.
            let loc = LocationOperand::cast_2(this);
            let other_loc = LocationOperand::cast_instruction_operand(other);
            let index_hi = (*loc).index();
            let index_lo = index_hi.wrapping_sub((*loc).num_stack_slots()).wrapping_add(1);
            let other_index_hi = other_loc.index();
            let other_index_lo = other_index_hi.wrapping_sub(other_loc.num_stack_slots()).wrapping_add(1);
            return other_index_hi >= index_lo && index_hi >= other_index_lo;
        }
        false
    }
}

impl LocationOperand {
    /// Return true if the locations can be moved to one another.
    pub unsafe fn is_compatible(this: *mut Self, op: *mut Self) -> bool {
        if InstructionOperand::is_register(this as *const InstructionOperand)
            || InstructionOperand::is_stack_slot(this as *const InstructionOperand)
        {
            InstructionOperand::is_register(op as *const InstructionOperand)
                || InstructionOperand::is_stack_slot(op as *const InstructionOperand)
        } else if !matches!(FP_ALIASING, AliasingKind::Combine) {
            // A backend may choose to generate the same instruction sequence regardless
            // of the FP representation. As a result, we can relax the compatibility and
            // allow a Double to be moved in a Float for example. However, this is only
            // allowed if registers do not overlap.
            (InstructionOperand::is_fp_register(this as *const InstructionOperand)
                || InstructionOperand::is_fp_stack_slot(this as *const InstructionOperand))
                && (InstructionOperand::is_fp_register(op as *const InstructionOperand)
                    || InstructionOperand::is_fp_stack_slot(op as *const InstructionOperand))
        } else if InstructionOperand::is_float_register(this as *const InstructionOperand)
            || InstructionOperand::is_float_stack_slot(this as *const InstructionOperand)
        {
            InstructionOperand::is_float_register(op as *const InstructionOperand)
                || InstructionOperand::is_float_stack_slot(op as *const InstructionOperand)
        } else if InstructionOperand::is_double_register(this as *const InstructionOperand)
            || InstructionOperand::is_double_stack_slot(this as *const InstructionOperand)
        {
            InstructionOperand::is_double_register(op as *const InstructionOperand)
                || InstructionOperand::is_double_stack_slot(op as *const InstructionOperand)
        } else {
            (InstructionOperand::is_simd128_register(this as *const InstructionOperand)
                || InstructionOperand::is_simd128_stack_slot(this as *const InstructionOperand))
                && (InstructionOperand::is_simd128_register(op as *const InstructionOperand)
                    || InstructionOperand::is_simd128_stack_slot(op as *const InstructionOperand))
        }
    }
}

impl InstructionOperand {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(this: *const Self) {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            basic_ostream::shl(shl_4::<StdoutStream, *const Self>(t.live(), this) as *mut basic_ostream, Some(endl));
        }
    }
}

pub unsafe fn print_instruction_operand(os: *mut basic_ostream, op: *const InstructionOperand) -> *mut basic_ostream {
    match (*op).kind() {
        InstructionOperandKind::UNALLOCATED => {
            let unalloc = UnallocatedOperand::cast_2(op);
            basic_ostream::shl_i32(print_str(os, c"v".as_ptr()), (*unalloc).virtual_register());
            if matches!((*unalloc).basic_policy(), BasicPolicy::FIXED_SLOT) {
                return print_str(
                    basic_ostream::shl_i32(print_str(os, c"(=".as_ptr()), (*unalloc).fixed_slot_index()),
                    c"S)".as_ptr(),
                );
            }
            match (*unalloc).extended_policy() {
                ExtendedPolicy::NONE => os,
                ExtendedPolicy::FIXED_REGISTER => print_str(
                    print_register::<Register>(
                        print_str(os, c"(=".as_ptr()),
                        RegisterBase::<Register>::from_code((*unalloc).fixed_register_index() as i8),
                    ),
                    c")".as_ptr(),
                ),
                ExtendedPolicy::FIXED_FP_REGISTER => print_str(
                    print_str(
                        print_str(os, c"(=".as_ptr()),
                        if InstructionOperand::is_simd128_register(unalloc as *const InstructionOperand) {
                            register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(
                                (*unalloc).fixed_register_index() as i8,
                            ))
                        } else {
                            register_name_xmm_register(RegisterBase::<XMMRegister>::from_code(
                                (*unalloc).fixed_register_index() as i8,
                            ))
                        },
                    ),
                    c")".as_ptr(),
                ),
                ExtendedPolicy::MUST_HAVE_REGISTER => print_str(os, c"(R)".as_ptr()),
                ExtendedPolicy::MUST_HAVE_SLOT => print_str(os, c"(S)".as_ptr()),
                ExtendedPolicy::SAME_AS_INPUT => print_str(
                    basic_ostream::shl_i32(print_str(os, c"(".as_ptr()), (*unalloc).input_index()),
                    c")".as_ptr(),
                ),
                ExtendedPolicy::REGISTER_OR_SLOT => print_str(os, c"(-)".as_ptr()),
                ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => print_str(os, c"(*)".as_ptr()),
            }
        }
        InstructionOperandKind::CONSTANT => print_str(
            basic_ostream::shl_i32(
                print_str(os, c"[constant:v".as_ptr()),
                ConstantOperand::cast_instruction_operand(op).virtual_register(),
            ),
            c"]".as_ptr(),
        ),
        InstructionOperandKind::IMMEDIATE => {
            let imm = ImmediateOperand::cast_instruction_operand(op);
            match imm.type_() {
                ImmediateType::INLINE_INT32 => {
                    basic_ostream::shl_i32(print_str(os, c"#".as_ptr()), imm.inline_int32_value())
                }
                ImmediateType::INLINE_INT64 => {
                    basic_ostream::shl_isize(print_str(os, c"#".as_ptr()), imm.inline_int64_value())
                }
                ImmediateType::INDEXED_RPO => print_str(
                    basic_ostream::shl_i32(print_str(os, c"[rpo_immediate:".as_ptr()), imm.indexed_value()),
                    c"]".as_ptr(),
                ),
                ImmediateType::INDEXED_IMM => print_str(
                    basic_ostream::shl_i32(print_str(os, c"[immediate:".as_ptr()), imm.indexed_value()),
                    c"]".as_ptr(),
                ),
            }
        }
        InstructionOperandKind::PENDING => print_str(
            basic_ostream::shl_void(
                print_str(os, c"[pending: ".as_ptr()),
                PendingOperand::cast(op).next() as *const rt::c_void,
            ),
            c"]".as_ptr(),
        ),
        InstructionOperandKind::ALLOCATED => {
            let allocated = LocationOperand::cast_instruction_operand(op);
            if InstructionOperand::is_stack_slot(op) {
                basic_ostream::shl_i32(print_str(os, c"[stack:".as_ptr()), allocated.index());
            } else if InstructionOperand::is_fp_stack_slot(op) {
                basic_ostream::shl_i32(print_str(os, c"[fp_stack:".as_ptr()), allocated.index());
            } else if InstructionOperand::is_register(op) {
                let name: *const i8 = if allocated.register_code() < NUM_REGISTERS as i32 {
                    register_name(RegisterBase::<Register>::from_code(allocated.register_code() as i8))
                } else {
                    RegisterBase::<Register>::get_special_register_name(allocated.register_code())
                };
                print_str(print_str(print_str(os, c"[".as_ptr()), name), c"|R".as_ptr());
            } else if InstructionOperand::is_double_register(op) {
                print_str(
                    print_register::<XMMRegister>(
                        print_str(os, c"[".as_ptr()),
                        RegisterBase::<XMMRegister>::from_code(allocated.register_code() as i8),
                    ),
                    c"|R".as_ptr(),
                );
            } else if InstructionOperand::is_float_register(op) {
                print_str(
                    print_register::<XMMRegister>(
                        print_str(os, c"[".as_ptr()),
                        RegisterBase::<XMMRegister>::from_code(allocated.register_code() as i8),
                    ),
                    c"|R".as_ptr(),
                );
            } else if InstructionOperand::is_simd256_register(op) {
                print_str(
                    print_register::<YMMRegister>(
                        print_str(os, c"[".as_ptr()),
                        YMMRegister::from_code(allocated.register_code()),
                    ),
                    c"|R".as_ptr(),
                );
            } else {
                print_str(
                    print_register::<XMMRegister>(
                        print_str(os, c"[".as_ptr()),
                        RegisterBase::<XMMRegister>::from_code(allocated.register_code() as i8),
                    ),
                    c"|R".as_ptr(),
                );
            }
            match allocated.representation() {
                MachineRepresentation::None => {
                    print_str(os, c"|-".as_ptr());
                }
                MachineRepresentation::Bit => {
                    print_str(os, c"|b".as_ptr());
                }
                MachineRepresentation::Word8 => {
                    print_str(os, c"|w8".as_ptr());
                }
                MachineRepresentation::Word16 => {
                    print_str(os, c"|w16".as_ptr());
                }
                MachineRepresentation::Word32 => {
                    print_str(os, c"|w32".as_ptr());
                }
                MachineRepresentation::Word64 => {
                    print_str(os, c"|w64".as_ptr());
                }
                MachineRepresentation::Float16 => {
                    print_str(os, c"|f16".as_ptr());
                }
                MachineRepresentation::Float32 => {
                    print_str(os, c"|f32".as_ptr());
                }
                MachineRepresentation::Float64 => {
                    print_str(os, c"|f64".as_ptr());
                }
                MachineRepresentation::Simd128 => {
                    print_str(os, c"|s128".as_ptr());
                }
                MachineRepresentation::Simd256 => {
                    print_str(os, c"|s256".as_ptr());
                }
                MachineRepresentation::TaggedSigned => {
                    print_str(os, c"|ts".as_ptr());
                }
                MachineRepresentation::TaggedPointer => {
                    print_str(os, c"|tp".as_ptr());
                }
                MachineRepresentation::Tagged => {
                    print_str(os, c"|t".as_ptr());
                }
                MachineRepresentation::CompressedPointer => {
                    print_str(os, c"|cp".as_ptr());
                }
                MachineRepresentation::Compressed => {
                    print_str(os, c"|c".as_ptr());
                }
                MachineRepresentation::ProtectedPointer => {
                    print_str(os, c"|pp".as_ptr());
                }
                MachineRepresentation::TrustedPointer => {
                    print_str(os, c"|ip".as_ptr());
                }
                MachineRepresentation::SandboxedPointer => {
                    print_str(os, c"|sb".as_ptr());
                }
                MachineRepresentation::MapWord | MachineRepresentation::Float16RawBits => {
                    unreachable!();
                }
            }
            print_str(os, c"]".as_ptr())
        }
        InstructionOperandKind::INVALID => print_str(os, c"(x)".as_ptr()),
    }
}

impl PrintOpcode<*const InstructionOperand> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, op: *const InstructionOperand) -> Self { print_instruction_operand(os, op) }
}

impl MoveOperands {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(this: *const Self) {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            basic_ostream::shl(
                shl_4::<StdoutStream, *const InstructionOperand>(
                    shl::<StdoutStream, 4>(
                        shl_4::<StdoutStream, *const InstructionOperand>(t.live(), Self::destination(this)),
                        rt::literal(b" = \0"),
                    ),
                    Self::source(this),
                ) as *mut basic_ostream,
                Some(endl),
            );
        }
    }
}

pub unsafe fn print_move_operands(os: *mut basic_ostream, mo: *const MoveOperands) -> *mut basic_ostream {
    print_instruction_operand(os, MoveOperands::destination(mo));
    if !InstructionOperand::equals(MoveOperands::source(mo), MoveOperands::destination(mo)) {
        print_instruction_operand(print_str(os, c" = ".as_ptr()), MoveOperands::source(mo));
    }
    os
}

impl ParallelMove {
    pub unsafe fn is_redundant(this: *const Self) -> bool {
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_const(this as *const ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_const(this as *const ZoneVector<*mut MoveOperands>),
        ) {
            if !MoveOperands::is_redundant(move_) {
                return false;
            }
        }
        true
    }

    /// Prepare this ParallelMove to insert move as if it happened in a subsequent
    /// ParallelMove.  move->source() may be changed.  Any MoveOperands added to
    /// to_eliminate must be Eliminated.
    pub unsafe fn prepare_insert_after(
        this: *const Self,
        move_: *mut MoveOperands,
        to_eliminate: *mut ZoneVector<*mut MoveOperands>,
    ) {
        if MoveOperands::is_redundant(move_) {
            return;
        }
        let no_aliasing = !InstructionOperand::has_complex_aliasing(MoveOperands::destination_mut(move_));
        let mut replacement: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        let mut eliminated: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        for curr in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_const(this as *const ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_const(this as *const ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_eliminated(curr) {
                continue;
            }
            if InstructionOperand::equals_canonicalized(
                MoveOperands::destination_mut(curr),
                MoveOperands::source_mut(move_),
            ) {
                // We must replace move's source with curr's destination in order to
                // insert it into this ParallelMove.
                replacement = curr;
                if no_aliasing && !eliminated.is_null() {
                    break;
                }
            }
            // Not `else if`: a multi-slot stack operand can both match `move`'s source
            // and interfere with `move`'s destination if `move` shifts it by a partial
            // width (e.g., `[fp_stack:2|s128] = [fp_stack:1|s128]` overlaps on slot 1).
            if InstructionOperand::interferes_with(
                MoveOperands::destination_mut(curr),
                MoveOperands::destination_mut(move_),
            ) {
                // We can eliminate curr, since move overwrites at least a part of its
                // destination, implying its value is no longer live.
                eliminated = curr;
                ZoneVector::<*mut MoveOperands>::push_back(to_eliminate, &raw const curr);
                if no_aliasing && !replacement.is_null() {
                    break;
                }
            }
        }
        if !replacement.is_null() {
            MoveOperands::set_source(move_, *MoveOperands::source_mut(replacement));
        }
    }

    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        if ZoneVector::<*mut MoveOperands>::size(this as *const ZoneVector<*mut MoveOperands>)
            != ZoneVector::<*mut MoveOperands>::size(that as *const ZoneVector<*mut MoveOperands>)
        {
            return false;
        }
        for i in 0..ZoneVector::<*mut MoveOperands>::size(this as *const ZoneVector<*mut MoveOperands>) {
            if !MoveOperands::equals(
                *ZoneVector::<*mut MoveOperands>::index_const(this as *const ZoneVector<*mut MoveOperands>, i),
                *ZoneVector::<*mut MoveOperands>::index_const(that as *const ZoneVector<*mut MoveOperands>, i),
            ) {
                return false;
            }
        }
        true
    }

    /// Eliminate all the MoveOperands in this ParallelMove.
    pub unsafe fn eliminate(this: *mut Self) {
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(this as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(this as *mut ZoneVector<*mut MoveOperands>),
        ) {
            MoveOperands::eliminate(move_);
        }
    }
}

impl Instruction {
    pub unsafe fn construct(this: *mut Self, opcode: u32) {
        (*this).opcode = opcode;
        (*this).bit_field = BitFieldUsize8::encode_usize::<{ BitFieldUsize8::MAX }, { BIT_FIELD_SHIFT_0 }>(0)
            | BitFieldUsize16_8::encode_usize::<{ BitFieldUsize16_8::MAX }, { BIT_FIELD_SHIFT_8 }>(0)
            | BitFieldUsize6::encode_usize::<{ BitFieldUsize6::MAX }, { BIT_FIELD_SHIFT_24 }>(0)
            | BitFieldBool30::encode_bool::<{ BIT_FIELD_SHIFT_30 }>(false);
        (*this).reference_map = std::ptr::null_mut::<ReferenceMap>();
        (*this).block = std::ptr::null_mut::<InstructionBlock>();
        rt::construct_array(
            &raw mut (*this).operands as *mut InstructionOperand,
            rt::len(&raw const (*this).operands),
            |e_1| *e_1 = InstructionOperand::new(),
        );
        (*this).parallel_moves[0] = std::ptr::null_mut::<ParallelMove>();
        (*this).parallel_moves[1] = std::ptr::null_mut::<ParallelMove>();
        // PendingOperands are required to be 8 byte aligned.
        const { assert!(offset_of!(Self, operands) % 8 == 0) };
    }

    pub unsafe fn construct_with_output_count(
        this: *mut Self,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) {
        (*this).opcode = opcode;
        (*this).bit_field =
            BitFieldUsize8::encode_usize::<{ BitFieldUsize8::MAX }, { BIT_FIELD_SHIFT_0 }>(output_count)
                | BitFieldUsize16_8::encode_usize::<{ BitFieldUsize16_8::MAX }, { BIT_FIELD_SHIFT_8 }>(input_count)
                | BitFieldUsize6::encode_usize::<{ BitFieldUsize6::MAX }, { BIT_FIELD_SHIFT_24 }>(temp_count)
                | BitFieldBool30::encode_bool::<{ BIT_FIELD_SHIFT_30 }>(false);
        (*this).reference_map = std::ptr::null_mut::<ReferenceMap>();
        (*this).block = std::ptr::null_mut::<InstructionBlock>();
        rt::construct_array(
            &raw mut (*this).operands as *mut InstructionOperand,
            rt::len(&raw const (*this).operands),
            |e_1| *e_1 = InstructionOperand::new(),
        );
        (*this).parallel_moves[0] = std::ptr::null_mut::<ParallelMove>();
        (*this).parallel_moves[1] = std::ptr::null_mut::<ParallelMove>();
        let mut offset: usize = 0;
        for i in 0..output_count {
            *(&raw mut (*this).operands as *mut InstructionOperand).add(offset) = *outputs.add(i);
            offset = offset.wrapping_add(1);
        }
        for i in 0..input_count {
            *(&raw mut (*this).operands as *mut InstructionOperand).add(offset) = *inputs.add(i);
            offset = offset.wrapping_add(1);
        }
        for i in 0..temp_count {
            *(&raw mut (*this).operands as *mut InstructionOperand).add(offset) = *temps.add(i);
            offset = offset.wrapping_add(1);
        }
    }

    pub unsafe fn are_moves_redundant(this: *const Self) -> bool {
        let mut i = GapPosition::FIRST_GAP_POSITION as i32;
        while i <= GapPosition::LAST_GAP_POSITION as i32 {
            if !(*(&raw const (*this).parallel_moves as *const *mut ParallelMove).offset(i as isize)).is_null()
                && !ParallelMove::is_redundant(
                    *(&raw const (*this).parallel_moves as *const *mut ParallelMove).offset(i as isize),
                )
            {
                return false;
            }
            i += 1;
        }
        true
    }

    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(this: *const Self) {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            basic_ostream::shl(shl_4::<StdoutStream, *const Self>(t.live(), this) as *mut basic_ostream, Some(endl));
        }
    }
}

pub unsafe fn print_parallel_move(os: *mut basic_ostream, pm: *const ParallelMove) -> *mut basic_ostream {
    let mut delimiter: *const i8 = rt::EMPTY.as_ptr();
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(pm as *const ZoneVector<*mut MoveOperands>),
        ZoneVector::<*mut MoveOperands>::end_const(pm as *const ZoneVector<*mut MoveOperands>),
    ) {
        if MoveOperands::is_eliminated(move_) {
            continue;
        }
        print_move_operands(print_str(os, delimiter), move_);
        delimiter = c"; ".as_ptr();
    }
    os
}

impl ReferenceMap {
    pub unsafe fn record_reference(this: *mut Self, op: *const AllocatedOperand) {
        // Do not record arguments as pointers.
        if InstructionOperand::is_stack_slot(&raw const (*op).base.base)
            && LocationOperand::cast_instruction_operand(&raw const (*op).base.base).index() < 0
        {
            return;
        }
        ZoneVector::<InstructionOperand>::push_back(&raw mut (*this).reference_operands, &raw const (*op).base.base);
    }
}

pub unsafe fn print_reference_map(os: *mut basic_ostream, pm: *const ReferenceMap) -> *mut basic_ostream {
    print_str(os, c"{".as_ptr());
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    for op in rt::each(
        ZoneVector::<InstructionOperand>::begin_const(&raw const (*pm).reference_operands),
        ZoneVector::<InstructionOperand>::end_const(&raw const (*pm).reference_operands),
    ) {
        print_instruction_operand(print_str(os, separator), op);
        separator = c";".as_ptr();
    }
    print_str(os, c"}".as_ptr())
}

pub unsafe fn print_arch_opcode(os: *mut basic_ostream, ao: *const ArchOpcode) -> *mut basic_ostream {
    match *ao {
        ArchOpcode::ArchTailCallCodeObject => print_str(os, c"ArchTailCallCodeObject".as_ptr()),
        ArchOpcode::ArchTailCallAddress => print_str(os, c"ArchTailCallAddress".as_ptr()),
        ArchOpcode::ArchTailCallWasm => print_str(os, c"ArchTailCallWasm".as_ptr()),
        ArchOpcode::ArchTailCallWasmIndirect => print_str(os, c"ArchTailCallWasmIndirect".as_ptr()),
        ArchOpcode::ArchCallCodeObject => print_str(os, c"ArchCallCodeObject".as_ptr()),
        ArchOpcode::ArchCallJSFunction => print_str(os, c"ArchCallJSFunction".as_ptr()),
        ArchOpcode::ArchCallWasmFunction => print_str(os, c"ArchCallWasmFunction".as_ptr()),
        ArchOpcode::ArchCallWasmFunctionIndirect => print_str(os, c"ArchCallWasmFunctionIndirect".as_ptr()),
        ArchOpcode::ArchCallCFunction => print_str(os, c"ArchCallCFunction".as_ptr()),
        ArchOpcode::ArchCallBuiltinPointer => print_str(os, c"ArchCallBuiltinPointer".as_ptr()),
        ArchOpcode::ArchPrepareCallCFunction => print_str(os, c"ArchPrepareCallCFunction".as_ptr()),
        ArchOpcode::ArchSaveCallerRegisters => print_str(os, c"ArchSaveCallerRegisters".as_ptr()),
        ArchOpcode::ArchRestoreCallerRegisters => print_str(os, c"ArchRestoreCallerRegisters".as_ptr()),
        ArchOpcode::ArchPrepareTailCall => print_str(os, c"ArchPrepareTailCall".as_ptr()),
        ArchOpcode::ArchJmp => print_str(os, c"ArchJmp".as_ptr()),
        ArchOpcode::ArchBinarySearchSwitch => print_str(os, c"ArchBinarySearchSwitch".as_ptr()),
        ArchOpcode::ArchTableSwitch => print_str(os, c"ArchTableSwitch".as_ptr()),
        ArchOpcode::ArchNop => print_str(os, c"ArchNop".as_ptr()),
        ArchOpcode::ArchPause => print_str(os, c"ArchPause".as_ptr()),
        ArchOpcode::ArchAbortCSADcheck => print_str(os, c"ArchAbortCSADcheck".as_ptr()),
        ArchOpcode::ArchDebugBreak => print_str(os, c"ArchDebugBreak".as_ptr()),
        ArchOpcode::ArchComment => print_str(os, c"ArchComment".as_ptr()),
        ArchOpcode::ArchDeoptimize => print_str(os, c"ArchDeoptimize".as_ptr()),
        ArchOpcode::ArchTrap => print_str(os, c"ArchTrap".as_ptr()),
        ArchOpcode::ArchRet => print_str(os, c"ArchRet".as_ptr()),
        ArchOpcode::ArchFramePointer => print_str(os, c"ArchFramePointer".as_ptr()),
        ArchOpcode::ArchRootPointer => print_str(os, c"ArchRootPointer".as_ptr()),
        ArchOpcode::ArchStackPointer => print_str(os, c"ArchStackPointer".as_ptr()),
        ArchOpcode::ArchSetStackPointer => print_str(os, c"ArchSetStackPointer".as_ptr()),
        ArchOpcode::ArchParentFramePointer => print_str(os, c"ArchParentFramePointer".as_ptr()),
        ArchOpcode::ArchTruncateDoubleToI => print_str(os, c"ArchTruncateDoubleToI".as_ptr()),
        ArchOpcode::ArchStackSlot => print_str(os, c"ArchStackSlot".as_ptr()),
        ArchOpcode::ArchStackPointerGreaterThan => print_str(os, c"ArchStackPointerGreaterThan".as_ptr()),
        ArchOpcode::ArchStackCheckOffset => print_str(os, c"ArchStackCheckOffset".as_ptr()),
        ArchOpcode::Ieee754Float64Acos => print_str(os, c"Ieee754Float64Acos".as_ptr()),
        ArchOpcode::Ieee754Float64Acosh => print_str(os, c"Ieee754Float64Acosh".as_ptr()),
        ArchOpcode::Ieee754Float64Asin => print_str(os, c"Ieee754Float64Asin".as_ptr()),
        ArchOpcode::Ieee754Float64Asinh => print_str(os, c"Ieee754Float64Asinh".as_ptr()),
        ArchOpcode::Ieee754Float64Atan => print_str(os, c"Ieee754Float64Atan".as_ptr()),
        ArchOpcode::Ieee754Float64Atanh => print_str(os, c"Ieee754Float64Atanh".as_ptr()),
        ArchOpcode::Ieee754Float64Atan2 => print_str(os, c"Ieee754Float64Atan2".as_ptr()),
        ArchOpcode::Ieee754Float64Cbrt => print_str(os, c"Ieee754Float64Cbrt".as_ptr()),
        ArchOpcode::Ieee754Float64Cos => print_str(os, c"Ieee754Float64Cos".as_ptr()),
        ArchOpcode::Ieee754Float64Cosh => print_str(os, c"Ieee754Float64Cosh".as_ptr()),
        ArchOpcode::Ieee754Float64Exp => print_str(os, c"Ieee754Float64Exp".as_ptr()),
        ArchOpcode::Ieee754Float64Expm1 => print_str(os, c"Ieee754Float64Expm1".as_ptr()),
        ArchOpcode::Ieee754Float64Log => print_str(os, c"Ieee754Float64Log".as_ptr()),
        ArchOpcode::Ieee754Float64Log1p => print_str(os, c"Ieee754Float64Log1p".as_ptr()),
        ArchOpcode::Ieee754Float64Log10 => print_str(os, c"Ieee754Float64Log10".as_ptr()),
        ArchOpcode::Ieee754Float64Log2 => print_str(os, c"Ieee754Float64Log2".as_ptr()),
        ArchOpcode::Ieee754Float64Pow => print_str(os, c"Ieee754Float64Pow".as_ptr()),
        ArchOpcode::Ieee754Float64Sin => print_str(os, c"Ieee754Float64Sin".as_ptr()),
        ArchOpcode::Ieee754Float64Sinh => print_str(os, c"Ieee754Float64Sinh".as_ptr()),
        ArchOpcode::Ieee754Float64Tan => print_str(os, c"Ieee754Float64Tan".as_ptr()),
        ArchOpcode::Ieee754Float64Tanh => print_str(os, c"Ieee754Float64Tanh".as_ptr()),
        ArchOpcode::AtomicExchangeInt8 => print_str(os, c"AtomicExchangeInt8".as_ptr()),
        ArchOpcode::AtomicExchangeUint8 => print_str(os, c"AtomicExchangeUint8".as_ptr()),
        ArchOpcode::AtomicExchangeInt16 => print_str(os, c"AtomicExchangeInt16".as_ptr()),
        ArchOpcode::AtomicExchangeUint16 => print_str(os, c"AtomicExchangeUint16".as_ptr()),
        ArchOpcode::AtomicExchangeWord32 => print_str(os, c"AtomicExchangeWord32".as_ptr()),
        ArchOpcode::AtomicExchangeWithWriteBarrier => print_str(os, c"AtomicExchangeWithWriteBarrier".as_ptr()),
        ArchOpcode::AtomicCompareExchangeInt8 => print_str(os, c"AtomicCompareExchangeInt8".as_ptr()),
        ArchOpcode::AtomicCompareExchangeUint8 => print_str(os, c"AtomicCompareExchangeUint8".as_ptr()),
        ArchOpcode::AtomicCompareExchangeInt16 => print_str(os, c"AtomicCompareExchangeInt16".as_ptr()),
        ArchOpcode::AtomicCompareExchangeUint16 => print_str(os, c"AtomicCompareExchangeUint16".as_ptr()),
        ArchOpcode::AtomicCompareExchangeWord32 => print_str(os, c"AtomicCompareExchangeWord32".as_ptr()),
        ArchOpcode::AtomicCompareExchangeWithWriteBarrier => {
            print_str(os, c"AtomicCompareExchangeWithWriteBarrier".as_ptr())
        }
        ArchOpcode::AtomicAddInt8 => print_str(os, c"AtomicAddInt8".as_ptr()),
        ArchOpcode::AtomicAddUint8 => print_str(os, c"AtomicAddUint8".as_ptr()),
        ArchOpcode::AtomicAddInt16 => print_str(os, c"AtomicAddInt16".as_ptr()),
        ArchOpcode::AtomicAddUint16 => print_str(os, c"AtomicAddUint16".as_ptr()),
        ArchOpcode::AtomicAddWord32 => print_str(os, c"AtomicAddWord32".as_ptr()),
        ArchOpcode::AtomicSubInt8 => print_str(os, c"AtomicSubInt8".as_ptr()),
        ArchOpcode::AtomicSubUint8 => print_str(os, c"AtomicSubUint8".as_ptr()),
        ArchOpcode::AtomicSubInt16 => print_str(os, c"AtomicSubInt16".as_ptr()),
        ArchOpcode::AtomicSubUint16 => print_str(os, c"AtomicSubUint16".as_ptr()),
        ArchOpcode::AtomicSubWord32 => print_str(os, c"AtomicSubWord32".as_ptr()),
        ArchOpcode::AtomicAndInt8 => print_str(os, c"AtomicAndInt8".as_ptr()),
        ArchOpcode::AtomicAndUint8 => print_str(os, c"AtomicAndUint8".as_ptr()),
        ArchOpcode::AtomicAndInt16 => print_str(os, c"AtomicAndInt16".as_ptr()),
        ArchOpcode::AtomicAndUint16 => print_str(os, c"AtomicAndUint16".as_ptr()),
        ArchOpcode::AtomicAndWord32 => print_str(os, c"AtomicAndWord32".as_ptr()),
        ArchOpcode::AtomicOrInt8 => print_str(os, c"AtomicOrInt8".as_ptr()),
        ArchOpcode::AtomicOrUint8 => print_str(os, c"AtomicOrUint8".as_ptr()),
        ArchOpcode::AtomicOrInt16 => print_str(os, c"AtomicOrInt16".as_ptr()),
        ArchOpcode::AtomicOrUint16 => print_str(os, c"AtomicOrUint16".as_ptr()),
        ArchOpcode::AtomicOrWord32 => print_str(os, c"AtomicOrWord32".as_ptr()),
        ArchOpcode::AtomicXorInt8 => print_str(os, c"AtomicXorInt8".as_ptr()),
        ArchOpcode::AtomicXorUint8 => print_str(os, c"AtomicXorUint8".as_ptr()),
        ArchOpcode::AtomicXorInt16 => print_str(os, c"AtomicXorInt16".as_ptr()),
        ArchOpcode::AtomicXorUint16 => print_str(os, c"AtomicXorUint16".as_ptr()),
        ArchOpcode::AtomicXorWord32 => print_str(os, c"AtomicXorWord32".as_ptr()),
        ArchOpcode::ArchStoreWithWriteBarrier => print_str(os, c"ArchStoreWithWriteBarrier".as_ptr()),
        ArchOpcode::ArchAtomicStoreWithWriteBarrier => print_str(os, c"ArchAtomicStoreWithWriteBarrier".as_ptr()),
        ArchOpcode::ArchStoreTrustedWithWriteBarrier => print_str(os, c"ArchStoreTrustedWithWriteBarrier".as_ptr()),
        ArchOpcode::ArchStoreSkippedWriteBarrier => print_str(os, c"ArchStoreSkippedWriteBarrier".as_ptr()),
        ArchOpcode::ArchAtomicStoreSkippedWriteBarrier => print_str(os, c"ArchAtomicStoreSkippedWriteBarrier".as_ptr()),
        ArchOpcode::ArchStoreTrustedSkippedWriteBarrier => {
            print_str(os, c"ArchStoreTrustedSkippedWriteBarrier".as_ptr())
        }
        ArchOpcode::AtomicLoadInt8 => print_str(os, c"AtomicLoadInt8".as_ptr()),
        ArchOpcode::AtomicLoadUint8 => print_str(os, c"AtomicLoadUint8".as_ptr()),
        ArchOpcode::AtomicLoadInt16 => print_str(os, c"AtomicLoadInt16".as_ptr()),
        ArchOpcode::AtomicLoadUint16 => print_str(os, c"AtomicLoadUint16".as_ptr()),
        ArchOpcode::AtomicLoadWord32 => print_str(os, c"AtomicLoadWord32".as_ptr()),
        ArchOpcode::AtomicStoreWord8 => print_str(os, c"AtomicStoreWord8".as_ptr()),
        ArchOpcode::AtomicStoreWord16 => print_str(os, c"AtomicStoreWord16".as_ptr()),
        ArchOpcode::AtomicStoreWord32 => print_str(os, c"AtomicStoreWord32".as_ptr()),
        ArchOpcode::ArchLoadTrustedPointer => print_str(os, c"ArchLoadTrustedPointer".as_ptr()),
        ArchOpcode::X64F64x2PromoteLowF32x4 => print_str(os, c"X64F64x2PromoteLowF32x4".as_ptr()),
        ArchOpcode::X64Movb => print_str(os, c"X64Movb".as_ptr()),
        ArchOpcode::X64Movdqu => print_str(os, c"X64Movdqu".as_ptr()),
        ArchOpcode::X64Movl => print_str(os, c"X64Movl".as_ptr()),
        ArchOpcode::X64Movq => print_str(os, c"X64Movq".as_ptr()),
        ArchOpcode::X64Movsd => print_str(os, c"X64Movsd".as_ptr()),
        ArchOpcode::X64Movss => print_str(os, c"X64Movss".as_ptr()),
        ArchOpcode::X64Movsh => print_str(os, c"X64Movsh".as_ptr()),
        ArchOpcode::X64Movsxbl => print_str(os, c"X64Movsxbl".as_ptr()),
        ArchOpcode::X64Movsxbq => print_str(os, c"X64Movsxbq".as_ptr()),
        ArchOpcode::X64Movsxlq => print_str(os, c"X64Movsxlq".as_ptr()),
        ArchOpcode::X64Movsxwl => print_str(os, c"X64Movsxwl".as_ptr()),
        ArchOpcode::X64Movsxwq => print_str(os, c"X64Movsxwq".as_ptr()),
        ArchOpcode::X64Movw => print_str(os, c"X64Movw".as_ptr()),
        ArchOpcode::X64Movzxbl => print_str(os, c"X64Movzxbl".as_ptr()),
        ArchOpcode::X64Movzxbq => print_str(os, c"X64Movzxbq".as_ptr()),
        ArchOpcode::X64Movzxwl => print_str(os, c"X64Movzxwl".as_ptr()),
        ArchOpcode::X64Movzxwq => print_str(os, c"X64Movzxwq".as_ptr()),
        ArchOpcode::X64Pextrb => print_str(os, c"X64Pextrb".as_ptr()),
        ArchOpcode::X64Pextrw => print_str(os, c"X64Pextrw".as_ptr()),
        ArchOpcode::X64Pinsrb => print_str(os, c"X64Pinsrb".as_ptr()),
        ArchOpcode::X64Pinsrd => print_str(os, c"X64Pinsrd".as_ptr()),
        ArchOpcode::X64Pinsrq => print_str(os, c"X64Pinsrq".as_ptr()),
        ArchOpcode::X64Pinsrw => print_str(os, c"X64Pinsrw".as_ptr()),
        ArchOpcode::X64S128Load16Splat => print_str(os, c"X64S128Load16Splat".as_ptr()),
        ArchOpcode::X64S128Load16x4S => print_str(os, c"X64S128Load16x4S".as_ptr()),
        ArchOpcode::X64S128Load16x4U => print_str(os, c"X64S128Load16x4U".as_ptr()),
        ArchOpcode::X64S128Load32Splat => print_str(os, c"X64S128Load32Splat".as_ptr()),
        ArchOpcode::X64S128Load32x2S => print_str(os, c"X64S128Load32x2S".as_ptr()),
        ArchOpcode::X64S128Load32x2U => print_str(os, c"X64S128Load32x2U".as_ptr()),
        ArchOpcode::X64S128Load64Splat => print_str(os, c"X64S128Load64Splat".as_ptr()),
        ArchOpcode::X64S128Load8Splat => print_str(os, c"X64S128Load8Splat".as_ptr()),
        ArchOpcode::X64S128Load8x8S => print_str(os, c"X64S128Load8x8S".as_ptr()),
        ArchOpcode::X64S128Load8x8U => print_str(os, c"X64S128Load8x8U".as_ptr()),
        ArchOpcode::X64S128Store32Lane => print_str(os, c"X64S128Store32Lane".as_ptr()),
        ArchOpcode::X64S128Store64Lane => print_str(os, c"X64S128Store64Lane".as_ptr()),
        ArchOpcode::X64Word64AtomicStoreWord64 => print_str(os, c"X64Word64AtomicStoreWord64".as_ptr()),
        ArchOpcode::X64Word64AtomicAddUint64 => print_str(os, c"X64Word64AtomicAddUint64".as_ptr()),
        ArchOpcode::X64Word64AtomicSubUint64 => print_str(os, c"X64Word64AtomicSubUint64".as_ptr()),
        ArchOpcode::X64Word64AtomicAndUint64 => print_str(os, c"X64Word64AtomicAndUint64".as_ptr()),
        ArchOpcode::X64Word64AtomicOrUint64 => print_str(os, c"X64Word64AtomicOrUint64".as_ptr()),
        ArchOpcode::X64Word64AtomicXorUint64 => print_str(os, c"X64Word64AtomicXorUint64".as_ptr()),
        ArchOpcode::X64Word64AtomicExchangeUint64 => print_str(os, c"X64Word64AtomicExchangeUint64".as_ptr()),
        ArchOpcode::X64Word64AtomicCompareExchangeUint64 => {
            print_str(os, c"X64Word64AtomicCompareExchangeUint64".as_ptr())
        }
        ArchOpcode::X64Movdqu256 => print_str(os, c"X64Movdqu256".as_ptr()),
        ArchOpcode::X64MovqDecompressTaggedSigned => print_str(os, c"X64MovqDecompressTaggedSigned".as_ptr()),
        ArchOpcode::X64MovqDecompressTagged => print_str(os, c"X64MovqDecompressTagged".as_ptr()),
        ArchOpcode::X64MovqCompressTagged => print_str(os, c"X64MovqCompressTagged".as_ptr()),
        ArchOpcode::X64MovqDecompressProtected => print_str(os, c"X64MovqDecompressProtected".as_ptr()),
        ArchOpcode::X64S256Load8Splat => print_str(os, c"X64S256Load8Splat".as_ptr()),
        ArchOpcode::X64S256Load16Splat => print_str(os, c"X64S256Load16Splat".as_ptr()),
        ArchOpcode::X64S256Load32Splat => print_str(os, c"X64S256Load32Splat".as_ptr()),
        ArchOpcode::X64S256Load64Splat => print_str(os, c"X64S256Load64Splat".as_ptr()),
        ArchOpcode::X64S256Load8x16S => print_str(os, c"X64S256Load8x16S".as_ptr()),
        ArchOpcode::X64S256Load8x16U => print_str(os, c"X64S256Load8x16U".as_ptr()),
        ArchOpcode::X64S256Load8x8U => print_str(os, c"X64S256Load8x8U".as_ptr()),
        ArchOpcode::X64S256Load16x8S => print_str(os, c"X64S256Load16x8S".as_ptr()),
        ArchOpcode::X64S256Load16x8U => print_str(os, c"X64S256Load16x8U".as_ptr()),
        ArchOpcode::X64S256Load32x4S => print_str(os, c"X64S256Load32x4S".as_ptr()),
        ArchOpcode::X64S256Load32x4U => print_str(os, c"X64S256Load32x4U".as_ptr()),
        ArchOpcode::SSEFloat32Add => print_str(os, c"SSEFloat32Add".as_ptr()),
        ArchOpcode::SSEFloat32Sub => print_str(os, c"SSEFloat32Sub".as_ptr()),
        ArchOpcode::SSEFloat32Mul => print_str(os, c"SSEFloat32Mul".as_ptr()),
        ArchOpcode::SSEFloat32Div => print_str(os, c"SSEFloat32Div".as_ptr()),
        ArchOpcode::SSEFloat64Add => print_str(os, c"SSEFloat64Add".as_ptr()),
        ArchOpcode::SSEFloat64Sub => print_str(os, c"SSEFloat64Sub".as_ptr()),
        ArchOpcode::SSEFloat64Mul => print_str(os, c"SSEFloat64Mul".as_ptr()),
        ArchOpcode::SSEFloat64Div => print_str(os, c"SSEFloat64Div".as_ptr()),
        ArchOpcode::AVXFloat32Add => print_str(os, c"AVXFloat32Add".as_ptr()),
        ArchOpcode::AVXFloat32Sub => print_str(os, c"AVXFloat32Sub".as_ptr()),
        ArchOpcode::AVXFloat32Mul => print_str(os, c"AVXFloat32Mul".as_ptr()),
        ArchOpcode::AVXFloat32Div => print_str(os, c"AVXFloat32Div".as_ptr()),
        ArchOpcode::AVXFloat64Add => print_str(os, c"AVXFloat64Add".as_ptr()),
        ArchOpcode::AVXFloat64Sub => print_str(os, c"AVXFloat64Sub".as_ptr()),
        ArchOpcode::AVXFloat64Mul => print_str(os, c"AVXFloat64Mul".as_ptr()),
        ArchOpcode::AVXFloat64Div => print_str(os, c"AVXFloat64Div".as_ptr()),
        ArchOpcode::X64Add => print_str(os, c"X64Add".as_ptr()),
        ArchOpcode::X64Add64_3 => print_str(os, c"X64Add64_3".as_ptr()),
        ArchOpcode::X64Add128 => print_str(os, c"X64Add128".as_ptr()),
        ArchOpcode::X64Add32 => print_str(os, c"X64Add32".as_ptr()),
        ArchOpcode::X64Sub128 => print_str(os, c"X64Sub128".as_ptr()),
        ArchOpcode::X64And => print_str(os, c"X64And".as_ptr()),
        ArchOpcode::X64And32 => print_str(os, c"X64And32".as_ptr()),
        ArchOpcode::X64Cmp => print_str(os, c"X64Cmp".as_ptr()),
        ArchOpcode::X64Cmp32 => print_str(os, c"X64Cmp32".as_ptr()),
        ArchOpcode::X64Cmp16 => print_str(os, c"X64Cmp16".as_ptr()),
        ArchOpcode::X64Cmp8 => print_str(os, c"X64Cmp8".as_ptr()),
        ArchOpcode::X64Test => print_str(os, c"X64Test".as_ptr()),
        ArchOpcode::X64Test32 => print_str(os, c"X64Test32".as_ptr()),
        ArchOpcode::X64Test16 => print_str(os, c"X64Test16".as_ptr()),
        ArchOpcode::X64Test8 => print_str(os, c"X64Test8".as_ptr()),
        ArchOpcode::X64Or => print_str(os, c"X64Or".as_ptr()),
        ArchOpcode::X64Or32 => print_str(os, c"X64Or32".as_ptr()),
        ArchOpcode::X64Xor => print_str(os, c"X64Xor".as_ptr()),
        ArchOpcode::X64Xor32 => print_str(os, c"X64Xor32".as_ptr()),
        ArchOpcode::X64Sub => print_str(os, c"X64Sub".as_ptr()),
        ArchOpcode::X64Sub32 => print_str(os, c"X64Sub32".as_ptr()),
        ArchOpcode::X64Imul => print_str(os, c"X64Imul".as_ptr()),
        ArchOpcode::X64ImulWide => print_str(os, c"X64ImulWide".as_ptr()),
        ArchOpcode::X64UmulWide => print_str(os, c"X64UmulWide".as_ptr()),
        ArchOpcode::X64Imul32 => print_str(os, c"X64Imul32".as_ptr()),
        ArchOpcode::X64ImulHigh32 => print_str(os, c"X64ImulHigh32".as_ptr()),
        ArchOpcode::X64UmulHigh32 => print_str(os, c"X64UmulHigh32".as_ptr()),
        ArchOpcode::X64Idiv => print_str(os, c"X64Idiv".as_ptr()),
        ArchOpcode::X64Idiv32 => print_str(os, c"X64Idiv32".as_ptr()),
        ArchOpcode::X64Udiv => print_str(os, c"X64Udiv".as_ptr()),
        ArchOpcode::X64Udiv32 => print_str(os, c"X64Udiv32".as_ptr()),
        ArchOpcode::X64Not => print_str(os, c"X64Not".as_ptr()),
        ArchOpcode::X64Not32 => print_str(os, c"X64Not32".as_ptr()),
        ArchOpcode::X64Neg => print_str(os, c"X64Neg".as_ptr()),
        ArchOpcode::X64Neg32 => print_str(os, c"X64Neg32".as_ptr()),
        ArchOpcode::X64Shl => print_str(os, c"X64Shl".as_ptr()),
        ArchOpcode::X64Shl32 => print_str(os, c"X64Shl32".as_ptr()),
        ArchOpcode::X64Shr => print_str(os, c"X64Shr".as_ptr()),
        ArchOpcode::X64Shr32 => print_str(os, c"X64Shr32".as_ptr()),
        ArchOpcode::X64Sar => print_str(os, c"X64Sar".as_ptr()),
        ArchOpcode::X64Sar32 => print_str(os, c"X64Sar32".as_ptr()),
        ArchOpcode::X64Rol => print_str(os, c"X64Rol".as_ptr()),
        ArchOpcode::X64Rol32 => print_str(os, c"X64Rol32".as_ptr()),
        ArchOpcode::X64Ror => print_str(os, c"X64Ror".as_ptr()),
        ArchOpcode::X64Ror32 => print_str(os, c"X64Ror32".as_ptr()),
        ArchOpcode::X64Lzcnt => print_str(os, c"X64Lzcnt".as_ptr()),
        ArchOpcode::X64Lzcnt32 => print_str(os, c"X64Lzcnt32".as_ptr()),
        ArchOpcode::X64Tzcnt => print_str(os, c"X64Tzcnt".as_ptr()),
        ArchOpcode::X64Tzcnt32 => print_str(os, c"X64Tzcnt32".as_ptr()),
        ArchOpcode::X64Popcnt => print_str(os, c"X64Popcnt".as_ptr()),
        ArchOpcode::X64Popcnt32 => print_str(os, c"X64Popcnt32".as_ptr()),
        ArchOpcode::X64Bswap => print_str(os, c"X64Bswap".as_ptr()),
        ArchOpcode::X64Bswap32 => print_str(os, c"X64Bswap32".as_ptr()),
        ArchOpcode::X64MFence => print_str(os, c"X64MFence".as_ptr()),
        ArchOpcode::X64LFence => print_str(os, c"X64LFence".as_ptr()),
        ArchOpcode::SSEFloat32Cmp => print_str(os, c"SSEFloat32Cmp".as_ptr()),
        ArchOpcode::SSEFloat32Sqrt => print_str(os, c"SSEFloat32Sqrt".as_ptr()),
        ArchOpcode::SSEFloat32ToFloat64 => print_str(os, c"SSEFloat32ToFloat64".as_ptr()),
        ArchOpcode::SSEFloat32ToInt32 => print_str(os, c"SSEFloat32ToInt32".as_ptr()),
        ArchOpcode::SSEFloat32ToUint32 => print_str(os, c"SSEFloat32ToUint32".as_ptr()),
        ArchOpcode::SSEFloat32Round => print_str(os, c"SSEFloat32Round".as_ptr()),
        ArchOpcode::SSEFloat64Cmp => print_str(os, c"SSEFloat64Cmp".as_ptr()),
        ArchOpcode::SSEFloat64Mod => print_str(os, c"SSEFloat64Mod".as_ptr()),
        ArchOpcode::SSEFloat64Sqrt => print_str(os, c"SSEFloat64Sqrt".as_ptr()),
        ArchOpcode::SSEFloat64Round => print_str(os, c"SSEFloat64Round".as_ptr()),
        ArchOpcode::SSEFloat32Max => print_str(os, c"SSEFloat32Max".as_ptr()),
        ArchOpcode::SSEFloat64Max => print_str(os, c"SSEFloat64Max".as_ptr()),
        ArchOpcode::SSEFloat32Min => print_str(os, c"SSEFloat32Min".as_ptr()),
        ArchOpcode::SSEFloat64Min => print_str(os, c"SSEFloat64Min".as_ptr()),
        ArchOpcode::SSEFloat64ToFloat32 => print_str(os, c"SSEFloat64ToFloat32".as_ptr()),
        ArchOpcode::SSEFloat64ToFloat16RawBits => print_str(os, c"SSEFloat64ToFloat16RawBits".as_ptr()),
        ArchOpcode::SSEFloat16RawBitsToFloat64 => print_str(os, c"SSEFloat16RawBitsToFloat64".as_ptr()),
        ArchOpcode::SSEFloat64ToInt32 => print_str(os, c"SSEFloat64ToInt32".as_ptr()),
        ArchOpcode::SSEFloat64ToUint32 => print_str(os, c"SSEFloat64ToUint32".as_ptr()),
        ArchOpcode::SSEFloat32ToInt64 => print_str(os, c"SSEFloat32ToInt64".as_ptr()),
        ArchOpcode::SSEFloat64ToInt64 => print_str(os, c"SSEFloat64ToInt64".as_ptr()),
        ArchOpcode::SSEFloat32ToUint64 => print_str(os, c"SSEFloat32ToUint64".as_ptr()),
        ArchOpcode::SSEFloat64ToUint64 => print_str(os, c"SSEFloat64ToUint64".as_ptr()),
        ArchOpcode::SSEInt32ToFloat64 => print_str(os, c"SSEInt32ToFloat64".as_ptr()),
        ArchOpcode::SSEInt32ToFloat32 => print_str(os, c"SSEInt32ToFloat32".as_ptr()),
        ArchOpcode::SSEInt64ToFloat32 => print_str(os, c"SSEInt64ToFloat32".as_ptr()),
        ArchOpcode::SSEInt64ToFloat64 => print_str(os, c"SSEInt64ToFloat64".as_ptr()),
        ArchOpcode::SSEUint64ToFloat32 => print_str(os, c"SSEUint64ToFloat32".as_ptr()),
        ArchOpcode::SSEUint64ToFloat64 => print_str(os, c"SSEUint64ToFloat64".as_ptr()),
        ArchOpcode::SSEUint32ToFloat64 => print_str(os, c"SSEUint32ToFloat64".as_ptr()),
        ArchOpcode::SSEUint32ToFloat32 => print_str(os, c"SSEUint32ToFloat32".as_ptr()),
        ArchOpcode::SSEFloat64ExtractLowWord32 => print_str(os, c"SSEFloat64ExtractLowWord32".as_ptr()),
        ArchOpcode::SSEFloat64ExtractHighWord32 => print_str(os, c"SSEFloat64ExtractHighWord32".as_ptr()),
        ArchOpcode::SSEFloat64InsertLowWord32 => print_str(os, c"SSEFloat64InsertLowWord32".as_ptr()),
        ArchOpcode::SSEFloat64InsertHighWord32 => print_str(os, c"SSEFloat64InsertHighWord32".as_ptr()),
        ArchOpcode::SSEFloat64LoadLowWord32 => print_str(os, c"SSEFloat64LoadLowWord32".as_ptr()),
        ArchOpcode::SSEFloat64SilenceNaN => print_str(os, c"SSEFloat64SilenceNaN".as_ptr()),
        ArchOpcode::AVXFloat32Cmp => print_str(os, c"AVXFloat32Cmp".as_ptr()),
        ArchOpcode::AVXFloat64Cmp => print_str(os, c"AVXFloat64Cmp".as_ptr()),
        ArchOpcode::X64Float64Abs => print_str(os, c"X64Float64Abs".as_ptr()),
        ArchOpcode::X64Float64Neg => print_str(os, c"X64Float64Neg".as_ptr()),
        ArchOpcode::X64Float32Abs => print_str(os, c"X64Float32Abs".as_ptr()),
        ArchOpcode::X64Float32Neg => print_str(os, c"X64Float32Neg".as_ptr()),
        ArchOpcode::X64MovqStoreTrustedPointer => print_str(os, c"X64MovqStoreTrustedPointer".as_ptr()),
        ArchOpcode::X64MovqEncodeSandboxedPointer => print_str(os, c"X64MovqEncodeSandboxedPointer".as_ptr()),
        ArchOpcode::X64MovqDecodeSandboxedPointer => print_str(os, c"X64MovqDecodeSandboxedPointer".as_ptr()),
        ArchOpcode::X64BitcastFI => print_str(os, c"X64BitcastFI".as_ptr()),
        ArchOpcode::X64BitcastDL => print_str(os, c"X64BitcastDL".as_ptr()),
        ArchOpcode::X64BitcastIF => print_str(os, c"X64BitcastIF".as_ptr()),
        ArchOpcode::X64BitcastLD => print_str(os, c"X64BitcastLD".as_ptr()),
        ArchOpcode::X64Lea32 => print_str(os, c"X64Lea32".as_ptr()),
        ArchOpcode::X64Lea => print_str(os, c"X64Lea".as_ptr()),
        ArchOpcode::X64Dec32 => print_str(os, c"X64Dec32".as_ptr()),
        ArchOpcode::X64Inc32 => print_str(os, c"X64Inc32".as_ptr()),
        ArchOpcode::X64Push => print_str(os, c"X64Push".as_ptr()),
        ArchOpcode::X64Poke => print_str(os, c"X64Poke".as_ptr()),
        ArchOpcode::X64Peek => print_str(os, c"X64Peek".as_ptr()),
        ArchOpcode::X64Cvttps2dq => print_str(os, c"X64Cvttps2dq".as_ptr()),
        ArchOpcode::X64Cvttpd2dq => print_str(os, c"X64Cvttpd2dq".as_ptr()),
        ArchOpcode::X64I32x4TruncF64x2UZero => print_str(os, c"X64I32x4TruncF64x2UZero".as_ptr()),
        ArchOpcode::X64I32x4TruncF32x4U => print_str(os, c"X64I32x4TruncF32x4U".as_ptr()),
        ArchOpcode::X64I32x8TruncF32x8U => print_str(os, c"X64I32x8TruncF32x8U".as_ptr()),
        ArchOpcode::X64FSplat => print_str(os, c"X64FSplat".as_ptr()),
        ArchOpcode::X64FExtractLane => print_str(os, c"X64FExtractLane".as_ptr()),
        ArchOpcode::X64FReplaceLane => print_str(os, c"X64FReplaceLane".as_ptr()),
        ArchOpcode::X64FAbs => print_str(os, c"X64FAbs".as_ptr()),
        ArchOpcode::X64FNeg => print_str(os, c"X64FNeg".as_ptr()),
        ArchOpcode::X64FSqrt => print_str(os, c"X64FSqrt".as_ptr()),
        ArchOpcode::X64FAdd => print_str(os, c"X64FAdd".as_ptr()),
        ArchOpcode::X64FSub => print_str(os, c"X64FSub".as_ptr()),
        ArchOpcode::X64FMul => print_str(os, c"X64FMul".as_ptr()),
        ArchOpcode::X64FDiv => print_str(os, c"X64FDiv".as_ptr()),
        ArchOpcode::X64FMin => print_str(os, c"X64FMin".as_ptr()),
        ArchOpcode::X64FMax => print_str(os, c"X64FMax".as_ptr()),
        ArchOpcode::X64FEq => print_str(os, c"X64FEq".as_ptr()),
        ArchOpcode::X64FNe => print_str(os, c"X64FNe".as_ptr()),
        ArchOpcode::X64FLt => print_str(os, c"X64FLt".as_ptr()),
        ArchOpcode::X64FLe => print_str(os, c"X64FLe".as_ptr()),
        ArchOpcode::X64F64x2Qfma => print_str(os, c"X64F64x2Qfma".as_ptr()),
        ArchOpcode::X64F64x2Qfms => print_str(os, c"X64F64x2Qfms".as_ptr()),
        ArchOpcode::X64Minpd => print_str(os, c"X64Minpd".as_ptr()),
        ArchOpcode::X64Maxpd => print_str(os, c"X64Maxpd".as_ptr()),
        ArchOpcode::X64F64x2Round => print_str(os, c"X64F64x2Round".as_ptr()),
        ArchOpcode::X64F64x2ConvertLowI32x4S => print_str(os, c"X64F64x2ConvertLowI32x4S".as_ptr()),
        ArchOpcode::X64F64x2ConvertLowI32x4U => print_str(os, c"X64F64x2ConvertLowI32x4U".as_ptr()),
        ArchOpcode::X64F32x4SConvertI32x4 => print_str(os, c"X64F32x4SConvertI32x4".as_ptr()),
        ArchOpcode::X64F32x8SConvertI32x8 => print_str(os, c"X64F32x8SConvertI32x8".as_ptr()),
        ArchOpcode::X64F32x4UConvertI32x4 => print_str(os, c"X64F32x4UConvertI32x4".as_ptr()),
        ArchOpcode::X64F32x8UConvertI32x8 => print_str(os, c"X64F32x8UConvertI32x8".as_ptr()),
        ArchOpcode::X64F32x4Qfma => print_str(os, c"X64F32x4Qfma".as_ptr()),
        ArchOpcode::X64F32x4Qfms => print_str(os, c"X64F32x4Qfms".as_ptr()),
        ArchOpcode::X64Minps => print_str(os, c"X64Minps".as_ptr()),
        ArchOpcode::X64Maxps => print_str(os, c"X64Maxps".as_ptr()),
        ArchOpcode::X64F32x4Round => print_str(os, c"X64F32x4Round".as_ptr()),
        ArchOpcode::X64F32x4DemoteF64x2Zero => print_str(os, c"X64F32x4DemoteF64x2Zero".as_ptr()),
        ArchOpcode::X64F16x8Round => print_str(os, c"X64F16x8Round".as_ptr()),
        ArchOpcode::X64I16x8SConvertF16x8 => print_str(os, c"X64I16x8SConvertF16x8".as_ptr()),
        ArchOpcode::X64I16x8UConvertF16x8 => print_str(os, c"X64I16x8UConvertF16x8".as_ptr()),
        ArchOpcode::X64F16x8SConvertI16x8 => print_str(os, c"X64F16x8SConvertI16x8".as_ptr()),
        ArchOpcode::X64F16x8UConvertI16x8 => print_str(os, c"X64F16x8UConvertI16x8".as_ptr()),
        ArchOpcode::X64F16x8DemoteF32x4Zero => print_str(os, c"X64F16x8DemoteF32x4Zero".as_ptr()),
        ArchOpcode::X64F16x8DemoteF64x2Zero => print_str(os, c"X64F16x8DemoteF64x2Zero".as_ptr()),
        ArchOpcode::X64F32x4PromoteLowF16x8 => print_str(os, c"X64F32x4PromoteLowF16x8".as_ptr()),
        ArchOpcode::X64F16x8Qfma => print_str(os, c"X64F16x8Qfma".as_ptr()),
        ArchOpcode::X64F16x8Qfms => print_str(os, c"X64F16x8Qfms".as_ptr()),
        ArchOpcode::X64Minph => print_str(os, c"X64Minph".as_ptr()),
        ArchOpcode::X64Maxph => print_str(os, c"X64Maxph".as_ptr()),
        ArchOpcode::X64ISplat => print_str(os, c"X64ISplat".as_ptr()),
        ArchOpcode::X64IExtractLane => print_str(os, c"X64IExtractLane".as_ptr()),
        ArchOpcode::X64IAbs => print_str(os, c"X64IAbs".as_ptr()),
        ArchOpcode::X64INeg => print_str(os, c"X64INeg".as_ptr()),
        ArchOpcode::X64IBitMask => print_str(os, c"X64IBitMask".as_ptr()),
        ArchOpcode::X64IShl => print_str(os, c"X64IShl".as_ptr()),
        ArchOpcode::X64IShrS => print_str(os, c"X64IShrS".as_ptr()),
        ArchOpcode::X64IAdd => print_str(os, c"X64IAdd".as_ptr()),
        ArchOpcode::X64ISub => print_str(os, c"X64ISub".as_ptr()),
        ArchOpcode::X64IMul => print_str(os, c"X64IMul".as_ptr()),
        ArchOpcode::X64IEq => print_str(os, c"X64IEq".as_ptr()),
        ArchOpcode::X64IGtS => print_str(os, c"X64IGtS".as_ptr()),
        ArchOpcode::X64IGeS => print_str(os, c"X64IGeS".as_ptr()),
        ArchOpcode::X64INe => print_str(os, c"X64INe".as_ptr()),
        ArchOpcode::X64IShrU => print_str(os, c"X64IShrU".as_ptr()),
        ArchOpcode::X64I64x2ExtMulLowI32x4S => print_str(os, c"X64I64x2ExtMulLowI32x4S".as_ptr()),
        ArchOpcode::X64I64x2ExtMulHighI32x4S => print_str(os, c"X64I64x2ExtMulHighI32x4S".as_ptr()),
        ArchOpcode::X64I64x2ExtMulLowI32x4U => print_str(os, c"X64I64x2ExtMulLowI32x4U".as_ptr()),
        ArchOpcode::X64I64x2ExtMulHighI32x4U => print_str(os, c"X64I64x2ExtMulHighI32x4U".as_ptr()),
        ArchOpcode::X64I64x2SConvertI32x4Low => print_str(os, c"X64I64x2SConvertI32x4Low".as_ptr()),
        ArchOpcode::X64I64x2SConvertI32x4High => print_str(os, c"X64I64x2SConvertI32x4High".as_ptr()),
        ArchOpcode::X64I64x4SConvertI32x4 => print_str(os, c"X64I64x4SConvertI32x4".as_ptr()),
        ArchOpcode::X64I64x2UConvertI32x4Low => print_str(os, c"X64I64x2UConvertI32x4Low".as_ptr()),
        ArchOpcode::X64I64x2UConvertI32x4High => print_str(os, c"X64I64x2UConvertI32x4High".as_ptr()),
        ArchOpcode::X64I64x4UConvertI32x4 => print_str(os, c"X64I64x4UConvertI32x4".as_ptr()),
        ArchOpcode::X64I32x4SConvertF32x4 => print_str(os, c"X64I32x4SConvertF32x4".as_ptr()),
        ArchOpcode::X64I32x8SConvertF32x8 => print_str(os, c"X64I32x8SConvertF32x8".as_ptr()),
        ArchOpcode::X64I32x4SConvertI16x8Low => print_str(os, c"X64I32x4SConvertI16x8Low".as_ptr()),
        ArchOpcode::X64I32x4SConvertI16x8High => print_str(os, c"X64I32x4SConvertI16x8High".as_ptr()),
        ArchOpcode::X64I32x8SConvertI16x8 => print_str(os, c"X64I32x8SConvertI16x8".as_ptr()),
        ArchOpcode::X64IMinS => print_str(os, c"X64IMinS".as_ptr()),
        ArchOpcode::X64IMaxS => print_str(os, c"X64IMaxS".as_ptr()),
        ArchOpcode::X64I32x4UConvertF32x4 => print_str(os, c"X64I32x4UConvertF32x4".as_ptr()),
        ArchOpcode::X64I32x8UConvertF32x8 => print_str(os, c"X64I32x8UConvertF32x8".as_ptr()),
        ArchOpcode::X64I32x4UConvertI16x8Low => print_str(os, c"X64I32x4UConvertI16x8Low".as_ptr()),
        ArchOpcode::X64I32x4UConvertI16x8High => print_str(os, c"X64I32x4UConvertI16x8High".as_ptr()),
        ArchOpcode::X64I32x8UConvertI16x8 => print_str(os, c"X64I32x8UConvertI16x8".as_ptr()),
        ArchOpcode::X64IMinU => print_str(os, c"X64IMinU".as_ptr()),
        ArchOpcode::X64IMaxU => print_str(os, c"X64IMaxU".as_ptr()),
        ArchOpcode::X64IGtU => print_str(os, c"X64IGtU".as_ptr()),
        ArchOpcode::X64IGeU => print_str(os, c"X64IGeU".as_ptr()),
        ArchOpcode::X64I32x4DotI16x8S => print_str(os, c"X64I32x4DotI16x8S".as_ptr()),
        ArchOpcode::X64I32x8DotI16x16S => print_str(os, c"X64I32x8DotI16x16S".as_ptr()),
        ArchOpcode::X64I32x4DotI8x16I7x16AddS => print_str(os, c"X64I32x4DotI8x16I7x16AddS".as_ptr()),
        ArchOpcode::X64I32x4ExtMulLowI16x8S => print_str(os, c"X64I32x4ExtMulLowI16x8S".as_ptr()),
        ArchOpcode::X64I32x4ExtMulHighI16x8S => print_str(os, c"X64I32x4ExtMulHighI16x8S".as_ptr()),
        ArchOpcode::X64I32x4ExtMulLowI16x8U => print_str(os, c"X64I32x4ExtMulLowI16x8U".as_ptr()),
        ArchOpcode::X64I32x4ExtMulHighI16x8U => print_str(os, c"X64I32x4ExtMulHighI16x8U".as_ptr()),
        ArchOpcode::X64I32x4ExtAddPairwiseI16x8S => print_str(os, c"X64I32x4ExtAddPairwiseI16x8S".as_ptr()),
        ArchOpcode::X64I32x8ExtAddPairwiseI16x16S => print_str(os, c"X64I32x8ExtAddPairwiseI16x16S".as_ptr()),
        ArchOpcode::X64I32x4ExtAddPairwiseI16x8U => print_str(os, c"X64I32x4ExtAddPairwiseI16x8U".as_ptr()),
        ArchOpcode::X64I32x8ExtAddPairwiseI16x16U => print_str(os, c"X64I32x8ExtAddPairwiseI16x16U".as_ptr()),
        ArchOpcode::X64I32x4TruncSatF64x2SZero => print_str(os, c"X64I32x4TruncSatF64x2SZero".as_ptr()),
        ArchOpcode::X64I32x4TruncSatF64x2UZero => print_str(os, c"X64I32x4TruncSatF64x2UZero".as_ptr()),
        ArchOpcode::X64I32X4ShiftZeroExtendI8x16 => print_str(os, c"X64I32X4ShiftZeroExtendI8x16".as_ptr()),
        ArchOpcode::X64IExtractLaneS => print_str(os, c"X64IExtractLaneS".as_ptr()),
        ArchOpcode::X64I16x8SConvertI8x16Low => print_str(os, c"X64I16x8SConvertI8x16Low".as_ptr()),
        ArchOpcode::X64I16x8SConvertI8x16High => print_str(os, c"X64I16x8SConvertI8x16High".as_ptr()),
        ArchOpcode::X64I16x16SConvertI8x16 => print_str(os, c"X64I16x16SConvertI8x16".as_ptr()),
        ArchOpcode::X64I16x8SConvertI32x4 => print_str(os, c"X64I16x8SConvertI32x4".as_ptr()),
        ArchOpcode::X64I16x16SConvertI32x8 => print_str(os, c"X64I16x16SConvertI32x8".as_ptr()),
        ArchOpcode::X64IAddSatS => print_str(os, c"X64IAddSatS".as_ptr()),
        ArchOpcode::X64ISubSatS => print_str(os, c"X64ISubSatS".as_ptr()),
        ArchOpcode::X64I16x8UConvertI8x16Low => print_str(os, c"X64I16x8UConvertI8x16Low".as_ptr()),
        ArchOpcode::X64I16x8UConvertI8x16High => print_str(os, c"X64I16x8UConvertI8x16High".as_ptr()),
        ArchOpcode::X64I16x16UConvertI8x16 => print_str(os, c"X64I16x16UConvertI8x16".as_ptr()),
        ArchOpcode::X64I16x8UConvertI32x4 => print_str(os, c"X64I16x8UConvertI32x4".as_ptr()),
        ArchOpcode::X64I16x16UConvertI32x8 => print_str(os, c"X64I16x16UConvertI32x8".as_ptr()),
        ArchOpcode::X64IAddSatU => print_str(os, c"X64IAddSatU".as_ptr()),
        ArchOpcode::X64ISubSatU => print_str(os, c"X64ISubSatU".as_ptr()),
        ArchOpcode::X64IRoundingAverageU => print_str(os, c"X64IRoundingAverageU".as_ptr()),
        ArchOpcode::X64I16x8ExtMulLowI8x16S => print_str(os, c"X64I16x8ExtMulLowI8x16S".as_ptr()),
        ArchOpcode::X64I16x8ExtMulHighI8x16S => print_str(os, c"X64I16x8ExtMulHighI8x16S".as_ptr()),
        ArchOpcode::X64I16x8ExtMulLowI8x16U => print_str(os, c"X64I16x8ExtMulLowI8x16U".as_ptr()),
        ArchOpcode::X64I16x8ExtMulHighI8x16U => print_str(os, c"X64I16x8ExtMulHighI8x16U".as_ptr()),
        ArchOpcode::X64I16x8ExtAddPairwiseI8x16S => print_str(os, c"X64I16x8ExtAddPairwiseI8x16S".as_ptr()),
        ArchOpcode::X64I16x16ExtAddPairwiseI8x32S => print_str(os, c"X64I16x16ExtAddPairwiseI8x32S".as_ptr()),
        ArchOpcode::X64I16x8ExtAddPairwiseI8x16U => print_str(os, c"X64I16x8ExtAddPairwiseI8x16U".as_ptr()),
        ArchOpcode::X64I16x16ExtAddPairwiseI8x32U => print_str(os, c"X64I16x16ExtAddPairwiseI8x32U".as_ptr()),
        ArchOpcode::X64I16x8Q15MulRSatS => print_str(os, c"X64I16x8Q15MulRSatS".as_ptr()),
        ArchOpcode::X64I16x8RelaxedQ15MulRS => print_str(os, c"X64I16x8RelaxedQ15MulRS".as_ptr()),
        ArchOpcode::X64I16x8DotI8x16I7x16S => print_str(os, c"X64I16x8DotI8x16I7x16S".as_ptr()),
        ArchOpcode::X64I8x16SConvertI16x8 => print_str(os, c"X64I8x16SConvertI16x8".as_ptr()),
        ArchOpcode::X64I8x32SConvertI16x16 => print_str(os, c"X64I8x32SConvertI16x16".as_ptr()),
        ArchOpcode::X64I8x16UConvertI16x8 => print_str(os, c"X64I8x16UConvertI16x8".as_ptr()),
        ArchOpcode::X64I8x32UConvertI16x16 => print_str(os, c"X64I8x32UConvertI16x16".as_ptr()),
        ArchOpcode::X64S128Const => print_str(os, c"X64S128Const".as_ptr()),
        ArchOpcode::X64S256Const => print_str(os, c"X64S256Const".as_ptr()),
        ArchOpcode::X64SZero => print_str(os, c"X64SZero".as_ptr()),
        ArchOpcode::X64SAllOnes => print_str(os, c"X64SAllOnes".as_ptr()),
        ArchOpcode::X64SNot => print_str(os, c"X64SNot".as_ptr()),
        ArchOpcode::X64SAnd => print_str(os, c"X64SAnd".as_ptr()),
        ArchOpcode::X64SOr => print_str(os, c"X64SOr".as_ptr()),
        ArchOpcode::X64SXor => print_str(os, c"X64SXor".as_ptr()),
        ArchOpcode::X64SSelect => print_str(os, c"X64SSelect".as_ptr()),
        ArchOpcode::X64SAndNot => print_str(os, c"X64SAndNot".as_ptr()),
        ArchOpcode::X64I8x16Swizzle => print_str(os, c"X64I8x16Swizzle".as_ptr()),
        ArchOpcode::X64I8x16Shuffle => print_str(os, c"X64I8x16Shuffle".as_ptr()),
        ArchOpcode::X64Vpshufd => print_str(os, c"X64Vpshufd".as_ptr()),
        ArchOpcode::X64I8x16Popcnt => print_str(os, c"X64I8x16Popcnt".as_ptr()),
        ArchOpcode::X64Shufps => print_str(os, c"X64Shufps".as_ptr()),
        ArchOpcode::X64S32x4Rotate => print_str(os, c"X64S32x4Rotate".as_ptr()),
        ArchOpcode::X64S32x4Swizzle => print_str(os, c"X64S32x4Swizzle".as_ptr()),
        ArchOpcode::X64S32x4Shuffle => print_str(os, c"X64S32x4Shuffle".as_ptr()),
        ArchOpcode::X64S16x8Blend => print_str(os, c"X64S16x8Blend".as_ptr()),
        ArchOpcode::X64S16x8HalfShuffle1 => print_str(os, c"X64S16x8HalfShuffle1".as_ptr()),
        ArchOpcode::X64S16x8HalfShuffle2 => print_str(os, c"X64S16x8HalfShuffle2".as_ptr()),
        ArchOpcode::X64S8x16Alignr => print_str(os, c"X64S8x16Alignr".as_ptr()),
        ArchOpcode::X64S16x8Dup => print_str(os, c"X64S16x8Dup".as_ptr()),
        ArchOpcode::X64S8x16Dup => print_str(os, c"X64S8x16Dup".as_ptr()),
        ArchOpcode::X64S16x8UnzipHigh => print_str(os, c"X64S16x8UnzipHigh".as_ptr()),
        ArchOpcode::X64S16x8UnzipLow => print_str(os, c"X64S16x8UnzipLow".as_ptr()),
        ArchOpcode::X64S8x16UnzipHigh => print_str(os, c"X64S8x16UnzipHigh".as_ptr()),
        ArchOpcode::X64S8x16UnzipLow => print_str(os, c"X64S8x16UnzipLow".as_ptr()),
        ArchOpcode::X64S64x2UnpackHigh => print_str(os, c"X64S64x2UnpackHigh".as_ptr()),
        ArchOpcode::X64S32x4UnpackHigh => print_str(os, c"X64S32x4UnpackHigh".as_ptr()),
        ArchOpcode::X64S16x8UnpackHigh => print_str(os, c"X64S16x8UnpackHigh".as_ptr()),
        ArchOpcode::X64S8x16UnpackHigh => print_str(os, c"X64S8x16UnpackHigh".as_ptr()),
        ArchOpcode::X64S32x8UnpackHigh => print_str(os, c"X64S32x8UnpackHigh".as_ptr()),
        ArchOpcode::X64S64x2UnpackLow => print_str(os, c"X64S64x2UnpackLow".as_ptr()),
        ArchOpcode::X64S32x4UnpackLow => print_str(os, c"X64S32x4UnpackLow".as_ptr()),
        ArchOpcode::X64S16x8UnpackLow => print_str(os, c"X64S16x8UnpackLow".as_ptr()),
        ArchOpcode::X64S8x16UnpackLow => print_str(os, c"X64S8x16UnpackLow".as_ptr()),
        ArchOpcode::X64S32x8UnpackLow => print_str(os, c"X64S32x8UnpackLow".as_ptr()),
        ArchOpcode::X64S8x16TransposeLow => print_str(os, c"X64S8x16TransposeLow".as_ptr()),
        ArchOpcode::X64S8x16TransposeHigh => print_str(os, c"X64S8x16TransposeHigh".as_ptr()),
        ArchOpcode::X64S8x8Reverse => print_str(os, c"X64S8x8Reverse".as_ptr()),
        ArchOpcode::X64S8x4Reverse => print_str(os, c"X64S8x4Reverse".as_ptr()),
        ArchOpcode::X64S8x2Reverse => print_str(os, c"X64S8x2Reverse".as_ptr()),
        ArchOpcode::X64V128AnyTrue => print_str(os, c"X64V128AnyTrue".as_ptr()),
        ArchOpcode::X64IAllTrue => print_str(os, c"X64IAllTrue".as_ptr()),
        ArchOpcode::X64Blendvpd => print_str(os, c"X64Blendvpd".as_ptr()),
        ArchOpcode::X64Blendvps => print_str(os, c"X64Blendvps".as_ptr()),
        ArchOpcode::X64Pblendvb => print_str(os, c"X64Pblendvb".as_ptr()),
        ArchOpcode::X64I64x4ExtMulI32x4S => print_str(os, c"X64I64x4ExtMulI32x4S".as_ptr()),
        ArchOpcode::X64I64x4ExtMulI32x4U => print_str(os, c"X64I64x4ExtMulI32x4U".as_ptr()),
        ArchOpcode::X64I32x8ExtMulI16x8S => print_str(os, c"X64I32x8ExtMulI16x8S".as_ptr()),
        ArchOpcode::X64I32x8ExtMulI16x8U => print_str(os, c"X64I32x8ExtMulI16x8U".as_ptr()),
        ArchOpcode::X64I16x16ExtMulI8x16S => print_str(os, c"X64I16x16ExtMulI8x16S".as_ptr()),
        ArchOpcode::X64I16x16ExtMulI8x16U => print_str(os, c"X64I16x16ExtMulI8x16U".as_ptr()),
        ArchOpcode::X64TraceInstruction => print_str(os, c"X64TraceInstruction".as_ptr()),
        ArchOpcode::X64F32x8Pmin => print_str(os, c"X64F32x8Pmin".as_ptr()),
        ArchOpcode::X64F32x8Pmax => print_str(os, c"X64F32x8Pmax".as_ptr()),
        ArchOpcode::X64F64x4Pmin => print_str(os, c"X64F64x4Pmin".as_ptr()),
        ArchOpcode::X64F64x4Pmax => print_str(os, c"X64F64x4Pmax".as_ptr()),
        ArchOpcode::X64ExtractF128 => print_str(os, c"X64ExtractF128".as_ptr()),
        ArchOpcode::X64F32x8Qfma => print_str(os, c"X64F32x8Qfma".as_ptr()),
        ArchOpcode::X64F32x8Qfms => print_str(os, c"X64F32x8Qfms".as_ptr()),
        ArchOpcode::X64F64x4Qfma => print_str(os, c"X64F64x4Qfma".as_ptr()),
        ArchOpcode::X64F64x4Qfms => print_str(os, c"X64F64x4Qfms".as_ptr()),
        ArchOpcode::X64InsertI128 => print_str(os, c"X64InsertI128".as_ptr()),
        ArchOpcode::X64I32x8DotI8x32I7x32AddS => print_str(os, c"X64I32x8DotI8x32I7x32AddS".as_ptr()),
        ArchOpcode::X64I16x16DotI8x32I7x32S => print_str(os, c"X64I16x16DotI8x32I7x32S".as_ptr()),
        ArchOpcode::X64F32x8Round => print_str(os, c"X64F32x8Round".as_ptr()),
    }
}

impl PrintOpcode<*const ArchOpcode> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, ao: *const ArchOpcode) -> Self { print_arch_opcode(os, ao) }
}

pub unsafe fn print_addressing_mode(os: *mut basic_ostream, am: *const AddressingMode) -> *mut basic_ostream {
    match *am {
        AddressingMode::Mode_None => os,
        AddressingMode::Mode_MR => print_str(os, c"MR".as_ptr()),
        AddressingMode::Mode_MRI => print_str(os, c"MRI".as_ptr()),
        AddressingMode::Mode_MR1 => print_str(os, c"MR1".as_ptr()),
        AddressingMode::Mode_MR2 => print_str(os, c"MR2".as_ptr()),
        AddressingMode::Mode_MR4 => print_str(os, c"MR4".as_ptr()),
        AddressingMode::Mode_MR8 => print_str(os, c"MR8".as_ptr()),
        AddressingMode::Mode_MR1I => print_str(os, c"MR1I".as_ptr()),
        AddressingMode::Mode_MR2I => print_str(os, c"MR2I".as_ptr()),
        AddressingMode::Mode_MR4I => print_str(os, c"MR4I".as_ptr()),
        AddressingMode::Mode_MR8I => print_str(os, c"MR8I".as_ptr()),
        AddressingMode::Mode_M1 => print_str(os, c"M1".as_ptr()),
        AddressingMode::Mode_M2 => print_str(os, c"M2".as_ptr()),
        AddressingMode::Mode_M4 => print_str(os, c"M4".as_ptr()),
        AddressingMode::Mode_M8 => print_str(os, c"M8".as_ptr()),
        AddressingMode::Mode_M1I => print_str(os, c"M1I".as_ptr()),
        AddressingMode::Mode_M2I => print_str(os, c"M2I".as_ptr()),
        AddressingMode::Mode_M4I => print_str(os, c"M4I".as_ptr()),
        AddressingMode::Mode_M8I => print_str(os, c"M8I".as_ptr()),
        AddressingMode::Mode_Root => print_str(os, c"Root".as_ptr()),
        AddressingMode::Mode_MCR => print_str(os, c"MCR".as_ptr()),
        AddressingMode::Mode_MCRI => print_str(os, c"MCRI".as_ptr()),
    }
}

impl PrintOpcode<*const AddressingMode> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, am: *const AddressingMode) -> Self { print_addressing_mode(os, am) }
}

pub unsafe fn print_flags_mode(os: *mut basic_ostream, fm: *const FlagsMode) -> *mut basic_ostream {
    match *fm {
        FlagsMode::Flags_none => os,
        FlagsMode::Flags_branch => print_str(os, c"branch".as_ptr()),
        FlagsMode::Flags_deoptimize => print_str(os, c"deoptimize".as_ptr()),
        FlagsMode::Flags_set => print_str(os, c"set".as_ptr()),
        FlagsMode::Flags_trap => print_str(os, c"trap".as_ptr()),
        FlagsMode::Flags_select => print_str(os, c"select".as_ptr()),
        FlagsMode::Flags_conditional_trap => print_str(os, c"conditional trap".as_ptr()),
        FlagsMode::Flags_conditional_branch => print_str(os, c"conditional branch".as_ptr()),
    }
}

impl PrintOpcode<*const FlagsMode> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, fm: *const FlagsMode) -> Self { print_flags_mode(os, fm) }
}

pub unsafe fn print_flags_condition(os: *mut basic_ostream, fc: *const FlagsCondition) -> *mut basic_ostream {
    match *fc {
        FlagsCondition::Equal => print_str(os, c"equal".as_ptr()),
        FlagsCondition::NotEqual => print_str(os, c"not equal".as_ptr()),
        FlagsCondition::SignedLessThan => print_str(os, c"signed less than".as_ptr()),
        FlagsCondition::SignedGreaterThanOrEqual => print_str(os, c"signed greater than or equal".as_ptr()),
        FlagsCondition::SignedLessThanOrEqual => print_str(os, c"signed less than or equal".as_ptr()),
        FlagsCondition::SignedGreaterThan => print_str(os, c"signed greater than".as_ptr()),
        FlagsCondition::UnsignedLessThan => print_str(os, c"unsigned less than".as_ptr()),
        FlagsCondition::UnsignedGreaterThanOrEqual => print_str(os, c"unsigned greater than or equal".as_ptr()),
        FlagsCondition::UnsignedLessThanOrEqual => print_str(os, c"unsigned less than or equal".as_ptr()),
        FlagsCondition::UnsignedGreaterThan => print_str(os, c"unsigned greater than".as_ptr()),
        FlagsCondition::FloatLessThanOrUnordered => print_str(os, c"less than or unordered (FP)".as_ptr()),
        FlagsCondition::FloatGreaterThanOrEqual => print_str(os, c"greater than or equal (FP)".as_ptr()),
        FlagsCondition::FloatLessThanOrEqual => print_str(os, c"less than or equal (FP)".as_ptr()),
        FlagsCondition::FloatGreaterThanOrUnordered => print_str(os, c"greater than or unordered (FP)".as_ptr()),
        FlagsCondition::FloatLessThan => print_str(os, c"less than (FP)".as_ptr()),
        FlagsCondition::FloatGreaterThanOrEqualOrUnordered => {
            print_str(os, c"greater than, equal or unordered (FP)".as_ptr())
        }
        FlagsCondition::FloatLessThanOrEqualOrUnordered => {
            print_str(os, c"less than, equal or unordered (FP)".as_ptr())
        }
        FlagsCondition::FloatGreaterThan => print_str(os, c"greater than (FP)".as_ptr()),
        FlagsCondition::UnorderedEqual => print_str(os, c"unordered equal".as_ptr()),
        FlagsCondition::UnorderedNotEqual => print_str(os, c"unordered not equal".as_ptr()),
        FlagsCondition::Overflow => print_str(os, c"overflow".as_ptr()),
        FlagsCondition::NotOverflow => print_str(os, c"not overflow".as_ptr()),
        FlagsCondition::PositiveOrZero => print_str(os, c"positive or zero".as_ptr()),
        FlagsCondition::Negative => print_str(os, c"negative".as_ptr()),
        FlagsCondition::IsNaN => print_str(os, c"is nan".as_ptr()),
        FlagsCondition::IsNotNaN => print_str(os, c"is not nan".as_ptr()),
    }
}

impl PrintOpcode<*const FlagsCondition> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, fc: *const FlagsCondition) -> Self { print_flags_condition(os, fc) }
}

pub unsafe fn print_instruction(os: *mut basic_ostream, instr: *const Instruction) -> *mut basic_ostream {
    print_str(os, c"gap ".as_ptr());
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        print_str(os, c"(".as_ptr());
        if !(*Instruction::parallel_moves(instr).offset(i as isize)).is_null() {
            print_parallel_move(os, *Instruction::parallel_moves(instr).offset(i as isize));
        }
        print_str(os, c") ".as_ptr());
        i += 1;
    }
    print_str(os, c"\n          ".as_ptr());
    if Instruction::output_count(instr) == 1 {
        print_str(print_instruction_operand(os, Instruction::output_at(instr, 0)), c" = ".as_ptr());
    } else if Instruction::output_count(instr) > 1 {
        print_instruction_operand(print_str(os, c"(".as_ptr()), Instruction::output_at(instr, 0));
        let mut i: usize = 1;
        while i < Instruction::output_count(instr) {
            print_instruction_operand(print_str(os, c", ".as_ptr()), Instruction::output_at(instr, i));
            i += 1;
        }
        print_str(os, c") = ".as_ptr());
    }
    print_arch_opcode(os, &BitFieldArchOpcode::decode_arch_opcode(Instruction::opcode(instr)));
    let am = BitFieldAddressingMode::decode_addressing_mode(Instruction::opcode(instr));
    if !matches!(am, AddressingMode::Mode_None) {
        print_addressing_mode(
            print_str(os, c" : ".as_ptr()),
            &BitFieldAddressingMode::decode_addressing_mode(Instruction::opcode(instr)),
        );
    }
    let fm = BitFieldFlagsMode::decode_flags_mode(Instruction::opcode(instr));
    if !matches!(fm, FlagsMode::Flags_none) {
        print_flags_condition(
            print_str(print_flags_mode(print_str(os, c" && ".as_ptr()), &raw const fm), c" if ".as_ptr()),
            &BitFieldFlagsCondition::decode_flags_condition(Instruction::opcode(instr)),
        );
    }
    let mut i: usize = 0;
    while i < Instruction::input_count(instr) {
        print_instruction_operand(print_str(os, c" ".as_ptr()), Instruction::input_at(instr, i));
        i += 1;
    }
    os
}

impl PrintOpcode<*const Instruction> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, instr: *const Instruction) -> Self { print_instruction(os, instr) }
}

impl Constant {
    pub unsafe fn construct(this: *mut Self, v: i32) {
        (*this).type_ = ConstantType::Int32;
        (*this).rmode = RelocInfoMode::NO_INFO;
        (*this).value = v as isize;
    }

    pub unsafe fn construct_from_relocatable_ptr_constant_info(this: *mut Self, info: RelocatablePtrConstantInfo) {
        (*this).rmode = RelocInfoMode::NO_INFO;
        if matches!(info.type_(), RelocatablePtrConstantInfoType::Int32) {
            (*this).type_ = ConstantType::Int32;
        } else if matches!(info.type_(), RelocatablePtrConstantInfoType::Int64) {
            (*this).type_ = ConstantType::Int64;
        } else {
            unreachable!();
        }
        (*this).value = info.value();
        (*this).rmode = info.rmode();
    }

    pub unsafe fn to_heap_object(this: *const Self) -> Handle<HeapObject> {
        let value = Handle::<HeapObject>::with_location((*this).value as usize as *mut usize);
        value
    }

    pub unsafe fn to_code(this: *const Self) -> Handle<Code> {
        let value = Handle::<Code>::with_location((*this).value as usize as *mut usize);
        value
    }
}

pub unsafe fn print_constant(os: *mut basic_ostream, constant: *const Constant) -> *mut basic_ostream {
    match (*constant).type_() {
        ConstantType::Int32 => basic_ostream::shl_i32(os, (*constant).to_int32()),
        ConstantType::Int64 => print_str(basic_ostream::shl_isize(os, (*constant).to_int64()), c"l".as_ptr()),
        ConstantType::Float32 => print_str(basic_ostream::shl_f32(os, (*constant).to_float32()), c"f".as_ptr()),
        ConstantType::Float64 => basic_ostream::shl_f64(os, Constant::to_float64(constant).value()),
        ConstantType::ExternalReference => print_external_reference(os, (*constant).to_external_reference()),
        // Fall through.
        ConstantType::HeapObject | ConstantType::CompressedHeapObject => print_brief(
            os,
            &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                Constant::to_heap_object(constant).deref_heap_object().base,
            ),
        ),
        ConstantType::RpoNumber => {
            basic_ostream::shl_i32(print_str(os, c"RPO".as_ptr()), (*constant).to_rpo_number().to_int())
        }
    }
}

impl PhiInstruction {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone, virtual_register: i32, input_count: usize) {
        (*this).virtual_register = virtual_register;
        (*this).output = UnallocatedOperand::with_policy(ExtendedPolicy::NONE, virtual_register).base;
        (*this).operands =
            ZoneVector::<i32>::with_size_and_def(input_count, InstructionOperand::INVALID_VIRTUAL_REGISTER, zone);
    }

    pub unsafe fn set_input(this: *mut Self, offset: usize, virtual_register: i32) {
        *ZoneVector::<i32>::index(&raw mut (*this).operands, offset) = virtual_register;
    }

    pub unsafe fn rename_input(this: *mut Self, offset: usize, virtual_register: i32) {
        *ZoneVector::<i32>::index(&raw mut (*this).operands, offset) = virtual_register;
    }
}

impl InstructionBlock {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        rpo_number: RpoNumber,
        loop_header: RpoNumber,
        loop_end: RpoNumber,
        dominator: RpoNumber,
        deferred: bool,
        handler: bool,
    ) {
        (*this).successors = ZoneVector::<RpoNumber>::new(zone);
        (*this).predecessors = ZoneVector::<RpoNumber>::new(zone);
        (*this).phis = ZoneVector::<*mut PhiInstruction>::new(zone);
        (*this).ao_number = RpoNumber::invalid();
        (*this).rpo_number = rpo_number;
        (*this).loop_header = loop_header;
        (*this).loop_end = loop_end;
        (*this).pgo_execution_count = 0;
        (*this).dominator = dominator;
        (*this).code_end = -1;
        (*this).bits_132 = 0;
        (*this).set_deferred(deferred);
        (*this).set_handler(handler);
        (*this).set_needs_frame(!(*V8_FLAGS.p()).turbo_elide_frames.to_bool());
        (*this).set_must_construct_frame(false);
        (*this).bits_133 = 0;
    }

    pub unsafe fn predecessor_index_of(this: *const Self, rpo_number: RpoNumber) -> usize {
        let mut j: usize = 0;
        let mut i = ZoneVector::<RpoNumber>::begin_const(&raw const (*this).predecessors);
        while i != ZoneVector::<RpoNumber>::end_const(&raw const (*this).predecessors) {
            if (*i).eq(rpo_number) {
                break;
            }
            i = i.add(1);
            j = j.wrapping_add(1);
        }
        j
    }
}

pub unsafe fn get_rpo(block: *const BasicBlock) -> RpoNumber {
    if block.is_null() {
        return RpoNumber::invalid();
    }
    RpoNumber::from_int(BasicBlock::rpo_number(block))
}

pub unsafe fn get_rpo_block(block: *const Block) -> RpoNumber {
    if block.is_null() {
        return RpoNumber::invalid();
    }
    RpoNumber::from_int(Block::index(block).id() as i32)
}

pub unsafe fn get_loop_end_rpo(block: *const BasicBlock) -> RpoNumber {
    if !BasicBlock::is_loop_header(block) {
        return RpoNumber::invalid();
    }
    RpoNumber::from_int(BasicBlock::rpo_number(BasicBlock::loop_end(block)))
}

pub unsafe fn get_loop_end_rpo_block(block: *const Block) -> RpoNumber {
    if !Block::is_loop(block) {
        return RpoNumber::invalid();
    }
    // In Turbofan, the `block->loop_end()` refers to the first after (outside)
    // the loop. In the relevant use cases, we retrieve the backedge block by
    // subtracting one from the rpo_number, so for Turboshaft we "fake" this by
    // adding 1 to the backedge block's rpo_number.
    RpoNumber::from_int(get_rpo_block(Block::last_predecessor(block)).to_int().wrapping_add(1))
}

pub unsafe fn instruction_block_for(zone: *mut Zone, block: *const BasicBlock) -> *mut InstructionBlock {
    let is_handler = !BasicBlock::empty(block)
        && matches!(Node::opcode(*BasicBlock::front_const(block)), IrOpcodeValue::IfException);
    let instr_block = Zone::make_instruction_block(
        zone,
        zone,
        get_rpo(block),
        get_rpo(BasicBlock::loop_header(block)),
        get_loop_end_rpo(block),
        get_rpo(BasicBlock::dominator(block)),
        BasicBlock::deferred(block),
        is_handler,
    );
    // Map successors and predecessors
    ZoneVector::<RpoNumber>::reserve(InstructionBlock::successors(instr_block), BasicBlock::successor_count(block));
    let range = BasicBlock::successors_const(block);
    for successor in
        rt::values(ZoneVector::<*mut BasicBlock>::begin_const(range), ZoneVector::<*mut BasicBlock>::end_const(range))
    {
        ZoneVector::<RpoNumber>::push_back_move(InstructionBlock::successors(instr_block), &mut get_rpo(successor));
    }
    ZoneVector::<RpoNumber>::reserve(InstructionBlock::predecessors(instr_block), BasicBlock::predecessor_count(block));
    let range_2 = BasicBlock::predecessors_const(block);
    for predecessor in rt::values(
        ZoneVector::<*mut BasicBlock>::begin_const(range_2),
        ZoneVector::<*mut BasicBlock>::end_const(range_2),
    ) {
        ZoneVector::<RpoNumber>::push_back_move(InstructionBlock::predecessors(instr_block), &mut get_rpo(predecessor));
    }
    instr_block
}

pub unsafe fn instruction_block_for_graph(
    zone: *mut Zone,
    graph: *const Graph,
    block: *const Block,
    loop_header: *const Block,
) -> *mut InstructionBlock {
    let is_handler =
        Operation::is::<{ OperationT::<CatchBlockBeginOp>::OPCODE as u8 }>(Block::first_operation(block, graph));
    let deferred = Block::get_custom_data(block, CustomDataKind::DeferredInSchedule) != 0;
    let instr_block = Zone::make_instruction_block(
        zone,
        zone,
        get_rpo_block(block),
        get_rpo_block(loop_header),
        get_loop_end_rpo_block(block),
        get_rpo_block(RandomAccessStackDominatorNode::get_dominator(block as *const RandomAccessStackDominatorNode)),
        deferred,
        is_handler,
    );
    // Map successors and predecessors.
    let mut succs = rt::room!(SmallVector<*mut Block, 4>);
    successor_blocks(&raw mut succs, Block::last_operation(block, graph));
    let _succs = rt::guard(&raw mut succs);
    ZoneVector::<RpoNumber>::reserve(
        InstructionBlock::successors(instr_block),
        <SmallVector<*mut Block, 4>>::size(&raw const succs),
    );
    for at_1 in
        rt::each(<SmallVector<*mut Block, 4>>::begin(&raw mut succs), <SmallVector<*mut Block, 4>>::end(&raw mut succs))
    {
        let successor = *at_1 as *const Block;
        ZoneVector::<RpoNumber>::push_back_move(
            InstructionBlock::successors(instr_block),
            &mut get_rpo_block(successor),
        );
    }
    ZoneVector::<RpoNumber>::reserve(
        InstructionBlock::predecessors(instr_block),
        Block::predecessor_count(block) as usize,
    );
    let mut predecessor = Block::last_predecessor(block) as *const Block;
    while !predecessor.is_null() {
        ZoneVector::<RpoNumber>::push_back_move(
            InstructionBlock::predecessors(instr_block),
            &mut get_rpo_block(predecessor),
        );
        predecessor = Block::neighboring_predecessor(predecessor);
    }
    reverse::<*mut RpoNumber, 0>(
        ZoneVector::<RpoNumber>::begin(InstructionBlock::predecessors(instr_block)),
        ZoneVector::<RpoNumber>::end(InstructionBlock::predecessors(instr_block)),
    );
    InstructionBlock::set_pgo_execution_count(instr_block, Block::pgo_execution_count(block));
    instr_block
}

pub unsafe fn print_printable_instruction_block(
    os: *mut basic_ostream,
    printable_block: *const PrintableInstructionBlock,
) -> *mut basic_ostream {
    let block = (*printable_block).block;
    let code = (*printable_block).code;
    print_rpo_number(print_str(os, c"B".as_ptr()), &InstructionBlock::rpo_number(block));
    if InstructionBlock::ao_number(block).is_valid() {
        print_rpo_number(print_str(os, c": AO#".as_ptr()), &InstructionBlock::ao_number(block));
    } else {
        print_str(os, c": AO#?".as_ptr());
    }
    if InstructionBlock::is_deferred(block) {
        print_str(os, c" (deferred)".as_ptr());
    }
    if !InstructionBlock::needs_frame(block) {
        print_str(os, c" (no frame)".as_ptr());
    }
    if InstructionBlock::must_construct_frame(block) {
        print_str(os, c" (construct frame)".as_ptr());
    }
    if InstructionBlock::must_deconstruct_frame(block) {
        print_str(os, c" (deconstruct frame)".as_ptr());
    }
    if InstructionBlock::is_loop_header(block) {
        print_str(
            print_rpo_number(
                print_str(
                    print_rpo_number(print_str(os, c" loop blocks: [".as_ptr()), &InstructionBlock::rpo_number(block)),
                    c", ".as_ptr(),
                ),
                &InstructionBlock::loop_end(block),
            ),
            c")".as_ptr(),
        );
    }
    print_str(
        basic_ostream::shl(
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(os, c"  instructions: [".as_ptr()),
                            InstructionBlock::code_start(block),
                        ),
                        c", ".as_ptr(),
                    ),
                    InstructionBlock::code_end(block),
                ),
                c")".as_ptr(),
            ),
            Some(endl),
        ),
        c" predecessors:".as_ptr(),
    );
    let range = InstructionBlock::predecessors_const(block);
    for pred in rt::values(ZoneVector::<RpoNumber>::begin_const(range), ZoneVector::<RpoNumber>::end_const(range)) {
        basic_ostream::shl_i32(print_str(os, c" B".as_ptr()), pred.to_int());
    }
    basic_ostream::shl(os, Some(endl));
    let range_2 = InstructionBlock::phis(block);
    for at_2 in rt::each(
        ZoneVector::<*mut PhiInstruction>::begin_const(range_2),
        ZoneVector::<*mut PhiInstruction>::end_const(range_2),
    ) {
        let phi = *at_2 as *const PhiInstruction;
        print_str(
            print_instruction_operand(print_str(os, c"     phi: ".as_ptr()), PhiInstruction::output(phi)),
            c" =".as_ptr(),
        );
        let range_3 = PhiInstruction::operands(phi);
        for input in rt::values(ZoneVector::<i32>::begin_const(range_3), ZoneVector::<i32>::end_const(range_3)) {
            basic_ostream::shl_i32(print_str(os, c" v".as_ptr()), input);
        }
        basic_ostream::shl(os, Some(endl));
    }
    let mut j = InstructionBlock::first_instruction_index(block);
    while j <= InstructionBlock::last_instruction_index(block) {
        basic_ostream::shl(
            print_instruction(
                print_str(
                    basic_ostream::shl_i32(print___iom_t6(print_str(os, c"   ".as_ptr()), setw(5)), j),
                    c": ".as_ptr(),
                ),
                InstructionSequence::instruction_at(code, j),
            ),
            Some(endl),
        );
        j = j.wrapping_add(1);
    }
    print_str(os, c" successors:".as_ptr());
    let range_3 = InstructionBlock::successors_const(block);
    for succ in rt::values(ZoneVector::<RpoNumber>::begin_const(range_3), ZoneVector::<RpoNumber>::end_const(range_3)) {
        basic_ostream::shl_i32(print_str(os, c" B".as_ptr()), succ.to_int());
    }
    basic_ostream::shl(os, Some(endl));
    os
}

impl PrintOpcode<*const PrintableInstructionBlock> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, printable_block: *const PrintableInstructionBlock) -> Self {
        print_printable_instruction_block(os, printable_block)
    }
}

impl InstructionSequence {
    pub unsafe fn instruction_blocks_for(
        zone: *mut Zone,
        schedule: *const Schedule,
    ) -> *mut ZoneVector<*mut InstructionBlock> {
        let blocks = Zone::allocate_array::<ZoneVector<*mut InstructionBlock>>(zone, 1);
        rt::new_at(
            blocks,
            ZoneVector::<*mut InstructionBlock>::with_size_and_def(
                ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order_const(schedule)) as i32 as usize,
                std::ptr::null_mut::<InstructionBlock>(),
                zone,
            ),
        );
        let mut rpo_number: usize = 0;
        let mut it = ZoneVector::<*mut BasicBlock>::begin_const(Schedule::rpo_order_const(schedule));
        while it != ZoneVector::<*mut BasicBlock>::end_const(Schedule::rpo_order_const(schedule)) {
            *ZoneVector::<*mut InstructionBlock>::index(blocks, rpo_number) = instruction_block_for(zone, *it);
            it = it.add(1);
            rpo_number = rpo_number.wrapping_add(1);
        }
        blocks
    }

    pub unsafe fn instruction_blocks_for_graph(
        zone: *mut Zone,
        graph: *const Graph,
    ) -> *mut ZoneVector<*mut InstructionBlock> {
        let blocks = Zone::allocate_array::<ZoneVector<*mut InstructionBlock>>(zone, 1);
        rt::new_at(
            blocks,
            ZoneVector::<*mut InstructionBlock>::with_size_and_def(
                Graph::block_count(graph) as i32 as usize,
                std::ptr::null_mut::<InstructionBlock>(),
                zone,
            ),
        );
        let mut rpo_number: usize = 0;
        // TODO(dmercadier): currently, the LoopFinder is just used to compute loop
        // headers. Since it's somewhat expensive to compute this, we should also use
        // the LoopFinder to compute the special RPO (we would only need to run the
        // LoopFinder once to compute both the special RPO and the loop headers).
        rt::object!(loop_finder = LoopFinder::construct(zone, graph, EnumSet::<ConfigFlags, i8>::new_2()));
        let range = Graph::blocks_const(graph);
        let mut begin = range.begin();
        let end = range.end();
        while !begin.eq(end) {
            let block = begin.deref();
            *ZoneVector::<*mut InstructionBlock>::index(blocks, rpo_number) =
                instruction_block_for_graph(zone, graph, block, LoopFinder::get_loop_header(loop_finder, block));
            rpo_number = rpo_number.wrapping_add(1);
            DerefPtrIterator::<*const Block>::inc(&raw mut begin);
        }
        blocks
    }

    pub unsafe fn validate_edge_split_form(this: *const Self) {
        // Validate blocks are in edge-split form: no block with multiple successors
        // has an edge to a block (== a successor) with more than one predecessors.
        let range = Self::instruction_blocks(this);
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if InstructionBlock::successor_count(block) > 1 {
                let range_2 = InstructionBlock::successors_const(block);
                for successor_id in
                    rt::each(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
                {
                    let successor = Self::instruction_block_at_const(this, *successor_id);
                    // Expect precisely one predecessor: "block".
                    check!(
                        InstructionBlock::predecessor_count(successor) == 1
                            && (*ZoneVector::<RpoNumber>::index_const(
                                InstructionBlock::predecessors_const(successor),
                                0
                            ))
                            .eq(InstructionBlock::rpo_number(block)),
                        c"successor->PredecessorCount() == 1 && successor->predecessors()[0] == block->rpo_number()"
                    );
                }
            }
        }
    }

    pub unsafe fn validate_deferred_block_exit_paths(this: *const Self) {
        // A deferred block with more than one successor must have all its successors
        // deferred.
        let range = Self::instruction_blocks(this);
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if !InstructionBlock::is_deferred(block) || InstructionBlock::successor_count(block) <= 1 {
                continue;
            }
            let range_2 = InstructionBlock::successors_const(block);
            for successor_id in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
            {
                check!(
                    InstructionBlock::is_deferred(Self::instruction_block_at_const(this, successor_id)),
                    c"InstructionBlockAt(successor_id)->IsDeferred()"
                );
            }
        }
    }

    pub unsafe fn validate_deferred_block_entry_paths(this: *const Self) {
        // If a deferred block has multiple predecessors, they have to
        // all be deferred. Otherwise, we can run into a situation where a range
        // that spills only in deferred blocks inserts its spill in the block, but
        // other ranges need moves inserted by resolve_control_flow in the predecessors,
        // which may clobber the register of this range.
        let range = Self::instruction_blocks(this);
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range),
            ZoneVector::<*mut InstructionBlock>::end_const(range),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if !InstructionBlock::is_deferred(block) || InstructionBlock::predecessor_count(block) <= 1 {
                continue;
            }
            let range_2 = InstructionBlock::predecessors_const(block);
            for predecessor_id in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
            {
                check!(
                    InstructionBlock::is_deferred(Self::instruction_block_at_const(this, predecessor_id)),
                    c"InstructionBlockAt(predecessor_id)->IsDeferred()"
                );
            }
        }
    }

    pub unsafe fn validate_ssa(this: *const Self) {
        // TODO(mtrofin): We could use a local zone here instead.
        rt::local!(
            definitions = BitVector::construct_with_length(Self::virtual_register_count(this), Self::zone(this))
        );
        for at_1 in rt::each(Self::begin(this), Self::end(this)) {
            let instruction = *at_1 as *const Instruction;
            let mut i: usize = 0;
            while i < Instruction::output_count(instruction) {
                let output = Instruction::output_at(instruction, i);
                let vreg: i32 = if (*output).is_constant() {
                    (*ConstantOperand::cast_2(output)).virtual_register()
                } else {
                    (*UnallocatedOperand::cast_2(output)).virtual_register()
                };
                check!(!BitVector::contains(definitions, vreg), c"!definitions.Contains(vreg)");
                BitVector::add(definitions, vreg);
                i += 1;
            }
        }
    }

    /// Puts the deferred blocks last and may rotate loops.
    pub unsafe fn compute_assembly_order(this: *mut Self) {
        let mut ao: i32 = 0;
        let invalid = RpoNumber::invalid();
        (*this).ao_blocks = Zone::allocate_array::<ZoneVector<*mut InstructionBlock>>(Self::zone(this), 1);
        rt::new_at((*this).ao_blocks, ZoneVector::<*mut InstructionBlock>::new(Self::zone(this)));
        ZoneVector::<*mut InstructionBlock>::reserve(
            (*this).ao_blocks,
            ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks),
        );
        // Place non-deferred blocks.
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin((*this).instruction_blocks),
            ZoneVector::<*mut InstructionBlock>::end((*this).instruction_blocks),
        ) {
            if InstructionBlock::is_deferred(block) {
                // skip deferred blocks.
                continue;
            }
            if InstructionBlock::ao_number(block).ne(invalid) {
                // loop rotated.
                continue;
            }
            if InstructionBlock::is_loop_header(block) {
                let mut header_align = true;
                if (*V8_FLAGS.p()).turbo_loop_rotation.to_bool() {
                    // Perform loop rotation for non-deferred loops.
                    let loop_end = *ZoneVector::<*mut InstructionBlock>::at(
                        (*this).instruction_blocks,
                        InstructionBlock::loop_end(block).to_size().wrapping_sub(1),
                    );
                    // Ignore deferred loop ends
                    // ends with goto
                    // not a degenerate infinite loop
                    if !InstructionBlock::is_deferred(loop_end)
                        && InstructionBlock::successor_count(loop_end) == 1
                        && loop_end != block
                    {
                        // If the last block has an unconditional jump back to the header,
                        // then move it to be in front of the header in the assembly order.
                        InstructionBlock::set_ao_number(loop_end, RpoNumber::from_int(ao));
                        ao = ao.wrapping_add(1);
                        ZoneVector::<*mut InstructionBlock>::push_back((*this).ao_blocks, &raw const loop_end);
                        // This block will be the new machine-level loop header, so align
                        // this block instead of the loop header block.
                        InstructionBlock::set_align_loop_headers(loop_end, true);
                        header_align = false;
                    }
                }
                InstructionBlock::set_align_loop_headers(block, header_align);
            }
            if InstructionBlock::loop_header(block).is_valid() {
                if InstructionBlock::is_table_switch_target(block) {
                    InstructionBlock::set_align_switch_targets(block, true);
                } else {
                    // If this block has no fallthrough predecessors then it can only be
                    // accessed via a jump.
                    let mut ao_pred_block =
                        InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::back((*this).ao_blocks));
                    if none_of(
                        ZoneVector::<RpoNumber>::begin(InstructionBlock::predecessors(block)),
                        ZoneVector::<RpoNumber>::end(InstructionBlock::predecessors(block)),
                        ComputeAssemblyOrderClosure { ao_pred_block: &raw mut ao_pred_block },
                    ) {
                        InstructionBlock::set_align_branch_targets(block, true);
                    }
                }
            }
            InstructionBlock::set_ao_number(block, RpoNumber::from_int(ao));
            ao = ao.wrapping_add(1);
            ZoneVector::<*mut InstructionBlock>::push_back((*this).ao_blocks, &raw const block);
        }
        // Add all leftover (deferred) blocks.
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin((*this).instruction_blocks),
            ZoneVector::<*mut InstructionBlock>::end((*this).instruction_blocks),
        ) {
            if InstructionBlock::ao_number(block).eq(invalid) {
                InstructionBlock::set_ao_number(block, RpoNumber::from_int(ao));
                ao = ao.wrapping_add(1);
                ZoneVector::<*mut InstructionBlock>::push_back((*this).ao_blocks, &raw const block);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeAssemblyOrderClosure {
    pub ao_pred_block: *mut RpoNumber,
}

impl ComputeAssemblyOrderClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: RpoNumber) -> bool { pred.eq(*(*this).ao_pred_block) }
}

impl Call<RpoNumber, bool, 0, (), 0> for ComputeAssemblyOrderClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pred: RpoNumber) -> bool { ComputeAssemblyOrderClosure::call(this, pred) }
}

impl InstructionSequence {
    pub unsafe fn recompute_assembly_order_for_testing(this: *mut Self) {
        let invalid = RpoNumber::invalid();
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin((*this).instruction_blocks),
            ZoneVector::<*mut InstructionBlock>::end((*this).instruction_blocks),
        ) {
            InstructionBlock::set_ao_number(block, invalid);
        }
        Self::compute_assembly_order(this);
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        instruction_zone: *mut Zone,
        instruction_blocks: *mut ZoneVector<*mut InstructionBlock>,
    ) {
        (*this).isolate = isolate;
        (*this).zone = instruction_zone;
        (*this).instruction_blocks = instruction_blocks;
        (*this).ao_blocks = std::ptr::null_mut::<ZoneVector<*mut InstructionBlock>>();
        ZoneAbslFlatHashMapSourcePosition::construct(
            &raw mut (*this).source_positions,
            Self::zone(this),
            ZoneVector::<*mut InstructionBlock>::size(instruction_blocks).wrapping_mul(2),
        );
        ZoneUnorderedMapConstant::construct(&raw mut (*this).constants, Self::zone(this), 256);
        (*this).immediates = ZoneVector::<Constant>::new(Self::zone(this));
        (*this).rpo_immediates = ZoneVector::<RpoNumber>::with_size(
            ZoneVector::<*mut InstructionBlock>::size(instruction_blocks),
            Self::zone(this),
        );
        (*this).instructions = ZoneVector::<*mut Instruction>::new(Self::zone(this));
        (*this).instruction_permutation = ZoneVector::<*mut Instruction>::new(Self::zone(this));
        (*this).next_virtual_register = 0;
        (*this).reference_maps = ZoneVector::<*mut ReferenceMap>::new(Self::zone(this));
        (*this).representations = ZoneVector::<MachineRepresentation>::new(Self::zone(this));
        (*this).representation_mask = 0;
        (*this).deoptimization_entries = ZoneVector::<DeoptimizationEntry>::new(Self::zone(this));
        (*this).current_block = std::ptr::null_mut::<InstructionBlock>();
        Self::compute_assembly_order(this);
    }

    pub unsafe fn next_virtual_register(this: *mut Self) -> i32 {
        let virtual_register = (*this).next_virtual_register;
        (*this).next_virtual_register = virtual_register.wrapping_add(1);
        let _cmp = cmp_ne_impl_i32(virtual_register, InstructionOperand::INVALID_VIRTUAL_REGISTER);
        rt::check!(_cmp, v8_fatal, c"virtual_register != InstructionOperand::kInvalidVirtualRegister");
        virtual_register
    }

    pub unsafe fn get_block_start(this: *const Self, rpo: RpoNumber) -> *mut Instruction {
        let block = Self::instruction_block_at_const(this, rpo);
        Self::instruction_at(this, InstructionBlock::code_start(block))
    }

    pub unsafe fn start_block(this: *mut Self, rpo: RpoNumber) {
        (*this).current_block = Self::instruction_block_at(this, rpo);
        let code_start = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions) as i32;
        InstructionBlock::set_code_start((*this).current_block, code_start);
    }

    pub unsafe fn end_block(this: *mut Self, rpo: RpoNumber) {
        let end = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions) as i32;
        check!(
            InstructionBlock::code_start((*this).current_block) >= 0
                && InstructionBlock::code_start((*this).current_block) < end,
            c"current_block_->code_start() >= 0 && current_block_->code_start() < end"
        );
        InstructionBlock::set_code_end((*this).current_block, end);
        (*this).current_block = std::ptr::null_mut::<InstructionBlock>();
    }

    pub unsafe fn end_block_with_terminator(this: *mut Self, rpo: RpoNumber, terminator: *mut Instruction) {
        Self::add_instruction(this, terminator);
        Self::end_block(this, rpo);
    }

    /// Used by the instruction selector while adding instructions.
    pub unsafe fn add_instruction(this: *mut Self, instr: *mut Instruction) -> i32 {
        let index = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions) as i32;
        Instruction::set_block(instr, (*this).current_block);
        ZoneVector::<*mut Instruction>::push_back(&raw mut (*this).instructions, &raw const instr);
        if Instruction::needs_reference_map(instr) {
            let reference_map = Zone::make::<ReferenceMap>(Self::zone(this), ReferenceMap::new(Self::zone(this)));
            ReferenceMap::set_instruction_position(reference_map, index);
            Instruction::set_reference_map(instr, reference_map);
            ZoneVector::<*mut ReferenceMap>::push_back(&raw mut (*this).reference_maps, &raw const reference_map);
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
    pub unsafe fn get_representation(this: *const Self, virtual_register: i32) -> MachineRepresentation {
        if virtual_register >= ZoneVector::<MachineRepresentation>::size(&raw const (*this).representations) as i32 {
            return Self::default_representation();
        }
        *ZoneVector::<MachineRepresentation>::index_const(&raw const (*this).representations, virtual_register as usize)
    }

    pub unsafe fn mark_as_representation(this: *mut Self, mut rep: MachineRepresentation, virtual_register: i32) {
        if virtual_register >= ZoneVector::<MachineRepresentation>::size(&raw const (*this).representations) as i32 {
            ZoneVector::<MachineRepresentation>::resize_with_value_usize(
                &raw mut (*this).representations,
                Self::virtual_register_count(this) as usize,
                &Self::default_representation(),
            );
        }
        rep = filter_representation(rep);
        *ZoneVector::<MachineRepresentation>::index(&raw mut (*this).representations, virtual_register as usize) = rep;
        (*this).representation_mask |= representation_bit(rep);
    }

    pub unsafe fn add_deoptimization_entry(
        this: *mut Self,
        descriptor: *mut FrameStateDescriptor,
        kind: DeoptimizeKind,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: *const FeedbackSource,
    ) -> i32 {
        let deoptimization_id =
            ZoneVector::<DeoptimizationEntry>::size(&raw const (*this).deoptimization_entries) as i32;
        ZoneVector::<DeoptimizationEntry>::push_back_move_3(
            &raw mut (*this).deoptimization_entries,
            &mut DeoptimizationEntry::new(descriptor, kind, reason, node_id, *feedback),
        );
        deoptimization_id
    }

    pub unsafe fn get_deoptimization_entry(this: *mut Self, state_id: i32) -> *const DeoptimizationEntry {
        ZoneVector::<DeoptimizationEntry>::index(&raw mut (*this).deoptimization_entries, state_id as usize)
    }

    pub unsafe fn input_rpo(this: *mut Self, instr: *mut Instruction, index: usize) -> RpoNumber {
        let operand = Instruction::input_at_mut(instr, index);
        let constant: Constant = if (*operand).is_immediate() {
            Self::get_immediate(this, ImmediateOperand::cast(operand))
        } else {
            Self::get_constant(this, (*ConstantOperand::cast(operand)).virtual_register())
        };
        constant.to_rpo_number()
    }

    pub unsafe fn get_source_position(
        this: *const Self,
        instr: *const Instruction,
        result: *mut SourcePosition,
    ) -> bool {
        let it = RawHashSetInstruction::find_const::<
            *const Instruction,
            map_slot_type<*const Instruction, SourcePosition>,
            FlatHashMapPolicyBase,
        >(&raw const (*this).source_positions.base.base.base, &raw const instr);
        if eq_const_iterator::<
            FlatHashMapPolicy<*const Instruction, SourcePosition>,
            HashEqHash<*const Instruction>,
            HashEqEq<*const Instruction>,
            pair<*const Instruction, SourcePosition>,
            map_slot_type<*const Instruction, SourcePosition>,
        >(
            &raw const it,
            &RawHashSetInstruction::end_const::<map_slot_type<*const Instruction, SourcePosition>>(
                &raw const (*this).source_positions.base.base.base,
            ),
        ) {
            return false;
        }
        *result = (*RawHashSetConstIteratorInstruction::arrow(&raw const it)).second;
        true
    }

    pub unsafe fn set_source_position(this: *mut Self, instr: *const Instruction, value: SourcePosition) {
        RawHashSetInstruction::insert_move(
            &raw mut (*this).source_positions.base.base.base,
            &mut make_pair::<*const Instruction, SourcePosition>(instr, value),
        );
    }

    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn print(this: *const Self) {
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            basic_ostream::shl(shl_4::<StdoutStream, *const Self>(t.live(), this) as *mut basic_ostream, Some(endl));
        }
    }

    pub unsafe fn print_block(this: *const Self, block_id: i32) {
        let rpo = RpoNumber::from_int(block_id);
        let block = Self::instruction_block_at_const(this, rpo);
        check!(InstructionBlock::rpo_number(block).eq(rpo), c"block->rpo_number() == rpo");
        {
            rt::temp!(t, StdoutStream);
            StdoutStream::construct(t.p());
            basic_ostream::shl(
                shl_4::<StdoutStream, *const PrintableInstructionBlock>(
                    t.live(),
                    &PrintableInstructionBlock { block, code: this },
                ) as *mut basic_ostream,
                Some(endl),
            );
        }
    }
}

pub static REGISTER_CONFIGURATION_FOR_TESTING: rt::Global<*const RegisterConfiguration> =
    rt::Global::new(std::ptr::null::<RegisterConfiguration>());

impl InstructionSequence {
    pub unsafe fn register_configuration_for_testing() -> *const RegisterConfiguration {
        *REGISTER_CONFIGURATION_FOR_TESTING.p()
    }

    pub unsafe fn set_register_configuration_for_testing(reg_config: *const RegisterConfiguration) {
        *REGISTER_CONFIGURATION_FOR_TESTING.p() = reg_config;
        *GET_REG_CONFIG.p() = Some(Self::register_configuration_for_testing);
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
                &Builtins::CallInterfaceDescriptorFor(Builtins::GetBuiltinFromBytecodeOffset(bailout_id)),
                config,
            );
            BuiltinContinuationFrameInfo::frame_size_in_bytes(&raw const info) as usize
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
    outer_state: *mut FrameStateDescriptor,
) -> usize {
    let outer_total_conservative_frame_size_in_bytes: usize = if outer_state.is_null() {
        0
    } else {
        FrameStateDescriptor::total_conservative_frame_size_in_bytes(outer_state)
    };
    get_conservative_frame_size_in_bytes(type_, parameters_count, locals_count, bailout_id, wasm_liftoff_frame_size)
        .wrapping_add(outer_total_conservative_frame_size_in_bytes)
}

impl FrameStateDescriptor {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        max_arguments: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        bytecode_array: MaybeHandle<BytecodeArray>,
        outer_state: *mut Self,
        wasm_liftoff_frame_size: u32,
        wasm_function_index: u32,
    ) {
        (*this).type_ = type_;
        (*this).bailout_id = bailout_id;
        (*this).frame_state_combine = state_combine;
        (*this).parameters_count = parameters_count;
        (*this).max_arguments = max_arguments;
        (*this).locals_count = locals_count;
        (*this).stack_count = stack_count;
        (*this).total_conservative_frame_size_in_bytes = get_total_conservative_frame_size_in_bytes(
            type_,
            parameters_count as usize,
            locals_count,
            bailout_id,
            wasm_liftoff_frame_size,
            outer_state,
        );
        (*this).values = StateValueList::new(zone);
        (*this).shared_info = shared_info;
        (*this).bytecode_array = bytecode_array;
        (*this).outer_state = outer_state;
        (*this).wasm_function_index = wasm_function_index;
    }

    /// The frame height on the stack, in number of slots, as serialized into a
    /// Translation and later used by the deoptimizer. Does *not* include
    /// information from the chain of outer states. Unlike |GetSize| this does not
    /// always include parameters, locals, and stack slots; instead, the returned
    /// slot kinds depend on the frame type.
    pub unsafe fn get_height(this: *const Self) -> usize {
        match Self::type_(this) {
            FrameStateType::UnoptimizedFunction => {
                // The accumulator is *not* included.
                Self::locals_count(this)
            }
            FrameStateType::BuiltinContinuation
            | FrameStateType::JSToWasmBuiltinContinuation
            | FrameStateType::WasmInlinedIntoJS => {
                // Custom, non-JS calling convention (that does not have a notion of
                // a receiver or context).
                Self::parameters_count(this) as usize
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
                Self::parameters_count(this) as usize
            }
            FrameStateType::LiftoffFunction => {
                Self::locals_count(this).wrapping_add(Self::parameters_count(this) as usize)
            }
        }
    }

    pub unsafe fn get_size(this: *const Self) -> usize {
        ((if Self::has_closure(this) { 1 } else { 0 } + Self::parameters_count(this) as i32) as usize)
            .wrapping_add(Self::locals_count(this))
            .wrapping_add(Self::stack_count(this))
            .wrapping_add(if Self::has_context(this) { 1i32 } else { 0i32 } as usize)
    }

    pub unsafe fn get_total_size(this: *const Self) -> usize {
        let mut total_size: usize = 0;
        let mut iter = this;
        while !iter.is_null() {
            total_size = total_size.wrapping_add(Self::get_size(iter));
            iter = (*iter).outer_state;
        }
        total_size
    }

    pub unsafe fn get_frame_count(this: *const Self) -> usize {
        let mut count: usize = 0;
        let mut iter = this;
        while !iter.is_null() {
            count = count.wrapping_add(1);
            iter = (*iter).outer_state;
        }
        count
    }

    pub unsafe fn get_js_frame_count(this: *const Self) -> usize {
        let mut count: usize = 0;
        let mut iter = this;
        while !iter.is_null() {
            if FrameStateFunctionInfo::is_js_function_type((*iter).type_) {
                count = count.wrapping_add(1);
            }
            iter = (*iter).outer_state;
        }
        count
    }
}

impl JSToWasmFrameStateDescriptor {
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        outer_state: *mut FrameStateDescriptor,
        wasm_signature: *const CanonicalSig,
    ) {
        FrameStateDescriptor::construct(
            this as *mut FrameStateDescriptor,
            zone,
            type_,
            bailout_id,
            state_combine,
            parameters_count,
            0,
            locals_count,
            stack_count,
            shared_info,
            MaybeHandle::<BytecodeArray>::new(),
            outer_state,
            u32::MAX,
            u32::MAX,
        );
        (*this).return_kind = wasm_return_type_from_signature(wasm_signature);
    }
}

pub unsafe fn print_rpo_number(os: *mut basic_ostream, rpo: *const RpoNumber) -> *mut basic_ostream {
    basic_ostream::shl_usize(os, (*rpo).to_size())
}

pub unsafe fn print_instruction_sequence(
    os: *mut basic_ostream,
    code: *const InstructionSequence,
) -> *mut basic_ostream {
    let mut i: usize = 0;
    while i < ZoneVector::<Constant>::size(&raw const (*code).immediates) {
        let constant = *ZoneVector::<Constant>::index_const(&raw const (*code).immediates, i);
        print_str(
            print_constant(
                print_str(basic_ostream::shl_usize(print_str(os, c"IMM#".as_ptr()), i), c": ".as_ptr()),
                &raw const constant,
            ),
            c"\n".as_ptr(),
        );
        i += 1;
    }
    let mut n: i32 = 0;
    let mut it = UnorderedMapConstant::begin_const(&raw const (*code).constants.base);
    while !eq_hash_const_iterator::<i32, Constant>(
        it,
        UnorderedMapConstant::end_const(&raw const (*code).constants.base),
    ) {
        print_str(
            print_constant(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(basic_ostream::shl_i32(print_str(os, c"CST#".as_ptr()), n), c": v".as_ptr()),
                        (*it.arrow()).first,
                    ),
                    c" = ".as_ptr(),
                ),
                &raw const (*it.arrow()).second,
            ),
            c"\n".as_ptr(),
        );
        n = n.wrapping_add(1);
        __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeConstant>>::inc(&raw mut it);
    }
    let mut i: i32 = 0;
    while i < InstructionSequence::instruction_block_count(code) {
        let block = InstructionSequence::instruction_block_at_const(code, RpoNumber::from_int(i));
        print_printable_instruction_block(os, &PrintableInstructionBlock { block, code });
        i += 1;
    }
    os
}

impl PrintOpcode<*const InstructionSequence> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, code: *const InstructionSequence) -> Self { print_instruction_sequence(os, code) }
}

pub unsafe fn print_state_value_kind(os: *mut basic_ostream, kind: StateValueKind) -> *mut basic_ostream {
    match kind {
        StateValueKind::ArgumentsElements => print_str(os, c"ArgumentsElements".as_ptr()),
        StateValueKind::ArgumentsLength => print_str(os, c"ArgumentsLength".as_ptr()),
        StateValueKind::RestLength => print_str(os, c"RestLength".as_ptr()),
        StateValueKind::Plain => print_str(os, c"Plain".as_ptr()),
        StateValueKind::OptimizedOut => print_str(os, c"OptimizedOut".as_ptr()),
        StateValueKind::NestedObject => print_str(os, c"NestedObject".as_ptr()),
        StateValueKind::Duplicate => print_str(os, c"Duplicate".as_ptr()),
        StateValueKind::StringConcat => print_str(os, c"StringConcat".as_ptr()),
    }
}

impl StateValueDescriptor {
    pub unsafe fn print(this: *const Self, os: *mut basic_ostream) {
        print_machine_type(
            print_str(print_state_value_kind(print_str(os, c"kind=".as_ptr()), (*this).kind), c", type=".as_ptr()),
            (*this).type_,
        );
        if matches!((*this).kind, StateValueKind::Duplicate | StateValueKind::NestedObject) {
            basic_ostream::shl_usize(print_str(os, c", id=".as_ptr()), (*this).id);
        } else if matches!((*this).kind, StateValueKind::ArgumentsElements) {
            print_create_arguments_type(print_str(os, c", args_type=".as_ptr()), *(*this).args_type());
        }
    }
}
