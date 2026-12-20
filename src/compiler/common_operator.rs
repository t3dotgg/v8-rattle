// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator.cc, src/compiler/common-operator.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::strcmp;
use crate::include::v8_internal::TagRange;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{pair, pair_u32_36f2};
use crate::src::base::flags::{Flags, base_op_or_T_T_62dcf};
use crate::src::base::hashing::hash_value_u32;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, machine_representation, op_shl_MachineRepresentation,
};
use crate::src::codegen::reloc_info::RelocInfo_Mode;
use crate::src::common::globals::{BranchHint, CreateArgumentsType, branch_hint, kBitsPerByte};
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSource_Hash};
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateInfo, FrameStateType, JSToWasmFrameStateFunctionInfo, OutputFrameStateCombine,
};
use crate::src::compiler::linkage::{CallDescriptor, Linkage, op_shl_CallDescriptor_ref};
use crate::src::compiler::node::{Node, NodeWrapper};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpParameter, Operator, Operator1_AtomicMemoryOrder, Operator1_BranchParameters, Operator1_DeoptimizeParameters,
    Operator1_FeedbackSource, Operator1_LoadTrustedPointerParameters, Operator1_ParameterInfo,
    Operator1_SparseInputMask, Operator1_const_CallDescriptor_ptr, Operator1_i32, Operator1_usize,
    Operator_PrintVerbosity, compiler_OpEqualTo_47585, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5,
    compiler_OpHash_e91c9, op_or, operator_print_verbosity,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::use_info::UseInfo;
use crate::src::copies::base::bits::{CountPopulation_u32, CountTrailingZeros_u32_32};
use crate::src::copies::base::hashing::{
    hash_combine_13bb, hash_combine_BranchSemantics_BranchHint, hash_combine_BranchSemantics_usize_usize_i32,
    hash_combine_DeoptimizeReason_usize, hash_combine_MachineRepresentation_Type,
    hash_combine_const_Operator_ptr_usize, hash_combine_fe54, hash_combine_i32_TrustedPointerTagRange,
    hash_combine_i32_i32_BranchHint, hash_combine_isize_i8_Type, hash_combine_u32_a80f, hash_combine_u32_i32,
    hash_range_const_i8_ptr,
};
use crate::src::copies::lib::__optional::comparison::op_eq_Type_Type_0;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;

pub unsafe fn op_shl_BranchHint(os: *mut ostream, hint: BranchHint) -> *mut ostream {
    match hint {
        branch_hint::kNone => return op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr()),
        branch_hint::kTrue => return op_shl_char_traits_i8_i8_ptr(os, c"True".as_ptr()),
        branch_hint::kFalse => return op_shl_char_traits_i8_i8_ptr(os, c"False".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_BranchSemantics(os: *mut ostream, semantics: BranchSemantics) -> *mut ostream {
    match semantics {
        branch_semantics::kJS => return op_shl_char_traits_i8_i8_ptr(os, c"JS".as_ptr()),
        branch_semantics::kMachine => return op_shl_char_traits_i8_i8_ptr(os, c"Machine".as_ptr()),
        branch_semantics::kUnspecified => return op_shl_char_traits_i8_i8_ptr(os, c"Unspecified".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl(os: *mut ostream, trap_id: TrapId) -> *mut ostream {
    match trap_id {
        trap_id::kTrapUnreachable => return op_shl_char_traits_i8_i8_ptr(os, c"TrapUnreachable".as_ptr()),
        trap_id::kTrapMemOutOfBounds => return op_shl_char_traits_i8_i8_ptr(os, c"TrapMemOutOfBounds".as_ptr()),
        trap_id::kTrapUnalignedAccess => return op_shl_char_traits_i8_i8_ptr(os, c"TrapUnalignedAccess".as_ptr()),
        trap_id::kTrapDivByZero => return op_shl_char_traits_i8_i8_ptr(os, c"TrapDivByZero".as_ptr()),
        trap_id::kTrapDivUnrepresentable => {
            return op_shl_char_traits_i8_i8_ptr(os, c"TrapDivUnrepresentable".as_ptr());
        }
        trap_id::kTrapRemByZero => return op_shl_char_traits_i8_i8_ptr(os, c"TrapRemByZero".as_ptr()),
        trap_id::kTrapFloatUnrepresentable => {
            return op_shl_char_traits_i8_i8_ptr(os, c"TrapFloatUnrepresentable".as_ptr());
        }
        trap_id::kTrapNullFunc => return op_shl_char_traits_i8_i8_ptr(os, c"TrapNullFunc".as_ptr()),
        trap_id::kTrapFuncSigMismatch => return op_shl_char_traits_i8_i8_ptr(os, c"TrapFuncSigMismatch".as_ptr()),
        trap_id::kTrapDataSegmentOutOfBounds => {
            return op_shl_char_traits_i8_i8_ptr(os, c"TrapDataSegmentOutOfBounds".as_ptr());
        }
        trap_id::kTrapElementSegmentOutOfBounds => {
            return op_shl_char_traits_i8_i8_ptr(os, c"TrapElementSegmentOutOfBounds".as_ptr());
        }
        trap_id::kTrapTableOutOfBounds => return op_shl_char_traits_i8_i8_ptr(os, c"TrapTableOutOfBounds".as_ptr()),
        trap_id::kTrapRethrowNull => return op_shl_char_traits_i8_i8_ptr(os, c"TrapRethrowNull".as_ptr()),
        trap_id::kTrapNullDereference => return op_shl_char_traits_i8_i8_ptr(os, c"TrapNullDereference".as_ptr()),
        trap_id::kTrapIllegalCast => return op_shl_char_traits_i8_i8_ptr(os, c"TrapIllegalCast".as_ptr()),
        trap_id::kTrapArrayOutOfBounds => return op_shl_char_traits_i8_i8_ptr(os, c"TrapArrayOutOfBounds".as_ptr()),
        trap_id::kTrapArrayTooLarge => return op_shl_char_traits_i8_i8_ptr(os, c"TrapArrayTooLarge".as_ptr()),
        trap_id::kTrapResume => return op_shl_char_traits_i8_i8_ptr(os, c"TrapResume".as_ptr()),
        trap_id::kTrapSuspend => return op_shl_char_traits_i8_i8_ptr(os, c"TrapSuspend".as_ptr()),
        trap_id::kTrapSwitch => return op_shl_char_traits_i8_i8_ptr(os, c"TrapSwitch".as_ptr()),
        trap_id::kTrapStringOffsetOutOfBounds => {
            return op_shl_char_traits_i8_i8_ptr(os, c"TrapStringOffsetOutOfBounds".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn TrapIdOf(op: *const Operator) -> TrapId {
    *OpParameter::<TrapId, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(op)
}

pub unsafe fn op_eq_BranchParameters_ref(lhs: *const BranchParameters, rhs: *const BranchParameters) -> bool {
    (*lhs).semantics() == (*rhs).semantics() && (*lhs).hint() == (*rhs).hint()
}

pub unsafe fn hash_value_BranchParameters_ref(p: *const BranchParameters) -> usize {
    hash_combine_BranchSemantics_BranchHint((*p).semantics(), &(*p).hint())
}

pub unsafe fn op_shl_BranchParameters_ref(os: *mut ostream, p: *const BranchParameters) -> *mut ostream {
    op_shl_BranchHint(
        op_shl_char_traits_i8_i8_ptr(op_shl_BranchSemantics(os, (*p).semantics()), c", ".as_ptr()),
        (*p).hint(),
    )
}

pub unsafe fn BranchParametersOf(op: *const Operator) -> *const BranchParameters {
    OpParameter::<BranchParameters, compiler_OpEqualTo_686cf<BranchParameters>, compiler_OpHash_b52b5<BranchParameters>>(
        op,
    )
}

pub unsafe fn BranchHintOf(op: *const Operator) -> BranchHint {
    match Operator::opcode(op) as IrOpcode_Value {
        IrOpcode::kIfValue => (*IfValueParametersOf(op)).hint(),
        IrOpcode::kIfDefault => *OpParameter::<BranchHint, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(op),
        // TODO(nicohartmann@): Should remove all uses of BranchHintOf for branches
        // and replace with BranchParametersOf.
        IrOpcode::kBranch => (*BranchParametersOf(op)).hint(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn op_eq_AssertParameters_ref(lhs: *const AssertParameters, rhs: *const AssertParameters) -> bool {
    AssertParameters::semantics(lhs) == AssertParameters::semantics(rhs)
        && strcmp(AssertParameters::condition_string(lhs), AssertParameters::condition_string(rhs)) == 0
        && strcmp(AssertParameters::file(lhs), AssertParameters::file(rhs)) == 0
        && AssertParameters::line(lhs) == AssertParameters::line(rhs)
}

pub unsafe fn hash_value_AssertParameters_ref(p: *const AssertParameters) -> usize {
    hash_combine_BranchSemantics_usize_usize_i32(
        AssertParameters::semantics(p),
        &hash_range_const_i8_ptr(
            AssertParameters::condition_string(p),
            AssertParameters::condition_string(p).add(rt::strlen(AssertParameters::condition_string(p))),
        ),
        &hash_range_const_i8_ptr(
            AssertParameters::file(p),
            AssertParameters::file(p).add(rt::strlen(AssertParameters::file(p))),
        ),
        &AssertParameters::line(p),
    )
}

pub unsafe fn op_shl_AssertParameters_ref(os: *mut ostream, p: *const AssertParameters) -> *mut ostream {
    ostream::op_shl_i32(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_BranchSemantics(os, AssertParameters::semantics(p)),
                            c", ".as_ptr(),
                        ),
                        AssertParameters::condition_string(p),
                    ),
                    c", ".as_ptr(),
                ),
                AssertParameters::file(p),
            ),
            c", ".as_ptr(),
        ),
        AssertParameters::line(p),
    )
}

pub unsafe fn AssertParametersOf(op: *const Operator) -> *const AssertParameters {
    OpParameter::<AssertParameters, compiler_OpEqualTo_686cf<AssertParameters>, compiler_OpHash_b52b5<AssertParameters>>(
        op,
    )
}

/// Helper function for return nodes, because returns have a hidden value input.
pub unsafe fn ValueInputCountOfReturn(op: *const Operator) -> i32 {
    // Return nodes have a hidden input at index 0 which we ignore in the value
    // input count.
    Operator::ValueInputCount(op).wrapping_sub(1)
}

pub unsafe fn op_eq_DeoptimizeParameters(lhs: DeoptimizeParameters, rhs: DeoptimizeParameters) -> bool {
    DeoptimizeParameters::reason(&raw const lhs) == DeoptimizeParameters::reason(&raw const rhs)
        && crate::src::compiler::feedback_source::op_eq(
            *DeoptimizeParameters::feedback(&raw const lhs),
            *DeoptimizeParameters::feedback(&raw const rhs),
        )
}

pub unsafe fn op_ne_DeoptimizeParameters(lhs: DeoptimizeParameters, rhs: DeoptimizeParameters) -> bool {
    !op_eq_DeoptimizeParameters(lhs, rhs)
}

pub unsafe fn hash_value_DeoptimizeParameters(p: DeoptimizeParameters) -> usize {
    let feedback_hash = rt::room!(FeedbackSource_Hash);
    hash_combine_DeoptimizeReason_usize(
        DeoptimizeParameters::reason(&raw const p),
        &feedback_hash.call(DeoptimizeParameters::feedback(&raw const p)),
    )
}

pub unsafe fn op_shl_DeoptimizeParameters(os: *mut ostream, p: DeoptimizeParameters) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::deoptimizer::deoptimize_reason::op_shl(os, DeoptimizeParameters::reason(&raw const p)),
            c", ".as_ptr(),
        ),
        DeoptimizeParameters::feedback(&raw const p),
    )
}

pub unsafe fn DeoptimizeParametersOf(op: *const Operator) -> *const DeoptimizeParameters {
    OpParameter::<
        DeoptimizeParameters,
        compiler_OpEqualTo_686cf<DeoptimizeParameters>,
        compiler_OpHash_b52b5<DeoptimizeParameters>,
    >(op)
}

pub unsafe fn op_eq_SelectParameters_ref(lhs: *const SelectParameters, rhs: *const SelectParameters) -> bool {
    (*lhs).representation() == (*rhs).representation()
        && (*lhs).hint() == (*rhs).hint()
        && (*lhs).semantics() == (*rhs).semantics()
}

pub unsafe fn op_ne_SelectParameters_ref(lhs: *const SelectParameters, rhs: *const SelectParameters) -> bool {
    !op_eq_SelectParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_SelectParameters_ref(p: *const SelectParameters) -> usize {
    hash_combine_fe54((*p).representation(), (*p).hint(), (*p).semantics())
}

pub unsafe fn op_shl_SelectParameters_ref(os: *mut ostream, p: *const SelectParameters) -> *mut ostream {
    op_shl_BranchSemantics(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_BranchHint(
                op_shl_char_traits_i8_i8_ptr(op_shl_MachineRepresentation(os, (*p).representation()), c", ".as_ptr()),
                (*p).hint(),
            ),
            c", ".as_ptr(),
        ),
        (*p).semantics(),
    )
}

pub unsafe fn SelectParametersOf(op: *const Operator) -> *const SelectParameters {
    OpParameter::<SelectParameters, compiler_OpEqualTo_686cf<SelectParameters>, compiler_OpHash_b52b5<SelectParameters>>(
        op,
    )
}

pub unsafe fn CallDescriptorOf(op: *const Operator) -> *const CallDescriptor {
    *OpParameter::<
        *const CallDescriptor,
        compiler_OpEqualTo_686cf<*const CallDescriptor>,
        compiler_OpHash_b52b5<*const CallDescriptor>,
    >(op)
}

pub unsafe fn ProjectionIndexOf(op: *const Operator) -> usize {
    *OpParameter::<usize, compiler_OpEqualTo_686cf<usize>, compiler_OpHash_b52b5<usize>>(op)
}

pub unsafe fn PhiRepresentationOf(op: *const Operator) -> MachineRepresentation {
    *OpParameter::<MachineRepresentation, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(op)
}

pub unsafe fn LoopExitValueRepresentationOf(op: *const Operator) -> MachineRepresentation {
    *OpParameter::<MachineRepresentation, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(op)
}

pub unsafe fn ParameterIndexOf(op: *const Operator) -> i32 {
    (*OpParameter::<ParameterInfo, compiler_OpEqualTo_686cf<ParameterInfo>, compiler_OpHash_b52b5<ParameterInfo>>(op))
        .index()
}

pub unsafe fn ParameterInfoOf(op: *const Operator) -> *const ParameterInfo {
    OpParameter::<ParameterInfo, compiler_OpEqualTo_686cf<ParameterInfo>, compiler_OpHash_b52b5<ParameterInfo>>(op)
}

pub unsafe fn op_eq(lhs: *const ParameterInfo, rhs: *const ParameterInfo) -> bool { (*lhs).index() == (*rhs).index() }

pub unsafe fn op_ne(lhs: *const ParameterInfo, rhs: *const ParameterInfo) -> bool { !op_eq(lhs, rhs) }

pub unsafe fn hash_value_ParameterInfo_ref(p: *const ParameterInfo) -> usize { (*p).index() as usize }

pub unsafe fn op_shl_ParameterInfo_ref(os: *mut ostream, i: *const ParameterInfo) -> *mut ostream {
    ostream::op_shl_i32(os, (*i).index());
    if !(*i).debug_name().is_null() {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c", debug name: ".as_ptr()), (*i).debug_name());
    }
    os
}

pub unsafe fn op_shl_ObjectStateInfo_ref(os: *mut ostream, i: *const ObjectStateInfo) -> *mut ostream {
    ostream::op_shl_i32(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"id:".as_ptr()), (*i).object_id()),
            c", size:".as_ptr(),
        ),
        (*i).size(),
    )
}

pub unsafe fn hash_value_ObjectStateInfo_ref(p: *const ObjectStateInfo) -> usize {
    hash_combine_u32_i32((*p).object_id(), &(*p).size())
}

pub unsafe fn op_shl_TypedObjectStateInfo_ref(os: *mut ostream, i: *const TypedObjectStateInfo) -> *mut ostream {
    op_shl_ZoneVector_MachineType_ptr(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"id:".as_ptr()), (*i).object_id()),
            c", ".as_ptr(),
        ),
        (*i).machine_types(),
    )
}

pub unsafe fn hash_value_TypedObjectStateInfo_ref(p: *const TypedObjectStateInfo) -> usize {
    hash_combine_u32_a80f((*p).object_id(), &(*p).machine_types())
}

pub unsafe fn op_eq_RelocatablePtrConstantInfo_ref(
    lhs: *const RelocatablePtrConstantInfo,
    rhs: *const RelocatablePtrConstantInfo,
) -> bool {
    (*lhs).rmode() == (*rhs).rmode() && (*lhs).value() == (*rhs).value() && (*lhs).type_() == (*rhs).type_()
}

pub unsafe fn op_ne_RelocatablePtrConstantInfo_ref(
    lhs: *const RelocatablePtrConstantInfo,
    rhs: *const RelocatablePtrConstantInfo,
) -> bool {
    !op_eq_RelocatablePtrConstantInfo_ref(lhs, rhs)
}

pub unsafe fn hash_value_RelocatablePtrConstantInfo_ref(p: *const RelocatablePtrConstantInfo) -> usize {
    hash_combine_isize_i8_Type((*p).value(), &(*p).rmode(), &(*p).type_())
}

pub unsafe fn op_shl_RelocatablePtrConstantInfo_ref(
    os: *mut ostream,
    p: *const RelocatablePtrConstantInfo,
) -> *mut ostream {
    ostream::op_shl_i32(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(ostream::op_shl_isize(os, (*p).value()), c", ".as_ptr()),
                (*p).rmode() as i32,
            ),
            c", ".as_ptr(),
        ),
        (*p).type_() as i32,
    )
}

impl SparseInputMask_InputIterator {
    pub unsafe fn ctor(this: *mut Self, bit_mask: u32, parent: *mut Node) {
        (*this).bit_mask_ = bit_mask;
        (*this).parent_ = parent;
        (*this).real_index_ = 0;
    }

    /// Advance the iterator to the next sparse input. Only valid if the iterator
    /// has not reached the end.
    pub unsafe fn Advance(this: *mut Self) {
        if Self::IsReal(this) {
            (*this).real_index_ = (*this).real_index_.wrapping_add(1);
        }
        (*this).bit_mask_ >>= 1;
    }

    /// Advance to the next real value or the end. Only valid if the iterator is
    /// not dense. Returns the number of empty values that were skipped. This can
    /// return 0 and in that case, it does not advance.
    pub unsafe fn AdvanceToNextRealOrEnd(this: *mut Self) -> usize {
        let count = CountTrailingZeros_u32_32((*this).bit_mask_) as usize;
        (*this).bit_mask_ = (*this).bit_mask_.wrapping_shr(count as u32);
        count
    }

    /// Get the current sparse input's real node value. Only valid if the
    /// current sparse input is real.
    pub unsafe fn GetReal(this: *const Self) -> *mut Node { Node::InputAt((*this).parent_, (*this).real_index_) }

    /// True if the current sparse input is a real input node.
    pub unsafe fn IsReal(this: *const Self) -> bool {
        (*this).bit_mask_ == SparseInputMask::kDenseBitMask || ((*this).bit_mask_ & SparseInputMask::kEntryMask) != 0
    }

    /// True if the iterator has reached the end of the sparse inputs.
    pub unsafe fn IsEnd(this: *const Self) -> bool {
        (*this).bit_mask_ == SparseInputMask::kEndMarker
            || ((*this).bit_mask_ == SparseInputMask::kDenseBitMask
                && (*this).real_index_ >= Node::InputCount((*this).parent_))
    }
}

impl SparseInputMask {
    /// Counts how many real values are in the sparse array. Only valid for
    /// non-dense masks.
    pub unsafe fn CountReal(this: *const Self) -> i32 {
        CountPopulation_u32((*this).bit_mask_).wrapping_sub(CountPopulation_u32(Self::kEndMarker)) as i32
    }

    /// Returns an iterator over the sparse inputs of {node}.
    pub unsafe fn IterateOverInputs(this: *mut Self, node: *mut Node) -> SparseInputMask_InputIterator {
        rt::local!(v_1, SparseInputMask_InputIterator);
        SparseInputMask_InputIterator::ctor(v_1, (*this).bit_mask_, node);
        *v_1
    }
}

pub unsafe fn op_eq_SparseInputMask_ref(lhs: *const SparseInputMask, rhs: *const SparseInputMask) -> bool {
    (*lhs).mask() == (*rhs).mask()
}

pub unsafe fn op_ne_SparseInputMask_ref(lhs: *const SparseInputMask, rhs: *const SparseInputMask) -> bool {
    !op_eq_SparseInputMask_ref(lhs, rhs)
}

pub unsafe fn hash_value_SparseInputMask_ref(p: *const SparseInputMask) -> usize { hash_value_u32((*p).mask()) }

pub unsafe fn op_shl_SparseInputMask_ref(os: *mut ostream, p: *const SparseInputMask) -> *mut ostream {
    if (*p).IsDense() {
        op_shl_char_traits_i8_i8_ptr(os, c"dense".as_ptr())
    } else {
        let mut mask = (*p).mask();
        op_shl_char_traits_i8_i8_ptr(os, c"sparse:".as_ptr());
        while mask != SparseInputMask::kEndMarker {
            if (mask & SparseInputMask::kEntryMask) != 0 {
                op_shl_char_traits_i8_i8_ptr(os, c"^".as_ptr());
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c".".as_ptr());
            }
            mask >>= 1;
        }
        os
    }
}

pub unsafe fn op_eq_TypedStateValueInfo_ref(lhs: *const TypedStateValueInfo, rhs: *const TypedStateValueInfo) -> bool {
    (*lhs).machine_types() == (*rhs).machine_types()
        && op_eq_SparseInputMask_ref(&(*lhs).sparse_input_mask(), &(*rhs).sparse_input_mask())
}

pub unsafe fn op_ne_TypedStateValueInfo_ref(lhs: *const TypedStateValueInfo, rhs: *const TypedStateValueInfo) -> bool {
    !op_eq_TypedStateValueInfo_ref(lhs, rhs)
}

pub unsafe fn hash_value_TypedStateValueInfo_ref(p: *const TypedStateValueInfo) -> usize {
    hash_combine_13bb((*p).machine_types(), &(*p).sparse_input_mask())
}

pub unsafe fn op_shl_TypedStateValueInfo_ref(os: *mut ostream, p: *const TypedStateValueInfo) -> *mut ostream {
    op_shl_SparseInputMask_ref(
        op_shl_char_traits_i8_i8_ptr(op_shl_ZoneVector_MachineType_ptr(os, (*p).machine_types()), c", ".as_ptr()),
        &(*p).sparse_input_mask(),
    )
}

pub unsafe fn hash_value_RegionObservability(observability: RegionObservability) -> usize { observability as usize }

pub unsafe fn op_shl_RegionObservability(os: *mut ostream, observability: RegionObservability) -> *mut ostream {
    match observability {
        region_observability::kObservable => return op_shl_char_traits_i8_i8_ptr(os, c"observable".as_ptr()),
        region_observability::kNotObservable => return op_shl_char_traits_i8_i8_ptr(os, c"not-observable".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn RegionObservabilityOf(op: *const Operator) -> RegionObservability {
    *OpParameter::<RegionObservability, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(op)
}

pub unsafe fn TypeGuardTypeOf(op: *const Operator) -> Type {
    *OpParameter::<Type, compiler_OpEqualTo_686cf<Type>, compiler_OpHash_b52b5<Type>>(op)
}

pub unsafe fn op_shl_ZoneVector_MachineType_ptr(
    os: *mut ostream,
    types: *const ZoneVector<MachineType>,
) -> *mut ostream {
    // Print all the MachineTypes, separated by commas.
    let mut first = true;
    for elem in rt::values(ZoneVector::<MachineType>::begin_const(types), ZoneVector::<MachineType>::end_const(types)) {
        if !first {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        first = false;
        crate::src::codegen::machine_type::op_shl(os, elem);
    }
    os
}

pub unsafe fn OsrValueIndexOf(op: *const Operator) -> i32 {
    *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(op)
}

pub unsafe fn SparseInputMaskOf(op: *const Operator) -> SparseInputMask {
    if Operator::opcode(op) as i32 == IrOpcode::kTypedStateValues as i32 {
        return (*OpParameter::<
            TypedStateValueInfo,
            compiler_OpEqualTo_686cf<TypedStateValueInfo>,
            compiler_OpHash_b52b5<TypedStateValueInfo>,
        >(op))
        .sparse_input_mask();
    }
    *OpParameter::<SparseInputMask, compiler_OpEqualTo_686cf<SparseInputMask>, compiler_OpHash_b52b5<SparseInputMask>>(
        op,
    )
}

pub unsafe fn MachineTypesOf(op: *const Operator) -> *const ZoneVector<MachineType> {
    if Operator::opcode(op) as i32 == IrOpcode::kTypedStateValues as i32 {
        return (*OpParameter::<
            TypedStateValueInfo,
            compiler_OpEqualTo_686cf<TypedStateValueInfo>,
            compiler_OpHash_b52b5<TypedStateValueInfo>,
        >(op))
        .machine_types();
    }
    (*OpParameter::<
        TypedObjectStateInfo,
        compiler_OpEqualTo_686cf<TypedObjectStateInfo>,
        compiler_OpHash_b52b5<TypedObjectStateInfo>,
    >(op))
    .machine_types()
}

pub unsafe fn op_eq_IfValueParameters_ref(l: *const IfValueParameters, r: *const IfValueParameters) -> bool {
    (*l).value() == (*r).value() && (*l).comparison_order() == (*r).comparison_order() && (*l).hint() == (*r).hint()
}

pub unsafe fn hash_value_IfValueParameters_ref(p: *const IfValueParameters) -> usize {
    hash_combine_i32_i32_BranchHint((*p).value(), &(*p).comparison_order(), &(*p).hint())
}

pub unsafe fn op_shl_IfValueParameters_ref(out: *mut ostream, p: *const IfValueParameters) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_BranchHint(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(out, (*p).value()), c" (order ".as_ptr()),
                    (*p).comparison_order(),
                ),
                c", hint ".as_ptr(),
            ),
            (*p).hint(),
        ),
        c")".as_ptr(),
    );
    out
}

pub unsafe fn IfValueParametersOf(op: *const Operator) -> *const IfValueParameters {
    OpParameter::<
        IfValueParameters,
        compiler_OpEqualTo_686cf<IfValueParameters>,
        compiler_OpHash_b52b5<IfValueParameters>,
    >(op)
}

pub unsafe fn op_eq_SLVerifierHintParameters_ref(
    p1: *const SLVerifierHintParameters,
    p2: *const SLVerifierHintParameters,
) -> bool {
    SLVerifierHintParameters::semantics(p1) == SLVerifierHintParameters::semantics(p2)
        && op_eq_Type_Type_0(
            SLVerifierHintParameters::override_output_type(p1),
            SLVerifierHintParameters::override_output_type(p2),
        )
}

pub unsafe fn hash_value_SLVerifierHintParameters_ref(p: *const SLVerifierHintParameters) -> usize {
    hash_combine_const_Operator_ptr_usize(
        SLVerifierHintParameters::semantics(p),
        &if (*SLVerifierHintParameters::override_output_type(p)).__Cr_to_bool_const_b2e93() {
            crate::src::compiler::turbofan_types::hash_value(*__Cr_optional_15d95::<Type>::__Cr_op_deref_const_d5249(
                SLVerifierHintParameters::override_output_type(p),
            ))
        } else {
            0
        },
    )
}

pub unsafe fn op_shl_SLVerifierHintParameters_ref(
    out: *mut ostream,
    p: *const SLVerifierHintParameters,
) -> *mut ostream {
    if !SLVerifierHintParameters::semantics(p).is_null() {
        Operator::PrintTo(SLVerifierHintParameters::semantics(p), out, operator_print_verbosity::kVerbose);
    } else {
        op_shl_char_traits_i8_i8_ptr(out, c"nullptr".as_ptr());
    }
    let t = SLVerifierHintParameters::override_output_type(p);
    if (*t).__Cr_to_bool_const_b2e93() {
        op_shl_char_traits_i8_i8_ptr(out, c", ".as_ptr());
        Type::PrintTo(__Cr_optional_15d95::<Type>::__Cr_op_arrow_const_0b061(t), out);
    } else {
        op_shl_char_traits_i8_i8_ptr(out, c", nullopt".as_ptr());
    }
    out
}

pub unsafe fn SLVerifierHintParametersOf(op: *const Operator) -> *const SLVerifierHintParameters {
    OpParameter::<
        SLVerifierHintParameters,
        compiler_OpEqualTo_686cf<SLVerifierHintParameters>,
        compiler_OpHash_b52b5<SLVerifierHintParameters>,
    >(op)
}

pub unsafe fn op_eq_ExitMachineGraphParameters_ref(
    lhs: *const ExitMachineGraphParameters,
    rhs: *const ExitMachineGraphParameters,
) -> bool {
    (*lhs).output_representation() == (*rhs).output_representation()
        && Type::Equals(ExitMachineGraphParameters::output_type(lhs), *ExitMachineGraphParameters::output_type(rhs))
}

pub unsafe fn hash_value_ExitMachineGraphParameters_ref(p: *const ExitMachineGraphParameters) -> usize {
    hash_combine_MachineRepresentation_Type((*p).output_representation(), *ExitMachineGraphParameters::output_type(p))
}

pub unsafe fn op_shl_ExitMachineGraphParameters_ref(
    os: *mut ostream,
    p: *const ExitMachineGraphParameters,
) -> *mut ostream {
    crate::src::compiler::turbofan_types::op_shl(
        op_shl_char_traits_i8_i8_ptr(op_shl_MachineRepresentation(os, (*p).output_representation()), c", ".as_ptr()),
        *ExitMachineGraphParameters::output_type(p),
    )
}

pub unsafe fn ExitMachineGraphParametersOf(op: *const Operator) -> *const ExitMachineGraphParameters {
    OpParameter::<
        ExitMachineGraphParameters,
        compiler_OpEqualTo_686cf<ExitMachineGraphParameters>,
        compiler_OpHash_b52b5<ExitMachineGraphParameters>,
    >(op)
}

pub unsafe fn hash_value_LoadTrustedPointerParameters_ref(params: *const LoadTrustedPointerParameters) -> usize {
    hash_combine_i32_TrustedPointerTagRange((*params).offset, &raw const (*params).tag)
}

pub unsafe fn op_shl_LoadTrustedPointerParameters(
    os: *mut ostream,
    params: LoadTrustedPointerParameters,
) -> *mut ostream {
    ostream::op_shl_u16(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u16(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"offset=".as_ptr()), params.offset),
                    c", tag.first=".as_ptr(),
                ),
                params.tag.first,
            ),
            c", tag.last=".as_ptr(),
        ),
        params.tag.last,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadTrustedPointerOperator {
    pub base: Operator1_LoadTrustedPointerParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadTrustedPointerOperator_vtable {
    pub destroy: unsafe fn(*mut LoadTrustedPointerOperator),
    pub delete: unsafe fn(*mut LoadTrustedPointerOperator),
    pub Equals: unsafe fn(*const LoadTrustedPointerOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const LoadTrustedPointerOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const LoadTrustedPointerOperator, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const LoadTrustedPointerOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static LoadTrustedPointerOperator_VTABLE: rt::Const<(rt::VTable<LoadTrustedPointerOperator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoadTrustedPointerOperator_vtable {
            destroy: LoadTrustedPointerOperator::dtor,
            delete: |p0| unsafe {
                LoadTrustedPointerOperator::dtor(p0);
                ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<LoadTrustedPointerOperator>());
            },
            Equals: |p0, p1| unsafe {
                Operator1_LoadTrustedPointerParameters::compiler_Equals_Operator_ptr_const_39a66(
                    p0 as *const Operator1_LoadTrustedPointerParameters,
                    p1,
                )
            },
            HashCode: |p0| unsafe {
                Operator1_LoadTrustedPointerParameters::compiler_HashCode_const_06820(
                    p0 as *const Operator1_LoadTrustedPointerParameters,
                )
            },
            PrintToImpl: |p0, p1, p2| unsafe {
                Operator1_LoadTrustedPointerParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_1a517(
                    p0 as *const Operator1_LoadTrustedPointerParameters,
                    p1,
                    p2,
                )
            },
            PrintParameter: |p0, p1, p2| unsafe {
                Operator1_LoadTrustedPointerParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cbc10(
                    p0 as *const Operator1_LoadTrustedPointerParameters,
                    p1,
                    p2,
                )
            },
        },
    },));

impl LoadTrustedPointerOperator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_LoadTrustedPointerParameters::compiler_dtor_228b3(
            this as *mut Operator1_LoadTrustedPointerParameters,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, offset: i32, tag: TagRange) {
        Operator1_LoadTrustedPointerParameters::ctor_LoadTrustedPointerParameters(
            this as *mut Operator1_LoadTrustedPointerParameters,
            IrOpcode::kLoadTrustedPointer as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kEliminatable),
            c"LoadTrustedPointer".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            LoadTrustedPointerParameters { offset, tag },
        );
        (*this).base.base.vptr = &raw const LoadTrustedPointerOperator_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorBuilder {
    pub unsafe fn LoadTrustedPointer(this: *mut Self, offset: i32, tag: TagRange) -> *const Operator {
        Zone::New_LoadTrustedPointerOperator((*this).zone_, offset, tag) as *const Operator
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache {
    pub kPlugOperator: CommonOperatorGlobalCache_PlugOperator,
    pub kDeadOperator: CommonOperatorGlobalCache_DeadOperator,
    pub kUnreachableOperator: CommonOperatorGlobalCache_UnreachableOperator,
    pub kIfTrueOperator: CommonOperatorGlobalCache_IfTrueOperator,
    pub kIfFalseOperator: CommonOperatorGlobalCache_IfFalseOperator,
    pub kIfSuccessOperator: CommonOperatorGlobalCache_IfSuccessOperator,
    pub kIfExceptionOperator: CommonOperatorGlobalCache_IfExceptionOperator,
    pub kThrowOperator: CommonOperatorGlobalCache_ThrowOperator,
    pub kTerminateOperator: CommonOperatorGlobalCache_TerminateOperator,
    pub kLoopExitOperator: CommonOperatorGlobalCache_LoopExitOperator,
    pub kLoopExitEffectOperator: CommonOperatorGlobalCache_LoopExitEffectOperator,
    pub kCheckpointOperator: CommonOperatorGlobalCache_CheckpointOperator,
    pub kFinishRegionOperator: CommonOperatorGlobalCache_FinishRegionOperator,
    pub kRetainOperator: CommonOperatorGlobalCache_RetainOperator,
    pub kEnd1Operator: CommonOperatorGlobalCache_EndOperator<1>,
    pub kEnd2Operator: CommonOperatorGlobalCache_EndOperator<2>,
    pub kEnd3Operator: CommonOperatorGlobalCache_EndOperator<3>,
    pub kEnd4Operator: CommonOperatorGlobalCache_EndOperator<4>,
    pub kEnd5Operator: CommonOperatorGlobalCache_EndOperator<5>,
    pub kEnd6Operator: CommonOperatorGlobalCache_EndOperator<6>,
    pub kEnd7Operator: CommonOperatorGlobalCache_EndOperator<7>,
    pub kEnd8Operator: CommonOperatorGlobalCache_EndOperator<8>,
    pub kReturn1Operator: CommonOperatorGlobalCache_ReturnOperator<1>,
    pub kReturn2Operator: CommonOperatorGlobalCache_ReturnOperator<2>,
    pub kReturn3Operator: CommonOperatorGlobalCache_ReturnOperator<3>,
    pub kReturn4Operator: CommonOperatorGlobalCache_ReturnOperator<4>,
    pub kBranchJSNoneOperator: CommonOperatorGlobalCache_BranchOperator<0, 0>,
    pub kBranchJSTrueOperator: CommonOperatorGlobalCache_BranchOperator<0, 1>,
    pub kBranchJSFalseOperator: CommonOperatorGlobalCache_BranchOperator<0, 2>,
    pub kBranchMachineNoneOperator: CommonOperatorGlobalCache_BranchOperator<1, 0>,
    pub kBranchMachineTrueOperator: CommonOperatorGlobalCache_BranchOperator<1, 1>,
    pub kBranchMachineFalseOperator: CommonOperatorGlobalCache_BranchOperator<1, 2>,
    pub kBranchUnspecifiedNoneOperator: CommonOperatorGlobalCache_BranchOperator<2, 0>,
    pub kBranchUnspecifiedTrueOperator: CommonOperatorGlobalCache_BranchOperator<2, 1>,
    pub kBranchUnspecifiedFalseOperator: CommonOperatorGlobalCache_BranchOperator<2, 2>,
    pub kEffectPhi1Operator: CommonOperatorGlobalCache_EffectPhiOperator<1>,
    pub kEffectPhi2Operator: CommonOperatorGlobalCache_EffectPhiOperator<2>,
    pub kEffectPhi3Operator: CommonOperatorGlobalCache_EffectPhiOperator<3>,
    pub kEffectPhi4Operator: CommonOperatorGlobalCache_EffectPhiOperator<4>,
    pub kEffectPhi5Operator: CommonOperatorGlobalCache_EffectPhiOperator<5>,
    pub kEffectPhi6Operator: CommonOperatorGlobalCache_EffectPhiOperator<6>,
    pub kBeginRegionObservableOperator: CommonOperatorGlobalCache_BeginRegionOperator<0>,
    pub kBeginRegionNotObservableOperator: CommonOperatorGlobalCache_BeginRegionOperator<1>,
    pub kLoop1Operator: CommonOperatorGlobalCache_LoopOperator<1>,
    pub kLoop2Operator: CommonOperatorGlobalCache_LoopOperator<2>,
    pub kMerge1Operator: CommonOperatorGlobalCache_MergeOperator<1>,
    pub kMerge2Operator: CommonOperatorGlobalCache_MergeOperator<2>,
    pub kMerge3Operator: CommonOperatorGlobalCache_MergeOperator<3>,
    pub kMerge4Operator: CommonOperatorGlobalCache_MergeOperator<4>,
    pub kMerge5Operator: CommonOperatorGlobalCache_MergeOperator<5>,
    pub kMerge6Operator: CommonOperatorGlobalCache_MergeOperator<6>,
    pub kMerge7Operator: CommonOperatorGlobalCache_MergeOperator<7>,
    pub kMerge8Operator: CommonOperatorGlobalCache_MergeOperator<8>,
    pub kLoopExitValuekTaggedOperator: CommonOperatorGlobalCache_LoopExitValueOperator_9,
    pub kDeoptimizeMinusZeroOperator: CommonOperatorGlobalCache_DeoptimizeOperator<29>,
    pub kDeoptimizeWrongMapOperator: CommonOperatorGlobalCache_DeoptimizeOperator<64>,
    pub kDeoptimizeInsufficientTypeFeedbackForGenericKeyedAccessOperator:
        CommonOperatorGlobalCache_DeoptimizeOperator<19>,
    pub kDeoptimizeInsufficientTypeFeedbackForGenericNamedAccessOperator:
        CommonOperatorGlobalCache_DeoptimizeOperator<20>,
    pub kDeoptimizeIfDivisionByZeroOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator<7>,
    pub kDeoptimizeIfHoleOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator<9>,
    pub kDeoptimizeIfMinusZeroOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator<29>,
    pub kDeoptimizeIfOverflowOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator<51>,
    pub kDeoptimizeIfSmiOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator<53>,
    pub kDeoptimizeUnlessLostPrecisionOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<27>,
    pub kDeoptimizeUnlessLostPrecisionOrNaNOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<28>,
    pub kDeoptimizeUnlessNotAHeapNumberOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<33>,
    pub kDeoptimizeUnlessNotANumberOrOddballOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<39>,
    pub kDeoptimizeUnlessNotASmiOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<40>,
    pub kDeoptimizeUnlessOutOfBoundsOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<0>,
    pub kDeoptimizeUnlessWrongInstanceTypeOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<63>,
    pub kDeoptimizeUnlessWrongMapOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator<64>,
    pub kTrapIfTrapDivUnrepresentableOperatorWithFrameState: CommonOperatorGlobalCache_TrapIfOperator<1525, true>,
    pub kTrapIfTrapFloatUnrepresentableOperatorWithFrameState: CommonOperatorGlobalCache_TrapIfOperator<1527, true>,
    pub kTrapIfTrapDivUnrepresentableOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapIfOperator<1525, false>,
    pub kTrapIfTrapFloatUnrepresentableOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapIfOperator<1527, false>,
    pub kTrapUnlessTrapUnreachableOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1520, true>,
    pub kTrapUnlessTrapMemOutOfBoundsOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1522, true>,
    pub kTrapUnlessTrapDivByZeroOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1524, true>,
    pub kTrapUnlessTrapDivUnrepresentableOperatorWithFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator<1525, true>,
    pub kTrapUnlessTrapRemByZeroOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1526, true>,
    pub kTrapUnlessTrapFloatUnrepresentableOperatorWithFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator<1527, true>,
    pub kTrapUnlessTrapTableOutOfBoundsOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1532, true>,
    pub kTrapUnlessTrapNullFuncOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1529, true>,
    pub kTrapUnlessTrapFuncSigMismatchOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1528, true>,
    pub kTrapUnlessTrapUnreachableOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1520, false>,
    pub kTrapUnlessTrapMemOutOfBoundsOperatorWithoutFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator<1522, false>,
    pub kTrapUnlessTrapDivByZeroOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1524, false>,
    pub kTrapUnlessTrapDivUnrepresentableOperatorWithoutFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator<1525, false>,
    pub kTrapUnlessTrapRemByZeroOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1526, false>,
    pub kTrapUnlessTrapFloatUnrepresentableOperatorWithoutFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator<1527, false>,
    pub kTrapUnlessTrapTableOutOfBoundsOperatorWithoutFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator<1532, false>,
    pub kTrapUnlessTrapNullFuncOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator<1529, false>,
    pub kTrapUnlessTrapFuncSigMismatchOperatorWithoutFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator<1528, false>,
    pub kPhikTagged1Operator: CommonOperatorGlobalCache_PhiOperator<9, 1>,
    pub kPhikTagged2Operator: CommonOperatorGlobalCache_PhiOperator<9, 2>,
    pub kPhikTagged3Operator: CommonOperatorGlobalCache_PhiOperator<9, 3>,
    pub kPhikTagged4Operator: CommonOperatorGlobalCache_PhiOperator<9, 4>,
    pub kPhikTagged5Operator: CommonOperatorGlobalCache_PhiOperator<9, 5>,
    pub kPhikTagged6Operator: CommonOperatorGlobalCache_PhiOperator<9, 6>,
    pub kPhikBit2Operator: CommonOperatorGlobalCache_PhiOperator<1, 2>,
    pub kPhikFloat642Operator: CommonOperatorGlobalCache_PhiOperator<18, 2>,
    pub kPhikWord322Operator: CommonOperatorGlobalCache_PhiOperator<4, 2>,
    pub kInductionVariablePhi4Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator<4>,
    pub kInductionVariablePhi5Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator<5>,
    pub kInductionVariablePhi6Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator<6>,
    pub kInductionVariablePhi7Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator<7>,
    pub kParameter0Operator: CommonOperatorGlobalCache_ParameterOperator<0>,
    pub kParameter1Operator: CommonOperatorGlobalCache_ParameterOperator<1>,
    pub kParameter2Operator: CommonOperatorGlobalCache_ParameterOperator<2>,
    pub kParameter3Operator: CommonOperatorGlobalCache_ParameterOperator<3>,
    pub kParameter4Operator: CommonOperatorGlobalCache_ParameterOperator<4>,
    pub kParameter5Operator: CommonOperatorGlobalCache_ParameterOperator<5>,
    pub kParameter6Operator: CommonOperatorGlobalCache_ParameterOperator<6>,
    pub kProjection0Operator: CommonOperatorGlobalCache_ProjectionOperator<0>,
    pub kProjection1Operator: CommonOperatorGlobalCache_ProjectionOperator<1>,
    pub kStateValues0Operator: CommonOperatorGlobalCache_StateValuesOperator<0>,
    pub kStateValues1Operator: CommonOperatorGlobalCache_StateValuesOperator<1>,
    pub kStateValues2Operator: CommonOperatorGlobalCache_StateValuesOperator<2>,
    pub kStateValues3Operator: CommonOperatorGlobalCache_StateValuesOperator<3>,
    pub kStateValues4Operator: CommonOperatorGlobalCache_StateValuesOperator<4>,
    pub kStateValues5Operator: CommonOperatorGlobalCache_StateValuesOperator<5>,
    pub kStateValues6Operator: CommonOperatorGlobalCache_StateValuesOperator<6>,
    pub kStateValues7Operator: CommonOperatorGlobalCache_StateValuesOperator<7>,
    pub kStateValues8Operator: CommonOperatorGlobalCache_StateValuesOperator<8>,
    pub kStateValues10Operator: CommonOperatorGlobalCache_StateValuesOperator<10>,
    pub kStateValues11Operator: CommonOperatorGlobalCache_StateValuesOperator<11>,
    pub kStateValues12Operator: CommonOperatorGlobalCache_StateValuesOperator<12>,
    pub kStateValues13Operator: CommonOperatorGlobalCache_StateValuesOperator<13>,
    pub kStateValues14Operator: CommonOperatorGlobalCache_StateValuesOperator<14>,
}

impl CommonOperatorGlobalCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CommonOperatorGlobalCache_PlugOperator::ctor(&raw mut (*this).kPlugOperator);
        CommonOperatorGlobalCache_DeadOperator::ctor(&raw mut (*this).kDeadOperator);
        CommonOperatorGlobalCache_UnreachableOperator::ctor(&raw mut (*this).kUnreachableOperator);
        CommonOperatorGlobalCache_IfTrueOperator::ctor(&raw mut (*this).kIfTrueOperator);
        CommonOperatorGlobalCache_IfFalseOperator::ctor(&raw mut (*this).kIfFalseOperator);
        CommonOperatorGlobalCache_IfSuccessOperator::ctor(&raw mut (*this).kIfSuccessOperator);
        CommonOperatorGlobalCache_IfExceptionOperator::ctor(&raw mut (*this).kIfExceptionOperator);
        CommonOperatorGlobalCache_ThrowOperator::ctor(&raw mut (*this).kThrowOperator);
        CommonOperatorGlobalCache_TerminateOperator::ctor(&raw mut (*this).kTerminateOperator);
        CommonOperatorGlobalCache_LoopExitOperator::ctor(&raw mut (*this).kLoopExitOperator);
        CommonOperatorGlobalCache_LoopExitEffectOperator::ctor(&raw mut (*this).kLoopExitEffectOperator);
        CommonOperatorGlobalCache_CheckpointOperator::ctor(&raw mut (*this).kCheckpointOperator);
        CommonOperatorGlobalCache_FinishRegionOperator::ctor(&raw mut (*this).kFinishRegionOperator);
        CommonOperatorGlobalCache_RetainOperator::ctor(&raw mut (*this).kRetainOperator);
        CommonOperatorGlobalCache_EndOperator::<1>::compiler_ctor_d3d3a(&raw mut (*this).kEnd1Operator);
        CommonOperatorGlobalCache_EndOperator::<2>::compiler_ctor_79254(&raw mut (*this).kEnd2Operator);
        CommonOperatorGlobalCache_EndOperator::<3>::compiler_ctor_09c38(&raw mut (*this).kEnd3Operator);
        CommonOperatorGlobalCache_EndOperator::<4>::compiler_ctor_a37f2(&raw mut (*this).kEnd4Operator);
        CommonOperatorGlobalCache_EndOperator::<5>::compiler_ctor_16be0(&raw mut (*this).kEnd5Operator);
        CommonOperatorGlobalCache_EndOperator::<6>::compiler_ctor_b07a5(&raw mut (*this).kEnd6Operator);
        CommonOperatorGlobalCache_EndOperator::<7>::compiler_ctor_55010(&raw mut (*this).kEnd7Operator);
        CommonOperatorGlobalCache_EndOperator::<8>::compiler_ctor_1dac4(&raw mut (*this).kEnd8Operator);
        CommonOperatorGlobalCache_ReturnOperator::<1>::compiler_ctor_0c5fe(&raw mut (*this).kReturn1Operator);
        CommonOperatorGlobalCache_ReturnOperator::<2>::compiler_ctor_95360(&raw mut (*this).kReturn2Operator);
        CommonOperatorGlobalCache_ReturnOperator::<3>::compiler_ctor_e6a31(&raw mut (*this).kReturn3Operator);
        CommonOperatorGlobalCache_ReturnOperator::<4>::compiler_ctor_7e2c6(&raw mut (*this).kReturn4Operator);
        CommonOperatorGlobalCache_BranchOperator::<0, 0>::compiler_ctor_51bbf(&raw mut (*this).kBranchJSNoneOperator);
        CommonOperatorGlobalCache_BranchOperator::<0, 1>::compiler_ctor_f2c1c(&raw mut (*this).kBranchJSTrueOperator);
        CommonOperatorGlobalCache_BranchOperator::<0, 2>::compiler_ctor_3a99a(&raw mut (*this).kBranchJSFalseOperator);
        CommonOperatorGlobalCache_BranchOperator::<1, 0>::compiler_ctor_653f8(
            &raw mut (*this).kBranchMachineNoneOperator,
        );
        CommonOperatorGlobalCache_BranchOperator::<1, 1>::compiler_ctor_33c1d(
            &raw mut (*this).kBranchMachineTrueOperator,
        );
        CommonOperatorGlobalCache_BranchOperator::<1, 2>::compiler_ctor_23a9b(
            &raw mut (*this).kBranchMachineFalseOperator,
        );
        CommonOperatorGlobalCache_BranchOperator::<2, 0>::compiler_ctor_164ad(
            &raw mut (*this).kBranchUnspecifiedNoneOperator,
        );
        CommonOperatorGlobalCache_BranchOperator::<2, 1>::compiler_ctor_18b6a(
            &raw mut (*this).kBranchUnspecifiedTrueOperator,
        );
        CommonOperatorGlobalCache_BranchOperator::<2, 2>::compiler_ctor_80a94(
            &raw mut (*this).kBranchUnspecifiedFalseOperator,
        );
        CommonOperatorGlobalCache_EffectPhiOperator::<1>::compiler_ctor_da2aa(&raw mut (*this).kEffectPhi1Operator);
        CommonOperatorGlobalCache_EffectPhiOperator::<2>::compiler_ctor_fc9c0(&raw mut (*this).kEffectPhi2Operator);
        CommonOperatorGlobalCache_EffectPhiOperator::<3>::compiler_ctor_e161a(&raw mut (*this).kEffectPhi3Operator);
        CommonOperatorGlobalCache_EffectPhiOperator::<4>::compiler_ctor_384fb(&raw mut (*this).kEffectPhi4Operator);
        CommonOperatorGlobalCache_EffectPhiOperator::<5>::compiler_ctor_09ce3(&raw mut (*this).kEffectPhi5Operator);
        CommonOperatorGlobalCache_EffectPhiOperator::<6>::compiler_ctor_0b898(&raw mut (*this).kEffectPhi6Operator);
        CommonOperatorGlobalCache_BeginRegionOperator::<0>::compiler_ctor_4d126(
            &raw mut (*this).kBeginRegionObservableOperator,
        );
        CommonOperatorGlobalCache_BeginRegionOperator::<1>::compiler_ctor_64741(
            &raw mut (*this).kBeginRegionNotObservableOperator,
        );
        CommonOperatorGlobalCache_LoopOperator::<1>::compiler_ctor_6d14d(&raw mut (*this).kLoop1Operator);
        CommonOperatorGlobalCache_LoopOperator::<2>::compiler_ctor_d674e(&raw mut (*this).kLoop2Operator);
        CommonOperatorGlobalCache_MergeOperator::<1>::compiler_ctor_49cbb(&raw mut (*this).kMerge1Operator);
        CommonOperatorGlobalCache_MergeOperator::<2>::compiler_ctor_a35f7(&raw mut (*this).kMerge2Operator);
        CommonOperatorGlobalCache_MergeOperator::<3>::compiler_ctor_24a03(&raw mut (*this).kMerge3Operator);
        CommonOperatorGlobalCache_MergeOperator::<4>::compiler_ctor_207d7(&raw mut (*this).kMerge4Operator);
        CommonOperatorGlobalCache_MergeOperator::<5>::compiler_ctor_e1efd(&raw mut (*this).kMerge5Operator);
        CommonOperatorGlobalCache_MergeOperator::<6>::compiler_ctor_97a0f(&raw mut (*this).kMerge6Operator);
        CommonOperatorGlobalCache_MergeOperator::<7>::compiler_ctor_db080(&raw mut (*this).kMerge7Operator);
        CommonOperatorGlobalCache_MergeOperator::<8>::compiler_ctor_41311(&raw mut (*this).kMerge8Operator);
        CommonOperatorGlobalCache_LoopExitValueOperator_9::ctor(&raw mut (*this).kLoopExitValuekTaggedOperator);
        CommonOperatorGlobalCache_DeoptimizeOperator::<29>::compiler_ctor_cee9f(
            &raw mut (*this).kDeoptimizeMinusZeroOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeOperator::<64>::compiler_ctor_84a56(
            &raw mut (*this).kDeoptimizeWrongMapOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeOperator::<19>::compiler_ctor_65fcc(
            &raw mut (*this).kDeoptimizeInsufficientTypeFeedbackForGenericKeyedAccessOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeOperator::<20>::compiler_ctor_78355(
            &raw mut (*this).kDeoptimizeInsufficientTypeFeedbackForGenericNamedAccessOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeIfOperator::<7>::compiler_ctor_3bf04(
            &raw mut (*this).kDeoptimizeIfDivisionByZeroOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeIfOperator::<9>::compiler_ctor_60209(
            &raw mut (*this).kDeoptimizeIfHoleOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeIfOperator::<29>::compiler_ctor_0866a(
            &raw mut (*this).kDeoptimizeIfMinusZeroOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeIfOperator::<51>::compiler_ctor_2b926(
            &raw mut (*this).kDeoptimizeIfOverflowOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeIfOperator::<53>::compiler_ctor_cb792(
            &raw mut (*this).kDeoptimizeIfSmiOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<27>::compiler_ctor_91b02(
            &raw mut (*this).kDeoptimizeUnlessLostPrecisionOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<28>::compiler_ctor_42e20(
            &raw mut (*this).kDeoptimizeUnlessLostPrecisionOrNaNOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<33>::compiler_ctor_25826(
            &raw mut (*this).kDeoptimizeUnlessNotAHeapNumberOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<39>::compiler_ctor_d0a04(
            &raw mut (*this).kDeoptimizeUnlessNotANumberOrOddballOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<40>::compiler_ctor_36765(
            &raw mut (*this).kDeoptimizeUnlessNotASmiOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<0>::compiler_ctor_4d5f0(
            &raw mut (*this).kDeoptimizeUnlessOutOfBoundsOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<63>::compiler_ctor_5950f(
            &raw mut (*this).kDeoptimizeUnlessWrongInstanceTypeOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<64>::compiler_ctor_29d97(
            &raw mut (*this).kDeoptimizeUnlessWrongMapOperator,
        );
        CommonOperatorGlobalCache_TrapIfOperator::<1525, true>::compiler_ctor_1b334(
            &raw mut (*this).kTrapIfTrapDivUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapIfOperator::<1527, true>::compiler_ctor_85150(
            &raw mut (*this).kTrapIfTrapFloatUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapIfOperator::<1525, false>::compiler_ctor_f3542(
            &raw mut (*this).kTrapIfTrapDivUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapIfOperator::<1527, false>::compiler_ctor_f1539(
            &raw mut (*this).kTrapIfTrapFloatUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1520, true>::compiler_ctor_cb5b5(
            &raw mut (*this).kTrapUnlessTrapUnreachableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1522, true>::compiler_ctor_2a56f(
            &raw mut (*this).kTrapUnlessTrapMemOutOfBoundsOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1524, true>::compiler_ctor_d601b(
            &raw mut (*this).kTrapUnlessTrapDivByZeroOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1525, true>::compiler_ctor_3ec3b(
            &raw mut (*this).kTrapUnlessTrapDivUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1526, true>::compiler_ctor_17e52(
            &raw mut (*this).kTrapUnlessTrapRemByZeroOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1527, true>::compiler_ctor_1c0f4(
            &raw mut (*this).kTrapUnlessTrapFloatUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1532, true>::compiler_ctor_a2e7b(
            &raw mut (*this).kTrapUnlessTrapTableOutOfBoundsOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1529, true>::compiler_ctor_52263(
            &raw mut (*this).kTrapUnlessTrapNullFuncOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1528, true>::compiler_ctor_48936(
            &raw mut (*this).kTrapUnlessTrapFuncSigMismatchOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1520, false>::compiler_ctor_ce0da(
            &raw mut (*this).kTrapUnlessTrapUnreachableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1522, false>::compiler_ctor_66a1f(
            &raw mut (*this).kTrapUnlessTrapMemOutOfBoundsOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1524, false>::compiler_ctor_3efe0(
            &raw mut (*this).kTrapUnlessTrapDivByZeroOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1525, false>::compiler_ctor_aacc7(
            &raw mut (*this).kTrapUnlessTrapDivUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1526, false>::compiler_ctor_bcee3(
            &raw mut (*this).kTrapUnlessTrapRemByZeroOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1527, false>::compiler_ctor_c4f4b(
            &raw mut (*this).kTrapUnlessTrapFloatUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1532, false>::compiler_ctor_fb8ac(
            &raw mut (*this).kTrapUnlessTrapTableOutOfBoundsOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1529, false>::compiler_ctor_a0bd8(
            &raw mut (*this).kTrapUnlessTrapNullFuncOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator::<1528, false>::compiler_ctor_1dd3f(
            &raw mut (*this).kTrapUnlessTrapFuncSigMismatchOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_PhiOperator::<9, 1>::compiler_ctor_859a4(&raw mut (*this).kPhikTagged1Operator);
        CommonOperatorGlobalCache_PhiOperator::<9, 2>::compiler_ctor_1ac92(&raw mut (*this).kPhikTagged2Operator);
        CommonOperatorGlobalCache_PhiOperator::<9, 3>::compiler_ctor_180ca(&raw mut (*this).kPhikTagged3Operator);
        CommonOperatorGlobalCache_PhiOperator::<9, 4>::compiler_ctor_511cc(&raw mut (*this).kPhikTagged4Operator);
        CommonOperatorGlobalCache_PhiOperator::<9, 5>::compiler_ctor_48f31(&raw mut (*this).kPhikTagged5Operator);
        CommonOperatorGlobalCache_PhiOperator::<9, 6>::compiler_ctor_9b517(&raw mut (*this).kPhikTagged6Operator);
        CommonOperatorGlobalCache_PhiOperator::<1, 2>::compiler_ctor_5bf8c(&raw mut (*this).kPhikBit2Operator);
        CommonOperatorGlobalCache_PhiOperator::<18, 2>::compiler_ctor_a294f(&raw mut (*this).kPhikFloat642Operator);
        CommonOperatorGlobalCache_PhiOperator::<4, 2>::compiler_ctor_e2a98(&raw mut (*this).kPhikWord322Operator);
        CommonOperatorGlobalCache_InductionVariablePhiOperator::<4>::compiler_ctor_887a3(
            &raw mut (*this).kInductionVariablePhi4Operator,
        );
        CommonOperatorGlobalCache_InductionVariablePhiOperator::<5>::compiler_ctor_48bd1(
            &raw mut (*this).kInductionVariablePhi5Operator,
        );
        CommonOperatorGlobalCache_InductionVariablePhiOperator::<6>::compiler_ctor_ff2df(
            &raw mut (*this).kInductionVariablePhi6Operator,
        );
        CommonOperatorGlobalCache_InductionVariablePhiOperator::<7>::compiler_ctor_03589(
            &raw mut (*this).kInductionVariablePhi7Operator,
        );
        CommonOperatorGlobalCache_ParameterOperator::<0>::compiler_ctor_5a3cf(&raw mut (*this).kParameter0Operator);
        CommonOperatorGlobalCache_ParameterOperator::<1>::compiler_ctor_5f3f5(&raw mut (*this).kParameter1Operator);
        CommonOperatorGlobalCache_ParameterOperator::<2>::compiler_ctor_c3a8c(&raw mut (*this).kParameter2Operator);
        CommonOperatorGlobalCache_ParameterOperator::<3>::compiler_ctor_37557(&raw mut (*this).kParameter3Operator);
        CommonOperatorGlobalCache_ParameterOperator::<4>::compiler_ctor_6d272(&raw mut (*this).kParameter4Operator);
        CommonOperatorGlobalCache_ParameterOperator::<5>::compiler_ctor_ad689(&raw mut (*this).kParameter5Operator);
        CommonOperatorGlobalCache_ParameterOperator::<6>::compiler_ctor_79479(&raw mut (*this).kParameter6Operator);
        CommonOperatorGlobalCache_ProjectionOperator::<0>::compiler_ctor_46172(&raw mut (*this).kProjection0Operator);
        CommonOperatorGlobalCache_ProjectionOperator::<1>::compiler_ctor_b67c8(&raw mut (*this).kProjection1Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<0>::compiler_ctor_6a1db(&raw mut (*this).kStateValues0Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<1>::compiler_ctor_4b57d(&raw mut (*this).kStateValues1Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<2>::compiler_ctor_dbb82(&raw mut (*this).kStateValues2Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<3>::compiler_ctor_c404a(&raw mut (*this).kStateValues3Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<4>::compiler_ctor_bbae1(&raw mut (*this).kStateValues4Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<5>::compiler_ctor_6d0cd(&raw mut (*this).kStateValues5Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<6>::compiler_ctor_07b0c(&raw mut (*this).kStateValues6Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<7>::compiler_ctor_a5431(&raw mut (*this).kStateValues7Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<8>::compiler_ctor_36095(&raw mut (*this).kStateValues8Operator);
        CommonOperatorGlobalCache_StateValuesOperator::<10>::compiler_ctor_c53ad(
            &raw mut (*this).kStateValues10Operator,
        );
        CommonOperatorGlobalCache_StateValuesOperator::<11>::compiler_ctor_f61c0(
            &raw mut (*this).kStateValues11Operator,
        );
        CommonOperatorGlobalCache_StateValuesOperator::<12>::compiler_ctor_75b93(
            &raw mut (*this).kStateValues12Operator,
        );
        CommonOperatorGlobalCache_StateValuesOperator::<13>::compiler_ctor_f11c8(
            &raw mut (*this).kStateValues13Operator,
        );
        CommonOperatorGlobalCache_StateValuesOperator::<14>::compiler_ctor_55b38(
            &raw mut (*this).kStateValues14Operator,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_CheckpointOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_CheckpointOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_CheckpointOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_CheckpointOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_CheckpointOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_CheckpointOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_CheckpointOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_CheckpointOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_CheckpointOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_CheckpointOperator_vtable {
        destroy: CommonOperatorGlobalCache_CheckpointOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_CheckpointOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_CheckpointOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_CheckpointOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kCheckpoint as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"Checkpoint".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_CheckpointOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeadOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeadOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeadOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeadOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeadOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeadOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_DeadOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeadOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeadOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeadOperator_vtable {
        destroy: CommonOperatorGlobalCache_DeadOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeadOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeadOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_DeadOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kDead as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kFoldable),
            c"Dead".as_ptr(),
            0,
            0,
            0,
            1,
            1,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_DeadOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_FinishRegionOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_FinishRegionOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_FinishRegionOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_FinishRegionOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_FinishRegionOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_FinishRegionOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_FinishRegionOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_FinishRegionOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_FinishRegionOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_FinishRegionOperator_vtable {
        destroy: CommonOperatorGlobalCache_FinishRegionOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_FinishRegionOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_FinishRegionOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_FinishRegionOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kFinishRegion as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"FinishRegion".as_ptr(),
            1,
            1,
            0,
            1,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_FinishRegionOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfExceptionOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfExceptionOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_IfExceptionOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_IfExceptionOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_IfExceptionOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_IfExceptionOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_IfExceptionOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_IfExceptionOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_IfExceptionOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_IfExceptionOperator_vtable {
        destroy: CommonOperatorGlobalCache_IfExceptionOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_IfExceptionOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_IfExceptionOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_IfExceptionOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kIfException as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"IfException".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            1,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_IfExceptionOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfFalseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfFalseOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_IfFalseOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_IfFalseOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_IfFalseOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_IfFalseOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_IfFalseOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_IfFalseOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_IfFalseOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_IfFalseOperator_vtable {
        destroy: CommonOperatorGlobalCache_IfFalseOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_IfFalseOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_IfFalseOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_IfFalseOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kIfFalse as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"IfFalse".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_IfFalseOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfSuccessOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfSuccessOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_IfSuccessOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_IfSuccessOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_IfSuccessOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_IfSuccessOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_IfSuccessOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_IfSuccessOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_IfSuccessOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_IfSuccessOperator_vtable {
        destroy: CommonOperatorGlobalCache_IfSuccessOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_IfSuccessOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_IfSuccessOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_IfSuccessOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kIfSuccess as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"IfSuccess".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_IfSuccessOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfTrueOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_IfTrueOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_IfTrueOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_IfTrueOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_IfTrueOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_IfTrueOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_IfTrueOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_IfTrueOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_IfTrueOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_IfTrueOperator_vtable {
        destroy: CommonOperatorGlobalCache_IfTrueOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_IfTrueOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_IfTrueOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_IfTrueOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kIfTrue as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"IfTrue".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_IfTrueOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopExitEffectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopExitEffectOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_LoopExitEffectOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_LoopExitEffectOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_LoopExitEffectOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_LoopExitEffectOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_LoopExitEffectOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_LoopExitEffectOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_LoopExitEffectOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_LoopExitEffectOperator_vtable {
        destroy: CommonOperatorGlobalCache_LoopExitEffectOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_LoopExitEffectOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_LoopExitEffectOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_LoopExitEffectOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kLoopExitEffect as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            c"LoopExitEffect".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_LoopExitEffectOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopExitOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopExitOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_LoopExitOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_LoopExitOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_LoopExitOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_LoopExitOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_LoopExitOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_LoopExitOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_LoopExitOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_LoopExitOperator_vtable {
        destroy: CommonOperatorGlobalCache_LoopExitOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_LoopExitOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_LoopExitOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_LoopExitOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kLoopExit as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"LoopExit".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_LoopExitOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PlugOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PlugOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PlugOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PlugOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PlugOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PlugOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PlugOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PlugOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PlugOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PlugOperator_vtable {
        destroy: CommonOperatorGlobalCache_PlugOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PlugOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PlugOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_PlugOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kPlug as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            c"Plug".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_PlugOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_RetainOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_RetainOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_RetainOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_RetainOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_RetainOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_RetainOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_RetainOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_RetainOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_RetainOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_RetainOperator_vtable {
        destroy: CommonOperatorGlobalCache_RetainOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_RetainOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_RetainOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_RetainOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kRetain as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"Retain".as_ptr(),
            1,
            1,
            0,
            0,
            1,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_RetainOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TerminateOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TerminateOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TerminateOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TerminateOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TerminateOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TerminateOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TerminateOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TerminateOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TerminateOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TerminateOperator_vtable {
        destroy: CommonOperatorGlobalCache_TerminateOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TerminateOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_TerminateOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TerminateOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kTerminate as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"Terminate".as_ptr(),
            0,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_TerminateOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ThrowOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ThrowOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ThrowOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ThrowOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ThrowOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ThrowOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_ThrowOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ThrowOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ThrowOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ThrowOperator_vtable {
        destroy: CommonOperatorGlobalCache_ThrowOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ThrowOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ThrowOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ThrowOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kThrow as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kKontrol),
            c"Throw".as_ptr(),
            0,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_ThrowOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_UnreachableOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_UnreachableOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_UnreachableOperator),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_UnreachableOperator),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_UnreachableOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_UnreachableOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_UnreachableOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_UnreachableOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_UnreachableOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_UnreachableOperator_vtable {
        destroy: CommonOperatorGlobalCache_UnreachableOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_UnreachableOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_UnreachableOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_UnreachableOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kUnreachable as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kFoldable),
            c"Unreachable".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_UnreachableOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator<const kInputCount: usize> {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_vtable<const kInputCount: usize> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator<kInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator<kInputCount>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator<kInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator<kInputCount>) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_EndOperator<kInputCount>, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_EndOperator::<1>::compiler_dtor_41ff1,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<1>::compiler_dtor_41ff1(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<1>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_41ff1(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    /// counts
    #[inline]
    pub unsafe fn compiler_ctor_d3d3a(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EndOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<2> {
        destroy: CommonOperatorGlobalCache_EndOperator::<2>::compiler_dtor_4be91,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<2>::compiler_dtor_4be91(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<2>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<2> {
    #[inline]
    pub unsafe fn compiler_dtor_4be91(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_79254(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EndOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<3> {
        destroy: CommonOperatorGlobalCache_EndOperator::<3>::compiler_dtor_f1b32,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<3>::compiler_dtor_f1b32(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<3>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<3> {
    #[inline]
    pub unsafe fn compiler_dtor_f1b32(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_09c38(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            3,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EndOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<4> {
        destroy: CommonOperatorGlobalCache_EndOperator::<4>::compiler_dtor_5ef53,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<4>::compiler_dtor_5ef53(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<4>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<4> {
    #[inline]
    pub unsafe fn compiler_dtor_5ef53(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_a37f2(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            4,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EndOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<5> {
        destroy: CommonOperatorGlobalCache_EndOperator::<5>::compiler_dtor_6044c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<5>::compiler_dtor_6044c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<5>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<5> {
    #[inline]
    pub unsafe fn compiler_dtor_6044c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_16be0(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            5,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EndOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<6> {
        destroy: CommonOperatorGlobalCache_EndOperator::<6>::compiler_dtor_8a4c7,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<6>::compiler_dtor_8a4c7(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<6>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<6> {
    #[inline]
    pub unsafe fn compiler_dtor_8a4c7(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_b07a5(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            6,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EndOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<7>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<7> {
        destroy: CommonOperatorGlobalCache_EndOperator::<7>::compiler_dtor_9fa76,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<7>::compiler_dtor_9fa76(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<7>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<7> {
    #[inline]
    pub unsafe fn compiler_dtor_9fa76(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_55010(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            7,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_7_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EndOperator_8_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_vtable<8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_vtable::<8> {
        destroy: CommonOperatorGlobalCache_EndOperator::<8>::compiler_dtor_b9d13,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator::<8>::compiler_dtor_b9d13(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator<8>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator<8> {
    #[inline]
    pub unsafe fn compiler_dtor_b9d13(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_1dac4(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"End".as_ptr(),
            0,
            0,
            8,
            0,
            0,
            0,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_EndOperator_8_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator<const kValueInputCount: usize> {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_vtable<const kValueInputCount: usize> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator<kValueInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator<kValueInputCount>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator<kValueInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator<kValueInputCount>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_ReturnOperator<kValueInputCount>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_ReturnOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_ReturnOperator::<1>::compiler_dtor_a1667,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator::<1>::compiler_dtor_a1667(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator<1>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_a1667(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    /// counts
    #[inline]
    pub unsafe fn compiler_ctor_0c5fe(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kNoThrow),
            /* name */ c"Return".as_ptr(),
            1 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_ReturnOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ReturnOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_vtable<2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_vtable::<2> {
        destroy: CommonOperatorGlobalCache_ReturnOperator::<2>::compiler_dtor_3aafa,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator::<2>::compiler_dtor_3aafa(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator<2>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator<2> {
    #[inline]
    pub unsafe fn compiler_dtor_3aafa(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_95360(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kNoThrow),
            /* name */ c"Return".as_ptr(),
            2 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_ReturnOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ReturnOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_vtable<3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_vtable::<3> {
        destroy: CommonOperatorGlobalCache_ReturnOperator::<3>::compiler_dtor_43f0c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator::<3>::compiler_dtor_43f0c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator<3>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator<3> {
    #[inline]
    pub unsafe fn compiler_dtor_43f0c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_e6a31(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kNoThrow),
            /* name */ c"Return".as_ptr(),
            3 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_ReturnOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ReturnOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_vtable<4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_vtable::<4> {
        destroy: CommonOperatorGlobalCache_ReturnOperator::<4>::compiler_dtor_5ccf3,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator::<4>::compiler_dtor_5ccf3(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator<4>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator<4> {
    #[inline]
    pub unsafe fn compiler_dtor_5ccf3(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_7e2c6(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kNoThrow),
            /* name */ c"Return".as_ptr(),
            4 + 1,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_ReturnOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator<const SEMANTICS: i32, const HINT: u8> {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_vtable<const SEMANTICS: i32, const HINT: u8> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator<SEMANTICS, HINT>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator<SEMANTICS, HINT>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator<SEMANTICS, HINT>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator<SEMANTICS, HINT>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_BranchOperator<SEMANTICS, HINT>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_BranchOperator<SEMANTICS, HINT>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_BranchOperator_0_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<0, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<0, 2> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<0, 2>::compiler_dtor_77125,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<0, 2>::compiler_dtor_77125(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<0, 2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<0, 2> {
    #[inline]
    pub unsafe fn compiler_dtor_77125(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    /// parameter
    #[inline]
    pub unsafe fn compiler_ctor_3a99a(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(0, 2),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_0_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_0_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<0, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<0, 0> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<0, 0>::compiler_dtor_a22cb,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<0, 0>::compiler_dtor_a22cb(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<0, 0>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<0, 0> {
    #[inline]
    pub unsafe fn compiler_dtor_a22cb(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_51bbf(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(0, 0),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_0_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_0_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<0, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<0, 1> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<0, 1>::compiler_dtor_b2aef,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<0, 1>::compiler_dtor_b2aef(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<0, 1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<0, 1> {
    #[inline]
    pub unsafe fn compiler_dtor_b2aef(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_f2c1c(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(0, 1),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_0_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_1_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<1, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<1, 2> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<1, 2>::compiler_dtor_dde4b,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<1, 2>::compiler_dtor_dde4b(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<1, 2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<1, 2> {
    #[inline]
    pub unsafe fn compiler_dtor_dde4b(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_23a9b(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(1, 2),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_1_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_1_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<1, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<1, 0> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<1, 0>::compiler_dtor_ed16c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<1, 0>::compiler_dtor_ed16c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<1, 0>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<1, 0> {
    #[inline]
    pub unsafe fn compiler_dtor_ed16c(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_653f8(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(1, 0),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_1_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_1_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<1, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<1, 1> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<1, 1>::compiler_dtor_9aaa9,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<1, 1>::compiler_dtor_9aaa9(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<1, 1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<1, 1> {
    #[inline]
    pub unsafe fn compiler_dtor_9aaa9(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_33c1d(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(1, 1),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_1_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_2_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<2, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<2, 2> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<2, 2>::compiler_dtor_7e27f,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<2, 2>::compiler_dtor_7e27f(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<2, 2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<2, 2> {
    #[inline]
    pub unsafe fn compiler_dtor_7e27f(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_80a94(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(2, 2),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_2_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_2_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<2, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<2, 0> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<2, 0>::compiler_dtor_8298b,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<2, 0>::compiler_dtor_8298b(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<2, 0>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<2, 0> {
    #[inline]
    pub unsafe fn compiler_dtor_8298b(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_164ad(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(2, 0),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_2_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BranchOperator_2_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_vtable<2, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_vtable::<2, 1> {
        destroy: CommonOperatorGlobalCache_BranchOperator::<2, 1>::compiler_dtor_8f359,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator::<2, 1>::compiler_dtor_8f359(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator<2, 1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_BranchParameters::compiler_Equals_Operator_ptr_const_37331(
                p0 as *const Operator1_BranchParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_BranchParameters::compiler_HashCode_const_3aadb(p0 as *const Operator1_BranchParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_5f09c(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_cb8ee(
                p0 as *const Operator1_BranchParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator<2, 1> {
    #[inline]
    pub unsafe fn compiler_dtor_8f359(this: *mut Self) {
        Operator1_BranchParameters::compiler_dtor_73284(this as *mut Operator1_BranchParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_18b6a(this: *mut Self) {
        Operator1_BranchParameters::ctor_BranchParameters(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            /* counts */ 2,
            BranchParameters::new(2, 1),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_2_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator<const kEffectInputCount: i32> {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_vtable<const kEffectInputCount: i32> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator<kEffectInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator<kEffectInputCount>),
    pub Equals:
        unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator<kEffectInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator<kEffectInputCount>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_EffectPhiOperator<kEffectInputCount>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator::<1>::compiler_dtor_7c91c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator::<1>::compiler_dtor_7c91c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator<1>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_7c91c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    /// counts
    #[inline]
    pub unsafe fn compiler_ctor_da2aa(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_EffectPhiOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_vtable<2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_vtable::<2> {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator::<2>::compiler_dtor_630c4,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator::<2>::compiler_dtor_630c4(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator<2>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator<2> {
    #[inline]
    pub unsafe fn compiler_dtor_630c4(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_fc9c0(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            2,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_EffectPhiOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_vtable<3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_vtable::<3> {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator::<3>::compiler_dtor_3c14e,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator::<3>::compiler_dtor_3c14e(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator<3>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator<3> {
    #[inline]
    pub unsafe fn compiler_dtor_3c14e(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_e161a(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            3,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_EffectPhiOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_vtable<4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_vtable::<4> {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator::<4>::compiler_dtor_b5a9f,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator::<4>::compiler_dtor_b5a9f(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator<4>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator<4> {
    #[inline]
    pub unsafe fn compiler_dtor_b5a9f(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_384fb(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            4,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_EffectPhiOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_vtable<5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_vtable::<5> {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator::<5>::compiler_dtor_db652,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator::<5>::compiler_dtor_db652(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator<5>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator<5> {
    #[inline]
    pub unsafe fn compiler_dtor_db652(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_09ce3(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            5,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_EffectPhiOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_vtable<6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_vtable::<6> {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator::<6>::compiler_dtor_28c28,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator::<6>::compiler_dtor_28c28(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator<6>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator<6> {
    #[inline]
    pub unsafe fn compiler_dtor_28c28(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_0b898(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"EffectPhi".as_ptr(),
            0,
            6,
            1,
            0,
            1,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_EffectPhiOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BeginRegionOperator<const kRegionObservability: u8> {
    pub base: Operator1_AtomicMemoryOrder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BeginRegionOperator_vtable<const kRegionObservability: u8> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BeginRegionOperator<kRegionObservability>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BeginRegionOperator<kRegionObservability>),
    pub Equals:
        unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator<kRegionObservability>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator<kRegionObservability>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_BeginRegionOperator<kRegionObservability>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_BeginRegionOperator<kRegionObservability>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_BeginRegionOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BeginRegionOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BeginRegionOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_BeginRegionOperator::<1>::compiler_dtor_53da7,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BeginRegionOperator::<1>::compiler_dtor_53da7(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BeginRegionOperator<1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_846f2(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_cc3f2(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_99749(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f34a(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BeginRegionOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_53da7(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_4d66d(this as *mut Operator1_AtomicMemoryOrder);
    }

    /// parameter
    #[inline]
    pub unsafe fn compiler_ctor_64741(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_RegionObservability(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kBeginRegion as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            1,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BeginRegionOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_BeginRegionOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BeginRegionOperator_vtable<0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BeginRegionOperator_vtable::<0> {
        destroy: CommonOperatorGlobalCache_BeginRegionOperator::<0>::compiler_dtor_96894,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BeginRegionOperator::<0>::compiler_dtor_96894(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BeginRegionOperator<0>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_846f2(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_cc3f2(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_99749(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_4f34a(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_BeginRegionOperator<0> {
    #[inline]
    pub unsafe fn compiler_dtor_96894(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_4d66d(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_4d126(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_RegionObservability(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kBeginRegion as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            /* counts */ 0,
            0,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BeginRegionOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopOperator<const kInputCount: usize> {
    pub base: Operator1_FeedbackSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopOperator_vtable<const kInputCount: usize> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_LoopOperator<kInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_LoopOperator<kInputCount>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator<kInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator<kInputCount>) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_LoopOperator<kInputCount>, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_LoopOperator<kInputCount>, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_LoopOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_LoopOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_LoopOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_LoopOperator::<1>::compiler_dtor_295c5,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_LoopOperator::<1>::compiler_dtor_295c5(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_LoopOperator<1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_FeedbackSource::compiler_Equals_Operator_ptr_const_36fd0(
                p0 as *const Operator1_FeedbackSource,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_FeedbackSource::compiler_HashCode_const_db0bd(p0 as *const Operator1_FeedbackSource)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a8ccd(
                p0 as *const Operator1_FeedbackSource,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_47f3f(
                p0 as *const Operator1_FeedbackSource,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_LoopOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_295c5(this: *mut Self) {
        Operator1_FeedbackSource::compiler_dtor_a1eb1(this as *mut Operator1_FeedbackSource);
    }

    /// counts
    #[inline]
    pub unsafe fn compiler_ctor_6d14d(this: *mut Self) {
        Operator1_FeedbackSource::ctor_FeedbackSource(
            this as *mut Operator1_FeedbackSource,
            IrOpcode::kLoop as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Loop".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_LoopOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_LoopOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_LoopOperator_vtable<2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_LoopOperator_vtable::<2> {
        destroy: CommonOperatorGlobalCache_LoopOperator::<2>::compiler_dtor_b6e1a,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_LoopOperator::<2>::compiler_dtor_b6e1a(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_LoopOperator<2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_FeedbackSource::compiler_Equals_Operator_ptr_const_36fd0(
                p0 as *const Operator1_FeedbackSource,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_FeedbackSource::compiler_HashCode_const_db0bd(p0 as *const Operator1_FeedbackSource)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_a8ccd(
                p0 as *const Operator1_FeedbackSource,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_47f3f(
                p0 as *const Operator1_FeedbackSource,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_LoopOperator<2> {
    #[inline]
    pub unsafe fn compiler_dtor_b6e1a(this: *mut Self) {
        Operator1_FeedbackSource::compiler_dtor_a1eb1(this as *mut Operator1_FeedbackSource);
    }

    #[inline]
    pub unsafe fn compiler_ctor_d674e(this: *mut Self) {
        Operator1_FeedbackSource::ctor_FeedbackSource(
            this as *mut Operator1_FeedbackSource,
            IrOpcode::kLoop as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Loop".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
            FeedbackSource::new(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_LoopOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator<const kInputCount: usize> {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_vtable<const kInputCount: usize> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator<kInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator<kInputCount>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator<kInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator<kInputCount>) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_MergeOperator<kInputCount>, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<1>::compiler_dtor_fe66b,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<1>::compiler_dtor_fe66b(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<1>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_fe66b(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    /// counts
    #[inline]
    pub unsafe fn compiler_ctor_49cbb(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_MergeOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<2> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<2>::compiler_dtor_aafda,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<2>::compiler_dtor_aafda(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<2>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<2> {
    #[inline]
    pub unsafe fn compiler_dtor_aafda(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_a35f7(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            2,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_MergeOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<3> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<3>::compiler_dtor_c9d39,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<3>::compiler_dtor_c9d39(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<3>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<3> {
    #[inline]
    pub unsafe fn compiler_dtor_c9d39(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_24a03(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            3,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_MergeOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<4> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<4>::compiler_dtor_0948d,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<4>::compiler_dtor_0948d(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<4>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<4> {
    #[inline]
    pub unsafe fn compiler_dtor_0948d(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_207d7(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            4,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_MergeOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<5> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<5>::compiler_dtor_3eef7,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<5>::compiler_dtor_3eef7(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<5>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<5> {
    #[inline]
    pub unsafe fn compiler_dtor_3eef7(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_e1efd(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            5,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_MergeOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<6> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<6>::compiler_dtor_21336,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<6>::compiler_dtor_21336(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<6>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<6> {
    #[inline]
    pub unsafe fn compiler_dtor_21336(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_97a0f(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            6,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_MergeOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<7>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<7> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<7>::compiler_dtor_096ab,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<7>::compiler_dtor_096ab(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<7>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<7> {
    #[inline]
    pub unsafe fn compiler_dtor_096ab(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_db080(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            7,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_7_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_MergeOperator_8_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_vtable<8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_vtable::<8> {
        destroy: CommonOperatorGlobalCache_MergeOperator::<8>::compiler_dtor_4cb0c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator::<8>::compiler_dtor_4cb0c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator<8>>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator<8> {
    #[inline]
    pub unsafe fn compiler_dtor_4cb0c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_41311(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            /* name */ c"Merge".as_ptr(),
            0,
            0,
            8,
            0,
            0,
            1,
        );
        (*this).base.vptr = &raw const CommonOperatorGlobalCache_MergeOperator_8_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopExitValueOperator_9 {
    pub base: Operator1_AtomicMemoryOrder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopExitValueOperator_9_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_LoopExitValueOperator_9),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_LoopExitValueOperator_9),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_LoopExitValueOperator_9, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_LoopExitValueOperator_9) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_LoopExitValueOperator_9, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_LoopExitValueOperator_9, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_LoopExitValueOperator_9_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_LoopExitValueOperator_9_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_LoopExitValueOperator_9_vtable {
        destroy: CommonOperatorGlobalCache_LoopExitValueOperator_9::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_LoopExitValueOperator_9::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_LoopExitValueOperator_9>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_LoopExitValueOperator_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kLoopExitValue as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kPure),
            c"LoopExitValue".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_LoopExitValueOperator_9_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator<const kReason: u8> {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_vtable<const kReason: u8> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator<kReason>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator<kReason>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator<kReason>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator<kReason>) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator<kReason>, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator<kReason>, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_19_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_vtable<19>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_vtable::<19> {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator::<19>::compiler_dtor_1a31a,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator::<19>::compiler_dtor_1a31a(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator<19>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator<19> {
    #[inline]
    pub unsafe fn compiler_dtor_1a31a(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_65fcc(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(19, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_19_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_20_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_vtable<20>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_vtable::<20> {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator::<20>::compiler_dtor_2e7a3,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator::<20>::compiler_dtor_2e7a3(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator<20>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator<20> {
    #[inline]
    pub unsafe fn compiler_dtor_2e7a3(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_78355(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(20, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_20_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_29_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_vtable<29>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_vtable::<29> {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator::<29>::compiler_dtor_80a6c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator::<29>::compiler_dtor_80a6c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator<29>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator<29> {
    #[inline]
    pub unsafe fn compiler_dtor_80a6c(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_cee9f(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(29, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_29_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_64_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_vtable<64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_vtable::<64> {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator::<64>::compiler_dtor_a62b1,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator::<64>::compiler_dtor_a62b1(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator<64>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator<64> {
    #[inline]
    pub unsafe fn compiler_dtor_a62b1(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_84a56(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            /* counts */ 1,
            DeoptimizeParameters::new(64, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_64_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator<const kReason: u8> {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable<const kReason: u8> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator<kReason>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator<kReason>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator<kReason>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator<kReason>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_DeoptimizeIfOperator<kReason>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_DeoptimizeIfOperator<kReason>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable<7>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable::<7> {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator::<7>::compiler_dtor_9ae45,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator::<7>::compiler_dtor_9ae45(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator<7>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator<7> {
    #[inline]
    pub unsafe fn compiler_dtor_9ae45(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_3bf04(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(7, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_7_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_9_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable<9>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable::<9> {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator::<9>::compiler_dtor_d2fb5,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator::<9>::compiler_dtor_d2fb5(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator<9>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator<9> {
    #[inline]
    pub unsafe fn compiler_dtor_d2fb5(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_60209(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(9, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_9_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_29_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable<29>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable::<29> {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator::<29>::compiler_dtor_85e9e,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator::<29>::compiler_dtor_85e9e(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator<29>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator<29> {
    #[inline]
    pub unsafe fn compiler_dtor_85e9e(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_0866a(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(29, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_29_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_51_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable<51>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable::<51> {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator::<51>::compiler_dtor_7ac40,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator::<51>::compiler_dtor_7ac40(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator<51>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator<51> {
    #[inline]
    pub unsafe fn compiler_dtor_7ac40(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_2b926(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(51, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_51_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_53_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable<53>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_vtable::<53> {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator::<53>::compiler_dtor_5f073,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator::<53>::compiler_dtor_5f073(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator<53>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator<53> {
    #[inline]
    pub unsafe fn compiler_dtor_5f073(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_cb792(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(53, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_53_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator<const kReason: u8> {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<const kReason: u8> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator<kReason>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator<kReason>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator<kReason>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator<kReason>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_DeoptimizeUnlessOperator<kReason>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_DeoptimizeUnlessOperator<kReason>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<27>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<27> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<27>::compiler_dtor_f05ac,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<27>::compiler_dtor_f05ac(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<27>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<27> {
    #[inline]
    pub unsafe fn compiler_dtor_f05ac(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_91b02(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(27, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<28>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<28> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<28>::compiler_dtor_fcc9d,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<28>::compiler_dtor_fcc9d(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<28>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<28> {
    #[inline]
    pub unsafe fn compiler_dtor_fcc9d(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_42e20(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(28, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<33>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<33> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<33>::compiler_dtor_79fb8,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<33>::compiler_dtor_79fb8(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<33>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<33> {
    #[inline]
    pub unsafe fn compiler_dtor_79fb8(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_25826(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(33, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<39>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<39> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<39>::compiler_dtor_52c00,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<39>::compiler_dtor_52c00(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<39>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<39> {
    #[inline]
    pub unsafe fn compiler_dtor_52c00(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_d0a04(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(39, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<40>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<40> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<40>::compiler_dtor_0b2a2,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<40>::compiler_dtor_0b2a2(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<40>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<40> {
    #[inline]
    pub unsafe fn compiler_dtor_0b2a2(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_36765(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(40, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<0> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<0>::compiler_dtor_5d19b,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<0>::compiler_dtor_5d19b(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<0>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<0> {
    #[inline]
    pub unsafe fn compiler_dtor_5d19b(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_4d5f0(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(0, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<63>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<63> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<63>::compiler_dtor_44eba,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<63>::compiler_dtor_44eba(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<63>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<63> {
    #[inline]
    pub unsafe fn compiler_dtor_44eba(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_5950f(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(63, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable<64>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_vtable::<64> {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<64>::compiler_dtor_9760e,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator::<64>::compiler_dtor_9760e(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator<64>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::compiler_Equals_Operator_ptr_const_b7bfa(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_DeoptimizeParameters::compiler_HashCode_const_34d9b(p0 as *const Operator1_DeoptimizeParameters)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_e4019(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_ea6f9(
                p0 as *const Operator1_DeoptimizeParameters,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator<64> {
    #[inline]
    pub unsafe fn compiler_dtor_9760e(this: *mut Self) {
        Operator1_DeoptimizeParameters::compiler_dtor_cdbfd(this as *mut Operator1_DeoptimizeParameters);
    }

    #[inline]
    pub unsafe fn compiler_ctor_29d97(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor_DeoptimizeParameters(
            this as *mut Operator1_DeoptimizeParameters,
            /* opcode */ IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            DeoptimizeParameters::new(64, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub base: Operator1_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_vtable<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub Equals:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_TrapIfOperator<TRAP_ID, HAS_FRAME_STATE>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1525_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_vtable<1525, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_vtable::<1525, false> {
        destroy: CommonOperatorGlobalCache_TrapIfOperator::<1525, false>::compiler_dtor_c81e6,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator::<1525, false>::compiler_dtor_c81e6(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapIfOperator<1525, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator<1525, false> {
    #[inline]
    pub unsafe fn compiler_dtor_c81e6(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    /// parameter
    #[inline]
    pub unsafe fn compiler_ctor_f3542(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1525_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1525_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_vtable<1525, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_vtable::<1525, true> {
        destroy: CommonOperatorGlobalCache_TrapIfOperator::<1525, true>::compiler_dtor_41a90,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator::<1525, true>::compiler_dtor_41a90(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapIfOperator<1525, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator<1525, true> {
    #[inline]
    pub unsafe fn compiler_dtor_41a90(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_1b334(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1525_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1527_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_vtable<1527, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_vtable::<1527, false> {
        destroy: CommonOperatorGlobalCache_TrapIfOperator::<1527, false>::compiler_dtor_4044e,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator::<1527, false>::compiler_dtor_4044e(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapIfOperator<1527, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator<1527, false> {
    #[inline]
    pub unsafe fn compiler_dtor_4044e(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_f1539(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1527_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1527_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_vtable<1527, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_vtable::<1527, true> {
        destroy: CommonOperatorGlobalCache_TrapIfOperator::<1527, true>::compiler_dtor_d235a,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator::<1527, true>::compiler_dtor_d235a(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapIfOperator<1527, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator<1527, true> {
    #[inline]
    pub unsafe fn compiler_dtor_d235a(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_85150(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1527_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub base: Operator1_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_vtable<const TRAP_ID: i32, const HAS_FRAME_STATE: bool> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>),
    pub Equals: unsafe fn(
        *const CommonOperatorGlobalCache_TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>,
        *const Operator,
    ) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_TrapUnlessOperator<TRAP_ID, HAS_FRAME_STATE>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1524_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1524, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1524, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1524, false>::compiler_dtor_e1d12,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1524, false>::compiler_dtor_e1d12(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1524, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1524, false> {
    #[inline]
    pub unsafe fn compiler_dtor_e1d12(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    /// parameter
    #[inline]
    pub unsafe fn compiler_ctor_3efe0(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1524,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1524_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1524_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1524, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1524, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1524, true>::compiler_dtor_89b60,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1524, true>::compiler_dtor_89b60(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1524, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1524, true> {
    #[inline]
    pub unsafe fn compiler_dtor_89b60(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_d601b(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1524,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1524_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1525_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1525, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1525, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1525, false>::compiler_dtor_ea310,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1525, false>::compiler_dtor_ea310(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1525, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1525, false> {
    #[inline]
    pub unsafe fn compiler_dtor_ea310(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_aacc7(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1525_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1525_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1525, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1525, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1525, true>::compiler_dtor_2d3c4,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1525, true>::compiler_dtor_2d3c4(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1525, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1525, true> {
    #[inline]
    pub unsafe fn compiler_dtor_2d3c4(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_3ec3b(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1525_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1527_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1527, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1527, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1527, false>::compiler_dtor_a2fa4,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1527, false>::compiler_dtor_a2fa4(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1527, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1527, false> {
    #[inline]
    pub unsafe fn compiler_dtor_a2fa4(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_c4f4b(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1527_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1527_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1527, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1527, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1527, true>::compiler_dtor_f49bf,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1527, true>::compiler_dtor_f49bf(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1527, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1527, true> {
    #[inline]
    pub unsafe fn compiler_dtor_f49bf(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_1c0f4(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1527_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1528_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1528, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1528, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1528, false>::compiler_dtor_09e8d,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1528, false>::compiler_dtor_09e8d(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1528, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1528, false> {
    #[inline]
    pub unsafe fn compiler_dtor_09e8d(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_1dd3f(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1528,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1528_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1528_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1528, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1528, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1528, true>::compiler_dtor_42f02,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1528, true>::compiler_dtor_42f02(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1528, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1528, true> {
    #[inline]
    pub unsafe fn compiler_dtor_42f02(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_48936(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1528,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1528_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1522_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1522, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1522, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1522, false>::compiler_dtor_48e58,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1522, false>::compiler_dtor_48e58(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1522, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1522, false> {
    #[inline]
    pub unsafe fn compiler_dtor_48e58(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_66a1f(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1522,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1522_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1522_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1522, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1522, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1522, true>::compiler_dtor_e1fc4,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1522, true>::compiler_dtor_e1fc4(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1522, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1522, true> {
    #[inline]
    pub unsafe fn compiler_dtor_e1fc4(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_2a56f(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1522,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1522_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1529_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1529, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1529, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1529, false>::compiler_dtor_2f642,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1529, false>::compiler_dtor_2f642(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1529, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1529, false> {
    #[inline]
    pub unsafe fn compiler_dtor_2f642(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_a0bd8(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1529,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1529_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1529_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1529, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1529, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1529, true>::compiler_dtor_f0e14,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1529, true>::compiler_dtor_f0e14(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1529, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1529, true> {
    #[inline]
    pub unsafe fn compiler_dtor_f0e14(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_52263(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1529,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1529_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1526_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1526, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1526, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1526, false>::compiler_dtor_5f750,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1526, false>::compiler_dtor_5f750(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1526, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1526, false> {
    #[inline]
    pub unsafe fn compiler_dtor_5f750(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_bcee3(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1526,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1526_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1526_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1526, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1526, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1526, true>::compiler_dtor_5956a,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1526, true>::compiler_dtor_5956a(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1526, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1526, true> {
    #[inline]
    pub unsafe fn compiler_dtor_5956a(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_17e52(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1526,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1526_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1532_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1532, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1532, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1532, false>::compiler_dtor_da82f,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1532, false>::compiler_dtor_da82f(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1532, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1532, false> {
    #[inline]
    pub unsafe fn compiler_dtor_da82f(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_fb8ac(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1532,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1532_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1532_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1532, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1532, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1532, true>::compiler_dtor_bebf8,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1532, true>::compiler_dtor_bebf8(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1532, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1532, true> {
    #[inline]
    pub unsafe fn compiler_dtor_bebf8(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_a2e7b(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1532,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1532_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1520_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1520, false>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1520, false> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1520, false>::compiler_dtor_f0341,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1520, false>::compiler_dtor_f0341(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1520, false>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1520, false> {
    #[inline]
    pub unsafe fn compiler_dtor_f0341(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_ce0da(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1520,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1520_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1520_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_vtable<1520, true>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_vtable::<1520, true> {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator::<1520, true>::compiler_dtor_f0226,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator::<1520, true>::compiler_dtor_f0226(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator<1520, true>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_i32::compiler_Equals_Operator_ptr_const_d9169(p0 as *const Operator1_i32, p1)
        },
        HashCode: |p0| unsafe { Operator1_i32::compiler_HashCode_const_89b45(p0 as *const Operator1_i32) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_96813(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_i32::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_de588(
                p0 as *const Operator1_i32,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator<1520, true> {
    #[inline]
    pub unsafe fn compiler_dtor_f0226(this: *mut Self) {
        Operator1_i32::compiler_dtor_efe08(this as *mut Operator1_i32);
    }

    #[inline]
    pub unsafe fn compiler_ctor_cb5b5(this: *mut Self) {
        Operator1_i32::ctor_TrapId(
            this as *mut Operator1_i32,
            /* opcode */ IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            /* name */ c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            /* counts */ 1,
            1520,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1520_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator<const kRep: u8, const kInputCount: i32> {
    pub base: Operator1_AtomicMemoryOrder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_vtable<const kRep: u8, const kInputCount: i32> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator<kRep, kInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator<kRep, kInputCount>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator<kRep, kInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator<kRep, kInputCount>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_PhiOperator<kRep, kInputCount>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_PhiOperator<kRep, kInputCount>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_PhiOperator_1_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<1, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<1, 2> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<1, 2>::compiler_dtor_20316,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<1, 2>::compiler_dtor_20316(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<1, 2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<1, 2> {
    #[inline]
    pub unsafe fn compiler_dtor_20316(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    /// parameter
    #[inline]
    pub unsafe fn compiler_ctor_5bf8c(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            1,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_1_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_18_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<18, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<18, 2> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<18, 2>::compiler_dtor_44474,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<18, 2>::compiler_dtor_44474(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<18, 2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<18, 2> {
    #[inline]
    pub unsafe fn compiler_dtor_44474(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_a294f(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            18,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_18_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_9_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<9, 1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<9, 1> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<9, 1>::compiler_dtor_c8e83,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<9, 1>::compiler_dtor_c8e83(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<9, 1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<9, 1> {
    #[inline]
    pub unsafe fn compiler_dtor_c8e83(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_859a4(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_9_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<9, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<9, 2> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<9, 2>::compiler_dtor_c39fc,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<9, 2>::compiler_dtor_c39fc(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<9, 2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<9, 2> {
    #[inline]
    pub unsafe fn compiler_dtor_c39fc(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_1ac92(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_9_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<9, 3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<9, 3> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<9, 3>::compiler_dtor_41d0e,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<9, 3>::compiler_dtor_41d0e(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<9, 3>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<9, 3> {
    #[inline]
    pub unsafe fn compiler_dtor_41d0e(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_180ca(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            3,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_9_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<9, 4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<9, 4> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<9, 4>::compiler_dtor_75301,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<9, 4>::compiler_dtor_75301(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<9, 4>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<9, 4> {
    #[inline]
    pub unsafe fn compiler_dtor_75301(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_511cc(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            4,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_9_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<9, 5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<9, 5> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<9, 5>::compiler_dtor_fb040,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<9, 5>::compiler_dtor_fb040(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<9, 5>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<9, 5> {
    #[inline]
    pub unsafe fn compiler_dtor_fb040(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_48f31(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            5,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_9_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<9, 6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<9, 6> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<9, 6>::compiler_dtor_6865f,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<9, 6>::compiler_dtor_6865f(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<9, 6>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<9, 6> {
    #[inline]
    pub unsafe fn compiler_dtor_6865f(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_9b517(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            6,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_PhiOperator_4_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_vtable<4, 2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_vtable::<4, 2> {
        destroy: CommonOperatorGlobalCache_PhiOperator::<4, 2>::compiler_dtor_32adf,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator::<4, 2>::compiler_dtor_32adf(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator<4, 2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_AtomicMemoryOrder::compiler_Equals_Operator_ptr_const_83e0d(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_AtomicMemoryOrder::compiler_HashCode_const_7c438(p0 as *const Operator1_AtomicMemoryOrder)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_d31dd(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_AtomicMemoryOrder::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_0513e(
                p0 as *const Operator1_AtomicMemoryOrder,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator<4, 2> {
    #[inline]
    pub unsafe fn compiler_dtor_32adf(this: *mut Self) {
        Operator1_AtomicMemoryOrder::compiler_dtor_9f43a(this as *mut Operator1_AtomicMemoryOrder);
    }

    #[inline]
    pub unsafe fn compiler_ctor_e2a98(this: *mut Self) {
        Operator1_AtomicMemoryOrder::ctor_MachineRepresentation(
            this as *mut Operator1_AtomicMemoryOrder,
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            /* counts */ 0,
            4,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_4_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator<const kInputCount: i32> {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable<const kInputCount: i32> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator<kInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator<kInputCount>),
    pub Equals:
        unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator<kInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator<kInputCount>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_InductionVariablePhiOperator<kInputCount>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable<4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable::<4> {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator::<4>::compiler_dtor_b1a9e,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator::<4>::compiler_dtor_b1a9e(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator<4>>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator<4> {
    #[inline]
    pub unsafe fn compiler_dtor_b1a9e(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    /// counts
    #[inline]
    pub unsafe fn compiler_ctor_887a3(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            4,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_InductionVariablePhiOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable<5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable::<5> {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator::<5>::compiler_dtor_e9928,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator::<5>::compiler_dtor_e9928(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator<5>>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator<5> {
    #[inline]
    pub unsafe fn compiler_dtor_e9928(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_48bd1(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            5,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_InductionVariablePhiOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable<6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable::<6> {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator::<6>::compiler_dtor_859ed,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator::<6>::compiler_dtor_859ed(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator<6>>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator<6> {
    #[inline]
    pub unsafe fn compiler_dtor_859ed(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_ff2df(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            6,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_InductionVariablePhiOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable<7>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_vtable::<7> {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator::<7>::compiler_dtor_a133c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator::<7>::compiler_dtor_a133c(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator<7>>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator<7> {
    #[inline]
    pub unsafe fn compiler_dtor_a133c(this: *mut Self) { Operator::dtor(this as *mut Operator); }

    #[inline]
    pub unsafe fn compiler_ctor_03589(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"InductionVariablePhi".as_ptr(),
            7,
            0,
            1,
            1,
            0,
            0,
        );
        (*this).base.vptr =
            &raw const CommonOperatorGlobalCache_InductionVariablePhiOperator_7_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator<const kIndex: i32> {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_vtable<const kIndex: i32> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator<kIndex>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator<kIndex>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator<kIndex>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator<kIndex>) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator<kIndex>, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator<kIndex>, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_vtable<0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_vtable::<0> {
        destroy: CommonOperatorGlobalCache_ParameterOperator::<0>::compiler_dtor_7bd27,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator::<0>::compiler_dtor_7bd27(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator<0>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_ParameterInfo::compiler_Equals_Operator_ptr_const_78065(p0 as *const Operator1_ParameterInfo, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_ParameterInfo::compiler_HashCode_const_647d6(p0 as *const Operator1_ParameterInfo)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator<0> {
    #[inline]
    pub unsafe fn compiler_dtor_7bd27(this: *mut Self) {
        Operator1_ParameterInfo::compiler_dtor_05981(this as *mut Operator1_ParameterInfo);
    }

    /// parameter and name
    #[inline]
    pub unsafe fn compiler_ctor_5a3cf(this: *mut Self) {
        Operator1_ParameterInfo::ctor_ParameterInfo(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(0, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ParameterOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_ParameterOperator::<1>::compiler_dtor_7c79e,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator::<1>::compiler_dtor_7c79e(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator<1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_ParameterInfo::compiler_Equals_Operator_ptr_const_78065(p0 as *const Operator1_ParameterInfo, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_ParameterInfo::compiler_HashCode_const_647d6(p0 as *const Operator1_ParameterInfo)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_7c79e(this: *mut Self) {
        Operator1_ParameterInfo::compiler_dtor_05981(this as *mut Operator1_ParameterInfo);
    }

    #[inline]
    pub unsafe fn compiler_ctor_5f3f5(this: *mut Self) {
        Operator1_ParameterInfo::ctor_ParameterInfo(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(1, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ParameterOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_vtable<2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_vtable::<2> {
        destroy: CommonOperatorGlobalCache_ParameterOperator::<2>::compiler_dtor_56b03,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator::<2>::compiler_dtor_56b03(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator<2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_ParameterInfo::compiler_Equals_Operator_ptr_const_78065(p0 as *const Operator1_ParameterInfo, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_ParameterInfo::compiler_HashCode_const_647d6(p0 as *const Operator1_ParameterInfo)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator<2> {
    #[inline]
    pub unsafe fn compiler_dtor_56b03(this: *mut Self) {
        Operator1_ParameterInfo::compiler_dtor_05981(this as *mut Operator1_ParameterInfo);
    }

    #[inline]
    pub unsafe fn compiler_ctor_c3a8c(this: *mut Self) {
        Operator1_ParameterInfo::ctor_ParameterInfo(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(2, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ParameterOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_vtable<3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_vtable::<3> {
        destroy: CommonOperatorGlobalCache_ParameterOperator::<3>::compiler_dtor_15d4c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator::<3>::compiler_dtor_15d4c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator<3>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_ParameterInfo::compiler_Equals_Operator_ptr_const_78065(p0 as *const Operator1_ParameterInfo, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_ParameterInfo::compiler_HashCode_const_647d6(p0 as *const Operator1_ParameterInfo)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator<3> {
    #[inline]
    pub unsafe fn compiler_dtor_15d4c(this: *mut Self) {
        Operator1_ParameterInfo::compiler_dtor_05981(this as *mut Operator1_ParameterInfo);
    }

    #[inline]
    pub unsafe fn compiler_ctor_37557(this: *mut Self) {
        Operator1_ParameterInfo::ctor_ParameterInfo(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(3, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ParameterOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_vtable<4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_vtable::<4> {
        destroy: CommonOperatorGlobalCache_ParameterOperator::<4>::compiler_dtor_9f297,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator::<4>::compiler_dtor_9f297(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator<4>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_ParameterInfo::compiler_Equals_Operator_ptr_const_78065(p0 as *const Operator1_ParameterInfo, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_ParameterInfo::compiler_HashCode_const_647d6(p0 as *const Operator1_ParameterInfo)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator<4> {
    #[inline]
    pub unsafe fn compiler_dtor_9f297(this: *mut Self) {
        Operator1_ParameterInfo::compiler_dtor_05981(this as *mut Operator1_ParameterInfo);
    }

    #[inline]
    pub unsafe fn compiler_ctor_6d272(this: *mut Self) {
        Operator1_ParameterInfo::ctor_ParameterInfo(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(4, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ParameterOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_vtable<5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_vtable::<5> {
        destroy: CommonOperatorGlobalCache_ParameterOperator::<5>::compiler_dtor_04980,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator::<5>::compiler_dtor_04980(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator<5>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_ParameterInfo::compiler_Equals_Operator_ptr_const_78065(p0 as *const Operator1_ParameterInfo, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_ParameterInfo::compiler_HashCode_const_647d6(p0 as *const Operator1_ParameterInfo)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator<5> {
    #[inline]
    pub unsafe fn compiler_dtor_04980(this: *mut Self) {
        Operator1_ParameterInfo::compiler_dtor_05981(this as *mut Operator1_ParameterInfo);
    }

    #[inline]
    pub unsafe fn compiler_ctor_ad689(this: *mut Self) {
        Operator1_ParameterInfo::ctor_ParameterInfo(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(5, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ParameterOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_vtable<6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_vtable::<6> {
        destroy: CommonOperatorGlobalCache_ParameterOperator::<6>::compiler_dtor_5f039,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator::<6>::compiler_dtor_5f039(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator<6>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_ParameterInfo::compiler_Equals_Operator_ptr_const_78065(p0 as *const Operator1_ParameterInfo, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_ParameterInfo::compiler_HashCode_const_647d6(p0 as *const Operator1_ParameterInfo)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_06d5b(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_595ac(
                p0 as *const Operator1_ParameterInfo,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator<6> {
    #[inline]
    pub unsafe fn compiler_dtor_5f039(this: *mut Self) {
        Operator1_ParameterInfo::compiler_dtor_05981(this as *mut Operator1_ParameterInfo);
    }

    #[inline]
    pub unsafe fn compiler_ctor_79479(this: *mut Self) {
        Operator1_ParameterInfo::ctor_ParameterInfo(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            /* name */ c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts, */ 0,
            ParameterInfo::new(6, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ProjectionOperator<const kIndex: usize> {
    pub base: Operator1_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ProjectionOperator_vtable<const kIndex: usize> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ProjectionOperator<kIndex>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ProjectionOperator<kIndex>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator<kIndex>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator<kIndex>) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator<kIndex>, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator<kIndex>, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ProjectionOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ProjectionOperator_vtable<0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ProjectionOperator_vtable::<0> {
        destroy: CommonOperatorGlobalCache_ProjectionOperator::<0>::compiler_dtor_3d370,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ProjectionOperator::<0>::compiler_dtor_3d370(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ProjectionOperator<0>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_usize::compiler_Equals_Operator_ptr_const_e1ecd(p0 as *const Operator1_usize, p1)
        },
        HashCode: |p0| unsafe { Operator1_usize::compiler_HashCode_const_3b9dd(p0 as *const Operator1_usize) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_usize::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2e270(
                p0 as *const Operator1_usize,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_usize::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e5168(
                p0 as *const Operator1_usize,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ProjectionOperator<0> {
    #[inline]
    pub unsafe fn compiler_dtor_3d370(this: *mut Self) {
        Operator1_usize::compiler_dtor_4cc6d(this as *mut Operator1_usize);
    }

    /// parameter
    #[inline]
    pub unsafe fn compiler_ctor_46172(this: *mut Self) {
        Operator1_usize::ctor_usize(
            this as *mut Operator1_usize,
            /* opcode */ IrOpcode::kProjection as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            0,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ProjectionOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_ProjectionOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ProjectionOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ProjectionOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_ProjectionOperator::<1>::compiler_dtor_fb1c7,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ProjectionOperator::<1>::compiler_dtor_fb1c7(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ProjectionOperator<1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_usize::compiler_Equals_Operator_ptr_const_e1ecd(p0 as *const Operator1_usize, p1)
        },
        HashCode: |p0| unsafe { Operator1_usize::compiler_HashCode_const_3b9dd(p0 as *const Operator1_usize) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_usize::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_2e270(
                p0 as *const Operator1_usize,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_usize::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_e5168(
                p0 as *const Operator1_usize,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_ProjectionOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_fb1c7(this: *mut Self) {
        Operator1_usize::compiler_dtor_4cc6d(this as *mut Operator1_usize);
    }

    #[inline]
    pub unsafe fn compiler_ctor_b67c8(this: *mut Self) {
        Operator1_usize::ctor_usize(
            this as *mut Operator1_usize,
            /* opcode */ IrOpcode::kProjection as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            /* counts, */ 0,
            1,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ProjectionOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator<const kInputCount: i32> {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_vtable<const kInputCount: i32> {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator<kInputCount>),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator<kInputCount>),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator<kInputCount>, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator<kInputCount>) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_StateValuesOperator<kInputCount>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
    pub PrintParameter: unsafe fn(
        *const CommonOperatorGlobalCache_StateValuesOperator<kInputCount>,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<0> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<0>::compiler_dtor_036a3,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<0>::compiler_dtor_036a3(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<0>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<0> {
    #[inline]
    pub unsafe fn compiler_dtor_036a3(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    /// parameter
    #[inline]
    pub unsafe fn compiler_ctor_6a1db(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_10_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<10>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<10> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<10>::compiler_dtor_bdb42,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<10>::compiler_dtor_bdb42(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_StateValuesOperator<10>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<10> {
    #[inline]
    pub unsafe fn compiler_dtor_bdb42(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_c53ad(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            10,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_10_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_11_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<11>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<11> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<11>::compiler_dtor_7ce44,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<11>::compiler_dtor_7ce44(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_StateValuesOperator<11>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<11> {
    #[inline]
    pub unsafe fn compiler_dtor_7ce44(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_f61c0(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            11,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_11_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_12_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<12>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<12> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<12>::compiler_dtor_bd96f,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<12>::compiler_dtor_bd96f(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_StateValuesOperator<12>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<12> {
    #[inline]
    pub unsafe fn compiler_dtor_bd96f(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_75b93(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            12,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_12_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_13_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<13>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<13> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<13>::compiler_dtor_d2e78,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<13>::compiler_dtor_d2e78(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_StateValuesOperator<13>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<13> {
    #[inline]
    pub unsafe fn compiler_dtor_d2e78(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_f11c8(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            13,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_13_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_14_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<14>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<14> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<14>::compiler_dtor_06686,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<14>::compiler_dtor_06686(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_StateValuesOperator<14>>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<14> {
    #[inline]
    pub unsafe fn compiler_dtor_06686(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_55b38(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            14,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_14_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<1> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<1>::compiler_dtor_fb629,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<1>::compiler_dtor_fb629(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<1>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<1> {
    #[inline]
    pub unsafe fn compiler_dtor_fb629(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_4b57d(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<2> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<2>::compiler_dtor_8dd84,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<2>::compiler_dtor_8dd84(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<2>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<2> {
    #[inline]
    pub unsafe fn compiler_dtor_8dd84(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_dbb82(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            2,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<3> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<3>::compiler_dtor_06e0c,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<3>::compiler_dtor_06e0c(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<3>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<3> {
    #[inline]
    pub unsafe fn compiler_dtor_06e0c(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_c404a(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            3,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<4>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<4> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<4>::compiler_dtor_c187a,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<4>::compiler_dtor_c187a(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<4>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<4> {
    #[inline]
    pub unsafe fn compiler_dtor_c187a(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_bbae1(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            4,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<5>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<5> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<5>::compiler_dtor_9b2ae,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<5>::compiler_dtor_9b2ae(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<5>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<5> {
    #[inline]
    pub unsafe fn compiler_dtor_9b2ae(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_6d0cd(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            5,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<6>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<6> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<6>::compiler_dtor_6f3a0,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<6>::compiler_dtor_6f3a0(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<6>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<6> {
    #[inline]
    pub unsafe fn compiler_dtor_6f3a0(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_07b0c(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            6,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<7>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<7> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<7>::compiler_dtor_264ca,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<7>::compiler_dtor_264ca(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<7>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<7> {
    #[inline]
    pub unsafe fn compiler_dtor_264ca(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_a5431(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            7,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_7_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static CommonOperatorGlobalCache_StateValuesOperator_8_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_vtable<8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_vtable::<8> {
        destroy: CommonOperatorGlobalCache_StateValuesOperator::<8>::compiler_dtor_98d0d,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator::<8>::compiler_dtor_98d0d(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator<8>>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_SparseInputMask::compiler_Equals_Operator_ptr_const_543d9(
                p0 as *const Operator1_SparseInputMask,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_SparseInputMask::compiler_HashCode_const_7661e(p0 as *const Operator1_SparseInputMask)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_25a4c(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::compiler_PrintParameter_ostream_ref_PrintVerbosity_const_2df0e(
                p0 as *const Operator1_SparseInputMask,
                p1,
                p2,
            )
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator<8> {
    #[inline]
    pub unsafe fn compiler_dtor_98d0d(this: *mut Self) {
        Operator1_SparseInputMask::compiler_dtor_d749f(this as *mut Operator1_SparseInputMask);
    }

    #[inline]
    pub unsafe fn compiler_ctor_36095(this: *mut Self) {
        Operator1_SparseInputMask::ctor_SparseInputMask(
            this as *mut Operator1_SparseInputMask,
            /* opcode */ IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            /* name */ c"StateValues".as_ptr(),
            8,
            0,
            0,
            1,
            0,
            /* counts */ 0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_8_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static GetCommonOperatorGlobalCache_object: rt::Global<LeakyObject<CommonOperatorGlobalCache, 6184>> =
    rt::Global::zeroed();

pub static GetCommonOperatorGlobalCache_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetCommonOperatorGlobalCache() -> *mut CommonOperatorGlobalCache {
    if GetCommonOperatorGlobalCache_object_guard.begin() {
        LeakyObject::<CommonOperatorGlobalCache, 6184>::base_ctor_233_21e75(GetCommonOperatorGlobalCache_object.p());
        GetCommonOperatorGlobalCache_object_guard.end();
    }
    LeakyObject::<CommonOperatorGlobalCache, 6184>::base_get_79fc9(GetCommonOperatorGlobalCache_object.p())
}

impl CommonOperatorBuilder {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).cache_ = GetCommonOperatorGlobalCache();
        (*this).zone_ = zone;
    }

    pub unsafe fn Checkpoint(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCheckpointOperator as *const Operator
    }

    pub unsafe fn Dead(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kDeadOperator as *const Operator
    }

    pub unsafe fn FinishRegion(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kFinishRegionOperator as *const Operator
    }

    pub unsafe fn IfException(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kIfExceptionOperator as *const Operator
    }

    pub unsafe fn IfFalse(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kIfFalseOperator as *const Operator
    }

    pub unsafe fn IfSuccess(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kIfSuccessOperator as *const Operator
    }

    pub unsafe fn IfTrue(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kIfTrueOperator as *const Operator
    }

    pub unsafe fn LoopExit(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kLoopExitOperator as *const Operator
    }

    pub unsafe fn LoopExitEffect(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kLoopExitEffectOperator as *const Operator
    }

    /// A dummy value node temporarily used as input when the actual value doesn't
    /// matter. This operator is inserted only in SimplifiedLowering and is
    /// expected to not survive dead code elimination.
    pub unsafe fn Plug(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kPlugOperator as *const Operator
    }

    pub unsafe fn Retain(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kRetainOperator as *const Operator
    }

    pub unsafe fn Terminate(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kTerminateOperator as *const Operator
    }

    pub unsafe fn Throw(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kThrowOperator as *const Operator
    }

    pub unsafe fn Unreachable(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kUnreachableOperator as *const Operator
    }

    pub unsafe fn End(this: *mut Self, control_input_count: usize) -> *const Operator {
        match control_input_count {
            1 => return &raw const (*(*this).cache_).kEnd1Operator as *const Operator,
            2 => return &raw const (*(*this).cache_).kEnd2Operator as *const Operator,
            3 => return &raw const (*(*this).cache_).kEnd3Operator as *const Operator,
            4 => return &raw const (*(*this).cache_).kEnd4Operator as *const Operator,
            5 => return &raw const (*(*this).cache_).kEnd5Operator as *const Operator,
            6 => return &raw const (*(*this).cache_).kEnd6Operator as *const Operator,
            7 => return &raw const (*(*this).cache_).kEnd7Operator as *const Operator,
            8 => return &raw const (*(*this).cache_).kEnd8Operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kEnd as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            c"End".as_ptr(),
            0,
            0,
            control_input_count,
            0,
            0,
            0,
        )
    }

    pub unsafe fn Return(this: *mut Self, value_input_count: i32) -> *const Operator {
        match value_input_count {
            1 => return &raw const (*(*this).cache_).kReturn1Operator as *const Operator,
            2 => return &raw const (*(*this).cache_).kReturn2Operator as *const Operator,
            3 => return &raw const (*(*this).cache_).kReturn3Operator as *const Operator,
            4 => return &raw const (*(*this).cache_).kReturn4Operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kReturn as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kNoThrow),
            c"Return".as_ptr(),
            value_input_count.wrapping_add(1) as usize,
            1,
            1,
            0,
            0,
            1,
        )
    }

    pub unsafe fn MajorGCForCompilerTesting(this: *mut Self) -> *const Operator {
        // We put MajorGCForCompilerTesting on both the effect and the control chain
        // so that it doesn't get hoisted out of (or pushed in) branches or move
        // before/after various loads/stores.
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kMajorGCForCompilerTesting as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kFoldable),
            c"MajorGCForCompilerTesting".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            1,
        )
    }

    pub unsafe fn StaticAssert(this: *mut Self, source: *const i8) -> *const Operator {
        Zone::New_Operator1_const_i8_ptr(
            Self::zone(this),
            IrOpcode::kStaticAssert as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kFoldable),
            c"StaticAssert".as_ptr(),
            1,
            1,
            0,
            0,
            1,
            0,
            source,
        ) as *const Operator
    }

    /// SLVerifierHint is used only during SimplifiedLowering. It may be introduced
    /// during lowering to provide additional hints for the verifier. These nodes
    /// are removed at the end of SimplifiedLowering after verification.
    pub unsafe fn SLVerifierHint(
        this: *mut Self,
        semantics: *const Operator,
        override_output_type: *const __Cr_optional_15d95<Type>,
    ) -> *const Operator {
        Zone::New_cbcf(
            Self::zone(this),
            IrOpcode::kSLVerifierHint as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            c"SLVerifierHint".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            SLVerifierHintParameters::new(semantics, *override_output_type),
        ) as *const Operator
    }

    /// TODO(nicohartmann@): Remove the default argument for {semantics} once all
    /// uses are updated.
    pub unsafe fn Branch(this: *mut Self, hint: BranchHint, semantics: BranchSemantics) -> *const Operator {
        if semantics == branch_semantics::kJS && hint == branch_hint::kNone {
            return &raw const (*(*this).cache_).kBranchJSNoneOperator.base.base;
        }
        if semantics == branch_semantics::kJS && hint == branch_hint::kTrue {
            return &raw const (*(*this).cache_).kBranchJSTrueOperator.base.base;
        }
        if semantics == branch_semantics::kJS && hint == branch_hint::kFalse {
            return &raw const (*(*this).cache_).kBranchJSFalseOperator.base.base;
        }
        if semantics == branch_semantics::kMachine && hint == branch_hint::kNone {
            return &raw const (*(*this).cache_).kBranchMachineNoneOperator.base.base;
        }
        if semantics == branch_semantics::kMachine && hint == branch_hint::kTrue {
            return &raw const (*(*this).cache_).kBranchMachineTrueOperator.base.base;
        }
        if semantics == branch_semantics::kMachine && hint == branch_hint::kFalse {
            return &raw const (*(*this).cache_).kBranchMachineFalseOperator.base.base;
        }
        if semantics == branch_semantics::kUnspecified && hint == branch_hint::kNone {
            return &raw const (*(*this).cache_).kBranchUnspecifiedNoneOperator.base.base;
        }
        if semantics == branch_semantics::kUnspecified && hint == branch_hint::kTrue {
            return &raw const (*(*this).cache_).kBranchUnspecifiedTrueOperator.base.base;
        }
        if semantics == branch_semantics::kUnspecified && hint == branch_hint::kFalse {
            return &raw const (*(*this).cache_).kBranchUnspecifiedFalseOperator.base.base;
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Deoptimize(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        if reason == deoptimize_reason::kMinusZero && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeMinusZeroOperator.base.base;
        }
        if reason == deoptimize_reason::kWrongMap && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeWrongMapOperator.base.base;
        }
        if reason == deoptimize_reason::kInsufficientTypeFeedbackForGenericKeyedAccess && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_)
                .kDeoptimizeInsufficientTypeFeedbackForGenericKeyedAccessOperator
                .base
                .base;
        }
        if reason == deoptimize_reason::kInsufficientTypeFeedbackForGenericNamedAccess && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_)
                .kDeoptimizeInsufficientTypeFeedbackForGenericNamedAccessOperator
                .base
                .base;
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcodes
        // name
        // counts
        // parameter
        Zone::New_Operator1_DeoptimizeParameters(
            Self::zone(this),
            IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            1,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn DeoptimizeIf(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        if reason == deoptimize_reason::kDivisionByZero && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeIfDivisionByZeroOperator.base.base;
        }
        if reason == deoptimize_reason::kHole && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeIfHoleOperator.base.base;
        }
        if reason == deoptimize_reason::kMinusZero && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeIfMinusZeroOperator.base.base;
        }
        if reason == deoptimize_reason::kOverflow && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeIfOverflowOperator.base.base;
        }
        if reason == deoptimize_reason::kSmi && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeIfSmiOperator.base.base;
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::New_Operator1_DeoptimizeParameters(
            Self::zone(this),
            IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn DeoptimizeUnless(
        this: *mut Self,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        if reason == deoptimize_reason::kLostPrecision && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessLostPrecisionOperator.base.base;
        }
        if reason == deoptimize_reason::kLostPrecisionOrNaN && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessLostPrecisionOrNaNOperator.base.base;
        }
        if reason == deoptimize_reason::kNotAHeapNumber && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessNotAHeapNumberOperator.base.base;
        }
        if reason == deoptimize_reason::kNotANumberOrOddball && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessNotANumberOrOddballOperator.base.base;
        }
        if reason == deoptimize_reason::kNotASmi && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessNotASmiOperator.base.base;
        }
        if reason == deoptimize_reason::kOutOfBounds && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessOutOfBoundsOperator.base.base;
        }
        if reason == deoptimize_reason::kWrongInstanceType && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessWrongInstanceTypeOperator.base.base;
        }
        if reason == deoptimize_reason::kWrongMap && !(*feedback).IsValid() {
            return &raw const (*(*this).cache_).kDeoptimizeUnlessWrongMapOperator.base.base;
        }
        // Uncached
        let parameter = DeoptimizeParameters::new(reason, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::New_Operator1_DeoptimizeParameters(
            Self::zone(this),
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn Assert(
        this: *mut Self,
        semantics: BranchSemantics,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) -> *const Operator {
        let parameter = AssertParameters::new(semantics, condition_string, file, line);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::New_Operator1_AssertParameters(
            Self::zone(this),
            IrOpcode::kAssert as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            c"Assert".as_ptr(),
            1,
            1,
            1,
            0,
            1,
            0,
            parameter,
        ) as *const Operator
    }

    pub unsafe fn TrapIf(this: *mut Self, trap_id: TrapId, has_frame_state: bool) -> *const Operator {
        match trap_id {
            trap_id::kTrapDivUnrepresentable => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapIfTrapDivUnrepresentableOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapIfTrapDivUnrepresentableOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapFloatUnrepresentable => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapIfTrapFloatUnrepresentableOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapIfTrapFloatUnrepresentableOperatorWithoutFrameState.base.base
                };
            }
            _ => {}
        }
        // Uncached
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::New_Operator1_TrapId(
            Self::zone(this),
            IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            c"TrapIf".as_ptr(),
            1i32.wrapping_add(has_frame_state as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            trap_id,
        ) as *const Operator
    }

    pub unsafe fn TrapUnless(this: *mut Self, trap_id: TrapId, has_frame_state: bool) -> *const Operator {
        match trap_id {
            trap_id::kTrapUnreachable => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapUnreachableOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapUnreachableOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapMemOutOfBounds => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapMemOutOfBoundsOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapMemOutOfBoundsOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapDivByZero => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapDivByZeroOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapDivByZeroOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapDivUnrepresentable => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapDivUnrepresentableOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapDivUnrepresentableOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapRemByZero => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapRemByZeroOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapRemByZeroOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapFloatUnrepresentable => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapFloatUnrepresentableOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapFloatUnrepresentableOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapTableOutOfBounds => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapTableOutOfBoundsOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapTableOutOfBoundsOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapNullFunc => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapNullFuncOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapNullFuncOperatorWithoutFrameState.base.base
                };
            }
            trap_id::kTrapFuncSigMismatch => {
                return if has_frame_state {
                    &raw const (*(*this).cache_).kTrapUnlessTrapFuncSigMismatchOperatorWithFrameState.base.base
                } else {
                    &raw const (*(*this).cache_).kTrapUnlessTrapFuncSigMismatchOperatorWithoutFrameState.base.base
                };
            }
            _ => {}
        }
        // Uncached
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::New_Operator1_TrapId(
            Self::zone(this),
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, /* properties */ Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            1i32.wrapping_add(has_frame_state as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            trap_id,
        ) as *const Operator
    }

    pub unsafe fn Switch(this: *mut Self, control_output_count: usize) -> *const Operator {
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kSwitch as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            c"Switch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            control_output_count,
        )
    }

    pub unsafe fn IfValue(this: *mut Self, index: i32, comparison_order: i32, hint: BranchHint) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_IfValueParameters(
            Self::zone(this),
            IrOpcode::kIfValue as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            c"IfValue".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
            IfValueParameters::new(index, comparison_order, hint),
        ) as *const Operator
    }

    pub unsafe fn IfDefault(this: *mut Self, hint: BranchHint) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_BranchHint(
            Self::zone(this),
            IrOpcode::kIfDefault as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            c"IfDefault".as_ptr(),
            0,
            0,
            1,
            0,
            0,
            1,
            hint,
        ) as *const Operator
    }

    pub unsafe fn Start(this: *mut Self, value_output_count: i32) -> *const Operator {
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kStart as u16,
            op_or(Operator::kFoldable, /* opcode */ Operator::kNoThrow),
            c"Start".as_ptr(),
            0,
            0,
            0,
            value_output_count as usize,
            1,
            1,
        )
    }

    pub unsafe fn Loop(this: *mut Self, control_input_count: i32, feedback: *const FeedbackSource) -> *const Operator {
        if !(*feedback).IsValid() {
            match control_input_count {
                1 => return &raw const (*(*this).cache_).kLoop1Operator.base.base,
                2 => return &raw const (*(*this).cache_).kLoop2Operator.base.base,
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_FeedbackSource(
            Self::zone(this),
            IrOpcode::kLoop as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            c"Loop".as_ptr(),
            0,
            0,
            control_input_count as usize,
            0,
            0,
            1,
            *feedback,
        ) as *const Operator
    }

    pub unsafe fn Merge(this: *mut Self, control_input_count: i32) -> *const Operator {
        match control_input_count {
            1 => return &raw const (*(*this).cache_).kMerge1Operator as *const Operator,
            2 => return &raw const (*(*this).cache_).kMerge2Operator as *const Operator,
            3 => return &raw const (*(*this).cache_).kMerge3Operator as *const Operator,
            4 => return &raw const (*(*this).cache_).kMerge4Operator as *const Operator,
            5 => return &raw const (*(*this).cache_).kMerge5Operator as *const Operator,
            6 => return &raw const (*(*this).cache_).kMerge6Operator as *const Operator,
            7 => return &raw const (*(*this).cache_).kMerge7Operator as *const Operator,
            8 => return &raw const (*(*this).cache_).kMerge8Operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kMerge as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            c"Merge".as_ptr(),
            0,
            0,
            control_input_count as usize,
            0,
            0,
            1,
        )
    }

    pub unsafe fn LoopExitValue(this: *mut Self, rep: MachineRepresentation) -> *const Operator {
        match rep {
            machine_representation::kTagged => &raw const (*(*this).cache_).kLoopExitValuekTaggedOperator.base.base,
            _ => {
                // Uncached.
                // --
                // name
                // counts
                // parameter
                Zone::New_Operator1_MachineRepresentation(
                    Self::zone(this),
                    IrOpcode::kLoopExitValue as u16,
                    Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
                    c"LoopExitValue".as_ptr(),
                    1,
                    0,
                    1,
                    1,
                    0,
                    0,
                    rep,
                ) as *const Operator
            }
        }
    }

    pub unsafe fn Parameter(this: *mut Self, index: i32, debug_name: *const i8) -> *const Operator {
        if debug_name.is_null() {
            match index {
                0 => return &raw const (*(*this).cache_).kParameter0Operator.base.base,
                1 => return &raw const (*(*this).cache_).kParameter1Operator.base.base,
                2 => return &raw const (*(*this).cache_).kParameter2Operator.base.base,
                3 => return &raw const (*(*this).cache_).kParameter3Operator.base.base,
                4 => return &raw const (*(*this).cache_).kParameter4Operator.base.base,
                5 => return &raw const (*(*this).cache_).kParameter5Operator.base.base,
                6 => return &raw const (*(*this).cache_).kParameter6Operator.base.base,
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter info
        Zone::New_Operator1_ParameterInfo(
            Self::zone(this),
            IrOpcode::kParameter as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(index, debug_name),
        ) as *const Operator
    }

    pub unsafe fn OsrValue(this: *mut Self, index: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_i32(
            Self::zone(this),
            IrOpcode::kOsrValue as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kNoProperties),
            c"OsrValue".as_ptr(),
            0,
            0,
            1,
            1,
            0,
            0,
            index,
        ) as *const Operator
    }

    pub unsafe fn Int32Constant(this: *mut Self, value: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_i32(
            Self::zone(this),
            IrOpcode::kInt32Constant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"Int32Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn Int64Constant(this: *mut Self, value: isize) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_isize(
            Self::zone(this),
            IrOpcode::kInt64Constant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"Int64Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn TaggedIndexConstant(this: *mut Self, value: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_i32(
            Self::zone(this),
            IrOpcode::kTaggedIndexConstant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"TaggedIndexConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn Float32Constant(this: *mut Self, value: f32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_f32(
            Self::zone(this),
            IrOpcode::kFloat32Constant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"Float32Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> *const Operator {
        Self::Float64Constant_Float64(
            this,
            Float64::FromBits(base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const value)),
        )
    }

    pub unsafe fn Float64Constant_Float64(this: *mut Self, value: Float64) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_Float64(
            Self::zone(this),
            IrOpcode::kFloat64Constant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"Float64Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn ExternalConstant(this: *mut Self, value: *const ExternalReference) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_ExternalReference(
            Self::zone(this),
            IrOpcode::kExternalConstant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"ExternalConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }

    pub unsafe fn NumberConstant(this: *mut Self, value: f64) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_f64(
            Self::zone(this),
            IrOpcode::kNumberConstant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"NumberConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn PointerConstant(this: *mut Self, value: isize) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_isize(
            Self::zone(this),
            IrOpcode::kPointerConstant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"PointerConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            value,
        ) as *const Operator
    }

    pub unsafe fn HeapConstant(this: *mut Self, value: *const Handle<HeapObject>) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_Handle_HeapObject(
            Self::zone(this),
            IrOpcode::kHeapConstant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"HeapConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }

    pub unsafe fn CompressedHeapConstant(this: *mut Self, value: *const Handle<HeapObject>) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_Handle_HeapObject(
            Self::zone(this),
            IrOpcode::kCompressedHeapConstant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"CompressedHeapConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }

    pub unsafe fn TrustedHeapConstant(this: *mut Self, value: *const Handle<HeapObject>) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_Handle_HeapObject(
            Self::zone(this),
            IrOpcode::kTrustedHeapConstant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"TrustedHeapConstant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            *value,
        ) as *const Operator
    }
}

pub unsafe fn HeapConstantOf(op: *const Operator) -> Handle<HeapObject> {
    *OpParameter::<
        Handle<HeapObject>,
        compiler_OpEqualTo_47585<Handle<HeapObject>>,
        compiler_OpHash_e91c9<Handle<HeapObject>>,
    >(op)
}

pub unsafe fn StaticAssertSourceOf(op: *const Operator) -> *const i8 {
    *OpParameter::<*const i8, compiler_OpEqualTo_686cf<*const i8>, compiler_OpHash_b52b5<*const i8>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn RelocatableInt32Constant(this: *mut Self, value: i32, rmode: RelocInfo_Mode) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_da73(
            Self::zone(this),
            IrOpcode::kRelocatableInt32Constant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"RelocatableInt32Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            RelocatablePtrConstantInfo::new(value, rmode),
        ) as *const Operator
    }

    pub unsafe fn RelocatableInt64Constant(this: *mut Self, value: isize, rmode: RelocInfo_Mode) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_da73(
            Self::zone(this),
            IrOpcode::kRelocatableInt64Constant as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"RelocatableInt64Constant".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            RelocatablePtrConstantInfo::new_isize(value, rmode),
        ) as *const Operator
    }

    pub unsafe fn ObjectId(this: *mut Self, object_id: u32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_u32(
            Self::zone(this),
            IrOpcode::kObjectId as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"ObjectId".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            object_id,
        ) as *const Operator
    }

    pub unsafe fn Select(
        this: *mut Self,
        rep: MachineRepresentation,
        hint: BranchHint,
        semantics: BranchSemantics,
    ) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_SelectParameters(
            Self::zone(this),
            IrOpcode::kSelect as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"Select".as_ptr(),
            3,
            0,
            0,
            1,
            0,
            0,
            SelectParameters::new(rep, hint, semantics),
        ) as *const Operator
    }

    pub unsafe fn Phi(this: *mut Self, rep: MachineRepresentation, value_input_count: i32) -> *const Operator {
        if machine_representation::kTagged == rep && 1 == value_input_count {
            return &raw const (*(*this).cache_).kPhikTagged1Operator.base.base;
        }
        if machine_representation::kTagged == rep && 2 == value_input_count {
            return &raw const (*(*this).cache_).kPhikTagged2Operator.base.base;
        }
        if machine_representation::kTagged == rep && 3 == value_input_count {
            return &raw const (*(*this).cache_).kPhikTagged3Operator.base.base;
        }
        if machine_representation::kTagged == rep && 4 == value_input_count {
            return &raw const (*(*this).cache_).kPhikTagged4Operator.base.base;
        }
        if machine_representation::kTagged == rep && 5 == value_input_count {
            return &raw const (*(*this).cache_).kPhikTagged5Operator.base.base;
        }
        if machine_representation::kTagged == rep && 6 == value_input_count {
            return &raw const (*(*this).cache_).kPhikTagged6Operator.base.base;
        }
        if machine_representation::kBit == rep && 2 == value_input_count {
            return &raw const (*(*this).cache_).kPhikBit2Operator.base.base;
        }
        if machine_representation::kFloat64 == rep && 2 == value_input_count {
            return &raw const (*(*this).cache_).kPhikFloat642Operator.base.base;
        }
        if machine_representation::kWord32 == rep && 2 == value_input_count {
            return &raw const (*(*this).cache_).kPhikWord322Operator.base.base;
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_MachineRepresentation(
            Self::zone(this),
            IrOpcode::kPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"Phi".as_ptr(),
            value_input_count as usize,
            0,
            1,
            1,
            0,
            0,
            rep,
        ) as *const Operator
    }

    pub unsafe fn TypeGuard(this: *mut Self, type_: Type) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_Type(
            Self::zone(this),
            IrOpcode::kTypeGuard as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"TypeGuard".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            type_,
        ) as *const Operator
    }

    pub unsafe fn EnterMachineGraph(this: *mut Self, use_info: UseInfo) -> *const Operator {
        Zone::New_Operator1_UseInfo(
            Self::zone(this),
            IrOpcode::kEnterMachineGraph as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kPure),
            c"EnterMachineGraph".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            use_info,
        ) as *const Operator
    }

    pub unsafe fn ExitMachineGraph(
        this: *mut Self,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> *const Operator {
        Zone::New_6d34(
            Self::zone(this),
            IrOpcode::kExitMachineGraph as u16,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kPure),
            c"ExitMachineGraph".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ExitMachineGraphParameters::new(output_representation, output_type),
        ) as *const Operator
    }

    pub unsafe fn EffectPhi(this: *mut Self, effect_input_count: i32) -> *const Operator {
        match effect_input_count {
            1 => return &raw const (*(*this).cache_).kEffectPhi1Operator as *const Operator,
            2 => return &raw const (*(*this).cache_).kEffectPhi2Operator as *const Operator,
            3 => return &raw const (*(*this).cache_).kEffectPhi3Operator as *const Operator,
            4 => return &raw const (*(*this).cache_).kEffectPhi4Operator as *const Operator,
            5 => return &raw const (*(*this).cache_).kEffectPhi5Operator as *const Operator,
            6 => return &raw const (*(*this).cache_).kEffectPhi6Operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kEffectPhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kKontrol),
            c"EffectPhi".as_ptr(),
            0,
            effect_input_count as usize,
            1,
            0,
            1,
            0,
        )
    }

    pub unsafe fn InductionVariablePhi(this: *mut Self, input_count: i32) -> *const Operator {
        match input_count {
            4 => return &raw const (*(*this).cache_).kInductionVariablePhi4Operator as *const Operator,
            5 => return &raw const (*(*this).cache_).kInductionVariablePhi5Operator as *const Operator,
            6 => return &raw const (*(*this).cache_).kInductionVariablePhi6Operator as *const Operator,
            7 => return &raw const (*(*this).cache_).kInductionVariablePhi7Operator as *const Operator,
            _ => {}
        }
        // Uncached.
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kInductionVariablePhi as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"InductionVariablePhi".as_ptr(),
            input_count as usize,
            0,
            1,
            1,
            0,
            0,
        )
    }

    pub unsafe fn BeginRegion(this: *mut Self, region_observability: RegionObservability) -> *const Operator {
        match region_observability {
            region_observability::kObservable => {
                return &raw const (*(*this).cache_).kBeginRegionObservableOperator.base.base;
            }
            region_observability::kNotObservable => {
                return &raw const (*(*this).cache_).kBeginRegionNotObservableOperator.base.base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn StateValues(this: *mut Self, arguments: i32, bitmask: SparseInputMask) -> *const Operator {
        if bitmask.IsDense() {
            match arguments {
                0 => return &raw const (*(*this).cache_).kStateValues0Operator.base.base,
                1 => return &raw const (*(*this).cache_).kStateValues1Operator.base.base,
                2 => return &raw const (*(*this).cache_).kStateValues2Operator.base.base,
                3 => return &raw const (*(*this).cache_).kStateValues3Operator.base.base,
                4 => return &raw const (*(*this).cache_).kStateValues4Operator.base.base,
                5 => return &raw const (*(*this).cache_).kStateValues5Operator.base.base,
                6 => return &raw const (*(*this).cache_).kStateValues6Operator.base.base,
                7 => return &raw const (*(*this).cache_).kStateValues7Operator.base.base,
                8 => return &raw const (*(*this).cache_).kStateValues8Operator.base.base,
                10 => return &raw const (*(*this).cache_).kStateValues10Operator.base.base,
                11 => return &raw const (*(*this).cache_).kStateValues11Operator.base.base,
                12 => return &raw const (*(*this).cache_).kStateValues12Operator.base.base,
                13 => return &raw const (*(*this).cache_).kStateValues13Operator.base.base,
                14 => return &raw const (*(*this).cache_).kStateValues14Operator.base.base,
                _ => {}
            }
        }
        // Uncached.
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_SparseInputMask(
            Self::zone(this),
            IrOpcode::kStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"StateValues".as_ptr(),
            arguments as usize,
            0,
            0,
            1,
            0,
            0,
            bitmask,
        ) as *const Operator
    }

    pub unsafe fn TypedStateValues(
        this: *mut Self,
        types: *const ZoneVector<MachineType>,
        bitmask: SparseInputMask,
    ) -> *const Operator {
        // --
        // name
        // counts
        // parameters
        Zone::New_Operator1_TypedStateValueInfo(
            Self::zone(this),
            IrOpcode::kTypedStateValues as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"TypedStateValues".as_ptr(),
            ZoneVector::<MachineType>::size(types) as i32 as usize,
            0,
            0,
            1,
            0,
            0,
            TypedStateValueInfo::new(types, bitmask),
        ) as *const Operator
    }

    pub unsafe fn ArgumentsElementsState(this: *mut Self, type_: CreateArgumentsType) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_CreateArgumentsType(
            Self::zone(this),
            IrOpcode::kArgumentsElementsState as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"ArgumentsElementsState".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            type_,
        ) as *const Operator
    }

    pub unsafe fn ArgumentsLengthState(this: *mut Self) -> *const Operator {
        // --
        // name
        // counts
        Zone::New_Operator(
            Self::zone(this),
            IrOpcode::kArgumentsLengthState as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"ArgumentsLengthState".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
        )
    }
}

pub unsafe fn ArgumentsStateTypeOf(op: *const Operator) -> CreateArgumentsType {
    *OpParameter::<CreateArgumentsType, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn ObjectState(this: *mut Self, object_id: u32, pointer_slots: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_ObjectStateInfo(
            Self::zone(this),
            IrOpcode::kObjectState as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"ObjectState".as_ptr(),
            pointer_slots as usize,
            0,
            0,
            1,
            0,
            0,
            ObjectStateInfo::new(object_id, pointer_slots),
        ) as *const Operator
    }

    pub unsafe fn TypedObjectState(
        this: *mut Self,
        object_id: u32,
        types: *const ZoneVector<MachineType>,
    ) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_TypedObjectStateInfo(
            Self::zone(this),
            IrOpcode::kTypedObjectState as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"TypedObjectState".as_ptr(),
            ZoneVector::<MachineType>::size(types) as i32 as usize,
            0,
            0,
            1,
            0,
            0,
            TypedObjectStateInfo::new(object_id, types),
        ) as *const Operator
    }
}

pub unsafe fn ObjectIdOf(op: *const Operator) -> u32 {
    match Operator::opcode(op) as IrOpcode_Value {
        IrOpcode::kObjectState => (*OpParameter::<
            ObjectStateInfo,
            compiler_OpEqualTo_686cf<ObjectStateInfo>,
            compiler_OpHash_b52b5<ObjectStateInfo>,
        >(op))
        .object_id(),
        IrOpcode::kTypedObjectState => (*OpParameter::<
            TypedObjectStateInfo,
            compiler_OpEqualTo_686cf<TypedObjectStateInfo>,
            compiler_OpHash_b52b5<TypedObjectStateInfo>,
        >(op))
        .object_id(),
        IrOpcode::kObjectId => *OpParameter::<u32, compiler_OpEqualTo_686cf<u32>, compiler_OpHash_b52b5<u32>>(op),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn DeadValueRepresentationOf(op: *const Operator) -> MachineRepresentation {
    *OpParameter::<MachineRepresentation, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn FrameState(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        function_info: *const FrameStateFunctionInfo,
    ) -> *const Operator {
        let state_info = FrameStateInfo::new(bailout_id, state_combine, function_info);
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_FrameStateInfo(
            Self::zone(this),
            IrOpcode::kFrameState as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"FrameState".as_ptr(),
            5,
            0,
            0,
            1,
            0,
            0,
            state_info,
        ) as *const Operator
    }

    pub unsafe fn Call(this: *mut Self, call_descriptor: *const CallDescriptor) -> *const Operator {
        Zone::New_CallOperator(Self::zone(this), call_descriptor) as *const Operator
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorBuilder_Call_CallOperator {
    pub base: Operator1_const_CallDescriptor_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorBuilder_Call_CallOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorBuilder_Call_CallOperator),
    pub delete: unsafe fn(*mut CommonOperatorBuilder_Call_CallOperator),
    pub Equals: unsafe fn(*const CommonOperatorBuilder_Call_CallOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorBuilder_Call_CallOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorBuilder_Call_CallOperator, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorBuilder_Call_CallOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorBuilder_Call_CallOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorBuilder_Call_CallOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorBuilder_Call_CallOperator_vtable {
        destroy: CommonOperatorBuilder_Call_CallOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorBuilder_Call_CallOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorBuilder_Call_CallOperator>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_const_CallDescriptor_ptr::compiler_Equals_Operator_ptr_const_6e902(
                p0 as *const Operator1_const_CallDescriptor_ptr,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_const_CallDescriptor_ptr::compiler_HashCode_const_ba32d(
                p0 as *const Operator1_const_CallDescriptor_ptr,
            )
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_const_CallDescriptor_ptr::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c576f(
                p0 as *const Operator1_const_CallDescriptor_ptr,
                p1,
                p2,
            )
        },
        PrintParameter: CommonOperatorBuilder_Call_CallOperator::PrintParameter,
    },
},));

impl CommonOperatorBuilder_Call_CallOperator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_const_CallDescriptor_ptr::compiler_dtor_f22ec(this as *mut Operator1_const_CallDescriptor_ptr);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, call_descriptor: *const CallDescriptor) {
        Operator1_const_CallDescriptor_ptr::ctor_CallDescriptor_ptr(
            this as *mut Operator1_const_CallDescriptor_ptr,
            IrOpcode::kCall as u16,
            CallDescriptor::properties(call_descriptor),
            c"Call".as_ptr(),
            CallDescriptor::InputCount(call_descriptor).wrapping_add(CallDescriptor::FrameStateCount(call_descriptor)),
            Operator::ZeroIfPure(CallDescriptor::properties(call_descriptor)),
            Operator::ZeroIfEliminatable(CallDescriptor::properties(call_descriptor)),
            CallDescriptor::ReturnCount(call_descriptor),
            Operator::ZeroIfPure(CallDescriptor::properties(call_descriptor)),
            Operator::ZeroIfNoThrow(CallDescriptor::properties(call_descriptor)),
            call_descriptor,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorBuilder_Call_CallOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallDescriptor_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Operator1_const_CallDescriptor_ptr::parameter(this as *const Operator1_const_CallDescriptor_ptr),
            ),
            c"]".as_ptr(),
        );
    }
}

impl CommonOperatorBuilder {
    pub unsafe fn TailCall(this: *mut Self, call_descriptor: *const CallDescriptor) -> *const Operator {
        Zone::New_TailCallOperator(Self::zone(this), call_descriptor) as *const Operator
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorBuilder_TailCall_TailCallOperator {
    pub base: Operator1_const_CallDescriptor_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorBuilder_TailCall_TailCallOperator_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorBuilder_TailCall_TailCallOperator),
    pub delete: unsafe fn(*mut CommonOperatorBuilder_TailCall_TailCallOperator),
    pub Equals: unsafe fn(*const CommonOperatorBuilder_TailCall_TailCallOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorBuilder_TailCall_TailCallOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorBuilder_TailCall_TailCallOperator, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorBuilder_TailCall_TailCallOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorBuilder_TailCall_TailCallOperator_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorBuilder_TailCall_TailCallOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorBuilder_TailCall_TailCallOperator_vtable {
        destroy: CommonOperatorBuilder_TailCall_TailCallOperator::dtor,
        delete: |p0| unsafe {
            CommonOperatorBuilder_TailCall_TailCallOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorBuilder_TailCall_TailCallOperator>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_const_CallDescriptor_ptr::compiler_Equals_Operator_ptr_const_6e902(
                p0 as *const Operator1_const_CallDescriptor_ptr,
                p1,
            )
        },
        HashCode: |p0| unsafe {
            Operator1_const_CallDescriptor_ptr::compiler_HashCode_const_ba32d(
                p0 as *const Operator1_const_CallDescriptor_ptr,
            )
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_const_CallDescriptor_ptr::compiler_PrintToImpl_ostream_ref_PrintVerbosity_const_c576f(
                p0 as *const Operator1_const_CallDescriptor_ptr,
                p1,
                p2,
            )
        },
        PrintParameter: CommonOperatorBuilder_TailCall_TailCallOperator::PrintParameter,
    },
},));

impl CommonOperatorBuilder_TailCall_TailCallOperator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_const_CallDescriptor_ptr::compiler_dtor_f22ec(this as *mut Operator1_const_CallDescriptor_ptr);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, call_descriptor: *const CallDescriptor) {
        Operator1_const_CallDescriptor_ptr::ctor_CallDescriptor_ptr(
            this as *mut Operator1_const_CallDescriptor_ptr,
            IrOpcode::kTailCall as u16,
            base_op_or_T_T_62dcf(CallDescriptor::properties(call_descriptor), Operator::kNoThrow),
            c"TailCall".as_ptr(),
            CallDescriptor::InputCount(call_descriptor).wrapping_add(CallDescriptor::FrameStateCount(call_descriptor)),
            1,
            1,
            0,
            0,
            1,
            call_descriptor,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorBuilder_TailCall_TailCallOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn PrintParameter(this: *const Self, os: *mut ostream, verbose: Operator_PrintVerbosity) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_CallDescriptor_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                *Operator1_const_CallDescriptor_ptr::parameter(this as *const Operator1_const_CallDescriptor_ptr),
            ),
            c"]".as_ptr(),
        );
    }
}

impl CommonOperatorBuilder {
    pub unsafe fn Projection(this: *mut Self, index: usize) -> *const Operator {
        match index {
            0 => return &raw const (*(*this).cache_).kProjection0Operator.base.base,
            1 => return &raw const (*(*this).cache_).kProjection1Operator.base.base,
            _ => {}
        }
        // Uncached.
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::New_Operator1_usize(
            Self::zone(this),
            IrOpcode::kProjection as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* flags */ Operator::kPure),
            c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            index,
        ) as *const Operator
    }

    /// Constructs a new merge or phi operator with the same opcode as {op}, but
    /// with {size} inputs.
    pub unsafe fn ResizeMergeOrPhi(this: *mut Self, op: *const Operator, size: i32) -> *const Operator {
        if Operator::opcode(op) as i32 == IrOpcode::kPhi as i32 {
            Self::Phi(this, PhiRepresentationOf(op), size)
        } else if Operator::opcode(op) as i32 == IrOpcode::kEffectPhi as i32 {
            Self::EffectPhi(this, size)
        } else if Operator::opcode(op) as i32 == IrOpcode::kMerge as i32 {
            Self::Merge(this, size)
        } else if Operator::opcode(op) as i32 == IrOpcode::kLoop as i32 {
            Self::Loop(this, size, &FeedbackSource::new())
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    /// Constructs function info for frame state construction.
    pub unsafe fn CreateFrameStateFunctionInfo(
        this: *mut Self,
        type_: FrameStateType,
        parameter_count: u16,
        max_arguments: u16,
        local_count: i32,
        shared_info: Handle<SharedFunctionInfo>,
        bytecode_array: Handle<BytecodeArray>,
    ) -> *const FrameStateFunctionInfo {
        Zone::internal_New_T_102_41a51::<FrameStateFunctionInfo>(
            Self::zone(this),
            FrameStateFunctionInfo::new(
                type_,
                parameter_count,
                max_arguments,
                local_count,
                shared_info,
                MaybeHandle::<BytecodeArray>::new_T_39::<BytecodeArray>(bytecode_array),
                0,
                u32::MAX,
            ),
        )
    }

    pub unsafe fn CreateJSToWasmFrameStateFunctionInfo(
        this: *mut Self,
        type_: FrameStateType,
        parameter_count: u16,
        local_count: i32,
        shared_info: Handle<SharedFunctionInfo>,
        signature: *const CanonicalSig,
    ) -> *const FrameStateFunctionInfo {
        Zone::internal_New_T_102_41a51::<JSToWasmFrameStateFunctionInfo>(
            Self::zone(this),
            JSToWasmFrameStateFunctionInfo::new(type_, parameter_count, local_count, shared_info, signature),
        ) as *const FrameStateFunctionInfo
    }

    pub unsafe fn DeadValue(this: *mut Self, rep: MachineRepresentation, value_input_count: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::New_Operator1_MachineRepresentation(
            Self::zone(this),
            IrOpcode::kDeadValue as u16,
            Flags::<u8, u8>::base_new_T_a7beb(/* opcode */ Operator::kPure),
            c"DeadValue".as_ptr(),
            value_input_count as usize,
            0,
            0,
            1,
            0,
            0,
            rep,
        ) as *const Operator
    }
}

pub unsafe fn FrameStateInfoOf(op: *const Operator) -> *const FrameStateInfo {
    OpParameter::<FrameStateInfo, compiler_OpEqualTo_686cf<FrameStateInfo>, compiler_OpHash_b52b5<FrameStateInfo>>(op)
}

/// The semantics of IrOpcode::kBranch changes throughout the pipeline, and in
/// particular is not the same before SimplifiedLowering (JS semantics) and after
/// (machine branch semantics). Some passes are applied both before and after
/// SimplifiedLowering, and use the BranchSemantics enum to know how branches
/// should be treated.
/// TODO(nicohartmann@): Need to remove BranchSemantics::kUnspecified once all
/// branch uses have been updated.
pub type BranchSemantics = i32;
pub mod branch_semantics {
    pub const kJS: i32 = 0;
    pub const kMachine: i32 = 1;
    pub const kUnspecified: i32 = 2;
}

#[inline]
pub unsafe fn NegateBranchHint(hint: BranchHint) -> BranchHint {
    match hint {
        branch_hint::kNone => return hint,
        branch_hint::kTrue => return branch_hint::kFalse,
        branch_hint::kFalse => return branch_hint::kTrue,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type TrapId = i32;
pub mod trap_id {
    pub const kTrapUnreachable: i32 = 1520;
    pub const kTrapMemOutOfBounds: i32 = 1522;
    pub const kTrapUnalignedAccess: i32 = 1523;
    pub const kTrapDivByZero: i32 = 1524;
    pub const kTrapDivUnrepresentable: i32 = 1525;
    pub const kTrapRemByZero: i32 = 1526;
    pub const kTrapFloatUnrepresentable: i32 = 1527;
    pub const kTrapNullFunc: i32 = 1529;
    pub const kTrapFuncSigMismatch: i32 = 1528;
    pub const kTrapDataSegmentOutOfBounds: i32 = 1530;
    pub const kTrapElementSegmentOutOfBounds: i32 = 1531;
    pub const kTrapTableOutOfBounds: i32 = 1532;
    pub const kTrapRethrowNull: i32 = 1533;
    pub const kTrapNullDereference: i32 = 1534;
    pub const kTrapIllegalCast: i32 = 1535;
    pub const kTrapArrayOutOfBounds: i32 = 1536;
    pub const kTrapArrayTooLarge: i32 = 1537;
    pub const kTrapResume: i32 = 1540;
    pub const kTrapSuspend: i32 = 1541;
    pub const kTrapSwitch: i32 = 1542;
    pub const kTrapStringOffsetOutOfBounds: i32 = 1538;
}

#[inline]
pub unsafe fn hash_value(id: TrapId) -> usize { id as u32 as usize }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchParameters {
    pub semantics_: BranchSemantics,
    pub hint_: BranchHint,
}

impl BranchParameters {
    #[inline]
    pub unsafe fn new(semantics: BranchSemantics, hint: BranchHint) -> Self {
        Self { semantics_: semantics, hint_: hint }
    }

    #[inline]
    pub unsafe fn semantics(self) -> BranchSemantics { self.semantics_ }

    #[inline]
    pub unsafe fn hint(self) -> BranchHint { self.hint_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertParameters {
    pub semantics_: BranchSemantics,
    pub condition_string_: *const i8,
    pub file_: *const i8,
    pub line_: i32,
}

impl AssertParameters {
    #[inline]
    pub unsafe fn new(semantics: BranchSemantics, condition_string: *const i8, file: *const i8, line: i32) -> Self {
        Self { semantics_: semantics, condition_string_: condition_string, file_: file, line_: line }
    }

    #[inline]
    pub unsafe fn semantics(this: *const Self) -> BranchSemantics { (*this).semantics_ }

    #[inline]
    pub unsafe fn condition_string(this: *const Self) -> *const i8 { (*this).condition_string_ }

    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 { (*this).file_ }

    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).line_ }
}

/// Parameters for the {Deoptimize} operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeParameters {
    pub reason_: DeoptimizeReason,
    pub feedback_: FeedbackSource,
}

impl DeoptimizeParameters {
    #[inline]
    pub unsafe fn new(reason: DeoptimizeReason, feedback: FeedbackSource) -> Self {
        Self { reason_: reason, feedback_: feedback }
    }

    #[inline]
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelectParameters {
    pub representation_: MachineRepresentation,
    pub hint_: BranchHint,
    pub semantics_: BranchSemantics,
}

impl SelectParameters {
    #[inline]
    pub unsafe fn new(representation: MachineRepresentation, hint: BranchHint, semantics: BranchSemantics) -> Self {
        Self { representation_: representation, hint_: hint, semantics_: semantics }
    }

    #[inline]
    pub unsafe fn representation(self) -> MachineRepresentation { self.representation_ }

    #[inline]
    pub unsafe fn hint(self) -> BranchHint { self.hint_ }

    #[inline]
    pub unsafe fn semantics(self) -> BranchSemantics { self.semantics_ }
}

/// The {IrOpcode::kParameter} opcode represents an incoming parameter to the
/// function. This class bundles the index and a debug name for such operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterInfo {
    pub index_: i32,
    pub debug_name_: *const i8,
}

impl ParameterInfo {
    pub const kMinIndex: i32 = Linkage::kJSCallClosureParamIndex;

    #[inline]
    pub unsafe fn new(index: i32, debug_name: *const i8) -> Self { Self { index_: index, debug_name_: debug_name } }

    #[inline]
    pub unsafe fn index(self) -> i32 { self.index_ }

    #[inline]
    pub unsafe fn debug_name(self) -> *const i8 { self.debug_name_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStateInfo {
    pub base: pair<u32, i32>,
}

impl ObjectStateInfo {
    #[inline]
    pub unsafe fn new(object_id: u32, size: i32) -> Self {
        Self { base: pair::<u32, i32>::__Cr_new_T_T_155_a811d(object_id, size) }
    }

    #[inline]
    pub unsafe fn object_id(self) -> u32 { self.base.first }

    #[inline]
    pub unsafe fn size(self) -> i32 { self.base.second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedObjectStateInfo {
    pub base: pair_u32_36f2,
}

impl TypedObjectStateInfo {
    #[inline]
    pub unsafe fn new(object_id: u32, machine_types: *const ZoneVector<MachineType>) -> Self {
        Self { base: pair_u32_36f2::__Cr_new_T_T_155_a811d(object_id, machine_types) }
    }

    #[inline]
    pub unsafe fn object_id(self) -> u32 { self.base.first }

    #[inline]
    pub unsafe fn machine_types(self) -> *const ZoneVector<MachineType> { self.base.second }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocatablePtrConstantInfo {
    pub value_: isize,
    pub rmode_: RelocInfo_Mode,
    pub type_: RelocatablePtrConstantInfo_Type,
}

pub type RelocatablePtrConstantInfo_Type = u32;
impl RelocatablePtrConstantInfo {
    pub const kInt32: RelocatablePtrConstantInfo_Type = 0;
    pub const kInt64: RelocatablePtrConstantInfo_Type = 1;

    #[inline]
    pub unsafe fn new(value: i32, rmode: RelocInfo_Mode) -> Self {
        Self { value_: value as isize, rmode_: rmode, type_: Self::kInt32 }
    }

    #[inline]
    pub unsafe fn new_isize(value: isize, rmode: RelocInfo_Mode) -> Self {
        Self { value_: value, rmode_: rmode, type_: Self::kInt64 }
    }

    #[inline]
    pub unsafe fn value(self) -> isize { self.value_ }

    #[inline]
    pub unsafe fn rmode(self) -> RelocInfo_Mode { self.rmode_ }

    #[inline]
    pub unsafe fn type_(self) -> RelocatablePtrConstantInfo_Type { self.type_ }
}

/// Used to define a sparse set of inputs. This can be used to efficiently encode
/// nodes that can have a lot of inputs, but where many inputs can have the same
/// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseInputMask {
    ///
    /// The sparse input mask has a bitmask specifying if the node's inputs are
    /// represented sparsely. If the bitmask value is 0, then the inputs are dense;
    /// otherwise, they should be interpreted as follows:
    ///
    ///   * The bitmask represents which values are real, with 1 for real values
    ///     and 0 for empty values.
    ///   * The inputs to the node are the real values, in the order of the 1s from
    ///     least- to most-significant.
    ///   * The top bit of the bitmask is a guard indicating the end of the values,
    ///     whether real or empty (and is not representative of a real input
    ///     itself). This is used so that we don't have to additionally store a
    ///     value count.
    ///
    /// So, for N 1s in the bitmask, there are N - 1 inputs into the node.
    pub bit_mask_: u32,
}

impl SparseInputMask {
    /// The mask representing a dense input set.
    pub const kDenseBitMask: u32 = 0;

    /// The bits representing the end of a sparse input set.
    pub const kEndMarker: u32 = 1;

    /// The mask for accessing a sparse input entry in the bitmask.
    pub const kEntryMask: u32 = 1;

    /// The number of bits in the mask, minus one for the end marker.
    pub const kMaxSparseInputs: i32 = (size_of::<u32>() * kBitsPerByte as usize - 1) as i32;
}

/// An iterator over a node's sparse inputs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseInputMask_InputIterator {
    pub bit_mask_: u32,
    pub parent_: *mut Node,
    pub real_index_: i32,
}

impl SparseInputMask_InputIterator {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Node { (*this).parent_ }

    #[inline]
    pub unsafe fn real_index(this: *const Self) -> i32 { (*this).real_index_ }

    /// Get the current sparse input, returning either a real input node if
    /// the current sparse input is real, or the given {empty_value} if the
    /// current sparse input is empty.
    #[inline]
    pub unsafe fn Get(this: *const Self, empty_value: *mut Node) -> *mut Node {
        if Self::IsReal(this) { Self::GetReal(this) } else { empty_value }
    }

    /// True if the current sparse input is an empty value.
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { !Self::IsReal(this) }
}

impl SparseInputMask {
    #[inline]
    pub unsafe fn new(bit_mask: u32) -> Self { Self { bit_mask_: bit_mask } }

    /// Provides a SparseInputMask representing a dense input set.
    #[inline]
    pub unsafe fn Dense() -> Self { Self::new(Self::kDenseBitMask) }

    #[inline]
    pub unsafe fn mask(self) -> u32 { self.bit_mask_ }

    #[inline]
    pub unsafe fn IsDense(self) -> bool { self.bit_mask_ == Self::kDenseBitMask }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedStateValueInfo {
    pub machine_types_: *const ZoneVector<MachineType>,
    pub sparse_input_mask_: SparseInputMask,
}

impl TypedStateValueInfo {
    #[inline]
    pub unsafe fn new(machine_types: *const ZoneVector<MachineType>, sparse_input_mask: SparseInputMask) -> Self {
        Self { machine_types_: machine_types, sparse_input_mask_: sparse_input_mask }
    }

    #[inline]
    pub unsafe fn machine_types(self) -> *const ZoneVector<MachineType> { self.machine_types_ }

    #[inline]
    pub unsafe fn sparse_input_mask(self) -> SparseInputMask { self.sparse_input_mask_ }
}

/// Used to mark a region (as identified by BeginRegion/FinishRegion) as either
/// JavaScript-observable or not (i.e. allocations are not JavaScript observable
/// themselves, but transitioning stores are).
pub type RegionObservability = u8;
pub mod region_observability {
    pub const kObservable: u8 = 0;
    pub const kNotObservable: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfValueParameters {
    pub value_: i32,
    pub comparison_order_: i32,
    pub hint_: BranchHint,
}

impl IfValueParameters {
    #[inline]
    pub unsafe fn new(value: i32, comparison_order: i32, hint: BranchHint) -> Self {
        Self { value_: value, comparison_order_: comparison_order, hint_: hint }
    }

    #[inline]
    pub unsafe fn value(self) -> i32 { self.value_ }

    #[inline]
    pub unsafe fn comparison_order(self) -> i32 { self.comparison_order_ }

    #[inline]
    pub unsafe fn hint(self) -> BranchHint { self.hint_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SLVerifierHintParameters {
    pub semantics_: *const Operator,
    pub override_output_type_: __Cr_optional_15d95<Type>,
}

impl SLVerifierHintParameters {
    #[inline]
    pub unsafe fn new(semantics: *const Operator, override_output_type: __Cr_optional_15d95<Type>) -> Self {
        Self { semantics_: semantics, override_output_type_: override_output_type }
    }

    #[inline]
    pub unsafe fn semantics(this: *const Self) -> *const Operator { (*this).semantics_ }

    #[inline]
    pub unsafe fn override_output_type(this: *const Self) -> *const __Cr_optional_15d95<Type> {
        &raw const (*this).override_output_type_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExitMachineGraphParameters {
    pub output_representation_: MachineRepresentation,
    pub output_type_: Type,
}

impl ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn new(output_representation: MachineRepresentation, output_type: Type) -> Self {
        Self { output_representation_: output_representation, output_type_: output_type }
    }

    #[inline]
    pub unsafe fn output_representation(self) -> MachineRepresentation { self.output_representation_ }

    #[inline]
    pub unsafe fn output_type(this: *const Self) -> *const Type { &raw const (*this).output_type_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadTrustedPointerParameters {
    pub offset: i32,
    pub tag: TagRange,
}

impl LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.offset == p1.offset && self.tag.op_eq(p1.tag) }
}

/// Interface for building common operators that can be used at any level of IR,
/// including JavaScript, mid-level, and low-level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorBuilder {
    pub cache_: *const CommonOperatorGlobalCache,
    pub zone_: *mut Zone,
}

impl CommonOperatorBuilder {
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

// Node wrappers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeWrapperBase {
    pub base: NodeWrapper,
}

impl CommonNodeWrapperBase {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: NodeWrapper::new(node) } }
}

/// TODO(jgruber): This class doesn't match the usual OpcodeNode naming
/// convention for historical reasons (it was originally a very basic typed node
/// wrapper similar to Effect and Control). Consider updating the name, with low
/// priority.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameState {
    pub base: CommonNodeWrapperBase,
}

impl FrameState {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: CommonNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn frame_state_info(self) -> *const FrameStateInfo { FrameStateInfoOf(Node::op(self.base.base.node())) }

    pub const kFrameStateParametersInput: i32 = 0;

    pub const kFrameStateLocalsInput: i32 = 1;

    pub const kFrameStateStackInput: i32 = 2;

    pub const kFrameStateContextInput: i32 = 3;

    pub const kFrameStateFunctionInput: i32 = 4;

    pub const kFrameStateOuterStateInput: i32 = 5;

    /// Note: The parameters should be accessed through StateValuesAccess.
    #[inline]
    pub unsafe fn parameters(self) -> *mut Node {
        let n = Node::InputAt(self.base.base.node(), Self::kFrameStateParametersInput);
        n
    }

    #[inline]
    pub unsafe fn locals(self) -> *mut Node {
        let n = Node::InputAt(self.base.base.node(), Self::kFrameStateLocalsInput);
        n
    }

    /// TODO(jgruber): Consider renaming this to the more meaningful
    /// 'accumulator'.
    #[inline]
    pub unsafe fn stack(self) -> *mut Node { Node::InputAt(self.base.base.node(), Self::kFrameStateStackInput) }

    #[inline]
    pub unsafe fn context(self) -> *mut Node { Node::InputAt(self.base.base.node(), Self::kFrameStateContextInput) }

    #[inline]
    pub unsafe fn function(self) -> *mut Node { Node::InputAt(self.base.base.node(), Self::kFrameStateFunctionInput) }

    /// An outer frame state exists for inlined functions; otherwise it points at
    /// the start node. Could also be dead.
    #[inline]
    pub unsafe fn outer_frame_state(self) -> *mut Node {
        let result = Node::InputAt(self.base.base.node(), Self::kFrameStateOuterStateInput);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartNode {
    pub base: CommonNodeWrapperBase,
}

impl StartNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: CommonNodeWrapperBase::new(node) } }

    /// These outputs are in addition to formal parameters.
    pub const kExtraOutputCount: i32 = 4 + true as i32;

    /// Takes the formal parameter count of the current function (including
    /// receiver) and returns the number of value outputs of the start node.
    #[inline]
    pub unsafe fn OutputArityForFormalParameterCount(argc: i32) -> i32 {
        let kClosure: i32 = 1;
        let kNewTarget: i32 = 1;
        let kArgCount: i32 = 1;
        let kDispatchHandle: i32 = 1;
        let kContext: i32 = 1;
        // Checking related linkage methods here since they rely on Start node
        // layout.
        argc.wrapping_add(kClosure)
            .wrapping_add(kNewTarget)
            .wrapping_add(kArgCount)
            .wrapping_add(kDispatchHandle)
            .wrapping_add(kContext)
    }

    #[inline]
    pub unsafe fn FormalParameterCount(self) -> i32 {
        Operator::ValueOutputCount(Node::op(self.base.base.node())).wrapping_sub(Self::kExtraOutputCount)
    }

    /// Note these functions don't return the index of the Start output; instead
    /// they return the index assigned to the Parameter node.
    /// TODO(jgruber): Consider unifying the two.
    #[inline]
    pub unsafe fn NewTargetParameterIndex(self) -> i32 {
        Linkage::GetJSCallNewTargetParamIndex(self.FormalParameterCount())
    }

    #[inline]
    pub unsafe fn ArgCountParameterIndex(self) -> i32 {
        Linkage::GetJSCallArgCountParamIndex(self.FormalParameterCount())
    }

    #[inline]
    pub unsafe fn ContextParameterIndex(self) -> i32 {
        Linkage::GetJSCallContextParamIndex(self.FormalParameterCount())
    }

    /// TODO(jgruber): Remove this function and use
    /// Linkage::GetJSCallContextParamIndex instead. This currently doesn't work
    /// because tests don't create valid Start nodes - for example, they may add
    /// only two context outputs (and not the closure, new target, argc). Once
    /// tests are fixed, remove this function.
    #[inline]
    pub unsafe fn ContextParameterIndex_MaybeNonStandardLayout(self) -> i32 {
        // The context is always the last parameter to a JavaScript function, and
        // {Parameter} indices start at -1, so value outputs of {Start} look like
        // this: closure, receiver, param0, ..., paramN, context.
        //
        // TODO(jgruber): This function is called from spots that operate on
        // CSA/Torque graphs; Start node layout appears to be different there.
        // These should be unified to avoid confusion. Once done, enable this
        // DCHECK: DCHECK_EQ(LastOutputIndex(), ContextOutputIndex());
        Operator::ValueOutputCount(Node::op(self.base.base.node())).wrapping_sub(2)
    }

    #[inline]
    pub unsafe fn LastParameterIndex_MaybeNonStandardLayout(self) -> i32 {
        self.ContextParameterIndex_MaybeNonStandardLayout()
    }

    /// Unlike ContextParameterIndex_MaybeNonStandardLayout above, these return
    /// output indices (and not the index assigned to a Parameter).
    #[inline]
    pub unsafe fn NewTargetOutputIndex(self) -> i32 {
        // Indices assigned to parameters are off-by-one (Parameters indices start
        // at -1). TODO(jgruber): Consider starting at 0.
        Linkage::GetJSCallNewTargetParamIndex(self.FormalParameterCount()).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn ArgCountOutputIndex(self) -> i32 {
        // Indices assigned to parameters are off-by-one (Parameters indices start
        // at -1). TODO(jgruber): Consider starting at 0.
        Linkage::GetJSCallArgCountParamIndex(self.FormalParameterCount()).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn ContextOutputIndex(self) -> i32 {
        // Indices assigned to parameters are off-by-one (Parameters indices start
        // at -1). TODO(jgruber): Consider starting at 0.
        Linkage::GetJSCallContextParamIndex(self.FormalParameterCount()).wrapping_add(1)
    }
}
