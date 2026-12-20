// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/common-operator.cc, src/compiler/common-operator.h

use crate::imports::strcmp;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::hashing::hash_value_u32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation, op_shl_MachineRepresentation};
use crate::src::codegen::reloc_info::RelocInfo_Mode;
use crate::src::common::globals::{BranchHint, CreateArgumentsType, branch_hint, kBitsPerByte};
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSource_Hash};
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::linkage::{CallDescriptor, Linkage, op_shl_CallDescriptor_ref};
use crate::src::compiler::node::{Node, NodeWrapper};
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpParameter_AssertParameters, OpParameter_BranchHint, OpParameter_BranchParameters,
    OpParameter_CreateArgumentsType, OpParameter_DeoptimizeParameters, OpParameter_ExitMachineGraphParameters,
    OpParameter_FrameStateInfo, OpParameter_Handle_HeapObject, OpParameter_IfValueParameters,
    OpParameter_MachineRepresentation, OpParameter_ObjectStateInfo, OpParameter_ParameterInfo,
    OpParameter_RegionObservability, OpParameter_SLVerifierHintParameters, OpParameter_SelectParameters,
    OpParameter_SparseInputMask, OpParameter_TrapId, OpParameter_Type, OpParameter_TypedObjectStateInfo,
    OpParameter_TypedStateValueInfo, OpParameter_const_CallDescriptor_ptr, OpParameter_const_i8_ptr, OpParameter_i32,
    OpParameter_u32, OpParameter_usize, Operator, Operator1_BranchParameters, Operator1_DeoptimizeParameters,
    Operator1_FeedbackSource, Operator1_LoadTrustedPointerParameters, Operator1_MachineRepresentation,
    Operator1_ParameterInfo, Operator1_RegionObservability, Operator1_SparseInputMask, Operator1_TrapId,
    Operator1_const_CallDescriptor_ptr, Operator1_usize, Operator_PrintVerbosity, op_or, operator_print_verbosity,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::use_info::UseInfo;
use crate::src::copies::base::bits::{CountPopulation_u32, CountTrailingZeros_u32_32};
use crate::src::copies::base::flags::{Flags_Property_u8, op_or_Flags_Property_u8_ref_Property};
use crate::src::copies::base::hashing::{
    hash_combine_13bb, hash_combine_BranchSemantics_BranchHint, hash_combine_BranchSemantics_usize_usize_i32,
    hash_combine_DeoptimizeReason_usize, hash_combine_MachineRepresentation_Type,
    hash_combine_const_Operator_ptr_usize, hash_combine_fe54, hash_combine_i32_TrustedPointerTagRange,
    hash_combine_i32_i32_BranchHint, hash_combine_isize_i8_Type, hash_combine_u32_a80f, hash_combine_u32_i32,
    hash_range_const_i8_ptr,
};
use crate::src::copies::base::lazy_instance::LeakyObject_CommonOperatorGlobalCache;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__optional::comparison::op_eq_Type_Type_0;
use crate::src::copies::lib::__optional::optional::__Cr_optional_Type_d4014;
use crate::src::copies::lib::__utility::pair::{pair_u32_36f2, pair_u32_i32};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::handles::handles::{Handle_BytecodeArray, Handle_HeapObject, Handle_SharedFunctionInfo};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector_MachineType;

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

pub unsafe fn TrapIdOf(op: *const Operator) -> TrapId { *OpParameter_TrapId(op) }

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

pub unsafe fn BranchParametersOf(op: *const Operator) -> *const BranchParameters { OpParameter_BranchParameters(op) }

pub unsafe fn BranchHintOf(op: *const Operator) -> BranchHint {
    match Operator::opcode(op) as IrOpcode_Value {
        IrOpcode::kIfValue => (*IfValueParametersOf(op)).hint(),
        IrOpcode::kIfDefault => *OpParameter_BranchHint(op),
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

pub unsafe fn AssertParametersOf(op: *const Operator) -> *const AssertParameters { OpParameter_AssertParameters(op) }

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
    OpParameter_DeoptimizeParameters(op)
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

pub unsafe fn SelectParametersOf(op: *const Operator) -> *const SelectParameters { OpParameter_SelectParameters(op) }

pub unsafe fn CallDescriptorOf(op: *const Operator) -> *const CallDescriptor {
    *OpParameter_const_CallDescriptor_ptr(op)
}

pub unsafe fn ProjectionIndexOf(op: *const Operator) -> usize { *OpParameter_usize(op) }

pub unsafe fn PhiRepresentationOf(op: *const Operator) -> MachineRepresentation {
    *OpParameter_MachineRepresentation(op)
}

pub unsafe fn LoopExitValueRepresentationOf(op: *const Operator) -> MachineRepresentation {
    *OpParameter_MachineRepresentation(op)
}

pub unsafe fn ParameterIndexOf(op: *const Operator) -> i32 { (*OpParameter_ParameterInfo(op)).index() }

pub unsafe fn ParameterInfoOf(op: *const Operator) -> *const ParameterInfo { OpParameter_ParameterInfo(op) }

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

    pub unsafe fn Advance(this: *mut Self) {
        if Self::IsReal(this) {
            (*this).real_index_ = (*this).real_index_.wrapping_add(1);
        }
        (*this).bit_mask_ >>= 1;
    }

    pub unsafe fn AdvanceToNextRealOrEnd(this: *mut Self) -> usize {
        let count = CountTrailingZeros_u32_32((*this).bit_mask_) as usize;
        (*this).bit_mask_ = (*this).bit_mask_.wrapping_shr(count as u32);
        count
    }

    pub unsafe fn GetReal(this: *const Self) -> *mut Node { Node::InputAt((*this).parent_, (*this).real_index_) }

    pub unsafe fn IsReal(this: *const Self) -> bool {
        (*this).bit_mask_ == SparseInputMask::kDenseBitMask || ((*this).bit_mask_ & SparseInputMask::kEntryMask) != 0
    }

    pub unsafe fn IsEnd(this: *const Self) -> bool {
        (*this).bit_mask_ == SparseInputMask::kEndMarker
            || ((*this).bit_mask_ == SparseInputMask::kDenseBitMask
                && (*this).real_index_ >= Node::InputCount((*this).parent_))
    }
}

impl SparseInputMask {
    pub unsafe fn CountReal(this: *const Self) -> i32 {
        CountPopulation_u32((*this).bit_mask_).wrapping_sub(CountPopulation_u32(Self::kEndMarker)) as i32
    }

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
        let mut mask: u32 = (*p).mask();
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

pub unsafe fn RegionObservabilityOf(op: *const Operator) -> RegionObservability { *OpParameter_RegionObservability(op) }

pub unsafe fn TypeGuardTypeOf(op: *const Operator) -> Type { *OpParameter_Type(op) }

pub unsafe fn op_shl_ZoneVector_MachineType_ptr(
    os: *mut ostream,
    types: *const ZoneVector_MachineType,
) -> *mut ostream {
    // Print all the MachineTypes, separated by commas.
    let mut first: bool = true;
    let range_1: *const ZoneVector_MachineType = types;
    for elem in rt::values(ZoneVector_MachineType::begin(range_1), ZoneVector_MachineType::end(range_1)) {
        if !first {
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
        }
        first = false;
        crate::src::codegen::machine_type::op_shl(os, elem);
    }
    os
}

pub unsafe fn OsrValueIndexOf(op: *const Operator) -> i32 { *OpParameter_i32(op) }

pub unsafe fn SparseInputMaskOf(op: *const Operator) -> SparseInputMask {
    if Operator::opcode(op) as i32 == IrOpcode::kTypedStateValues as i32 {
        return (*OpParameter_TypedStateValueInfo(op)).sparse_input_mask();
    }
    *OpParameter_SparseInputMask(op)
}

pub unsafe fn MachineTypesOf(op: *const Operator) -> *const ZoneVector_MachineType {
    if Operator::opcode(op) as i32 == IrOpcode::kTypedStateValues as i32 {
        return (*OpParameter_TypedStateValueInfo(op)).machine_types();
    }
    (*OpParameter_TypedObjectStateInfo(op)).machine_types()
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

pub unsafe fn IfValueParametersOf(op: *const Operator) -> *const IfValueParameters { OpParameter_IfValueParameters(op) }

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
        &if (*SLVerifierHintParameters::override_output_type(p)).to_bool() {
            crate::src::compiler::turbofan_types::hash_value(*__Cr_optional_Type_d4014::op_deref_const(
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
    let t: *const __Cr_optional_Type_d4014 = SLVerifierHintParameters::override_output_type(p);
    if (*t).to_bool() {
        op_shl_char_traits_i8_i8_ptr(out, c", ".as_ptr());
        Type::PrintTo(__Cr_optional_Type_d4014::op_arrow_const(t), out);
    } else {
        op_shl_char_traits_i8_i8_ptr(out, c", nullopt".as_ptr());
    }
    out
}

pub unsafe fn SLVerifierHintParametersOf(op: *const Operator) -> *const SLVerifierHintParameters {
    OpParameter_SLVerifierHintParameters(op)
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
    OpParameter_ExitMachineGraphParameters(op)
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
                Operator1_LoadTrustedPointerParameters::Equals(p0 as *const Operator1_LoadTrustedPointerParameters, p1)
            },
            HashCode: |p0| unsafe {
                Operator1_LoadTrustedPointerParameters::HashCode(p0 as *const Operator1_LoadTrustedPointerParameters)
            },
            PrintToImpl: |p0, p1, p2| unsafe {
                Operator1_LoadTrustedPointerParameters::PrintToImpl(
                    p0 as *const Operator1_LoadTrustedPointerParameters,
                    p1,
                    p2,
                )
            },
            PrintParameter: |p0, p1, p2| unsafe {
                Operator1_LoadTrustedPointerParameters::PrintParameter(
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
        Operator1_LoadTrustedPointerParameters::dtor(this as *mut Operator1_LoadTrustedPointerParameters);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, offset: i32, tag: TrustedPointerTagRange) {
        Operator1_LoadTrustedPointerParameters::ctor(
            this as *mut Operator1_LoadTrustedPointerParameters,
            IrOpcode::kLoadTrustedPointer as u16,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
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
    pub unsafe fn LoadTrustedPointer(
        this: *mut Self,
        mut offset: i32,
        mut tag: TrustedPointerTagRange,
    ) -> *const Operator {
        &raw const (*Zone::New_8929((*this).zone_, &raw mut offset, &raw mut tag)).base.base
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
    pub kEnd1Operator: CommonOperatorGlobalCache_EndOperator_1,
    pub kEnd2Operator: CommonOperatorGlobalCache_EndOperator_2,
    pub kEnd3Operator: CommonOperatorGlobalCache_EndOperator_3,
    pub kEnd4Operator: CommonOperatorGlobalCache_EndOperator_4,
    pub kEnd5Operator: CommonOperatorGlobalCache_EndOperator_5,
    pub kEnd6Operator: CommonOperatorGlobalCache_EndOperator_6,
    pub kEnd7Operator: CommonOperatorGlobalCache_EndOperator_7,
    pub kEnd8Operator: CommonOperatorGlobalCache_EndOperator_8,
    pub kReturn1Operator: CommonOperatorGlobalCache_ReturnOperator_1,
    pub kReturn2Operator: CommonOperatorGlobalCache_ReturnOperator_2,
    pub kReturn3Operator: CommonOperatorGlobalCache_ReturnOperator_3,
    pub kReturn4Operator: CommonOperatorGlobalCache_ReturnOperator_4,
    pub kBranchJSNoneOperator: CommonOperatorGlobalCache_BranchOperator_0_0,
    pub kBranchJSTrueOperator: CommonOperatorGlobalCache_BranchOperator_0_1,
    pub kBranchJSFalseOperator: CommonOperatorGlobalCache_BranchOperator_0_2,
    pub kBranchMachineNoneOperator: CommonOperatorGlobalCache_BranchOperator_1_0,
    pub kBranchMachineTrueOperator: CommonOperatorGlobalCache_BranchOperator_1_1,
    pub kBranchMachineFalseOperator: CommonOperatorGlobalCache_BranchOperator_1_2,
    pub kBranchUnspecifiedNoneOperator: CommonOperatorGlobalCache_BranchOperator_2_0,
    pub kBranchUnspecifiedTrueOperator: CommonOperatorGlobalCache_BranchOperator_2_1,
    pub kBranchUnspecifiedFalseOperator: CommonOperatorGlobalCache_BranchOperator_2_2,
    pub kEffectPhi1Operator: CommonOperatorGlobalCache_EffectPhiOperator_1,
    pub kEffectPhi2Operator: CommonOperatorGlobalCache_EffectPhiOperator_2,
    pub kEffectPhi3Operator: CommonOperatorGlobalCache_EffectPhiOperator_3,
    pub kEffectPhi4Operator: CommonOperatorGlobalCache_EffectPhiOperator_4,
    pub kEffectPhi5Operator: CommonOperatorGlobalCache_EffectPhiOperator_5,
    pub kEffectPhi6Operator: CommonOperatorGlobalCache_EffectPhiOperator_6,
    pub kBeginRegionObservableOperator: CommonOperatorGlobalCache_BeginRegionOperator_0,
    pub kBeginRegionNotObservableOperator: CommonOperatorGlobalCache_BeginRegionOperator_1,
    pub kLoop1Operator: CommonOperatorGlobalCache_LoopOperator_1,
    pub kLoop2Operator: CommonOperatorGlobalCache_LoopOperator_2,
    pub kMerge1Operator: CommonOperatorGlobalCache_MergeOperator_1,
    pub kMerge2Operator: CommonOperatorGlobalCache_MergeOperator_2,
    pub kMerge3Operator: CommonOperatorGlobalCache_MergeOperator_3,
    pub kMerge4Operator: CommonOperatorGlobalCache_MergeOperator_4,
    pub kMerge5Operator: CommonOperatorGlobalCache_MergeOperator_5,
    pub kMerge6Operator: CommonOperatorGlobalCache_MergeOperator_6,
    pub kMerge7Operator: CommonOperatorGlobalCache_MergeOperator_7,
    pub kMerge8Operator: CommonOperatorGlobalCache_MergeOperator_8,
    pub kLoopExitValuekTaggedOperator: CommonOperatorGlobalCache_LoopExitValueOperator_9,
    pub kDeoptimizeMinusZeroOperator: CommonOperatorGlobalCache_DeoptimizeOperator_29,
    pub kDeoptimizeWrongMapOperator: CommonOperatorGlobalCache_DeoptimizeOperator_64,
    pub kDeoptimizeInsufficientTypeFeedbackForGenericKeyedAccessOperator:
        CommonOperatorGlobalCache_DeoptimizeOperator_19,
    pub kDeoptimizeInsufficientTypeFeedbackForGenericNamedAccessOperator:
        CommonOperatorGlobalCache_DeoptimizeOperator_20,
    pub kDeoptimizeIfDivisionByZeroOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator_7,
    pub kDeoptimizeIfHoleOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator_9,
    pub kDeoptimizeIfMinusZeroOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator_29,
    pub kDeoptimizeIfOverflowOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator_51,
    pub kDeoptimizeIfSmiOperator: CommonOperatorGlobalCache_DeoptimizeIfOperator_53,
    pub kDeoptimizeUnlessLostPrecisionOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27,
    pub kDeoptimizeUnlessLostPrecisionOrNaNOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28,
    pub kDeoptimizeUnlessNotAHeapNumberOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33,
    pub kDeoptimizeUnlessNotANumberOrOddballOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39,
    pub kDeoptimizeUnlessNotASmiOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40,
    pub kDeoptimizeUnlessOutOfBoundsOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0,
    pub kDeoptimizeUnlessWrongInstanceTypeOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63,
    pub kDeoptimizeUnlessWrongMapOperator: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64,
    pub kTrapIfTrapDivUnrepresentableOperatorWithFrameState: CommonOperatorGlobalCache_TrapIfOperator_1525_1,
    pub kTrapIfTrapFloatUnrepresentableOperatorWithFrameState: CommonOperatorGlobalCache_TrapIfOperator_1527_1,
    pub kTrapIfTrapDivUnrepresentableOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapIfOperator_1525_0,
    pub kTrapIfTrapFloatUnrepresentableOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapIfOperator_1527_0,
    pub kTrapUnlessTrapUnreachableOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1520_1,
    pub kTrapUnlessTrapMemOutOfBoundsOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1522_1,
    pub kTrapUnlessTrapDivByZeroOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1524_1,
    pub kTrapUnlessTrapDivUnrepresentableOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1525_1,
    pub kTrapUnlessTrapRemByZeroOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1526_1,
    pub kTrapUnlessTrapFloatUnrepresentableOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1527_1,
    pub kTrapUnlessTrapTableOutOfBoundsOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1532_1,
    pub kTrapUnlessTrapNullFuncOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1529_1,
    pub kTrapUnlessTrapFuncSigMismatchOperatorWithFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1528_1,
    pub kTrapUnlessTrapUnreachableOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1520_0,
    pub kTrapUnlessTrapMemOutOfBoundsOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1522_0,
    pub kTrapUnlessTrapDivByZeroOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1524_0,
    pub kTrapUnlessTrapDivUnrepresentableOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1525_0,
    pub kTrapUnlessTrapRemByZeroOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1526_0,
    pub kTrapUnlessTrapFloatUnrepresentableOperatorWithoutFrameState:
        CommonOperatorGlobalCache_TrapUnlessOperator_1527_0,
    pub kTrapUnlessTrapTableOutOfBoundsOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1532_0,
    pub kTrapUnlessTrapNullFuncOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1529_0,
    pub kTrapUnlessTrapFuncSigMismatchOperatorWithoutFrameState: CommonOperatorGlobalCache_TrapUnlessOperator_1528_0,
    pub kPhikTagged1Operator: CommonOperatorGlobalCache_PhiOperator_9_1,
    pub kPhikTagged2Operator: CommonOperatorGlobalCache_PhiOperator_9_2,
    pub kPhikTagged3Operator: CommonOperatorGlobalCache_PhiOperator_9_3,
    pub kPhikTagged4Operator: CommonOperatorGlobalCache_PhiOperator_9_4,
    pub kPhikTagged5Operator: CommonOperatorGlobalCache_PhiOperator_9_5,
    pub kPhikTagged6Operator: CommonOperatorGlobalCache_PhiOperator_9_6,
    pub kPhikBit2Operator: CommonOperatorGlobalCache_PhiOperator_1_2,
    pub kPhikFloat642Operator: CommonOperatorGlobalCache_PhiOperator_18_2,
    pub kPhikWord322Operator: CommonOperatorGlobalCache_PhiOperator_4_2,
    pub kInductionVariablePhi4Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator_4,
    pub kInductionVariablePhi5Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator_5,
    pub kInductionVariablePhi6Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator_6,
    pub kInductionVariablePhi7Operator: CommonOperatorGlobalCache_InductionVariablePhiOperator_7,
    pub kParameter0Operator: CommonOperatorGlobalCache_ParameterOperator_0,
    pub kParameter1Operator: CommonOperatorGlobalCache_ParameterOperator_1,
    pub kParameter2Operator: CommonOperatorGlobalCache_ParameterOperator_2,
    pub kParameter3Operator: CommonOperatorGlobalCache_ParameterOperator_3,
    pub kParameter4Operator: CommonOperatorGlobalCache_ParameterOperator_4,
    pub kParameter5Operator: CommonOperatorGlobalCache_ParameterOperator_5,
    pub kParameter6Operator: CommonOperatorGlobalCache_ParameterOperator_6,
    pub kProjection0Operator: CommonOperatorGlobalCache_ProjectionOperator_0,
    pub kProjection1Operator: CommonOperatorGlobalCache_ProjectionOperator_1,
    pub kStateValues0Operator: CommonOperatorGlobalCache_StateValuesOperator_0,
    pub kStateValues1Operator: CommonOperatorGlobalCache_StateValuesOperator_1,
    pub kStateValues2Operator: CommonOperatorGlobalCache_StateValuesOperator_2,
    pub kStateValues3Operator: CommonOperatorGlobalCache_StateValuesOperator_3,
    pub kStateValues4Operator: CommonOperatorGlobalCache_StateValuesOperator_4,
    pub kStateValues5Operator: CommonOperatorGlobalCache_StateValuesOperator_5,
    pub kStateValues6Operator: CommonOperatorGlobalCache_StateValuesOperator_6,
    pub kStateValues7Operator: CommonOperatorGlobalCache_StateValuesOperator_7,
    pub kStateValues8Operator: CommonOperatorGlobalCache_StateValuesOperator_8,
    pub kStateValues10Operator: CommonOperatorGlobalCache_StateValuesOperator_10,
    pub kStateValues11Operator: CommonOperatorGlobalCache_StateValuesOperator_11,
    pub kStateValues12Operator: CommonOperatorGlobalCache_StateValuesOperator_12,
    pub kStateValues13Operator: CommonOperatorGlobalCache_StateValuesOperator_13,
    pub kStateValues14Operator: CommonOperatorGlobalCache_StateValuesOperator_14,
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
        CommonOperatorGlobalCache_EndOperator_1::ctor(&raw mut (*this).kEnd1Operator);
        CommonOperatorGlobalCache_EndOperator_2::ctor(&raw mut (*this).kEnd2Operator);
        CommonOperatorGlobalCache_EndOperator_3::ctor(&raw mut (*this).kEnd3Operator);
        CommonOperatorGlobalCache_EndOperator_4::ctor(&raw mut (*this).kEnd4Operator);
        CommonOperatorGlobalCache_EndOperator_5::ctor(&raw mut (*this).kEnd5Operator);
        CommonOperatorGlobalCache_EndOperator_6::ctor(&raw mut (*this).kEnd6Operator);
        CommonOperatorGlobalCache_EndOperator_7::ctor(&raw mut (*this).kEnd7Operator);
        CommonOperatorGlobalCache_EndOperator_8::ctor(&raw mut (*this).kEnd8Operator);
        CommonOperatorGlobalCache_ReturnOperator_1::ctor(&raw mut (*this).kReturn1Operator);
        CommonOperatorGlobalCache_ReturnOperator_2::ctor(&raw mut (*this).kReturn2Operator);
        CommonOperatorGlobalCache_ReturnOperator_3::ctor(&raw mut (*this).kReturn3Operator);
        CommonOperatorGlobalCache_ReturnOperator_4::ctor(&raw mut (*this).kReturn4Operator);
        CommonOperatorGlobalCache_BranchOperator_0_0::ctor(&raw mut (*this).kBranchJSNoneOperator);
        CommonOperatorGlobalCache_BranchOperator_0_1::ctor(&raw mut (*this).kBranchJSTrueOperator);
        CommonOperatorGlobalCache_BranchOperator_0_2::ctor(&raw mut (*this).kBranchJSFalseOperator);
        CommonOperatorGlobalCache_BranchOperator_1_0::ctor(&raw mut (*this).kBranchMachineNoneOperator);
        CommonOperatorGlobalCache_BranchOperator_1_1::ctor(&raw mut (*this).kBranchMachineTrueOperator);
        CommonOperatorGlobalCache_BranchOperator_1_2::ctor(&raw mut (*this).kBranchMachineFalseOperator);
        CommonOperatorGlobalCache_BranchOperator_2_0::ctor(&raw mut (*this).kBranchUnspecifiedNoneOperator);
        CommonOperatorGlobalCache_BranchOperator_2_1::ctor(&raw mut (*this).kBranchUnspecifiedTrueOperator);
        CommonOperatorGlobalCache_BranchOperator_2_2::ctor(&raw mut (*this).kBranchUnspecifiedFalseOperator);
        CommonOperatorGlobalCache_EffectPhiOperator_1::ctor(&raw mut (*this).kEffectPhi1Operator);
        CommonOperatorGlobalCache_EffectPhiOperator_2::ctor(&raw mut (*this).kEffectPhi2Operator);
        CommonOperatorGlobalCache_EffectPhiOperator_3::ctor(&raw mut (*this).kEffectPhi3Operator);
        CommonOperatorGlobalCache_EffectPhiOperator_4::ctor(&raw mut (*this).kEffectPhi4Operator);
        CommonOperatorGlobalCache_EffectPhiOperator_5::ctor(&raw mut (*this).kEffectPhi5Operator);
        CommonOperatorGlobalCache_EffectPhiOperator_6::ctor(&raw mut (*this).kEffectPhi6Operator);
        CommonOperatorGlobalCache_BeginRegionOperator_0::ctor(&raw mut (*this).kBeginRegionObservableOperator);
        CommonOperatorGlobalCache_BeginRegionOperator_1::ctor(&raw mut (*this).kBeginRegionNotObservableOperator);
        CommonOperatorGlobalCache_LoopOperator_1::ctor(&raw mut (*this).kLoop1Operator);
        CommonOperatorGlobalCache_LoopOperator_2::ctor(&raw mut (*this).kLoop2Operator);
        CommonOperatorGlobalCache_MergeOperator_1::ctor(&raw mut (*this).kMerge1Operator);
        CommonOperatorGlobalCache_MergeOperator_2::ctor(&raw mut (*this).kMerge2Operator);
        CommonOperatorGlobalCache_MergeOperator_3::ctor(&raw mut (*this).kMerge3Operator);
        CommonOperatorGlobalCache_MergeOperator_4::ctor(&raw mut (*this).kMerge4Operator);
        CommonOperatorGlobalCache_MergeOperator_5::ctor(&raw mut (*this).kMerge5Operator);
        CommonOperatorGlobalCache_MergeOperator_6::ctor(&raw mut (*this).kMerge6Operator);
        CommonOperatorGlobalCache_MergeOperator_7::ctor(&raw mut (*this).kMerge7Operator);
        CommonOperatorGlobalCache_MergeOperator_8::ctor(&raw mut (*this).kMerge8Operator);
        CommonOperatorGlobalCache_LoopExitValueOperator_9::ctor(&raw mut (*this).kLoopExitValuekTaggedOperator);
        CommonOperatorGlobalCache_DeoptimizeOperator_29::ctor(&raw mut (*this).kDeoptimizeMinusZeroOperator);
        CommonOperatorGlobalCache_DeoptimizeOperator_64::ctor(&raw mut (*this).kDeoptimizeWrongMapOperator);
        CommonOperatorGlobalCache_DeoptimizeOperator_19::ctor(
            &raw mut (*this).kDeoptimizeInsufficientTypeFeedbackForGenericKeyedAccessOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeOperator_20::ctor(
            &raw mut (*this).kDeoptimizeInsufficientTypeFeedbackForGenericNamedAccessOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeIfOperator_7::ctor(&raw mut (*this).kDeoptimizeIfDivisionByZeroOperator);
        CommonOperatorGlobalCache_DeoptimizeIfOperator_9::ctor(&raw mut (*this).kDeoptimizeIfHoleOperator);
        CommonOperatorGlobalCache_DeoptimizeIfOperator_29::ctor(&raw mut (*this).kDeoptimizeIfMinusZeroOperator);
        CommonOperatorGlobalCache_DeoptimizeIfOperator_51::ctor(&raw mut (*this).kDeoptimizeIfOverflowOperator);
        CommonOperatorGlobalCache_DeoptimizeIfOperator_53::ctor(&raw mut (*this).kDeoptimizeIfSmiOperator);
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27::ctor(
            &raw mut (*this).kDeoptimizeUnlessLostPrecisionOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28::ctor(
            &raw mut (*this).kDeoptimizeUnlessLostPrecisionOrNaNOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33::ctor(
            &raw mut (*this).kDeoptimizeUnlessNotAHeapNumberOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39::ctor(
            &raw mut (*this).kDeoptimizeUnlessNotANumberOrOddballOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40::ctor(&raw mut (*this).kDeoptimizeUnlessNotASmiOperator);
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0::ctor(
            &raw mut (*this).kDeoptimizeUnlessOutOfBoundsOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63::ctor(
            &raw mut (*this).kDeoptimizeUnlessWrongInstanceTypeOperator,
        );
        CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64::ctor(&raw mut (*this).kDeoptimizeUnlessWrongMapOperator);
        CommonOperatorGlobalCache_TrapIfOperator_1525_1::ctor(
            &raw mut (*this).kTrapIfTrapDivUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapIfOperator_1527_1::ctor(
            &raw mut (*this).kTrapIfTrapFloatUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapIfOperator_1525_0::ctor(
            &raw mut (*this).kTrapIfTrapDivUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapIfOperator_1527_0::ctor(
            &raw mut (*this).kTrapIfTrapFloatUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1520_1::ctor(
            &raw mut (*this).kTrapUnlessTrapUnreachableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1522_1::ctor(
            &raw mut (*this).kTrapUnlessTrapMemOutOfBoundsOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1524_1::ctor(
            &raw mut (*this).kTrapUnlessTrapDivByZeroOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1525_1::ctor(
            &raw mut (*this).kTrapUnlessTrapDivUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1526_1::ctor(
            &raw mut (*this).kTrapUnlessTrapRemByZeroOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1527_1::ctor(
            &raw mut (*this).kTrapUnlessTrapFloatUnrepresentableOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1532_1::ctor(
            &raw mut (*this).kTrapUnlessTrapTableOutOfBoundsOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1529_1::ctor(
            &raw mut (*this).kTrapUnlessTrapNullFuncOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1528_1::ctor(
            &raw mut (*this).kTrapUnlessTrapFuncSigMismatchOperatorWithFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1520_0::ctor(
            &raw mut (*this).kTrapUnlessTrapUnreachableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1522_0::ctor(
            &raw mut (*this).kTrapUnlessTrapMemOutOfBoundsOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1524_0::ctor(
            &raw mut (*this).kTrapUnlessTrapDivByZeroOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1525_0::ctor(
            &raw mut (*this).kTrapUnlessTrapDivUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1526_0::ctor(
            &raw mut (*this).kTrapUnlessTrapRemByZeroOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1527_0::ctor(
            &raw mut (*this).kTrapUnlessTrapFloatUnrepresentableOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1532_0::ctor(
            &raw mut (*this).kTrapUnlessTrapTableOutOfBoundsOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1529_0::ctor(
            &raw mut (*this).kTrapUnlessTrapNullFuncOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_TrapUnlessOperator_1528_0::ctor(
            &raw mut (*this).kTrapUnlessTrapFuncSigMismatchOperatorWithoutFrameState,
        );
        CommonOperatorGlobalCache_PhiOperator_9_1::ctor(&raw mut (*this).kPhikTagged1Operator);
        CommonOperatorGlobalCache_PhiOperator_9_2::ctor(&raw mut (*this).kPhikTagged2Operator);
        CommonOperatorGlobalCache_PhiOperator_9_3::ctor(&raw mut (*this).kPhikTagged3Operator);
        CommonOperatorGlobalCache_PhiOperator_9_4::ctor(&raw mut (*this).kPhikTagged4Operator);
        CommonOperatorGlobalCache_PhiOperator_9_5::ctor(&raw mut (*this).kPhikTagged5Operator);
        CommonOperatorGlobalCache_PhiOperator_9_6::ctor(&raw mut (*this).kPhikTagged6Operator);
        CommonOperatorGlobalCache_PhiOperator_1_2::ctor(&raw mut (*this).kPhikBit2Operator);
        CommonOperatorGlobalCache_PhiOperator_18_2::ctor(&raw mut (*this).kPhikFloat642Operator);
        CommonOperatorGlobalCache_PhiOperator_4_2::ctor(&raw mut (*this).kPhikWord322Operator);
        CommonOperatorGlobalCache_InductionVariablePhiOperator_4::ctor(&raw mut (*this).kInductionVariablePhi4Operator);
        CommonOperatorGlobalCache_InductionVariablePhiOperator_5::ctor(&raw mut (*this).kInductionVariablePhi5Operator);
        CommonOperatorGlobalCache_InductionVariablePhiOperator_6::ctor(&raw mut (*this).kInductionVariablePhi6Operator);
        CommonOperatorGlobalCache_InductionVariablePhiOperator_7::ctor(&raw mut (*this).kInductionVariablePhi7Operator);
        CommonOperatorGlobalCache_ParameterOperator_0::ctor(&raw mut (*this).kParameter0Operator);
        CommonOperatorGlobalCache_ParameterOperator_1::ctor(&raw mut (*this).kParameter1Operator);
        CommonOperatorGlobalCache_ParameterOperator_2::ctor(&raw mut (*this).kParameter2Operator);
        CommonOperatorGlobalCache_ParameterOperator_3::ctor(&raw mut (*this).kParameter3Operator);
        CommonOperatorGlobalCache_ParameterOperator_4::ctor(&raw mut (*this).kParameter4Operator);
        CommonOperatorGlobalCache_ParameterOperator_5::ctor(&raw mut (*this).kParameter5Operator);
        CommonOperatorGlobalCache_ParameterOperator_6::ctor(&raw mut (*this).kParameter6Operator);
        CommonOperatorGlobalCache_ProjectionOperator_0::ctor(&raw mut (*this).kProjection0Operator);
        CommonOperatorGlobalCache_ProjectionOperator_1::ctor(&raw mut (*this).kProjection1Operator);
        CommonOperatorGlobalCache_StateValuesOperator_0::ctor(&raw mut (*this).kStateValues0Operator);
        CommonOperatorGlobalCache_StateValuesOperator_1::ctor(&raw mut (*this).kStateValues1Operator);
        CommonOperatorGlobalCache_StateValuesOperator_2::ctor(&raw mut (*this).kStateValues2Operator);
        CommonOperatorGlobalCache_StateValuesOperator_3::ctor(&raw mut (*this).kStateValues3Operator);
        CommonOperatorGlobalCache_StateValuesOperator_4::ctor(&raw mut (*this).kStateValues4Operator);
        CommonOperatorGlobalCache_StateValuesOperator_5::ctor(&raw mut (*this).kStateValues5Operator);
        CommonOperatorGlobalCache_StateValuesOperator_6::ctor(&raw mut (*this).kStateValues6Operator);
        CommonOperatorGlobalCache_StateValuesOperator_7::ctor(&raw mut (*this).kStateValues7Operator);
        CommonOperatorGlobalCache_StateValuesOperator_8::ctor(&raw mut (*this).kStateValues8Operator);
        CommonOperatorGlobalCache_StateValuesOperator_10::ctor(&raw mut (*this).kStateValues10Operator);
        CommonOperatorGlobalCache_StateValuesOperator_11::ctor(&raw mut (*this).kStateValues11Operator);
        CommonOperatorGlobalCache_StateValuesOperator_12::ctor(&raw mut (*this).kStateValues12Operator);
        CommonOperatorGlobalCache_StateValuesOperator_13::ctor(&raw mut (*this).kStateValues13Operator);
        CommonOperatorGlobalCache_StateValuesOperator_14::ctor(&raw mut (*this).kStateValues14Operator);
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kFoldable),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kNoThrow),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kNoProperties),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kKontrol),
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
            Flags_Property_u8::new_Property(Operator::kFoldable),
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
pub struct CommonOperatorGlobalCache_EndOperator_1 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_1) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_2 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_2) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_2_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_2>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_3 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_3_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_3),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_3),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_3, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_3) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_3, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_3_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_3::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_3::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_3>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_4 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_4) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_4, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_4_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_4::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_4>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_5 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_5_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_5),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_5),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_5, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_5) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_5, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_5_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_5::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_5::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_5>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_6 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_6_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_6),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_6),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_6, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_6) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_6, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_6_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_6::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_6::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_6>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_7 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_7_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_7),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_7),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_7, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_7) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_7, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_7_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_7::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_7::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_7>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_8 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EndOperator_8_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_8),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EndOperator_8),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_8, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_8) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_EndOperator_8, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EndOperator_8_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EndOperator_8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EndOperator_8_vtable {
        destroy: CommonOperatorGlobalCache_EndOperator_8::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EndOperator_8::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EndOperator_8>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EndOperator_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

impl CommonOperatorGlobalCache_EndOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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

impl CommonOperatorGlobalCache_EndOperator_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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

impl CommonOperatorGlobalCache_EndOperator_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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

impl CommonOperatorGlobalCache_EndOperator_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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

impl CommonOperatorGlobalCache_EndOperator_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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

impl CommonOperatorGlobalCache_EndOperator_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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

impl CommonOperatorGlobalCache_EndOperator_7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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

impl CommonOperatorGlobalCache_EndOperator_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEnd as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"End".as_ptr(),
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
pub struct CommonOperatorGlobalCache_ReturnOperator_1 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ReturnOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_ReturnOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_2 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ReturnOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_2_vtable {
        destroy: CommonOperatorGlobalCache_ReturnOperator_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator_2>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_3 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_3_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_3),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_3),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_3, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_3) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_3, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ReturnOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_3_vtable {
        destroy: CommonOperatorGlobalCache_ReturnOperator_3::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator_3::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator_3>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_4 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ReturnOperator_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ReturnOperator_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_4) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ReturnOperator_4, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ReturnOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ReturnOperator_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ReturnOperator_4_vtable {
        destroy: CommonOperatorGlobalCache_ReturnOperator_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ReturnOperator_4::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ReturnOperator_4>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ReturnOperator_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

impl CommonOperatorGlobalCache_ReturnOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            c"Return".as_ptr(),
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

impl CommonOperatorGlobalCache_ReturnOperator_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            c"Return".as_ptr(),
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

impl CommonOperatorGlobalCache_ReturnOperator_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            c"Return".as_ptr(),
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

impl CommonOperatorGlobalCache_ReturnOperator_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kReturn as u16,
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            c"Return".as_ptr(),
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
pub struct CommonOperatorGlobalCache_BranchOperator_0_2 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_0_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_0_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_0_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_0_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_0_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_0_2_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_0_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_0_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_0_2>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_0_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_0_0 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_0_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_0_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_0_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_0_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_0_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_0_0_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_0_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_0_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_0_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_0_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_0_1 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_0_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_0_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_0_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_0_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_0_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_0_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_0_1_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_0_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_0_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_0_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_0_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_1_2 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_1_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_1_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_1_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_1_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_1_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_1_2_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_1_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_1_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_1_2>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_1_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_1_0 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_1_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_1_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_1_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_1_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_1_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_1_0_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_1_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_1_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_1_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_1_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_1_1 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_1_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_1_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_1_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_1_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_1_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_1_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_1_1_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_1_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_1_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_1_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_1_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_2_2 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_2_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_2_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_2_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_2_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_2_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_2_2_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_2_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_2_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_2_2>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_2_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_2_0 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_2_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_2_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_2_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_2_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_2_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_2_0_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_2_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_2_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_2_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_2_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_2_1 {
    pub base: Operator1_BranchParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BranchOperator_2_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_2_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BranchOperator_2_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BranchOperator_2_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BranchOperator_2_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BranchOperator_2_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BranchOperator_2_1_vtable {
        destroy: CommonOperatorGlobalCache_BranchOperator_2_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BranchOperator_2_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BranchOperator_2_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_BranchParameters::Equals(p0 as *const Operator1_BranchParameters, p1) },
        HashCode: |p0| unsafe { Operator1_BranchParameters::HashCode(p0 as *const Operator1_BranchParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintToImpl(p0 as *const Operator1_BranchParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_BranchParameters::PrintParameter(p0 as *const Operator1_BranchParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BranchOperator_2_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_BranchParameters::dtor(this as *mut Operator1_BranchParameters); }
}

impl CommonOperatorGlobalCache_BranchOperator_0_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(0, 2),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_0_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_0_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(0, 0),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_0_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_0_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(0, 1),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_0_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_1_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(1, 2),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_1_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_1_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(1, 0),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_1_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_1_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(1, 1),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_1_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_2_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(2, 2),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_2_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_2_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(2, 0),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_2_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BranchOperator_2_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_BranchParameters::ctor(
            this as *mut Operator1_BranchParameters,
            IrOpcode::kBranch as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Branch".as_ptr(),
            1,
            0,
            1,
            0,
            0,
            2,
            BranchParameters::new(2, 1),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BranchOperator_2_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_1 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_2 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_2_vtable {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator_2>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_3 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_3_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_3),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_3),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_3, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_3) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_3, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_3_vtable {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator_3::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator_3::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator_3>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_4 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_4) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_4, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_4_vtable {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator_4::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator_4>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_5 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_5_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_5),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_5),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_5, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_5) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_5, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_5_vtable {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator_5::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator_5::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator_5>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_6 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_EffectPhiOperator_6_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_6),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_EffectPhiOperator_6),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_6, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_6) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_EffectPhiOperator_6, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_EffectPhiOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_EffectPhiOperator_6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_EffectPhiOperator_6_vtable {
        destroy: CommonOperatorGlobalCache_EffectPhiOperator_6::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_EffectPhiOperator_6::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_EffectPhiOperator_6>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_EffectPhiOperator_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

impl CommonOperatorGlobalCache_EffectPhiOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"EffectPhi".as_ptr(),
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

impl CommonOperatorGlobalCache_EffectPhiOperator_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"EffectPhi".as_ptr(),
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

impl CommonOperatorGlobalCache_EffectPhiOperator_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"EffectPhi".as_ptr(),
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

impl CommonOperatorGlobalCache_EffectPhiOperator_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"EffectPhi".as_ptr(),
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

impl CommonOperatorGlobalCache_EffectPhiOperator_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"EffectPhi".as_ptr(),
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

impl CommonOperatorGlobalCache_EffectPhiOperator_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kEffectPhi as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"EffectPhi".as_ptr(),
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
pub struct CommonOperatorGlobalCache_BeginRegionOperator_1 {
    pub base: Operator1_RegionObservability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BeginRegionOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BeginRegionOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BeginRegionOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BeginRegionOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BeginRegionOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BeginRegionOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_BeginRegionOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BeginRegionOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BeginRegionOperator_1>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_RegionObservability::Equals(p0 as *const Operator1_RegionObservability, p1)
        },
        HashCode: |p0| unsafe { Operator1_RegionObservability::HashCode(p0 as *const Operator1_RegionObservability) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_RegionObservability::PrintToImpl(p0 as *const Operator1_RegionObservability, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_RegionObservability::PrintParameter(p0 as *const Operator1_RegionObservability, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BeginRegionOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_RegionObservability::dtor(this as *mut Operator1_RegionObservability);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BeginRegionOperator_0 {
    pub base: Operator1_RegionObservability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_BeginRegionOperator_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_BeginRegionOperator_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_BeginRegionOperator_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_BeginRegionOperator_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_BeginRegionOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_BeginRegionOperator_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_BeginRegionOperator_0_vtable {
        destroy: CommonOperatorGlobalCache_BeginRegionOperator_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_BeginRegionOperator_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_BeginRegionOperator_0>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_RegionObservability::Equals(p0 as *const Operator1_RegionObservability, p1)
        },
        HashCode: |p0| unsafe { Operator1_RegionObservability::HashCode(p0 as *const Operator1_RegionObservability) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_RegionObservability::PrintToImpl(p0 as *const Operator1_RegionObservability, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_RegionObservability::PrintParameter(p0 as *const Operator1_RegionObservability, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_BeginRegionOperator_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_RegionObservability::dtor(this as *mut Operator1_RegionObservability);
    }
}

impl CommonOperatorGlobalCache_BeginRegionOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_RegionObservability::ctor(
            this as *mut Operator1_RegionObservability,
            IrOpcode::kBeginRegion as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            0,
            1,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BeginRegionOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_BeginRegionOperator_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_RegionObservability::ctor(
            this as *mut Operator1_RegionObservability,
            IrOpcode::kBeginRegion as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"BeginRegion".as_ptr(),
            0,
            1,
            0,
            0,
            1,
            0,
            0,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_BeginRegionOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopOperator_1 {
    pub base: Operator1_FeedbackSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_LoopOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_LoopOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_1) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_LoopOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_LoopOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_LoopOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_LoopOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_LoopOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_LoopOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_FeedbackSource::Equals(p0 as *const Operator1_FeedbackSource, p1) },
        HashCode: |p0| unsafe { Operator1_FeedbackSource::HashCode(p0 as *const Operator1_FeedbackSource) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::PrintToImpl(p0 as *const Operator1_FeedbackSource, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::PrintParameter(p0 as *const Operator1_FeedbackSource, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_LoopOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_FeedbackSource::dtor(this as *mut Operator1_FeedbackSource); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopOperator_2 {
    pub base: Operator1_FeedbackSource,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_LoopOperator_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_LoopOperator_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_LoopOperator_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_2) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_LoopOperator_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_LoopOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_LoopOperator_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_LoopOperator_2_vtable {
        destroy: CommonOperatorGlobalCache_LoopOperator_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_LoopOperator_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_LoopOperator_2>());
        },
        Equals: |p0, p1| unsafe { Operator1_FeedbackSource::Equals(p0 as *const Operator1_FeedbackSource, p1) },
        HashCode: |p0| unsafe { Operator1_FeedbackSource::HashCode(p0 as *const Operator1_FeedbackSource) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::PrintToImpl(p0 as *const Operator1_FeedbackSource, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_FeedbackSource::PrintParameter(p0 as *const Operator1_FeedbackSource, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_LoopOperator_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_FeedbackSource::dtor(this as *mut Operator1_FeedbackSource); }
}

impl CommonOperatorGlobalCache_LoopOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_FeedbackSource::ctor(
            this as *mut Operator1_FeedbackSource,
            IrOpcode::kLoop as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Loop".as_ptr(),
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

impl CommonOperatorGlobalCache_LoopOperator_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_FeedbackSource::ctor(
            this as *mut Operator1_FeedbackSource,
            IrOpcode::kLoop as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Loop".as_ptr(),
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
pub struct CommonOperatorGlobalCache_MergeOperator_1 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_1) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_2 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_2) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_2_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_2>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_3 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_3_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_3),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_3),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_3, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_3) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_3, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_3_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_3::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_3::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_3>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_4 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_4) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_4, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_4_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_4::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_4>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_5 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_5_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_5),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_5),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_5, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_5) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_5, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_5_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_5::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_5::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_5>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_6 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_6_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_6),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_6),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_6, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_6) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_6, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_6_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_6::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_6::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_6>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_7 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_7_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_7),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_7),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_7, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_7) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_7, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_7_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_7::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_7::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_7>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_8 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_MergeOperator_8_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_8),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_MergeOperator_8),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_8, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_8) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_MergeOperator_8, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_MergeOperator_8_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_MergeOperator_8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_MergeOperator_8_vtable {
        destroy: CommonOperatorGlobalCache_MergeOperator_8::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_MergeOperator_8::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_MergeOperator_8>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_MergeOperator_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

impl CommonOperatorGlobalCache_MergeOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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

impl CommonOperatorGlobalCache_MergeOperator_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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

impl CommonOperatorGlobalCache_MergeOperator_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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

impl CommonOperatorGlobalCache_MergeOperator_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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

impl CommonOperatorGlobalCache_MergeOperator_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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

impl CommonOperatorGlobalCache_MergeOperator_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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

impl CommonOperatorGlobalCache_MergeOperator_7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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

impl CommonOperatorGlobalCache_MergeOperator_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kMerge as u16,
            Flags_Property_u8::new_Property(Operator::kKontrol),
            c"Merge".as_ptr(),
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
    pub base: Operator1_MachineRepresentation,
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
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_LoopExitValueOperator_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kLoopExitValue as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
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
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_19 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_19_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_19),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_19),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_19, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_19) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_19, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_19, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_19_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_19_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_19_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator_19::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator_19::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator_19>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator_19 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_20 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_20_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_20),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_20),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_20, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_20) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_20, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_20, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_20_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_20_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_20_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator_20::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator_20::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator_20>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator_20 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_29 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_29_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_29),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_29),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_29, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_29) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_29, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_29, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_29_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_29_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_29_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator_29::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator_29::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator_29>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator_29 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_64 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeOperator_64_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_64),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeOperator_64),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_64, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_64) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_64, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeOperator_64, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeOperator_64_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeOperator_64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeOperator_64_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeOperator_64::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeOperator_64::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeOperator_64>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeOperator_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

impl CommonOperatorGlobalCache_DeoptimizeOperator_19 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            1,
            DeoptimizeParameters::new(19, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_19_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeOperator_20 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            1,
            DeoptimizeParameters::new(20, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_20_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeOperator_29 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            1,
            DeoptimizeParameters::new(29, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_29_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeOperator_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimize as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"Deoptimize".as_ptr(),
            1,
            1,
            1,
            0,
            0,
            1,
            DeoptimizeParameters::new(64, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeOperator_64_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_7 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_7_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_7),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_7),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_7, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_7) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_7, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_7, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_7_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator_7::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator_7::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator_7>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_9 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_9_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_9),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_9),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_9, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_9) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_9, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_9, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_9_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_9_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_9_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator_9::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator_9::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator_9>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_29 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_29_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_29),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_29),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_29, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_29) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_29, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_29, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_29_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_29_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_29_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator_29::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator_29::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator_29>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_29 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_51 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_51_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_51),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_51),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_51, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_51) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_51, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_51, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_51_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_51_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_51_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator_51::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator_51::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator_51>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_51 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_53 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeIfOperator_53_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_53),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeIfOperator_53),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_53, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_53) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_53, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeIfOperator_53, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeIfOperator_53_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeIfOperator_53_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeIfOperator_53_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeIfOperator_53::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeIfOperator_53::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeIfOperator_53>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_53 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(7, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_7_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(9, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_9_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_29 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(29, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_29_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_51 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(51, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_51_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeIfOperator_53 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeIf".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(53, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeIfOperator_53_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64 {
    pub base: Operator1_DeoptimizeParameters,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64_vtable {
        destroy: CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64>(),
            );
        },
        Equals: |p0, p1| unsafe {
            Operator1_DeoptimizeParameters::Equals(p0 as *const Operator1_DeoptimizeParameters, p1)
        },
        HashCode: |p0| unsafe { Operator1_DeoptimizeParameters::HashCode(p0 as *const Operator1_DeoptimizeParameters) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintToImpl(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_DeoptimizeParameters::PrintParameter(p0 as *const Operator1_DeoptimizeParameters, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_DeoptimizeParameters::dtor(this as *mut Operator1_DeoptimizeParameters);
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(27, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_27_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(28, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_28_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(33, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_33_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(39, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_39_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(40, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_40_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(0, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(63, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_63_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_DeoptimizeParameters::ctor(
            this as *mut Operator1_DeoptimizeParameters,
            IrOpcode::kDeoptimizeUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            1,
            DeoptimizeParameters::new(64, FeedbackSource::new()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_DeoptimizeUnlessOperator_64_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1525_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1525_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1525_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1525_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1525_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_1525_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_1525_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapIfOperator_1525_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator_1525_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_TrapIfOperator_1525_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator_1525_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1525_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1525_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1525_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1525_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1525_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1525_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_1525_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_1525_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapIfOperator_1525_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator_1525_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_TrapIfOperator_1525_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator_1525_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1527_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1527_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1527_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1527_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1527_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_1527_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_1527_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapIfOperator_1527_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator_1527_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_TrapIfOperator_1527_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator_1527_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1527_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapIfOperator_1527_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1527_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapIfOperator_1527_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapIfOperator_1527_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapIfOperator_1527_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapIfOperator_1527_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapIfOperator_1527_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapIfOperator_1527_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapIfOperator_1527_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_TrapIfOperator_1527_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapIfOperator_1527_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

impl CommonOperatorGlobalCache_TrapIfOperator_1525_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1525_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapIfOperator_1525_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1525_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapIfOperator_1527_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapIf".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1527_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapIfOperator_1527_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapIf as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapIf".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapIfOperator_1527_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1524_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1524_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1524_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1524_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1524_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1524_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1524_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1524_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1524_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1524_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1524_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1524_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1524_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1524_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1524_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1524_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1524_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1524_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1524_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1524_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1524_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1524_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1524_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1525_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1525_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1525_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1525_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1525_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1525_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1525_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1525_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1525_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1525_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1525_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1525_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1525_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1525_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1525_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1525_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1525_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1525_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1525_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1525_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1525_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1525_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1525_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1527_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1527_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1527_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1527_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1527_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1527_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1527_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1527_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1527_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1527_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1527_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1527_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1527_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1527_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1527_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1527_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1527_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1527_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1527_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1527_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1527_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1527_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1527_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1528_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1528_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1528_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1528_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1528_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1528_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1528_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1528_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1528_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1528_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1528_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1528_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1528_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1528_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1528_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1528_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1528_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1528_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1528_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1528_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1528_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1528_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1528_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1522_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1522_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1522_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1522_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1522_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1522_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1522_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1522_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1522_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1522_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1522_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1522_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1522_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1522_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1522_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1522_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1522_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1522_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1522_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1522_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1522_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1522_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1522_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1529_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1529_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1529_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1529_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1529_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1529_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1529_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1529_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1529_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1529_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1529_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1529_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1529_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1529_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1529_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1529_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1529_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1529_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1529_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1529_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1529_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1529_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1529_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1526_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1526_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1526_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1526_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1526_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1526_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1526_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1526_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1526_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1526_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1526_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1526_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1526_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1526_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1526_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1526_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1526_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1526_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1526_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1526_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1526_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1526_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1526_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1532_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1532_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1532_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1532_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1532_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1532_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1532_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1532_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1532_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1532_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1532_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1532_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1532_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1532_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1532_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1532_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1532_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1532_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1532_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1532_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1532_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1532_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1532_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1520_0 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1520_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1520_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1520_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1520_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1520_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1520_0_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1520_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1520_0::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1520_0>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1520_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1520_1 {
    pub base: Operator1_TrapId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_TrapUnlessOperator_1520_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1520_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_TrapUnlessOperator_1520_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_TrapUnlessOperator_1520_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_TrapUnlessOperator_1520_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_TrapUnlessOperator_1520_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_TrapUnlessOperator_1520_1_vtable {
        destroy: CommonOperatorGlobalCache_TrapUnlessOperator_1520_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_TrapUnlessOperator_1520_1::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_TrapUnlessOperator_1520_1>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator1_TrapId::Equals(p0 as *const Operator1_TrapId, p1) },
        HashCode: |p0| unsafe { Operator1_TrapId::HashCode(p0 as *const Operator1_TrapId) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_TrapId::PrintToImpl(p0 as *const Operator1_TrapId, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_TrapId::PrintParameter(p0 as *const Operator1_TrapId, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_TrapUnlessOperator_1520_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_TrapId::dtor(this as *mut Operator1_TrapId); }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1524_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1524,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1524_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1524_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1524,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1524_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1525_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1525_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1525_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1525,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1525_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1527_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1527_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1527_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1527,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1527_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1528_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1528,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1528_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1528_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1528,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1528_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1522_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1522,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1522_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1522_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1522,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1522_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1529_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1529,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1529_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1529_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1529,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1529_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1526_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1526,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1526_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1526_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1526,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1526_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1532_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1532,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1532_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1532_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1532,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1532_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1520_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + false as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1520,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1520_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_TrapUnlessOperator_1520_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_TrapId::ctor(
            this as *mut Operator1_TrapId,
            IrOpcode::kTrapUnless as u16,
            op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr(),
            (1 + true as i32) as usize,
            1,
            1,
            0,
            1,
            1,
            1520,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_TrapUnlessOperator_1520_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_1_2 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_1_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_1_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_1_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_1_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_1_2) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_1_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_1_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_1_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_1_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_1_2_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_1_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_1_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_1_2>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_1_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_18_2 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_18_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_18_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_18_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_18_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_18_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_18_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_18_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_18_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_18_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_18_2_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_18_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_18_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_18_2>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_18_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_1 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_1) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_9_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_9_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_9_1_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_9_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_9_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_9_1>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_9_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_2 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_2) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_9_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_9_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_9_2_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_9_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_9_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_9_2>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_9_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_3 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_3_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_3),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_3),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_3, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_3) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_3, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_3, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_9_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_9_3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_9_3_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_9_3::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_9_3::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_9_3>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_9_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_4 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_4) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_4, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_4, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_9_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_9_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_9_4_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_9_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_9_4::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_9_4>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_9_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_5 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_5_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_5),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_5),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_5, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_5) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_5, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_5, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_9_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_9_5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_9_5_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_9_5::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_9_5::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_9_5>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_9_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_6 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_9_6_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_6),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_9_6),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_6, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_6) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_6, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_9_6, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_9_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_9_6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_9_6_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_9_6::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_9_6::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_9_6>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_9_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_4_2 {
    pub base: Operator1_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_PhiOperator_4_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_4_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_PhiOperator_4_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_4_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_4_2) -> usize,
    pub PrintToImpl: unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_4_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_PhiOperator_4_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_PhiOperator_4_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_PhiOperator_4_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_PhiOperator_4_2_vtable {
        destroy: CommonOperatorGlobalCache_PhiOperator_4_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_PhiOperator_4_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_PhiOperator_4_2>());
        },
        Equals: |p0, p1| unsafe {
            Operator1_MachineRepresentation::Equals(p0 as *const Operator1_MachineRepresentation, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_MachineRepresentation::HashCode(p0 as *const Operator1_MachineRepresentation)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintToImpl(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_MachineRepresentation::PrintParameter(p0 as *const Operator1_MachineRepresentation, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_PhiOperator_4_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_MachineRepresentation::dtor(this as *mut Operator1_MachineRepresentation);
    }
}

impl CommonOperatorGlobalCache_PhiOperator_1_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_1_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_18_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            0,
            18,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_18_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_9_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_9_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_9_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            3,
            0,
            1,
            1,
            0,
            0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_9_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            4,
            0,
            1,
            1,
            0,
            0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_9_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            5,
            0,
            1,
            1,
            0,
            0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_9_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            6,
            0,
            1,
            1,
            0,
            0,
            9,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_9_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_PhiOperator_4_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_MachineRepresentation::ctor(
            this as *mut Operator1_MachineRepresentation,
            IrOpcode::kPhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Phi".as_ptr(),
            2,
            0,
            1,
            1,
            0,
            0,
            4,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_PhiOperator_4_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_4 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_4) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_InductionVariablePhiOperator_4,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_4_vtable {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator_4::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator_4>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_5 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_5_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_5),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_5),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_5, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_5) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_InductionVariablePhiOperator_5,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_5_vtable {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator_5::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator_5::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator_5>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_6 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_6_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_6),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_6),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_6, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_6) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_InductionVariablePhiOperator_6,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_6_vtable {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator_6::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator_6::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator_6>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_7 {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_InductionVariablePhiOperator_7_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_7),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_InductionVariablePhiOperator_7),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_7, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_InductionVariablePhiOperator_7) -> usize,
    pub PrintToImpl: unsafe fn(
        *const CommonOperatorGlobalCache_InductionVariablePhiOperator_7,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static CommonOperatorGlobalCache_InductionVariablePhiOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_InductionVariablePhiOperator_7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_InductionVariablePhiOperator_7_vtable {
        destroy: CommonOperatorGlobalCache_InductionVariablePhiOperator_7::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_InductionVariablePhiOperator_7::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<CommonOperatorGlobalCache_InductionVariablePhiOperator_7>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"InductionVariablePhi".as_ptr(),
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

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"InductionVariablePhi".as_ptr(),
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

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"InductionVariablePhi".as_ptr(),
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

impl CommonOperatorGlobalCache_InductionVariablePhiOperator_7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kInductionVariablePhi as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"InductionVariablePhi".as_ptr(),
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
pub struct CommonOperatorGlobalCache_ParameterOperator_0 {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_0_vtable {
        destroy: CommonOperatorGlobalCache_ParameterOperator_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_ParameterInfo::Equals(p0 as *const Operator1_ParameterInfo, p1) },
        HashCode: |p0| unsafe { Operator1_ParameterInfo::HashCode(p0 as *const Operator1_ParameterInfo) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintToImpl(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintParameter(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ParameterInfo::dtor(this as *mut Operator1_ParameterInfo); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_1 {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_ParameterOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_ParameterInfo::Equals(p0 as *const Operator1_ParameterInfo, p1) },
        HashCode: |p0| unsafe { Operator1_ParameterInfo::HashCode(p0 as *const Operator1_ParameterInfo) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintToImpl(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintParameter(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ParameterInfo::dtor(this as *mut Operator1_ParameterInfo); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_2 {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_2_vtable {
        destroy: CommonOperatorGlobalCache_ParameterOperator_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator_2>());
        },
        Equals: |p0, p1| unsafe { Operator1_ParameterInfo::Equals(p0 as *const Operator1_ParameterInfo, p1) },
        HashCode: |p0| unsafe { Operator1_ParameterInfo::HashCode(p0 as *const Operator1_ParameterInfo) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintToImpl(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintParameter(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ParameterInfo::dtor(this as *mut Operator1_ParameterInfo); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_3 {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_3_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_3),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_3),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_3, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_3) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_3, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_3, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_3_vtable {
        destroy: CommonOperatorGlobalCache_ParameterOperator_3::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator_3::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator_3>());
        },
        Equals: |p0, p1| unsafe { Operator1_ParameterInfo::Equals(p0 as *const Operator1_ParameterInfo, p1) },
        HashCode: |p0| unsafe { Operator1_ParameterInfo::HashCode(p0 as *const Operator1_ParameterInfo) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintToImpl(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintParameter(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ParameterInfo::dtor(this as *mut Operator1_ParameterInfo); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_4 {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_4) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_4, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_4, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_4_vtable {
        destroy: CommonOperatorGlobalCache_ParameterOperator_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator_4::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator_4>());
        },
        Equals: |p0, p1| unsafe { Operator1_ParameterInfo::Equals(p0 as *const Operator1_ParameterInfo, p1) },
        HashCode: |p0| unsafe { Operator1_ParameterInfo::HashCode(p0 as *const Operator1_ParameterInfo) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintToImpl(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintParameter(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ParameterInfo::dtor(this as *mut Operator1_ParameterInfo); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_5 {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_5_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_5),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_5),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_5, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_5) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_5, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_5, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_5_vtable {
        destroy: CommonOperatorGlobalCache_ParameterOperator_5::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator_5::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator_5>());
        },
        Equals: |p0, p1| unsafe { Operator1_ParameterInfo::Equals(p0 as *const Operator1_ParameterInfo, p1) },
        HashCode: |p0| unsafe { Operator1_ParameterInfo::HashCode(p0 as *const Operator1_ParameterInfo) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintToImpl(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintParameter(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ParameterInfo::dtor(this as *mut Operator1_ParameterInfo); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_6 {
    pub base: Operator1_ParameterInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ParameterOperator_6_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_6),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ParameterOperator_6),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_6, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_6) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_6, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ParameterOperator_6, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ParameterOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ParameterOperator_6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ParameterOperator_6_vtable {
        destroy: CommonOperatorGlobalCache_ParameterOperator_6::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ParameterOperator_6::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ParameterOperator_6>());
        },
        Equals: |p0, p1| unsafe { Operator1_ParameterInfo::Equals(p0 as *const Operator1_ParameterInfo, p1) },
        HashCode: |p0| unsafe { Operator1_ParameterInfo::HashCode(p0 as *const Operator1_ParameterInfo) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintToImpl(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ParameterInfo::PrintParameter(p0 as *const Operator1_ParameterInfo, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_ParameterOperator_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ParameterInfo::dtor(this as *mut Operator1_ParameterInfo); }
}

impl CommonOperatorGlobalCache_ParameterOperator_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_ParameterInfo::ctor(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(0, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_ParameterOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_ParameterInfo::ctor(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(1, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_ParameterOperator_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_ParameterInfo::ctor(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(2, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_ParameterOperator_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_ParameterInfo::ctor(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(3, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_ParameterOperator_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_ParameterInfo::ctor(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(4, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_ParameterOperator_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_ParameterInfo::ctor(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(5, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_ParameterOperator_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_ParameterInfo::ctor(
            this as *mut Operator1_ParameterInfo,
            IrOpcode::kParameter as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Parameter".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            ParameterInfo::new(6, std::ptr::null::<i8>()),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ParameterOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ProjectionOperator_0 {
    pub base: Operator1_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ProjectionOperator_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ProjectionOperator_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ProjectionOperator_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ProjectionOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ProjectionOperator_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ProjectionOperator_0_vtable {
        destroy: CommonOperatorGlobalCache_ProjectionOperator_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ProjectionOperator_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ProjectionOperator_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_usize::Equals(p0 as *const Operator1_usize, p1) },
        HashCode: |p0| unsafe { Operator1_usize::HashCode(p0 as *const Operator1_usize) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_usize::PrintToImpl(p0 as *const Operator1_usize, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_usize::PrintParameter(p0 as *const Operator1_usize, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ProjectionOperator_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_usize::dtor(this as *mut Operator1_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ProjectionOperator_1 {
    pub base: Operator1_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_ProjectionOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_ProjectionOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_ProjectionOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_ProjectionOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_ProjectionOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_ProjectionOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_ProjectionOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_ProjectionOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_ProjectionOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_ProjectionOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_usize::Equals(p0 as *const Operator1_usize, p1) },
        HashCode: |p0| unsafe { Operator1_usize::HashCode(p0 as *const Operator1_usize) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator1_usize::PrintToImpl(p0 as *const Operator1_usize, p1, p2) },
        PrintParameter: |p0, p1, p2| unsafe { Operator1_usize::PrintParameter(p0 as *const Operator1_usize, p1, p2) },
    },
},));

impl CommonOperatorGlobalCache_ProjectionOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_usize::dtor(this as *mut Operator1_usize); }
}

impl CommonOperatorGlobalCache_ProjectionOperator_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_usize::ctor(
            this as *mut Operator1_usize,
            IrOpcode::kProjection as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            0,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ProjectionOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_ProjectionOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_usize::ctor(
            this as *mut Operator1_usize,
            IrOpcode::kProjection as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"Projection".as_ptr(),
            1,
            0,
            1,
            1,
            0,
            0,
            1,
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_ProjectionOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_0 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_0_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_0),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_0),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_0, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_0) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_0, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_0, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_0_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_0_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_0::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_0::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_0>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_10 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_10_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_10),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_10),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_10, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_10) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_10, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_10, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_10_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_10_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_10_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_10::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_10::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_10>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_11 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_11_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_11),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_11),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_11, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_11) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_11, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_11, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_11_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_11_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_11_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_11::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_11::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_11>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_11 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_12 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_12_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_12),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_12),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_12, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_12) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_12, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_12, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_12_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_12_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_12_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_12::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_12::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_12>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_12 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_13 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_13_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_13),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_13),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_13, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_13) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_13, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_13, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_13_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_13_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_13_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_13::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_13::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_13>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_13 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_14 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_14_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_14),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_14),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_14, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_14) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_14, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_14, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_14_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_14_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_14_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_14::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_14::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_14>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_14 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_1 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_1_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_1),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_1),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_1, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_1) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_1, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_1, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_1_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_1_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_1::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_1::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_1>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_2 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_2_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_2),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_2),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_2, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_2) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_2, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_2, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_2_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_2_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_2::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_2::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_2>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_3 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_3_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_3),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_3),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_3, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_3) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_3, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_3, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_3_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_3_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_3::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_3::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_3>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_4 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_4_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_4),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_4),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_4, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_4) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_4, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_4, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_4_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_4_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_4::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_4::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_4>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_5 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_5_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_5),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_5),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_5, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_5) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_5, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_5, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_5_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_5_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_5::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_5::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_5>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_6 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_6_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_6),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_6),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_6, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_6) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_6, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_6, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_6_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_6_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_6::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_6::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_6>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_7 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_7_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_7),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_7),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_7, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_7) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_7, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_7, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_7_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_7_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_7_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_7::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_7::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_7>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_8 {
    pub base: Operator1_SparseInputMask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonOperatorGlobalCache_StateValuesOperator_8_vtable {
    pub destroy: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_8),
    pub delete: unsafe fn(*mut CommonOperatorGlobalCache_StateValuesOperator_8),
    pub Equals: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_8, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_8) -> usize,
    pub PrintToImpl:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_8, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter:
        unsafe fn(*const CommonOperatorGlobalCache_StateValuesOperator_8, *mut ostream, Operator_PrintVerbosity),
}

pub static CommonOperatorGlobalCache_StateValuesOperator_8_VTABLE: rt::Const<(
    rt::VTable<CommonOperatorGlobalCache_StateValuesOperator_8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CommonOperatorGlobalCache_StateValuesOperator_8_vtable {
        destroy: CommonOperatorGlobalCache_StateValuesOperator_8::dtor,
        delete: |p0| unsafe {
            CommonOperatorGlobalCache_StateValuesOperator_8::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<CommonOperatorGlobalCache_StateValuesOperator_8>());
        },
        Equals: |p0, p1| unsafe { Operator1_SparseInputMask::Equals(p0 as *const Operator1_SparseInputMask, p1) },
        HashCode: |p0| unsafe { Operator1_SparseInputMask::HashCode(p0 as *const Operator1_SparseInputMask) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintToImpl(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_SparseInputMask::PrintParameter(p0 as *const Operator1_SparseInputMask, p1, p2)
        },
    },
},));

impl CommonOperatorGlobalCache_StateValuesOperator_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_SparseInputMask::dtor(this as *mut Operator1_SparseInputMask); }
}

impl CommonOperatorGlobalCache_StateValuesOperator_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            0,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_0_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            10,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_10_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_11 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            11,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_11_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_12 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            12,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_12_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_13 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            13,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_13_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_14 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            14,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_14_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            1,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            2,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            3,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            4,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_4_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            5,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_5_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            6,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_6_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            7,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_7_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl CommonOperatorGlobalCache_StateValuesOperator_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator1_SparseInputMask::ctor(
            this as *mut Operator1_SparseInputMask,
            IrOpcode::kStateValues as u16,
            Flags_Property_u8::new_Property(Operator::kPure),
            c"StateValues".as_ptr(),
            8,
            0,
            0,
            1,
            0,
            0,
            SparseInputMask::Dense(),
        );
        (*this).base.base.vptr =
            &raw const CommonOperatorGlobalCache_StateValuesOperator_8_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static GetCommonOperatorGlobalCache_object: rt::Global<LeakyObject_CommonOperatorGlobalCache> =
    rt::Global::zeroed();

pub static GetCommonOperatorGlobalCache_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetCommonOperatorGlobalCache() -> *mut CommonOperatorGlobalCache {
    if GetCommonOperatorGlobalCache_object_guard.begin() {
        LeakyObject_CommonOperatorGlobalCache::ctor(GetCommonOperatorGlobalCache_object.p());
        GetCommonOperatorGlobalCache_object_guard.end();
    }
    LeakyObject_CommonOperatorGlobalCache::get(GetCommonOperatorGlobalCache_object.p())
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

    pub unsafe fn End(this: *mut Self, mut control_input_count: usize) -> *const Operator {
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
        Zone::New_Operator_Value_f48d(
            Self::zone(this),
            &mut IrOpcode::kEnd,
            &mut Operator::kKontrol,
            c"End".as_ptr() as *const [i8; 4],
            &mut 0,
            &mut 0,
            &raw mut control_input_count,
            &mut 0,
            &mut 0,
            &mut 0,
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
        Zone::New_Operator_Value_b22e(
            Self::zone(this),
            &mut IrOpcode::kReturn,
            &mut Operator::kNoThrow,
            c"Return".as_ptr() as *const [i8; 7],
            &mut value_input_count.wrapping_add(1),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
        )
    }

    pub unsafe fn MajorGCForCompilerTesting(this: *mut Self) -> *const Operator {
        // We put MajorGCForCompilerTesting on both the effect and the control chain
        // so that it doesn't get hoisted out of (or pushed in) branches or move
        // before/after various loads/stores.
        Zone::New_Operator_Value_8761(
            Self::zone(this),
            &mut IrOpcode::kMajorGCForCompilerTesting,
            &mut Operator::kFoldable,
            c"MajorGCForCompilerTesting".as_ptr() as *const [i8; 26],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
        )
    }

    pub unsafe fn StaticAssert(this: *mut Self, mut source: *const i8) -> *const Operator {
        Zone::New_6724(
            Self::zone(this),
            &mut IrOpcode::kStaticAssert,
            &mut Operator::kFoldable,
            c"StaticAssert".as_ptr() as *const [i8; 13],
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &raw mut source,
        ) as *const Operator
    }

    pub unsafe fn SLVerifierHint(
        this: *mut Self,
        semantics: *const Operator,
        override_output_type: *const __Cr_optional_Type_d4014,
    ) -> *const Operator {
        Zone::New_e5dd(
            Self::zone(this),
            &mut IrOpcode::kSLVerifierHint,
            &mut Operator::kNoProperties,
            c"SLVerifierHint".as_ptr() as *const [i8; 15],
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut SLVerifierHintParameters::new(semantics, *override_output_type),
        ) as *const Operator
    }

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
        let mut parameter = DeoptimizeParameters::new(reason, *feedback);
        Zone::New_7d46(
            Self::zone(this),
            &mut IrOpcode::kDeoptimize,
            &mut op_or(Operator::kFoldable, Operator::kNoThrow),
            c"Deoptimize".as_ptr() as *const [i8; 11],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &raw mut parameter,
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
        let mut parameter = DeoptimizeParameters::new(reason, *feedback);
        Zone::New_db6a(
            Self::zone(this),
            &mut IrOpcode::kDeoptimizeIf,
            &mut op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeIf".as_ptr() as *const [i8; 13],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &raw mut parameter,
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
        let mut parameter = DeoptimizeParameters::new(reason, *feedback);
        Zone::New_2e7c(
            Self::zone(this),
            &mut IrOpcode::kDeoptimizeUnless,
            &mut op_or(Operator::kFoldable, Operator::kNoThrow),
            c"DeoptimizeUnless".as_ptr() as *const [i8; 17],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &raw mut parameter,
        ) as *const Operator
    }

    pub unsafe fn Assert(
        this: *mut Self,
        semantics: BranchSemantics,
        condition_string: *const i8,
        file: *const i8,
        line: i32,
    ) -> *const Operator {
        let mut parameter = AssertParameters::new(semantics, condition_string, file, line);
        Zone::New_1462(
            Self::zone(this),
            &mut IrOpcode::kAssert,
            &mut op_or(Operator::kFoldable, Operator::kNoThrow),
            c"Assert".as_ptr() as *const [i8; 7],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 0,
            &raw mut parameter,
        ) as *const Operator
    }

    pub unsafe fn TrapIf(this: *mut Self, mut trap_id: TrapId, has_frame_state: bool) -> *const Operator {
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
        Zone::New_Operator1_TrapId_b63e(
            Self::zone(this),
            &mut IrOpcode::kTrapIf,
            &mut op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapIf".as_ptr() as *const [i8; 7],
            &mut 1i32.wrapping_add(has_frame_state as i32),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &raw mut trap_id,
        ) as *const Operator
    }

    pub unsafe fn TrapUnless(this: *mut Self, mut trap_id: TrapId, has_frame_state: bool) -> *const Operator {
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
        Zone::New_Operator1_TrapId_adcb(
            Self::zone(this),
            &mut IrOpcode::kTrapUnless,
            &mut op_or(Operator::kFoldable, Operator::kNoThrow),
            c"TrapUnless".as_ptr() as *const [i8; 11],
            &mut 1i32.wrapping_add(has_frame_state as i32),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &raw mut trap_id,
        ) as *const Operator
    }

    pub unsafe fn Switch(this: *mut Self, mut control_output_count: usize) -> *const Operator {
        Zone::New_Operator_Value_dfd4(
            Self::zone(this),
            &mut IrOpcode::kSwitch,
            &mut Operator::kKontrol,
            c"Switch".as_ptr() as *const [i8; 7],
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut control_output_count,
        )
    }

    pub unsafe fn IfValue(this: *mut Self, index: i32, comparison_order: i32, hint: BranchHint) -> *const Operator {
        Zone::New_53d4(
            Self::zone(this),
            &mut IrOpcode::kIfValue,
            &mut Operator::kKontrol,
            c"IfValue".as_ptr() as *const [i8; 8],
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut IfValueParameters::new(index, comparison_order, hint),
        ) as *const Operator
    }

    pub unsafe fn IfDefault(this: *mut Self, mut hint: BranchHint) -> *const Operator {
        Zone::New_ba58(
            Self::zone(this),
            &mut IrOpcode::kIfDefault,
            &mut Operator::kKontrol,
            c"IfDefault".as_ptr() as *const [i8; 10],
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &raw mut hint,
        ) as *const Operator
    }

    pub unsafe fn Start(this: *mut Self, mut value_output_count: i32) -> *const Operator {
        Zone::New_Operator_Value_71dc(
            Self::zone(this),
            &mut IrOpcode::kStart,
            &mut op_or(Operator::kFoldable, Operator::kNoThrow),
            c"Start".as_ptr() as *const [i8; 6],
            &mut 0,
            &mut 0,
            &mut 0,
            &raw mut value_output_count,
            &mut 1,
            &mut 1,
        )
    }

    pub unsafe fn Loop(
        this: *mut Self,
        mut control_input_count: i32,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        if !(*feedback).IsValid() {
            match control_input_count {
                1 => return &raw const (*(*this).cache_).kLoop1Operator.base.base,
                2 => return &raw const (*(*this).cache_).kLoop2Operator.base.base,
                _ => {}
            }
        }
        // Uncached.
        Zone::New_4d3f(
            Self::zone(this),
            &mut IrOpcode::kLoop,
            &mut Operator::kKontrol,
            c"Loop".as_ptr() as *const [i8; 5],
            &mut 0,
            &mut 0,
            &raw mut control_input_count,
            &mut 0,
            &mut 0,
            &mut 1,
            feedback,
        ) as *const Operator
    }

    pub unsafe fn Merge(this: *mut Self, mut control_input_count: i32) -> *const Operator {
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
        Zone::New_Operator_Value_54e6(
            Self::zone(this),
            &mut IrOpcode::kMerge,
            &mut Operator::kKontrol,
            c"Merge".as_ptr() as *const [i8; 6],
            &mut 0,
            &mut 0,
            &raw mut control_input_count,
            &mut 0,
            &mut 0,
            &mut 1,
        )
    }

    pub unsafe fn LoopExitValue(this: *mut Self, mut rep: MachineRepresentation) -> *const Operator {
        match rep {
            machine_representation::kTagged => &raw const (*(*this).cache_).kLoopExitValuekTaggedOperator.base.base,
            _ => {
                // Uncached.
                Zone::New_c4c6(
                    Self::zone(this),
                    &mut IrOpcode::kLoopExitValue,
                    &mut Operator::kPure,
                    c"LoopExitValue".as_ptr() as *const [i8; 14],
                    &mut 1,
                    &mut 0,
                    &mut 1,
                    &mut 1,
                    &mut 0,
                    &mut 0,
                    &raw mut rep,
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
        Zone::New_1b18(
            Self::zone(this),
            &mut IrOpcode::kParameter,
            &mut Operator::kPure,
            c"Parameter".as_ptr() as *const [i8; 10],
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut ParameterInfo::new(index, debug_name),
        ) as *const Operator
    }

    pub unsafe fn OsrValue(this: *mut Self, mut index: i32) -> *const Operator {
        Zone::New_Operator1_i32_4df5(
            Self::zone(this),
            &mut IrOpcode::kOsrValue,
            &mut Operator::kNoProperties,
            c"OsrValue".as_ptr() as *const [i8; 9],
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut index,
        ) as *const Operator
    }

    pub unsafe fn Int32Constant(this: *mut Self, mut value: i32) -> *const Operator {
        Zone::New_Operator1_i32_b843(
            Self::zone(this),
            &mut IrOpcode::kInt32Constant,
            &mut Operator::kPure,
            c"Int32Constant".as_ptr() as *const [i8; 14],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut value,
        ) as *const Operator
    }

    pub unsafe fn Int64Constant(this: *mut Self, mut value: isize) -> *const Operator {
        Zone::New_Operator1_isize_4ce5(
            Self::zone(this),
            &mut IrOpcode::kInt64Constant,
            &mut Operator::kPure,
            c"Int64Constant".as_ptr() as *const [i8; 14],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut value,
        ) as *const Operator
    }

    pub unsafe fn TaggedIndexConstant(this: *mut Self, mut value: i32) -> *const Operator {
        Zone::New_Operator1_i32_c9c2(
            Self::zone(this),
            &mut IrOpcode::kTaggedIndexConstant,
            &mut Operator::kPure,
            c"TaggedIndexConstant".as_ptr() as *const [i8; 20],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut value,
        ) as *const Operator
    }

    pub unsafe fn Float32Constant(this: *mut Self, mut value: f32) -> *const Operator {
        Zone::New_Operator1_f32_54be(
            Self::zone(this),
            &mut IrOpcode::kFloat32Constant,
            &mut Operator::kPure,
            c"Float32Constant".as_ptr() as *const [i8; 16],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut value,
        ) as *const Operator
    }

    pub unsafe fn Float64Constant(this: *mut Self, value: f64) -> *const Operator {
        Self::Float64Constant_Float64(this, Float64::FromBits(bit_cast_usize_f64(&raw const value)))
    }

    pub unsafe fn Float64Constant_Float64(this: *mut Self, mut value: Float64) -> *const Operator {
        Zone::New_8a63(
            Self::zone(this),
            &mut IrOpcode::kFloat64Constant,
            &mut Operator::kPure,
            c"Float64Constant".as_ptr() as *const [i8; 16],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut value,
        ) as *const Operator
    }

    pub unsafe fn ExternalConstant(this: *mut Self, value: *const ExternalReference) -> *const Operator {
        Zone::New_c498(
            Self::zone(this),
            &mut IrOpcode::kExternalConstant,
            &mut Operator::kPure,
            c"ExternalConstant".as_ptr() as *const [i8; 17],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            value,
        ) as *const Operator
    }

    pub unsafe fn NumberConstant(this: *mut Self, mut value: f64) -> *const Operator {
        Zone::New_Operator1_f64_b155(
            Self::zone(this),
            &mut IrOpcode::kNumberConstant,
            &mut Operator::kPure,
            c"NumberConstant".as_ptr() as *const [i8; 15],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut value,
        ) as *const Operator
    }

    pub unsafe fn PointerConstant(this: *mut Self, mut value: isize) -> *const Operator {
        Zone::New_Operator1_isize_5b35(
            Self::zone(this),
            &mut IrOpcode::kPointerConstant,
            &mut Operator::kPure,
            c"PointerConstant".as_ptr() as *const [i8; 16],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut value,
        ) as *const Operator
    }

    pub unsafe fn HeapConstant(this: *mut Self, value: *const Handle_HeapObject) -> *const Operator {
        Zone::New_19d3(
            Self::zone(this),
            &mut IrOpcode::kHeapConstant,
            &mut Operator::kPure,
            c"HeapConstant".as_ptr() as *const [i8; 13],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            value,
        ) as *const Operator
    }

    pub unsafe fn CompressedHeapConstant(this: *mut Self, value: *const Handle_HeapObject) -> *const Operator {
        Zone::New_3588(
            Self::zone(this),
            &mut IrOpcode::kCompressedHeapConstant,
            &mut Operator::kPure,
            c"CompressedHeapConstant".as_ptr() as *const [i8; 23],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            value,
        ) as *const Operator
    }

    pub unsafe fn TrustedHeapConstant(this: *mut Self, value: *const Handle_HeapObject) -> *const Operator {
        Zone::New_7303(
            Self::zone(this),
            &mut IrOpcode::kTrustedHeapConstant,
            &mut Operator::kPure,
            c"TrustedHeapConstant".as_ptr() as *const [i8; 20],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            value,
        ) as *const Operator
    }
}

pub unsafe fn HeapConstantOf(op: *const Operator) -> Handle_HeapObject { *OpParameter_Handle_HeapObject(op) }

pub unsafe fn StaticAssertSourceOf(op: *const Operator) -> *const i8 { *OpParameter_const_i8_ptr(op) }

impl CommonOperatorBuilder {
    pub unsafe fn RelocatableInt32Constant(this: *mut Self, value: i32, rmode: RelocInfo_Mode) -> *const Operator {
        Zone::New_3ef1(
            Self::zone(this),
            &mut IrOpcode::kRelocatableInt32Constant,
            &mut Operator::kPure,
            c"RelocatableInt32Constant".as_ptr() as *const [i8; 25],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut RelocatablePtrConstantInfo::new(value, rmode),
        ) as *const Operator
    }

    pub unsafe fn RelocatableInt64Constant(this: *mut Self, value: isize, rmode: RelocInfo_Mode) -> *const Operator {
        Zone::New_3ef1(
            Self::zone(this),
            &mut IrOpcode::kRelocatableInt64Constant,
            &mut Operator::kPure,
            c"RelocatableInt64Constant".as_ptr() as *const [i8; 25],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut RelocatablePtrConstantInfo::new_isize(value, rmode),
        ) as *const Operator
    }

    pub unsafe fn ObjectId(this: *mut Self, mut object_id: u32) -> *const Operator {
        Zone::New_Operator1_u32_038a(
            Self::zone(this),
            &mut IrOpcode::kObjectId,
            &mut Operator::kPure,
            c"ObjectId".as_ptr() as *const [i8; 9],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut object_id,
        ) as *const Operator
    }

    pub unsafe fn Select(
        this: *mut Self,
        rep: MachineRepresentation,
        hint: BranchHint,
        semantics: BranchSemantics,
    ) -> *const Operator {
        Zone::New_2599(
            Self::zone(this),
            &mut IrOpcode::kSelect,
            &mut Operator::kPure,
            c"Select".as_ptr() as *const [i8; 7],
            &mut 3,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut SelectParameters::new(rep, hint, semantics),
        ) as *const Operator
    }

    pub unsafe fn Phi(this: *mut Self, mut rep: MachineRepresentation, mut value_input_count: i32) -> *const Operator {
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
        Zone::New_1f29(
            Self::zone(this),
            &mut IrOpcode::kPhi,
            &mut Operator::kPure,
            c"Phi".as_ptr() as *const [i8; 4],
            &raw mut value_input_count,
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut rep,
        ) as *const Operator
    }

    pub unsafe fn TypeGuard(this: *mut Self, mut type_: Type) -> *const Operator {
        Zone::New_Operator1_Type_ad5e(
            Self::zone(this),
            &mut IrOpcode::kTypeGuard,
            &mut Operator::kPure,
            c"TypeGuard".as_ptr() as *const [i8; 10],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut type_,
        ) as *const Operator
    }

    pub unsafe fn EnterMachineGraph(this: *mut Self, mut use_info: UseInfo) -> *const Operator {
        Zone::New_d80d(
            Self::zone(this),
            &mut IrOpcode::kEnterMachineGraph,
            &mut Operator::kPure,
            c"EnterMachineGraph".as_ptr() as *const [i8; 18],
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut use_info,
        ) as *const Operator
    }

    pub unsafe fn ExitMachineGraph(
        this: *mut Self,
        output_representation: MachineRepresentation,
        output_type: Type,
    ) -> *const Operator {
        Zone::New_21f3(
            Self::zone(this),
            &mut IrOpcode::kExitMachineGraph,
            &mut Operator::kPure,
            c"ExitMachineGraph".as_ptr() as *const [i8; 17],
            &mut 1,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut ExitMachineGraphParameters::new(output_representation, output_type),
        ) as *const Operator
    }

    pub unsafe fn EffectPhi(this: *mut Self, mut effect_input_count: i32) -> *const Operator {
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
        Zone::New_Operator_Value_af7c(
            Self::zone(this),
            &mut IrOpcode::kEffectPhi,
            &mut Operator::kKontrol,
            c"EffectPhi".as_ptr() as *const [i8; 10],
            &mut 0,
            &raw mut effect_input_count,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 0,
        )
    }

    pub unsafe fn InductionVariablePhi(this: *mut Self, mut input_count: i32) -> *const Operator {
        // increment and at least one bound.
        match input_count {
            4 => return &raw const (*(*this).cache_).kInductionVariablePhi4Operator as *const Operator,
            5 => return &raw const (*(*this).cache_).kInductionVariablePhi5Operator as *const Operator,
            6 => return &raw const (*(*this).cache_).kInductionVariablePhi6Operator as *const Operator,
            7 => return &raw const (*(*this).cache_).kInductionVariablePhi7Operator as *const Operator,
            _ => {}
        }
        // Uncached.
        Zone::New_Operator_Value_9aaa(
            Self::zone(this),
            &mut IrOpcode::kInductionVariablePhi,
            &mut Operator::kPure,
            c"InductionVariablePhi".as_ptr() as *const [i8; 21],
            &raw mut input_count,
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 0,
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

    pub unsafe fn StateValues(this: *mut Self, mut arguments: i32, mut bitmask: SparseInputMask) -> *const Operator {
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
        Zone::New_dad1(
            Self::zone(this),
            &mut IrOpcode::kStateValues,
            &mut Operator::kPure,
            c"StateValues".as_ptr() as *const [i8; 12],
            &raw mut arguments,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut bitmask,
        ) as *const Operator
    }

    pub unsafe fn TypedStateValues(
        this: *mut Self,
        types: *const ZoneVector_MachineType,
        bitmask: SparseInputMask,
    ) -> *const Operator {
        Zone::New_3061(
            Self::zone(this),
            &mut IrOpcode::kTypedStateValues,
            &mut Operator::kPure,
            c"TypedStateValues".as_ptr() as *const [i8; 17],
            &mut (ZoneVector_MachineType::size(types) as i32),
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut TypedStateValueInfo::new(types, bitmask),
        ) as *const Operator
    }

    pub unsafe fn ArgumentsElementsState(this: *mut Self, mut type_: CreateArgumentsType) -> *const Operator {
        Zone::New_07e8(
            Self::zone(this),
            &mut IrOpcode::kArgumentsElementsState,
            &mut Operator::kPure,
            c"ArgumentsElementsState".as_ptr() as *const [i8; 23],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut type_,
        ) as *const Operator
    }

    pub unsafe fn ArgumentsLengthState(this: *mut Self) -> *const Operator {
        Zone::New_Operator_Value_dd59(
            Self::zone(this),
            &mut IrOpcode::kArgumentsLengthState,
            &mut Operator::kPure,
            c"ArgumentsLengthState".as_ptr() as *const [i8; 21],
            &mut 0,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
        )
    }
}

pub unsafe fn ArgumentsStateTypeOf(op: *const Operator) -> CreateArgumentsType { *OpParameter_CreateArgumentsType(op) }

impl CommonOperatorBuilder {
    pub unsafe fn ObjectState(this: *mut Self, object_id: u32, mut pointer_slots: i32) -> *const Operator {
        Zone::New_f8c6(
            Self::zone(this),
            &mut IrOpcode::kObjectState,
            &mut Operator::kPure,
            c"ObjectState".as_ptr() as *const [i8; 12],
            &raw mut pointer_slots,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut ObjectStateInfo::new(object_id, pointer_slots),
        ) as *const Operator
    }

    pub unsafe fn TypedObjectState(
        this: *mut Self,
        object_id: u32,
        types: *const ZoneVector_MachineType,
    ) -> *const Operator {
        Zone::New_dbed(
            Self::zone(this),
            &mut IrOpcode::kTypedObjectState,
            &mut Operator::kPure,
            c"TypedObjectState".as_ptr() as *const [i8; 17],
            &mut (ZoneVector_MachineType::size(types) as i32),
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &mut TypedObjectStateInfo::new(object_id, types),
        ) as *const Operator
    }
}

pub unsafe fn ObjectIdOf(op: *const Operator) -> u32 {
    match Operator::opcode(op) as IrOpcode_Value {
        IrOpcode::kObjectState => (*OpParameter_ObjectStateInfo(op)).object_id(),
        IrOpcode::kTypedObjectState => (*OpParameter_TypedObjectStateInfo(op)).object_id(),
        IrOpcode::kObjectId => *OpParameter_u32(op),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn DeadValueRepresentationOf(op: *const Operator) -> MachineRepresentation {
    *OpParameter_MachineRepresentation(op)
}

impl CommonOperatorBuilder {
    pub unsafe fn FrameState(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        function_info: *const FrameStateFunctionInfo,
    ) -> *const Operator {
        let mut state_info = FrameStateInfo::new(bailout_id, state_combine, function_info);
        Zone::New_522d(
            Self::zone(this),
            &mut IrOpcode::kFrameState,
            &mut Operator::kPure,
            c"FrameState".as_ptr() as *const [i8; 11],
            &mut 5,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut state_info,
        ) as *const Operator
    }

    pub unsafe fn Call(this: *mut Self, mut call_descriptor: *const CallDescriptor) -> *const Operator {
        &raw const (*Zone::New_CallOperator_085d(Self::zone(this), &raw mut call_descriptor)).base.base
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
            Operator1_const_CallDescriptor_ptr::Equals(p0 as *const Operator1_const_CallDescriptor_ptr, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_const_CallDescriptor_ptr::HashCode(p0 as *const Operator1_const_CallDescriptor_ptr)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_const_CallDescriptor_ptr::PrintToImpl(p0 as *const Operator1_const_CallDescriptor_ptr, p1, p2)
        },
        PrintParameter: CommonOperatorBuilder_Call_CallOperator::PrintParameter,
    },
},));

impl CommonOperatorBuilder_Call_CallOperator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_const_CallDescriptor_ptr::dtor(this as *mut Operator1_const_CallDescriptor_ptr);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, call_descriptor: *const CallDescriptor) {
        Operator1_const_CallDescriptor_ptr::ctor(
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
    pub unsafe fn TailCall(this: *mut Self, mut call_descriptor: *const CallDescriptor) -> *const Operator {
        &raw const (*Zone::New_TailCallOperator_c77e(Self::zone(this), &raw mut call_descriptor)).base.base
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
            Operator1_const_CallDescriptor_ptr::Equals(p0 as *const Operator1_const_CallDescriptor_ptr, p1)
        },
        HashCode: |p0| unsafe {
            Operator1_const_CallDescriptor_ptr::HashCode(p0 as *const Operator1_const_CallDescriptor_ptr)
        },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_const_CallDescriptor_ptr::PrintToImpl(p0 as *const Operator1_const_CallDescriptor_ptr, p1, p2)
        },
        PrintParameter: CommonOperatorBuilder_TailCall_TailCallOperator::PrintParameter,
    },
},));

impl CommonOperatorBuilder_TailCall_TailCallOperator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Operator1_const_CallDescriptor_ptr::dtor(this as *mut Operator1_const_CallDescriptor_ptr);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, call_descriptor: *const CallDescriptor) {
        Operator1_const_CallDescriptor_ptr::ctor(
            this as *mut Operator1_const_CallDescriptor_ptr,
            IrOpcode::kTailCall as u16,
            op_or_Flags_Property_u8_ref_Property(CallDescriptor::properties(call_descriptor), Operator::kNoThrow),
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
    pub unsafe fn Projection(this: *mut Self, mut index: usize) -> *const Operator {
        match index {
            0 => return &raw const (*(*this).cache_).kProjection0Operator.base.base,
            1 => return &raw const (*(*this).cache_).kProjection1Operator.base.base,
            _ => {}
        }
        // Uncached.
        Zone::New_Operator1_usize_ad86(
            Self::zone(this),
            &mut IrOpcode::kProjection,
            &mut Operator::kPure,
            c"Projection".as_ptr() as *const [i8; 11],
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut index,
        ) as *const Operator
    }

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

    pub unsafe fn CreateFrameStateFunctionInfo(
        this: *mut Self,
        mut type_: FrameStateType,
        mut parameter_count: u16,
        mut max_arguments: u16,
        mut local_count: i32,
        mut shared_info: Handle_SharedFunctionInfo,
        mut bytecode_array: Handle_BytecodeArray,
    ) -> *const FrameStateFunctionInfo {
        Zone::New_ea3e(
            Self::zone(this),
            &raw mut type_,
            &raw mut parameter_count,
            &raw mut max_arguments,
            &raw mut local_count,
            &raw mut shared_info,
            &raw mut bytecode_array,
        )
    }

    pub unsafe fn CreateJSToWasmFrameStateFunctionInfo(
        this: *mut Self,
        mut type_: FrameStateType,
        mut parameter_count: u16,
        mut local_count: i32,
        mut shared_info: Handle_SharedFunctionInfo,
        mut signature: *const CanonicalSig,
    ) -> *const FrameStateFunctionInfo {
        Zone::New_f13c(
            Self::zone(this),
            &raw mut type_,
            &raw mut parameter_count,
            &raw mut local_count,
            &raw mut shared_info,
            &raw mut signature,
        ) as *const FrameStateFunctionInfo
    }

    pub unsafe fn DeadValue(
        this: *mut Self,
        mut rep: MachineRepresentation,
        mut value_input_count: i32,
    ) -> *const Operator {
        Zone::New_8734(
            Self::zone(this),
            &mut IrOpcode::kDeadValue,
            &mut Operator::kPure,
            c"DeadValue".as_ptr() as *const [i8; 10],
            &raw mut value_input_count,
            &mut 0,
            &mut 0,
            &mut 1,
            &mut 0,
            &mut 0,
            &raw mut rep,
        ) as *const Operator
    }
}

pub unsafe fn FrameStateInfoOf(op: *const Operator) -> *const FrameStateInfo { OpParameter_FrameStateInfo(op) }

// The semantics of IrOpcode::kBranch changes throughout the pipeline, and in
// particular is not the same before SimplifiedLowering (JS semantics) and after
// (machine branch semantics). Some passes are applied both before and after
// SimplifiedLowering, and use the BranchSemantics enum to know how branches
// should be treated.
// TODO(nicohartmann@): Need to remove BranchSemantics::kUnspecified once all
// branch uses have been updated.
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

// Parameters for the {Deoptimize} operator.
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

// The {IrOpcode::kParameter} opcode represents an incoming parameter to the
// function. This class bundles the index and a debug name for such operators.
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
    pub base: pair_u32_i32,
}

impl ObjectStateInfo {
    #[inline]
    pub unsafe fn new(object_id: u32, size: i32) -> Self {
        Self { base: pair_u32_i32::new_u32_ref_i32_ref_0(object_id, size) }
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
    pub unsafe fn new(object_id: u32, machine_types: *const ZoneVector_MachineType) -> Self {
        Self { base: pair_u32_36f2::new_u32_ref_6326(object_id, machine_types) }
    }

    #[inline]
    pub unsafe fn object_id(self) -> u32 { self.base.first }

    #[inline]
    pub unsafe fn machine_types(self) -> *const ZoneVector_MachineType { self.base.second }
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

// Used to define a sparse set of inputs. This can be used to efficiently encode
// nodes that can have a lot of inputs, but where many inputs can have the same
// value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SparseInputMask {
    //
    // The sparse input mask has a bitmask specifying if the node's inputs are
    // represented sparsely. If the bitmask value is 0, then the inputs are dense;
    // otherwise, they should be interpreted as follows:
    //
    //   * The bitmask represents which values are real, with 1 for real values
    //     and 0 for empty values.
    //   * The inputs to the node are the real values, in the order of the 1s from
    //     least- to most-significant.
    //   * The top bit of the bitmask is a guard indicating the end of the values,
    //     whether real or empty (and is not representative of a real input
    //     itself). This is used so that we don't have to additionally store a
    //     value count.
    //
    // So, for N 1s in the bitmask, there are N - 1 inputs into the node.
    pub bit_mask_: u32,
}

impl SparseInputMask {
    // The mask representing a dense input set.
    pub const kDenseBitMask: u32 = 0;

    // The bits representing the end of a sparse input set.
    pub const kEndMarker: u32 = 1;

    // The mask for accessing a sparse input entry in the bitmask.
    pub const kEntryMask: u32 = 1;

    // The number of bits in the mask, minus one for the end marker.
    pub const kMaxSparseInputs: i32 = (size_of::<u32>() * kBitsPerByte as usize - 1) as i32;
}

// An iterator over a node's sparse inputs.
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

    // Get the current sparse input, returning either a real input node if
    // the current sparse input is real, or the given {empty_value} if the
    // current sparse input is empty.
    #[inline]
    pub unsafe fn Get(this: *const Self, empty_value: *mut Node) -> *mut Node {
        if Self::IsReal(this) { Self::GetReal(this) } else { empty_value }
    }

    // True if the current sparse input is an empty value.
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { !Self::IsReal(this) }
}

impl SparseInputMask {
    #[inline]
    pub unsafe fn new(bit_mask: u32) -> Self { Self { bit_mask_: bit_mask } }

    // Provides a SparseInputMask representing a dense input set.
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
    pub machine_types_: *const ZoneVector_MachineType,
    pub sparse_input_mask_: SparseInputMask,
}

impl TypedStateValueInfo {
    #[inline]
    pub unsafe fn new(machine_types: *const ZoneVector_MachineType, sparse_input_mask: SparseInputMask) -> Self {
        Self { machine_types_: machine_types, sparse_input_mask_: sparse_input_mask }
    }

    #[inline]
    pub unsafe fn machine_types(self) -> *const ZoneVector_MachineType { self.machine_types_ }

    #[inline]
    pub unsafe fn sparse_input_mask(self) -> SparseInputMask { self.sparse_input_mask_ }
}

// Used to mark a region (as identified by BeginRegion/FinishRegion) as either
// JavaScript-observable or not (i.e. allocations are not JavaScript observable
// themselves, but transitioning stores are).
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
    pub override_output_type_: __Cr_optional_Type_d4014,
}

impl SLVerifierHintParameters {
    #[inline]
    pub unsafe fn new(semantics: *const Operator, override_output_type: __Cr_optional_Type_d4014) -> Self {
        Self { semantics_: semantics, override_output_type_: override_output_type }
    }

    #[inline]
    pub unsafe fn semantics(this: *const Self) -> *const Operator { (*this).semantics_ }

    #[inline]
    pub unsafe fn override_output_type(this: *const Self) -> *const __Cr_optional_Type_d4014 {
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
    pub tag: TrustedPointerTagRange,
}

impl LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.offset == p1.offset && self.tag.op_eq(p1.tag) }
}

// Interface for building common operators that can be used at any level of IR,
// including JavaScript, mid-level, and low-level.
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonNodeWrapperBase {
    pub base: NodeWrapper,
}

impl CommonNodeWrapperBase {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: NodeWrapper::new(node) } }
}

// TODO(jgruber): This class doesn't match the usual OpcodeNode naming
// convention for historical reasons (it was originally a very basic typed node
// wrapper similar to Effect and Control). Consider updating the name, with low
// priority.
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

    // Note: The parameters should be accessed through StateValuesAccess.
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

    // TODO(jgruber): Consider renaming this to the more meaningful
    // 'accumulator'.
    #[inline]
    pub unsafe fn stack(self) -> *mut Node { Node::InputAt(self.base.base.node(), Self::kFrameStateStackInput) }

    #[inline]
    pub unsafe fn context(self) -> *mut Node { Node::InputAt(self.base.base.node(), Self::kFrameStateContextInput) }

    #[inline]
    pub unsafe fn function(self) -> *mut Node { Node::InputAt(self.base.base.node(), Self::kFrameStateFunctionInput) }

    // An outer frame state exists for inlined functions; otherwise it points at
    // the start node. Could also be dead.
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

    // These outputs are in addition to formal parameters.
    pub const kExtraOutputCount: i32 = 4 + true as i32;

    // Takes the formal parameter count of the current function (including
    // receiver) and returns the number of value outputs of the start node.
    #[inline]
    pub unsafe fn OutputArityForFormalParameterCount(argc: i32) -> i32 {
        let kClosure: i32 = 1;
        let kNewTarget: i32 = 1;
        let kArgCount: i32 = 1;
        let kDispatchHandle: i32 = 1;
        let kContext: i32 = 1;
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

    // Note these functions don't return the index of the Start output; instead
    // they return the index assigned to the Parameter node.
    // TODO(jgruber): Consider unifying the two.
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

    // TODO(jgruber): Remove this function and use
    // Linkage::GetJSCallContextParamIndex instead. This currently doesn't work
    // because tests don't create valid Start nodes - for example, they may add
    // only two context outputs (and not the closure, new target, argc). Once
    // tests are fixed, remove this function.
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

    // Unlike ContextParameterIndex_MaybeNonStandardLayout above, these return
    // output indices (and not the index assigned to a Parameter).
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
