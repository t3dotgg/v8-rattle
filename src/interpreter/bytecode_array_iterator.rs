// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-iterator.cc, src/interpreter/bytecode-array-iterator.h

use std::ptr;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::ostream::ostream;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::bounds::{is_in_half_open_range_u32, is_in_range_void};
use crate::src::base::logging::{check_eq, check_with_msg, unreachable};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedbackTypeIndex, CompareOperationFeedback,
    CompareOperationFeedbackTypeIndex, EMBEDDED_FEEDBACK_OPERAND_INDEX, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle, handle_local_isolate};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::interpreter::bytecode_decoder::BytecodeDecoder;
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandType, operand_scale};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter_intrinsics::{IntrinsicId, IntrinsicsHelper};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::{
    FeedbackVector, binary_operation_hint_from_feedback, compare_operation_hint_from_feedback,
};
use crate::src::objects::fixed_array::{TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffset {
    pub case_value: i32,
    pub target_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffsets {
    pub iterator: *const BytecodeArrayIterator,
    pub table_start: i32,
    pub table_size: i32,
    pub case_value_base: i32,
}

/// Minimal iterator implementation for use in ranged-for.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffsetsIterator {
    pub iterator: *const BytecodeArrayIterator,
    pub current: TaggedSmi,
    pub index: i32,
    pub table_offset: i32,
    pub table_end: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFeedbackHintTraitsCompareOperationFeedback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedFeedbackHintTraitsBinaryOperationFeedback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIterator {
    pub bytecode_array: Handle<BytecodeArray>,
    pub start: *mut u8,
    pub end: *mut u8,
    /// The cursor always points to the active bytecode. If there's a prefix, the
    /// prefix is at (cursor - 1).
    pub cursor: *mut u8,
    pub current_bytecode: Bytecode,
    pub operand_scale: OperandScale,
    pub prefix_size: i32,
    pub local_heap: *mut LocalHeap,
}

impl BytecodeArrayIterator {
    #[inline]
    pub unsafe fn clone(ret: *mut Self, this: *const Self, no_gc: DisallowGarbageCollection) {
        *ret = Self::new(this, no_gc);
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        (*this).cursor = (*this).cursor.offset(Self::current_bytecode_size_without_prefix(this) as isize);
        Self::update_current_bytecode(this);
    }

    #[inline]
    pub unsafe fn current_bytecode(this: *const Self) -> Bytecode { (*this).current_bytecode }

    #[inline]
    pub unsafe fn current_bytecode_size(this: *const Self) -> i32 {
        (*this).prefix_size.wrapping_add(Self::current_bytecode_size_without_prefix(this))
    }

    #[inline]
    pub unsafe fn current_bytecode_size_without_prefix(this: *const Self) -> i32 {
        Bytecodes::size((*this).current_bytecode, Self::current_operand_scale(this))
    }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn current_offset(this: *const Self) -> i32 {
        (rt::ptr_diff((*this).cursor, (*this).start) as i32).wrapping_sub((*this).prefix_size)
    }

    #[inline]
    pub unsafe fn current_operand_offset(this: *const Self, operand_index: i32) -> i32 {
        Bytecodes::get_operand_offset(Self::current_bytecode(this), operand_index, Self::current_operand_scale(this))
    }

    #[inline]
    pub unsafe fn next_offset(this: *const Self) -> i32 {
        Self::current_offset(this).wrapping_add(Self::current_bytecode_size(this))
    }

    #[inline]
    pub unsafe fn current_operand_scale(this: *const Self) -> OperandScale { (*this).operand_scale }

    #[inline]
    // DCHECK(!bytecode_array.is_null());
    pub unsafe fn bytecode_array(this: *const Self) -> DirectHandle<BytecodeArray> {
        DirectHandle::from_handle((*this).bytecode_array)
    }

    #[inline]
    pub unsafe fn update_pointers_callback(iterator: *mut rt::c_void) { Self::update_pointers(iterator as *mut Self); }

    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).cursor.is_null() }

    #[inline]
    pub unsafe fn new(other: *const Self, no_gc: DisallowGarbageCollection) -> Self {
        Self {
            bytecode_array: (*other).bytecode_array,
            start: (*other).start,
            end: (*other).end,
            cursor: (*other).cursor,
            current_bytecode: (*other).current_bytecode,
            operand_scale: (*other).operand_scale,
            prefix_size: (*other).prefix_size,
            local_heap: ptr::null_mut(),
        }
    }

    #[inline]
    pub unsafe fn update_current_bytecode(this: *mut Self) {
        if (*this).cursor >= (*this).end {
            (*this).cursor = ptr::null_mut();
            (*this).prefix_size = 0;
            (*this).current_bytecode = Bytecode::Illegal;
            rt::dcheck!(Self::done(this));
            return;
        }
        rt::dcheck!(!Self::done(this));
        (*this).current_bytecode = Bytecodes::from_byte(*(*this).cursor);
        if Bytecodes::is_prefix_scaling_bytecode((*this).current_bytecode) {
            (*this).operand_scale = Bytecodes::prefix_bytecode_to_operand_scale((*this).current_bytecode);
            (*this).cursor = (*this).cursor.add(1);
            (*this).current_bytecode = Bytecodes::from_byte(*(*this).cursor);
            rt::dcheck!(!Bytecodes::is_prefix_scaling_bytecode((*this).current_bytecode));
            (*this).prefix_size = 1;
        } else {
            (*this).operand_scale = operand_scale::SINGLE;
            (*this).prefix_size = 0;
        }
    }
}

impl rt::Destroy for BytecodeArrayIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayIterator) { BytecodeArrayIterator::destroy(this) }
}

impl BytecodeArrayIterator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(this: *mut Self, bytecode_array: Handle<BytecodeArray>, initial_offset: i32) {
        (*this).bytecode_array = bytecode_array;
        (*this).start = BytecodeArray::get_first_bytecode_address((*this).bytecode_array.arrow().arrow()) as *mut u8;
        (*this).end = (*this).start.offset(BytecodeArray::length((*this).bytecode_array.arrow().arrow()) as isize);
        (*this).cursor = (*this).start;
        (*this).operand_scale = operand_scale::SINGLE;
        (*this).prefix_size = 0;
        (*this).local_heap = if !LocalHeap::current().is_null() {
            LocalHeap::current()
        } else {
            Isolate::main_thread_local_heap(Isolate::Current())
        };
        LocalHeap::add_gc_epilogue_callback(
            (*this).local_heap,
            Some(Self::update_pointers_callback),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
        Self::update_current_bytecode(this);
        if initial_offset != 0 {
            Self::advance_to(this, initial_offset);
        }
    }

    pub unsafe fn construct_with_no_gc(
        this: *mut Self,
        bytecode_array: Handle<BytecodeArray>,
        initial_offset: i32,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        Self::construct_tagged(this, bytecode_array.deref(), initial_offset, no_gc);
        (*this).bytecode_array = bytecode_array;
    }

    pub unsafe fn construct_tagged(
        this: *mut Self,
        bytecode_array: Tagged<BytecodeArray>,
        initial_offset: i32,
        no_gc: *mut DisallowGarbageCollection,
    ) {
        (*this).bytecode_array = Handle::new();
        (*this).start = BytecodeArray::get_first_bytecode_address(bytecode_array.arrow()) as *mut u8;
        (*this).end = (*this).start.offset(BytecodeArray::length(bytecode_array.arrow()) as isize);
        (*this).cursor = (*this).start;
        (*this).operand_scale = operand_scale::SINGLE;
        (*this).prefix_size = 0;
        (*this).local_heap = ptr::null_mut();
        // Don't add a GC callback, since we're in a no_gc scope.
        Self::update_current_bytecode(this);
        if initial_offset != 0 {
            Self::advance_to(this, initial_offset);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).local_heap.is_null() {
            LocalHeap::remove_gc_epilogue_callback(
                (*this).local_heap,
                Some(Self::update_pointers_callback),
                this as *mut rt::c_void,
            );
        }
    }

    /// Prefer AdvanceTo over set_offset if the new offset is greater than the
    /// current offset as it is more efficient.
    pub unsafe fn advance_to(this: *mut Self, offset: i32) {
        rt::dcheck!(is_in_range_void(
            (*this).cursor.offset(((*this).prefix_size as isize).wrapping_neg()) as *mut rt::c_void,
            (*this).start as *mut rt::c_void,
            (*this).start.offset(offset as isize) as *mut rt::c_void
        ));
        rt::dcheck!(Self::current_offset(this) <= offset);
        while Self::current_offset(this) < offset {
            Self::advance(this);
        }
        // Make sure we're always at a valid offset.
        check_eq!(Self::current_offset(this), offset, c"current_offset() == offset");
    }

    pub unsafe fn set_offset(this: *mut Self, offset: i32) {
        rt::dcheck!(offset >= 0);
        if !is_in_range_void(
            (*this).cursor.offset(((*this).prefix_size as isize).wrapping_neg()) as *mut rt::c_void,
            (*this).start as *mut rt::c_void,
            (*this).start.offset(offset as isize) as *mut rt::c_void,
        ) {
            Self::reset(this);
        }
        // Advance to the given offset instead of just setting cursor.
        // This way, we can guarantee that the offset is always valid.
        Self::advance_to(this, offset);
    }

    pub unsafe fn reset(this: *mut Self) {
        (*this).cursor = (*this).start;
        Self::update_current_bytecode(this);
    }

    /// protected
    pub unsafe fn set_offset_unchecked(this: *mut Self, offset: i32) {
        rt::dcheck!(offset >= 0);
        (*this).cursor = (*this).start.offset(offset as isize);
        Self::update_current_bytecode(this);
    }

    /// Whether the given offset is reachable in this bytecode array.
    pub unsafe fn is_valid_offset(bytecode_array: Handle<BytecodeArray>, offset: i32) -> bool {
        {
            rt::object!(it = Self::construct(bytecode_array, 0));
            while !Self::done(it) {
                if Self::current_offset(it) == offset {
                    return true;
                }
                if Self::current_offset(it) > offset {
                    break;
                }
                Self::advance(it);
            }
        }
        false
    }

    pub unsafe fn is_valid_osr_entry_offset(bytecode_array: Handle<BytecodeArray>, offset: i32) -> bool {
        rt::object!(it = Self::construct(bytecode_array, offset));
        Self::current_bytecode_is_valid_osr_entry(it)
    }

    pub unsafe fn current_bytecode_is_valid_osr_entry(this: *const Self) -> bool {
        matches!(Self::current_bytecode(this), Bytecode::JumpLoop)
    }

    pub unsafe fn apply_debug_break(this: *mut Self) {
        // Get the raw bytecode from the bytecode array. This may give us a
        // scaling prefix, which we can patch with the matching debug-break
        // variant.
        let cursor = (*this).cursor.offset(((*this).prefix_size as isize).wrapping_neg());
        let bytecode = Bytecodes::from_byte(*cursor);
        if Bytecodes::is_debug_break(bytecode) {
            return;
        }
        let debugbreak = Bytecodes::get_debug_break(bytecode);
        *cursor = Bytecodes::to_byte(debugbreak);
    }

    pub unsafe fn get_unsigned_operand(this: *const Self, operand_index: i32, operand_type: OperandType) -> u32 {
        rt::dcheck!(operand_index >= 0);
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(Self::current_bytecode(this)));
        rt::dcheck!(operand_type == Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index));
        rt::dcheck!(Bytecodes::is_unsigned_operand_type(operand_type));
        let operand_start = ((*this).cursor as usize).wrapping_add(Bytecodes::get_operand_offset(
            Self::current_bytecode(this),
            operand_index,
            Self::current_operand_scale(this),
        ) as usize);
        BytecodeDecoder::decode_unsigned_operand(operand_start, operand_type, Self::current_operand_scale(this))
    }

    pub unsafe fn get_signed_operand(this: *const Self, operand_index: i32, operand_type: OperandType) -> i32 {
        rt::dcheck!(operand_index >= 0);
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(Self::current_bytecode(this)));
        rt::dcheck!(operand_type == Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index));
        rt::dcheck!(!Bytecodes::is_unsigned_operand_type(operand_type));
        let operand_start = ((*this).cursor as usize).wrapping_add(Bytecodes::get_operand_offset(
            Self::current_bytecode(this),
            operand_index,
            Self::current_operand_scale(this),
        ) as usize);
        BytecodeDecoder::decode_signed_operand(operand_start, operand_type, Self::current_operand_scale(this))
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::Flag8);
    pub unsafe fn get_flag8_operand(this: *const Self, operand_index: i32) -> u32 {
        Self::get_unsigned_operand(this, operand_index, OperandType::Flag8)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::Flag16);
    pub unsafe fn get_flag16_operand(this: *const Self, operand_index: i32) -> u32 {
        Self::get_unsigned_operand(this, operand_index, OperandType::Flag16)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::UImm);
    pub unsafe fn get_unsigned_immediate_operand(this: *const Self, operand_index: i32) -> u32 {
        Self::get_unsigned_operand(this, operand_index, OperandType::UImm)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::Imm);
    pub unsafe fn get_immediate_operand(this: *const Self, operand_index: i32) -> i32 {
        Self::get_signed_operand(this, operand_index, OperandType::Imm)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::RegCount);
    pub unsafe fn get_register_count_operand(this: *const Self, operand_index: i32) -> u32 {
        Self::get_unsigned_operand(this, operand_index, OperandType::RegCount)
    }

    pub unsafe fn get_constant_pool_index_operand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::ConstantPoolIndex));
        Self::get_unsigned_operand(this, operand_index, operand_type)
    }

    pub unsafe fn get_feedback_slot_operand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::FeedbackSlot));
        Self::get_unsigned_operand(this, operand_index, operand_type)
    }

    pub unsafe fn get_context_slot_operand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::ContextSlot));
        Self::get_unsigned_operand(this, operand_index, operand_type)
    }

    pub unsafe fn get_coverage_slot_operand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::CoverageSlot));
        Self::get_unsigned_operand(this, operand_index, operand_type)
    }

    pub unsafe fn get_slot_operand(this: *const Self, operand_index: i32) -> FeedbackSlot {
        let index = Self::get_feedback_slot_operand(this, operand_index) as i32;
        FeedbackVector::to_slot(index as isize)
    }

    pub unsafe fn get_parameter(this: *const Self, parameter_index: i32) -> Register {
        rt::dcheck!(parameter_index >= 0);
        // The parameter indices are shifted by 1 (receiver is the
        // first entry).
        Register::from_parameter_index(parameter_index.wrapping_add(1))
    }

    pub unsafe fn get_register_operand(this: *const Self, operand_index: i32) -> Register {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        let operand_start = ((*this).cursor as usize).wrapping_add(Bytecodes::get_operand_offset(
            Self::current_bytecode(this),
            operand_index,
            Self::current_operand_scale(this),
        ) as usize);
        BytecodeDecoder::decode_register_operand(operand_start, operand_type, Self::current_operand_scale(this))
    }

    pub unsafe fn get_star_target_register(this: *const Self) -> Register {
        let bytecode = Self::current_bytecode(this);
        rt::dcheck!(Bytecodes::is_any_star(bytecode));
        if Bytecodes::is_short_star(bytecode) {
            Register::from_short_star(bytecode)
        } else {
            Self::get_register_operand(this, 0)
        }
    }

    pub unsafe fn get_register_pair_operand(this: *const Self, operand_index: i32) -> pair<Register, Register> {
        let first = Self::get_register_operand(this, operand_index);
        let second = Register::new(first.index().wrapping_add(1));
        make_pair(first, second)
    }

    pub unsafe fn get_register_list_operand(this: *const Self, operand_index: i32) -> RegisterList {
        let first = Self::get_register_operand(this, operand_index);
        let count = Self::get_register_count_operand(this, operand_index.wrapping_add(1));
        RegisterList::with_first_reg_index(first.index(), count as i32)
    }

    pub unsafe fn get_register_operand_range(this: *const Self, operand_index: i32) -> u32 {
        rt::dcheck!(operand_index <= Bytecodes::number_of_operands(Self::current_bytecode(this)));
        let operand_types = Bytecodes::get_operand_types(Self::current_bytecode(this));
        let operand_type = *operand_types.offset(operand_index as isize);
        rt::dcheck!(Bytecodes::is_register_operand_type(operand_type));
        if matches!(operand_type, OperandType::RegList | OperandType::RegOutList) {
            Self::get_register_count_operand(this, operand_index.wrapping_add(1))
        } else {
            Bytecodes::get_number_of_registers_represented_by(operand_type)
        }
    }

    pub unsafe fn get_runtime_id_operand(this: *const Self, operand_index: i32) -> FunctionId {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::RuntimeId));
        let raw_id = Self::get_unsigned_operand(this, operand_index, operand_type);
        FunctionId::from_raw(raw_id as i32)
    }

    pub unsafe fn get_native_context_index_operand(this: *const Self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::NativeContextIndex));
        Self::get_unsigned_operand(this, operand_index, operand_type)
    }

    pub unsafe fn get_intrinsic_id_operand(this: *const Self, operand_index: i32) -> FunctionId {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::IntrinsicId));
        let raw_id = Self::get_unsigned_operand(this, operand_index, operand_type);
        IntrinsicsHelper::to_runtime_id(IntrinsicId::from_raw(raw_id as i32))
    }

    pub unsafe fn get_abort_reason_operand(this: *const Self, operand_index: i32) -> AbortReason {
        let operand_type = Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::AbortReason));
        AbortReason::from_raw(Self::get_unsigned_operand(this, operand_index, operand_type) as u8)
    }

    pub unsafe fn get_constant_at_index(this: *const Self, index: i32) -> TaggedObject {
        let constant_pool = BytecodeArray::constant_pool(Self::bytecode_array(this).arrow().arrow().arrow());
        check_with_msg!(
            is_in_half_open_range_u32(
                index,
                0,
                *SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
                    constant_pool.arrow() as *const TrustedFixedArrayBase
                ))
            ),
            c"Constant pool index out of bounds"
        );
        TaggedArrayBase::<TrustedFixedArray, Object, TrustedFixedArrayBase>::get(
            constant_pool.arrow() as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
            index as u32,
        )
    }

    pub unsafe fn get_constant_at_index_with_isolate(
        this: *const Self,
        index: i32,
        isolate: *mut Isolate,
    ) -> Handle<Object> {
        handle::<Object, TaggedObject>(Self::get_constant_at_index(this, index), isolate)
    }

    pub unsafe fn get_constant_at_index_with_isolate_local_isolate(
        this: *const Self,
        index: i32,
        isolate: *mut LocalIsolate,
    ) -> Handle<Object> {
        handle_local_isolate::<Object, TaggedObject>(Self::get_constant_at_index(this, index), isolate)
    }

    pub unsafe fn get_constant_at_index_as_smi(this: *const Self, index: i32) -> TaggedSmi {
        let object = Self::get_constant_at_index(this, index);
        check_with_msg!(is_smi_object(object), c"Constant pool entry is not a Smi");
        cast::<Smi, Object, _, _>(object)
    }

    pub unsafe fn get_constant_for_operand(
        this: *const Self,
        operand_index: i32,
        isolate: *mut Isolate,
    ) -> Handle<Object> {
        Self::get_constant_at_index_with_isolate(
            this,
            Self::get_constant_pool_index_operand(this, operand_index) as i32,
            isolate,
        )
    }

    pub unsafe fn get_constant_for_operand_local_isolate(
        this: *const Self,
        operand_index: i32,
        isolate: *mut LocalIsolate,
    ) -> Handle<Object> {
        Self::get_constant_at_index_with_isolate_local_isolate(
            this,
            Self::get_constant_pool_index_operand(this, operand_index) as i32,
            isolate,
        )
    }

    /// Returns the relative offset of the branch target at the current bytecode.
    /// It is an error to call this method if the bytecode is not for a jump or
    /// conditional jump. Returns a negative offset for backward jumps.
    pub unsafe fn get_relative_jump_target_offset(this: *const Self) -> i32 {
        let bytecode = Self::current_bytecode(this);
        if Bytecodes::is_jump_immediate(bytecode) {
            let mut relative_offset = Self::get_unsigned_immediate_operand(this, 0) as i32;
            if matches!(bytecode, Bytecode::JumpLoop) {
                relative_offset = relative_offset.wrapping_neg();
            }
            relative_offset
        } else if Bytecodes::is_jump_constant(bytecode) {
            let smi = Self::get_constant_at_index_as_smi(this, Self::get_constant_pool_index_operand(this, 0) as i32);
            smi.value()
        } else {
            unreachable!()
        }
    }

    /// Returns the absolute offset of the branch target at the current bytecode.
    /// It is an error to call this method if the bytecode is not for a jump or
    /// conditional jump.
    pub unsafe fn get_jump_target_offset(this: *const Self) -> i32 {
        Self::get_absolute_offset(this, Self::get_relative_jump_target_offset(this))
    }

    /// Returns an iterator over the absolute offsets of the targets of the current
    /// switch bytecode's jump table. It is an error to call this method if the
    /// bytecode is not a switch.
    pub unsafe fn get_jump_table_target_offsets(this: *const Self) -> JumpTableTargetOffsets {
        let table_start: u32;
        let table_size: u32;
        let case_value_base: i32;
        if matches!(Self::current_bytecode(this), Bytecode::SwitchOnGeneratorState) {
            table_start = Self::get_constant_pool_index_operand(this, 1);
            table_size = Self::get_unsigned_immediate_operand(this, 2);
            case_value_base = 0;
        } else {
            rt::dcheck!(matches!(Self::current_bytecode(this), Bytecode::SwitchOnSmiNoFeedback));
            table_start = Self::get_constant_pool_index_operand(this, 0);
            table_size = Self::get_unsigned_immediate_operand(this, 1);
            case_value_base = Self::get_immediate_operand(this, 2);
        }
        {
            rt::local!(
                v = JumpTableTargetOffsets::construct(this, table_start as i32, table_size as i32, case_value_base)
            );
            *v
        }
    }

    /// Returns the absolute offset of the bytecode at the given relative offset
    /// from the current bytecode.
    pub unsafe fn get_absolute_offset(this: *const Self, relative_offset: i32) -> i32 {
        Self::current_offset(this).wrapping_add(relative_offset).wrapping_add((*this).prefix_size)
    }

    // DCHECK(!bytecode_array.is_null());
    pub unsafe fn print_current_bytecode_to(this: *const Self, os: *mut ostream) -> *mut ostream {
        BytecodeDecoder::decode(
            os,
            (*this).cursor.offset(((*this).prefix_size as isize).wrapping_neg()),
            BytecodeArray::constant_pool((*this).bytecode_array.arrow().arrow()),
            true,
        )
    }

    pub unsafe fn update_pointers(this: *mut Self) {
        rt::dcheck!(!(*this).bytecode_array.base.is_null());
        let start = BytecodeArray::get_first_bytecode_address((*this).bytecode_array.arrow().arrow()) as *mut u8;
        if start != (*this).start {
            (*this).start = start;
            let end = start.offset(BytecodeArray::length((*this).bytecode_array.arrow().arrow()) as isize);
            if !(*this).cursor.is_null() {
                let distance_to_end = rt::ptr_diff((*this).end, (*this).cursor) as usize;
                (*this).cursor = end.offset((distance_to_end as isize).wrapping_neg());
            }
            (*this).end = end;
        }
    }

    pub unsafe fn get_embedded_feedback(this: *const Self, operand_index: i32) -> u8 {
        rt::dcheck!(operand_index >= 0);
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(Self::current_bytecode(this)));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type(Self::current_bytecode(this), operand_index),
            OperandType::EmbeddedFeedback
        ));
        let embedded_feedback_start =
            ((*this).cursor as usize).wrapping_add(Self::current_operand_offset(this, operand_index) as usize);
        BytecodeDecoder::racy_decode_embedded_feedback(embedded_feedback_start)
    }
}

impl EmbeddedFeedbackHintTraitsCompareOperationFeedback {
    pub unsafe fn from_feedback(feedback_value: u32) -> CompareOperationHint {
        compare_operation_hint_from_feedback(feedback_value as i32)
    }
}

impl EmbeddedFeedbackHintTraitsBinaryOperationFeedback {
    pub unsafe fn from_feedback(feedback_value: u32) -> BinaryOperationHint {
        binary_operation_hint_from_feedback(feedback_value as i32)
    }
}

impl BytecodeArrayIterator {
    pub unsafe fn get_embedded_operation_hint_binary_operation_feedback(this: *mut Self) -> BinaryOperationHint {
        // DCHECK(Traits::IsWithEmbeddedFeedbackOp(current_bytecode()));
        let operand_index: i32 = if Bytecodes::is_unary_op_with_embedded_feedback(Self::current_bytecode(this)) {
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX
        } else {
            EMBEDDED_FEEDBACK_OPERAND_INDEX
        };
        let type_feedback = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            Self::get_embedded_feedback(this, operand_index),
        )) as u32;
        EmbeddedFeedbackHintTraitsBinaryOperationFeedback::from_feedback(type_feedback)
    }

    pub unsafe fn get_embedded_operation_hint_compare_operation_feedback(this: *mut Self) -> CompareOperationHint {
        // DCHECK(Traits::IsWithEmbeddedFeedbackOp(current_bytecode()));
        let operand_index: i32 = if Bytecodes::is_unary_op_with_embedded_feedback(Self::current_bytecode(this)) {
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX
        } else {
            EMBEDDED_FEEDBACK_OPERAND_INDEX
        };
        let type_feedback = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            Self::get_embedded_feedback(this, operand_index),
        )) as u32;
        EmbeddedFeedbackHintTraitsCompareOperationFeedback::from_feedback(type_feedback)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::EmbeddedFeedback);
    pub unsafe fn get_embedded_feedback_offset(this: *const Self, operand_index: i32) -> i32 {
        (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG)
            .wrapping_add(Self::current_offset(this))
            .wrapping_add((*this).prefix_size)
            .wrapping_add(Self::current_operand_offset(this, operand_index))
    }
}

impl JumpTableTargetOffsets {
    pub unsafe fn construct(
        this: *mut Self,
        iterator: *const BytecodeArrayIterator,
        table_start: i32,
        table_size: i32,
        case_value_base: i32,
    ) {
        (*this).iterator = iterator;
        (*this).table_start = table_start;
        (*this).table_size = table_size;
        (*this).case_value_base = case_value_base;
    }

    pub unsafe fn begin(this: *const Self) -> JumpTableTargetOffsetsIterator {
        rt::local!(
            v = JumpTableTargetOffsetsIterator::construct(
                (*this).case_value_base,
                (*this).table_start,
                (*this).table_start.wrapping_add((*this).table_size),
                (*this).iterator
            )
        );
        *v
    }

    pub unsafe fn end(this: *const Self) -> JumpTableTargetOffsetsIterator {
        rt::local!(
            v = JumpTableTargetOffsetsIterator::construct(
                (*this).case_value_base.wrapping_add((*this).table_size),
                (*this).table_start.wrapping_add((*this).table_size),
                (*this).table_start.wrapping_add((*this).table_size),
                (*this).iterator
            )
        );
        *v
    }

    pub unsafe fn size(this: *const Self) -> i32 { (*this).table_size }
}

impl JumpTableTargetOffsetsIterator {
    pub unsafe fn construct(
        this: *mut Self,
        case_value: i32,
        table_offset: i32,
        table_end: i32,
        iterator: *const BytecodeArrayIterator,
    ) {
        (*this).iterator = iterator;
        (*this).current = TaggedSmi::new();
        (*this).index = case_value;
        (*this).table_offset = table_offset;
        (*this).table_end = table_end;
    }

    // DCHECK_LT(table_offset, table_end);
    pub unsafe fn deref(this: *mut Self) -> JumpTableTargetOffset {
        JumpTableTargetOffset {
            case_value: (*this).index,
            target_offset: BytecodeArrayIterator::get_absolute_offset(
                (*this).iterator,
                Smi::to_int(TaggedObject::from_tagged_impl(
                    BytecodeArrayIterator::get_constant_at_index_as_smi((*this).iterator, (*this).table_offset).base,
                )),
            ),
        }
    }

    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::dcheck!((*this).table_offset < (*this).table_end);
        (*this).table_offset = (*this).table_offset.wrapping_add(1);
        (*this).index = (*this).index.wrapping_add(1);
        this
    }

    // DCHECK_EQ(iterator, other.iterator);
    // DCHECK_EQ(table_end, other.table_end);
    // DCHECK_EQ(index - other.index, table_offset - other.table_offset);
    pub unsafe fn ne(this: *mut Self, other: *const Self) -> bool { (*this).index != (*other).index }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/interpreter/bytecode_array_iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
