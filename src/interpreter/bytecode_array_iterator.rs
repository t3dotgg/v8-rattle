// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-iterator.cc, src/interpreter/bytecode-array-iterator.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bounds::{IsInHalfOpenRange_i32_u32, IsInRange};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    BinaryOperationFeedback, CompareOperationFeedback, kEmbeddedFeedbackOperandIndex,
    kUnaryEmbeddedFeedbackOperandIndex,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle_Object, handle_Object_LocalIsolate_ptr};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::interpreter::bytecode_decoder::BytecodeDecoder;
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandType, operand_scale, operand_type};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::interpreter::interpreter_intrinsics::{IntrinsicsHelper, IntrinsicsHelper_IntrinsicId};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::feedback_vector::{
    BinaryOperationHintFromFeedback, CompareOperationHintFromFeedback, FeedbackVector,
};
use crate::src::objects::fixed_array::TaggedArrayBase_bb52;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::utils::utils::FeedbackSlot;

impl BytecodeArrayIterator {
    pub unsafe fn ctor(this: *mut Self, bytecode_array: Handle<BytecodeArray>, initial_offset: i32) {
        (*this).bytecode_array_ = bytecode_array;
        (*this).start_ =
            BytecodeArray::GetFirstBytecodeAddress((*this).bytecode_array_.internal_op_arrow_const_e867b().op_arrow())
                as *mut u8;
        (*this).end_ = (*this)
            .start_
            .offset(BytecodeArray::length((*this).bytecode_array_.internal_op_arrow_const_e867b().op_arrow()) as isize);
        (*this).cursor_ = (*this).start_;
        (*this).operand_scale_ = operand_scale::kSingle;
        (*this).prefix_size_ = 0;
        (*this).local_heap_ = if !LocalHeap::Current().is_null() {
            LocalHeap::Current()
        } else {
            Isolate::main_thread_local_heap(Isolate::Current())
        };
        LocalHeap::AddGCEpilogueCallback(
            (*this).local_heap_,
            Some(Self::UpdatePointersCallback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::kAll,
        );
        Self::UpdateCurrentBytecode(this);
        if initial_offset != 0 {
            Self::AdvanceTo(this, initial_offset);
        }
    }

    pub unsafe fn ctor_DisallowGarbageCollection_ref(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        initial_offset: i32,
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        Self::ctor_Tagged_BytecodeArray(this, bytecode_array.internal_op_deref_const_a21ff(), initial_offset, no_gc);
        (*this).bytecode_array_ = bytecode_array;
    }

    pub unsafe fn ctor_Tagged_BytecodeArray(
        this: *mut Self,
        bytecode_array: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        initial_offset: i32,
        no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        (*this).bytecode_array_ = Handle::<BytecodeArray>::new();
        (*this).start_ = BytecodeArray::GetFirstBytecodeAddress(bytecode_array.op_arrow()) as *mut u8;
        (*this).end_ = (*this).start_.offset(BytecodeArray::length(bytecode_array.op_arrow()) as isize);
        (*this).cursor_ = (*this).start_;
        (*this).operand_scale_ = operand_scale::kSingle;
        (*this).prefix_size_ = 0;
        (*this).local_heap_ = std::ptr::null_mut::<LocalHeap>();
        // Don't add a GC callback, since we're in a no_gc scope.
        Self::UpdateCurrentBytecode(this);
        if initial_offset != 0 {
            Self::AdvanceTo(this, initial_offset);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).local_heap_.is_null() {
            LocalHeap::RemoveGCEpilogueCallback(
                (*this).local_heap_,
                Some(Self::UpdatePointersCallback),
                this as *mut rt::c_void,
            );
        }
    }

    /// Prefer AdvanceTo over SetOffset if the new offset is greater than the
    /// current offset as it is more efficient.
    pub unsafe fn AdvanceTo(this: *mut Self, offset: i32) {
        while Self::current_offset(this) < offset {
            Self::Advance(this);
        }
        // Make sure we're always at a valid offset.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(Self::current_offset(this), offset);
        rt::check!(_cmp, V8_Fatal, c"current_offset() == offset");
    }

    pub unsafe fn SetOffset(this: *mut Self, offset: i32) {
        if !IsInRange(
            (*this).cursor_.offset(((*this).prefix_size_ as isize).wrapping_neg()) as *mut rt::c_void,
            (*this).start_ as *mut rt::c_void,
            (*this).start_.offset(offset as isize) as *mut rt::c_void,
        ) {
            Self::Reset(this);
        }
        // Advance to the given offset instead of just setting cursor_.
        // This way, we can guarantee that the offset is always valid.
        Self::AdvanceTo(this, offset);
    }

    pub unsafe fn Reset(this: *mut Self) {
        (*this).cursor_ = (*this).start_;
        Self::UpdateCurrentBytecode(this);
    }

    /// protected
    pub unsafe fn SetOffsetUnchecked(this: *mut Self, offset: i32) {
        (*this).cursor_ = (*this).start_.offset(offset as isize);
        Self::UpdateCurrentBytecode(this);
    }

    /// Whether the given offset is reachable in this bytecode array.
    pub unsafe fn IsValidOffset(bytecode_array: Handle<BytecodeArray>, offset: i32) -> bool {
        {
            rt::local!(it, Self);
            Self::ctor(it, bytecode_array, 0);
            let _it = rt::guard(it);
            while !Self::done(it) {
                if Self::current_offset(it) == offset {
                    return true;
                }
                if Self::current_offset(it) > offset {
                    break;
                }
                Self::Advance(it);
            }
        }
        false
    }

    pub unsafe fn IsValidOSREntryOffset(bytecode_array: Handle<BytecodeArray>, offset: i32) -> bool {
        rt::local!(it, Self);
        Self::ctor(it, bytecode_array, offset);
        let _it = rt::guard(it);
        Self::CurrentBytecodeIsValidOSREntry(it)
    }

    pub unsafe fn CurrentBytecodeIsValidOSREntry(this: *const Self) -> bool {
        Self::current_bytecode(this) == bytecode::kJumpLoop
    }

    pub unsafe fn ApplyDebugBreak(this: *mut Self) {
        // Get the raw bytecode from the bytecode array. This may give us a
        // scaling prefix, which we can patch with the matching debug-break
        // variant.
        let cursor = (*this).cursor_.offset(((*this).prefix_size_ as isize).wrapping_neg());
        let bytecode = Bytecodes::FromByte(*cursor);
        if Bytecodes::IsDebugBreak(bytecode) {
            return;
        }
        let debugbreak = Bytecodes::GetDebugBreak(bytecode);
        *cursor = Bytecodes::ToByte(debugbreak);
    }

    pub unsafe fn GetUnsignedOperand(this: *const Self, operand_index: i32, operand_type: OperandType) -> u32 {
        let operand_start = ((*this).cursor_ as usize).wrapping_add(Bytecodes::GetOperandOffset(
            Self::current_bytecode(this),
            operand_index,
            Self::current_operand_scale(this),
        ) as usize);
        BytecodeDecoder::DecodeUnsignedOperand(operand_start, operand_type, Self::current_operand_scale(this))
    }

    pub unsafe fn GetSignedOperand(this: *const Self, operand_index: i32, operand_type: OperandType) -> i32 {
        let operand_start = ((*this).cursor_ as usize).wrapping_add(Bytecodes::GetOperandOffset(
            Self::current_bytecode(this),
            operand_index,
            Self::current_operand_scale(this),
        ) as usize);
        BytecodeDecoder::DecodeSignedOperand(operand_start, operand_type, Self::current_operand_scale(this))
    }

    pub unsafe fn GetFlag8Operand(this: *const Self, operand_index: i32) -> u32 {
        Self::GetUnsignedOperand(this, operand_index, operand_type::kFlag8)
    }

    pub unsafe fn GetFlag16Operand(this: *const Self, operand_index: i32) -> u32 {
        Self::GetUnsignedOperand(this, operand_index, operand_type::kFlag16)
    }

    pub unsafe fn GetUnsignedImmediateOperand(this: *const Self, operand_index: i32) -> u32 {
        Self::GetUnsignedOperand(this, operand_index, operand_type::kUImm)
    }

    pub unsafe fn GetImmediateOperand(this: *const Self, operand_index: i32) -> i32 {
        Self::GetSignedOperand(this, operand_index, operand_type::kImm)
    }

    pub unsafe fn GetRegisterCountOperand(this: *const Self, operand_index: i32) -> u32 {
        Self::GetUnsignedOperand(this, operand_index, operand_type::kRegCount)
    }

    pub unsafe fn GetConstantPoolIndexOperand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        Self::GetUnsignedOperand(this, operand_index, operand_type)
    }

    pub unsafe fn GetFeedbackSlotOperand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        Self::GetUnsignedOperand(this, operand_index, operand_type)
    }

    pub unsafe fn GetContextSlotOperand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        Self::GetUnsignedOperand(this, operand_index, operand_type)
    }

    pub unsafe fn GetCoverageSlotOperand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        Self::GetUnsignedOperand(this, operand_index, operand_type)
    }

    pub unsafe fn GetSlotOperand(this: *const Self, operand_index: i32) -> FeedbackSlot {
        let index = Self::GetFeedbackSlotOperand(this, operand_index) as i32;
        FeedbackVector::ToSlot(index as isize)
    }

    pub unsafe fn GetParameter(this: *const Self, parameter_index: i32) -> Register {
        // The parameter indices are shifted by 1 (receiver is the
        // first entry).
        Register::FromParameterIndex(parameter_index.wrapping_add(1))
    }

    pub unsafe fn GetRegisterOperand(this: *const Self, operand_index: i32) -> Register {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        let operand_start = ((*this).cursor_ as usize).wrapping_add(Bytecodes::GetOperandOffset(
            Self::current_bytecode(this),
            operand_index,
            Self::current_operand_scale(this),
        ) as usize);
        BytecodeDecoder::DecodeRegisterOperand(operand_start, operand_type, Self::current_operand_scale(this))
    }

    pub unsafe fn GetStarTargetRegister(this: *const Self) -> Register {
        let bytecode = Self::current_bytecode(this);
        if Bytecodes::IsShortStar(bytecode) {
            Register::FromShortStar(bytecode)
        } else {
            Self::GetRegisterOperand(this, 0)
        }
    }

    pub unsafe fn GetRegisterPairOperand(this: *const Self, operand_index: i32) -> pair<Register, Register> {
        let first = Self::GetRegisterOperand(this, operand_index);
        let second = Register::new(first.index().wrapping_add(1));
        __Cr_make_pair_T_T_525_9be21::<Register, Register>(first, second)
    }

    pub unsafe fn GetRegisterListOperand(this: *const Self, operand_index: i32) -> RegisterList {
        let first = Self::GetRegisterOperand(this, operand_index);
        let count = Self::GetRegisterCountOperand(this, operand_index.wrapping_add(1));
        RegisterList::new_i32(first.index(), count as i32)
    }

    pub unsafe fn GetRegisterOperandRange(this: *const Self, operand_index: i32) -> u32 {
        let operand_types = Bytecodes::GetOperandTypes(Self::current_bytecode(this));
        let operand_type = *operand_types.offset(operand_index as isize);
        if operand_type == operand_type::kRegList || operand_type == operand_type::kRegOutList {
            Self::GetRegisterCountOperand(this, operand_index.wrapping_add(1))
        } else {
            Bytecodes::GetNumberOfRegistersRepresentedBy(operand_type)
        }
    }

    pub unsafe fn GetRuntimeIdOperand(this: *const Self, operand_index: i32) -> Runtime_FunctionId {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        let raw_id = Self::GetUnsignedOperand(this, operand_index, operand_type);
        raw_id as Runtime_FunctionId
    }

    pub unsafe fn GetNativeContextIndexOperand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        Self::GetUnsignedOperand(this, operand_index, operand_type)
    }

    pub unsafe fn GetIntrinsicIdOperand(this: *const Self, operand_index: i32) -> Runtime_FunctionId {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        let raw_id = Self::GetUnsignedOperand(this, operand_index, operand_type);
        IntrinsicsHelper::ToRuntimeId(raw_id as IntrinsicsHelper_IntrinsicId)
    }

    pub unsafe fn GetAbortReasonOperand(this: *const Self, operand_index: i32) -> AbortReason {
        let operand_type = Bytecodes::GetOperandType(Self::current_bytecode(this), operand_index);
        Self::GetUnsignedOperand(this, operand_index, operand_type) as AbortReason
    }

    pub unsafe fn GetConstantAtIndex(this: *const Self, index: i32) -> Tagged_Object {
        let constant_pool = BytecodeArray::constant_pool(
            Self::bytecode_array(this).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        rt::check!(
            IsInHalfOpenRange_i32_u32(
                index,
                0,
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                    constant_pool.op_arrow() as *const TrustedFixedArrayBase
                ))
            ),
            V8_Fatal,
            c"Constant pool index out of bounds"
        );
        TaggedArrayBase_bb52::internal_get_u32_const_83419(
            constant_pool.op_arrow() as *const TaggedArrayBase_bb52,
            index as u32,
        )
    }

    pub unsafe fn GetConstantAtIndex_Isolate_ptr(
        this: *const Self,
        index: i32,
        isolate: *mut Isolate,
    ) -> Handle<Object> {
        handle_Object(Self::GetConstantAtIndex(this, index), isolate)
    }

    pub unsafe fn GetConstantAtIndex_LocalIsolate_ptr(
        this: *const Self,
        index: i32,
        isolate: *mut LocalIsolate,
    ) -> Handle<Object> {
        handle_Object_LocalIsolate_ptr(Self::GetConstantAtIndex(this, index), isolate)
    }

    pub unsafe fn GetConstantAtIndexAsSmi(this: *const Self, index: i32) -> Tagged_Smi {
        let object = Self::GetConstantAtIndex(this, index);
        rt::check!(IsSmi_Tagged_Object(object), V8_Fatal, c"Constant pool entry is not a Smi");
        Cast_Smi_Object_Tagged(object, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn GetConstantForOperand(
        this: *const Self,
        operand_index: i32,
        isolate: *mut Isolate,
    ) -> Handle<Object> {
        Self::GetConstantAtIndex_Isolate_ptr(
            this,
            Self::GetConstantPoolIndexOperand(this, operand_index) as i32,
            isolate,
        )
    }

    pub unsafe fn GetConstantForOperand_LocalIsolate_ptr(
        this: *const Self,
        operand_index: i32,
        isolate: *mut LocalIsolate,
    ) -> Handle<Object> {
        Self::GetConstantAtIndex_LocalIsolate_ptr(
            this,
            Self::GetConstantPoolIndexOperand(this, operand_index) as i32,
            isolate,
        )
    }

    /// Returns the relative offset of the branch target at the current bytecode.
    /// It is an error to call this method if the bytecode is not for a jump or
    /// conditional jump. Returns a negative offset for backward jumps.
    pub unsafe fn GetRelativeJumpTargetOffset(this: *const Self) -> i32 {
        let bytecode = Self::current_bytecode(this);
        if Bytecodes::IsJumpImmediate(bytecode) {
            let mut relative_offset = Self::GetUnsignedImmediateOperand(this, 0) as i32;
            if bytecode == bytecode::kJumpLoop {
                relative_offset = relative_offset.wrapping_neg();
            }
            relative_offset
        } else if Bytecodes::IsJumpConstant(bytecode) {
            let smi = Self::GetConstantAtIndexAsSmi(this, Self::GetConstantPoolIndexOperand(this, 0) as i32);
            smi.value()
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        }
    }

    /// Returns the absolute offset of the branch target at the current bytecode.
    /// It is an error to call this method if the bytecode is not for a jump or
    /// conditional jump.
    pub unsafe fn GetJumpTargetOffset(this: *const Self) -> i32 {
        Self::GetAbsoluteOffset(this, Self::GetRelativeJumpTargetOffset(this))
    }

    /// Returns an iterator over the absolute offsets of the targets of the current
    /// switch bytecode's jump table. It is an error to call this method if the
    /// bytecode is not a switch.
    pub unsafe fn GetJumpTableTargetOffsets(this: *const Self) -> JumpTableTargetOffsets {
        let table_start: u32;
        let table_size: u32;
        let case_value_base: i32;
        if Self::current_bytecode(this) == bytecode::kSwitchOnGeneratorState {
            table_start = Self::GetConstantPoolIndexOperand(this, 1);
            table_size = Self::GetUnsignedImmediateOperand(this, 2);
            case_value_base = 0;
        } else {
            table_start = Self::GetConstantPoolIndexOperand(this, 0);
            table_size = Self::GetUnsignedImmediateOperand(this, 1);
            case_value_base = Self::GetImmediateOperand(this, 2);
        }
        {
            rt::local!(v_1, JumpTableTargetOffsets);
            JumpTableTargetOffsets::ctor(v_1, this, table_start as i32, table_size as i32, case_value_base);
            *v_1
        }
    }

    /// Returns the absolute offset of the bytecode at the given relative offset
    /// from the current bytecode.
    pub unsafe fn GetAbsoluteOffset(this: *const Self, relative_offset: i32) -> i32 {
        Self::current_offset(this).wrapping_add(relative_offset).wrapping_add((*this).prefix_size_)
    }

    pub unsafe fn PrintCurrentBytecodeTo(this: *const Self, os: *mut ostream) -> *mut ostream {
        BytecodeDecoder::Decode(
            os,
            (*this).cursor_.offset(((*this).prefix_size_ as isize).wrapping_neg()),
            BytecodeArray::constant_pool((*this).bytecode_array_.internal_op_arrow_const_e867b().op_arrow()),
            true,
        )
    }

    pub unsafe fn UpdatePointers(this: *mut Self) {
        let start =
            BytecodeArray::GetFirstBytecodeAddress((*this).bytecode_array_.internal_op_arrow_const_e867b().op_arrow())
                as *mut u8;
        if start != (*this).start_ {
            (*this).start_ = start;
            let end =
                start
                    .offset(BytecodeArray::length((*this).bytecode_array_.internal_op_arrow_const_e867b().op_arrow())
                        as isize);
            if !(*this).cursor_.is_null() {
                let distance_to_end = rt::ptr_diff((*this).end_, (*this).cursor_) as usize;
                (*this).cursor_ = end.offset((distance_to_end as isize).wrapping_neg());
            }
            (*this).end_ = end;
        }
    }

    pub unsafe fn GetEmbeddedFeedback(this: *const Self, operand_index: i32) -> u8 {
        let embedded_feedback_start =
            ((*this).cursor_ as usize).wrapping_add(Self::current_operand_offset(this, operand_index) as usize);
        BytecodeDecoder::RacyDecodeEmbeddedFeedback(embedded_feedback_start)
    }
}

impl EmbeddedFeedbackHintTraits_CompareOperationFeedback {
    pub unsafe fn FromFeedback(feedback_value: u32) -> CompareOperationHint {
        CompareOperationHintFromFeedback(feedback_value as i32)
    }
}

impl EmbeddedFeedbackHintTraits_BinaryOperationFeedback {
    pub unsafe fn FromFeedback(feedback_value: u32) -> BinaryOperationHint {
        BinaryOperationHintFromFeedback(feedback_value as i32)
    }
}

impl BytecodeArrayIterator {
    pub unsafe fn GetEmbeddedOperationHint_BinaryOperationFeedback(this: *mut Self) -> BinaryOperationHint {
        let operand_index: i32 = if Bytecodes::IsUnaryOpWithEmbeddedFeedback(Self::current_bytecode(this)) {
            kUnaryEmbeddedFeedbackOperandIndex
        } else {
            kEmbeddedFeedbackOperandIndex
        };
        let type_feedback = BinaryOperationFeedback::DecodeTypeIndex(Self::GetEmbeddedFeedback(this, operand_index));
        EmbeddedFeedbackHintTraits_BinaryOperationFeedback::FromFeedback(type_feedback)
    }

    pub unsafe fn GetEmbeddedOperationHint_CompareOperationFeedback(this: *mut Self) -> CompareOperationHint {
        let operand_index: i32 = if Bytecodes::IsUnaryOpWithEmbeddedFeedback(Self::current_bytecode(this)) {
            kUnaryEmbeddedFeedbackOperandIndex
        } else {
            kEmbeddedFeedbackOperandIndex
        };
        let type_feedback = CompareOperationFeedback::DecodeTypeIndex(Self::GetEmbeddedFeedback(this, operand_index));
        EmbeddedFeedbackHintTraits_CompareOperationFeedback::FromFeedback(type_feedback)
    }

    pub unsafe fn GetEmbeddedFeedbackOffset(this: *const Self, operand_index: i32) -> i32 {
        (BytecodeArray::kHeaderSize - kHeapObjectTag)
            .wrapping_add(Self::current_offset(this))
            .wrapping_add((*this).prefix_size_)
            .wrapping_add(Self::current_operand_offset(this, operand_index))
    }
}

impl JumpTableTargetOffsets {
    pub unsafe fn ctor(
        this: *mut Self,
        iterator: *const BytecodeArrayIterator,
        table_start: i32,
        table_size: i32,
        case_value_base: i32,
    ) {
        (*this).iterator_ = iterator;
        (*this).table_start_ = table_start;
        (*this).table_size_ = table_size;
        (*this).case_value_base_ = case_value_base;
    }

    pub unsafe fn begin(this: *const Self) -> JumpTableTargetOffsets_iterator {
        rt::local!(v_1, JumpTableTargetOffsets_iterator);
        JumpTableTargetOffsets_iterator::ctor(
            v_1,
            (*this).case_value_base_,
            (*this).table_start_,
            (*this).table_start_.wrapping_add((*this).table_size_),
            (*this).iterator_,
        );
        *v_1
    }

    pub unsafe fn end(this: *const Self) -> JumpTableTargetOffsets_iterator {
        rt::local!(v_1, JumpTableTargetOffsets_iterator);
        JumpTableTargetOffsets_iterator::ctor(
            v_1,
            (*this).case_value_base_.wrapping_add((*this).table_size_),
            (*this).table_start_.wrapping_add((*this).table_size_),
            (*this).table_start_.wrapping_add((*this).table_size_),
            (*this).iterator_,
        );
        *v_1
    }

    pub unsafe fn size(this: *const Self) -> i32 { (*this).table_size_ }
}

impl JumpTableTargetOffsets_iterator {
    pub unsafe fn ctor(
        this: *mut Self,
        case_value: i32,
        table_offset: i32,
        table_end: i32,
        iterator: *const BytecodeArrayIterator,
    ) {
        (*this).iterator_ = iterator;
        (*this).current_ = Tagged_Smi::new();
        (*this).index_ = case_value;
        (*this).table_offset_ = table_offset;
        (*this).table_end_ = table_end;
    }

    pub unsafe fn op_deref(this: *mut Self) -> JumpTableTargetOffset {
        JumpTableTargetOffset {
            case_value: (*this).index_,
            target_offset: BytecodeArrayIterator::GetAbsoluteOffset(
                (*this).iterator_,
                Smi::ToInt(Tagged_Object::new_TaggedImpl_1_usize(
                    BytecodeArrayIterator::GetConstantAtIndexAsSmi((*this).iterator_, (*this).table_offset_).base,
                )),
            ),
        }
    }

    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).table_offset_ = (*this).table_offset_.wrapping_add(1);
        (*this).index_ = (*this).index_.wrapping_add(1);
        this
    }

    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool { (*this).index_ != (*other).index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffset {
    pub case_value: i32,
    pub target_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffsets {
    pub iterator_: *const BytecodeArrayIterator,
    pub table_start_: i32,
    pub table_size_: i32,
    pub case_value_base_: i32,
}

/// Minimal iterator implementation for use in ranged-for.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffsets_iterator {
    pub iterator_: *const BytecodeArrayIterator,
    pub current_: Tagged_Smi,
    pub index_: i32,
    pub table_offset_: i32,
    pub table_end_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFeedbackHintTraits_CompareOperationFeedback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFeedbackHintTraits_BinaryOperationFeedback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIterator {
    pub bytecode_array_: Handle<BytecodeArray>,
    pub start_: *mut u8,
    pub end_: *mut u8,
    /// The cursor always points to the active bytecode. If there's a prefix, the
    /// prefix is at (cursor - 1).
    pub cursor_: *mut u8,
    pub current_bytecode_: Bytecode,
    pub operand_scale_: OperandScale,
    pub prefix_size_: i32,
    pub local_heap_: *mut LocalHeap,
}

impl rt::Destroy for BytecodeArrayIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayIterator) { BytecodeArrayIterator::dtor(this) }
}

impl BytecodeArrayIterator {
    #[inline]
    pub unsafe fn Clone_(ret: *mut Self, this: *const Self, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) {
        *ret = Self::new(this, no_gc);
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        (*this).cursor_ = (*this).cursor_.offset(Self::current_bytecode_size_without_prefix(this) as isize);
        Self::UpdateCurrentBytecode(this);
    }

    #[inline]
    pub unsafe fn current_bytecode(this: *const Self) -> Bytecode { (*this).current_bytecode_ }

    #[inline]
    pub unsafe fn current_bytecode_size(this: *const Self) -> i32 {
        (*this).prefix_size_.wrapping_add(Self::current_bytecode_size_without_prefix(this))
    }

    #[inline]
    pub unsafe fn current_bytecode_size_without_prefix(this: *const Self) -> i32 {
        Bytecodes::Size((*this).current_bytecode_, Self::current_operand_scale(this))
    }

    #[inline]
    pub unsafe fn current_offset(this: *const Self) -> i32 {
        (rt::ptr_diff((*this).cursor_, (*this).start_) as i32).wrapping_sub((*this).prefix_size_)
    }

    #[inline]
    pub unsafe fn current_operand_offset(this: *const Self, operand_index: i32) -> i32 {
        Bytecodes::GetOperandOffset(Self::current_bytecode(this), operand_index, Self::current_operand_scale(this))
    }

    #[inline]
    pub unsafe fn next_offset(this: *const Self) -> i32 {
        Self::current_offset(this).wrapping_add(Self::current_bytecode_size(this))
    }

    #[inline]
    pub unsafe fn current_operand_scale(this: *const Self) -> OperandScale { (*this).operand_scale_ }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> DirectHandle<BytecodeArray> {
        DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef((*this).bytecode_array_)
    }

    #[inline]
    pub unsafe fn UpdatePointersCallback(iterator: *mut rt::c_void) { Self::UpdatePointers(iterator as *mut Self); }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).cursor_.is_null() }

    #[inline]
    pub unsafe fn new(other: *const Self, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> Self {
        Self {
            bytecode_array_: (*other).bytecode_array_,
            start_: (*other).start_,
            end_: (*other).end_,
            cursor_: (*other).cursor_,
            current_bytecode_: (*other).current_bytecode_,
            operand_scale_: (*other).operand_scale_,
            prefix_size_: (*other).prefix_size_,
            local_heap_: std::ptr::null_mut::<LocalHeap>(),
        }
    }

    #[inline]
    pub unsafe fn UpdateCurrentBytecode(this: *mut Self) {
        if (*this).cursor_ >= (*this).end_ {
            (*this).cursor_ = std::ptr::null_mut::<u8>();
            (*this).prefix_size_ = 0;
            (*this).current_bytecode_ = bytecode::kIllegal;
            return;
        }
        (*this).current_bytecode_ = Bytecodes::FromByte(*(*this).cursor_);
        if Bytecodes::IsPrefixScalingBytecode((*this).current_bytecode_) {
            (*this).operand_scale_ = Bytecodes::PrefixBytecodeToOperandScale((*this).current_bytecode_);
            (*this).cursor_ = (*this).cursor_.add(1);
            (*this).current_bytecode_ = Bytecodes::FromByte(*(*this).cursor_);
            (*this).prefix_size_ = 1;
        } else {
            (*this).operand_scale_ = operand_scale::kSingle;
            (*this).prefix_size_ = 0;
        }
    }
}
