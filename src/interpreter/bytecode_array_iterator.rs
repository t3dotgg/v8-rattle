// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-array-iterator.cc, src/interpreter/bytecode-array-iterator.h

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::ostream::ostream;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::bounds::{is_in_half_open_range_u32, is_in_range_void};
use crate::src::base::logging::{check_eq, check_with_msg, unreachable};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedbackTypeIndex, CompareOperationFeedback,
    CompareOperationFeedbackTypeIndex, EMBEDDED_FEEDBACK_OPERAND_INDEX, UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle, handle_local_isolate};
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
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffset {
    pub case_value: i32,
    pub target_offset: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffsets {
    pub iterator: Ptr<BytecodeArrayIterator>,
    pub table_start: i32,
    pub table_size: i32,
    pub case_value_base: i32,
}

/// Minimal iterator implementation for use in ranged-for.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableTargetOffsetsIterator {
    pub iterator: Ptr<BytecodeArrayIterator>,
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
    pub bytecode_array: Handle_2<BytecodeArray>,
    pub start: Ptr<u8>,
    pub end: Ptr<u8>,
    /// The cursor always points to the active bytecode. If there's a prefix, the
    /// prefix is at (cursor - 1).
    pub cursor: Ptr<u8>,
    pub current_bytecode: Bytecode,
    pub operand_scale: OperandScale,
    pub prefix_size: i32,
    pub local_heap: Ptr<LocalHeap>,
}

impl BytecodeArrayIterator {
    #[inline]
    pub unsafe fn clone(&self, ret: Ptr<Self>, no_gc: DisallowGarbageCollection) {
        *ret.m() = Self::new(self.p(), no_gc);
    }

    #[inline]
    pub unsafe fn advance(&self) {
        self.m().cursor = self.cursor.offset(self.current_bytecode_size_without_prefix() as isize);
        self.update_current_bytecode();
    }

    #[inline]
    pub unsafe fn current_bytecode(&self) -> Bytecode { self.current_bytecode }

    #[inline]
    pub unsafe fn current_bytecode_size(&self) -> i32 {
        self.prefix_size.wrapping_add(self.current_bytecode_size_without_prefix())
    }

    #[inline]
    pub unsafe fn current_bytecode_size_without_prefix(&self) -> i32 {
        Bytecodes::size(self.current_bytecode, self.current_operand_scale())
    }

    #[inline]
    // DCHECK(!done());
    pub unsafe fn current_offset(&self) -> i32 {
        (rt::ptr_diff(self.cursor, self.start) as i32).wrapping_sub(self.prefix_size)
    }

    #[inline]
    pub unsafe fn current_operand_offset(&self, operand_index: i32) -> i32 {
        Bytecodes::get_operand_offset(self.current_bytecode(), operand_index, self.current_operand_scale())
    }

    #[inline]
    pub unsafe fn next_offset(&self) -> i32 { self.current_offset().wrapping_add(self.current_bytecode_size()) }

    #[inline]
    pub unsafe fn current_operand_scale(&self) -> OperandScale { self.operand_scale }

    #[inline]
    // DCHECK(!bytecode_array.is_null());
    pub unsafe fn bytecode_array(&self) -> DirectHandle<BytecodeArray> {
        DirectHandle::from_handle(self.bytecode_array)
    }

    #[inline]
    pub unsafe fn update_pointers_callback(iterator: Ptr<rt::c_void>) { iterator.cast::<Self>().update_pointers(); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_callback_plain(p0: *mut rt::c_void) { Self::update_pointers_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn done(&self) -> bool { self.cursor.is_null() }

    #[inline]
    pub unsafe fn new(other: Ptr<Self>, no_gc: DisallowGarbageCollection) -> Self {
        Self {
            bytecode_array: other.bytecode_array,
            start: other.start,
            end: other.end,
            cursor: other.cursor,
            current_bytecode: other.current_bytecode,
            operand_scale: other.operand_scale,
            prefix_size: other.prefix_size,
            local_heap: Ptr::null(),
        }
    }

    #[inline]
    pub unsafe fn update_current_bytecode(&self) {
        if self.cursor >= self.end {
            self.m().cursor = Ptr::null();
            self.m().prefix_size = 0;
            self.m().current_bytecode = Bytecode::Illegal;
            rt::dcheck!(self.done());
            return;
        }
        rt::dcheck!(!self.done());
        self.m().current_bytecode = Bytecodes::from_byte(*self.cursor);
        if Bytecodes::is_prefix_scaling_bytecode(self.current_bytecode) {
            self.m().operand_scale = Bytecodes::prefix_bytecode_to_operand_scale(self.current_bytecode);
            self.m().cursor = self.cursor.add(1);
            self.m().current_bytecode = Bytecodes::from_byte(*self.cursor);
            rt::dcheck!(!Bytecodes::is_prefix_scaling_bytecode(self.current_bytecode));
            self.m().prefix_size = 1;
        } else {
            self.m().operand_scale = operand_scale::SINGLE;
            self.m().prefix_size = 0;
        }
    }
}

impl rt::Destroy for BytecodeArrayIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeArrayIterator) { BytecodeArrayIterator::destroy(&*this) }
}

impl BytecodeArrayIterator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, bytecode_array: Handle_2<BytecodeArray>, initial_offset: i32) {
        self.m().bytecode_array = bytecode_array;
        self.m().start = Ptr::new(self.bytecode_array.get_first_bytecode_address() as *mut u8);
        self.m().end = self.start.offset(self.bytecode_array.length() as isize);
        self.m().cursor = self.start;
        self.m().operand_scale = operand_scale::SINGLE;
        self.m().prefix_size = 0;
        self.m().local_heap = if !LocalHeap::current().is_null() {
            LocalHeap::current()
        } else {
            Isolate::Current().main_thread_local_heap()
        };
        self.local_heap.add_gc_epilogue_callback(
            Some(Self::update_pointers_callback_plain),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
        self.update_current_bytecode();
        if initial_offset != 0 {
            self.advance_to(initial_offset);
        }
    }

    pub unsafe fn construct_with_no_gc(
        &self,
        bytecode_array: Handle_2<BytecodeArray>,
        initial_offset: i32,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        self.construct_tagged(bytecode_array.deref(), initial_offset, no_gc);
        self.m().bytecode_array = bytecode_array;
    }

    pub unsafe fn construct_tagged(
        &self,
        bytecode_array: Tagged<BytecodeArray>,
        initial_offset: i32,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        self.m().bytecode_array = Handle_2::<BytecodeArray>::new();
        self.m().start = Ptr::new(bytecode_array.get_first_bytecode_address() as *mut u8);
        self.m().end = self.start.offset(bytecode_array.length() as isize);
        self.m().cursor = self.start;
        self.m().operand_scale = operand_scale::SINGLE;
        self.m().prefix_size = 0;
        self.m().local_heap = Ptr::null();
        // Don't add a GC callback, since we're in a no_gc scope.
        self.update_current_bytecode();
        if initial_offset != 0 {
            self.advance_to(initial_offset);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        if !self.local_heap.is_null() {
            self.local_heap.remove_gc_epilogue_callback(Some(Self::update_pointers_callback_plain), self.p().cast());
        }
    }

    /// Prefer AdvanceTo over set_offset if the new offset is greater than the
    /// current offset as it is more efficient.
    pub unsafe fn advance_to(&self, offset: i32) {
        rt::dcheck!(is_in_range_void(
            self.cursor.offset((self.prefix_size as isize).wrapping_neg()).cast(),
            self.start.cast(),
            self.start.offset(offset as isize).cast()
        ));
        rt::dcheck!(self.current_offset() <= offset);
        while self.current_offset() < offset {
            self.advance();
        }
        // Make sure we're always at a valid offset.
        check_eq!(self.current_offset(), offset, c"current_offset() == offset");
    }

    pub unsafe fn set_offset(&self, offset: i32) {
        rt::dcheck!(offset >= 0);
        if !is_in_range_void(
            self.cursor.offset((self.prefix_size as isize).wrapping_neg()).cast(),
            self.start.cast(),
            self.start.offset(offset as isize).cast(),
        ) {
            self.reset();
        }
        // Advance to the given offset instead of just setting cursor.
        // This way, we can guarantee that the offset is always valid.
        self.advance_to(offset);
    }

    pub unsafe fn reset(&self) {
        self.m().cursor = self.start;
        self.update_current_bytecode();
    }

    /// protected
    pub unsafe fn set_offset_unchecked(&self, offset: i32) {
        rt::dcheck!(offset >= 0);
        self.m().cursor = self.start.offset(offset as isize);
        self.update_current_bytecode();
    }

    /// Whether the given offset is reachable in this bytecode array.
    pub unsafe fn is_valid_offset(bytecode_array: Handle_2<BytecodeArray>, offset: i32) -> bool {
        {
            rt::object!(it = Self::construct(bytecode_array, 0));
            while !it.done() {
                if it.current_offset() == offset {
                    return true;
                }
                if it.current_offset() > offset {
                    break;
                }
                it.advance();
            }
        }
        false
    }

    pub unsafe fn is_valid_osr_entry_offset(bytecode_array: Handle_2<BytecodeArray>, offset: i32) -> bool {
        rt::object!(it = Self::construct(bytecode_array, offset));
        it.current_bytecode_is_valid_osr_entry()
    }

    pub unsafe fn current_bytecode_is_valid_osr_entry(&self) -> bool {
        matches!(self.current_bytecode(), Bytecode::JumpLoop)
    }

    pub unsafe fn apply_debug_break(&self) {
        // Get the raw bytecode from the bytecode array. This may give us a
        // scaling prefix, which we can patch with the matching debug-break
        // variant.
        let cursor = self.cursor.offset((self.prefix_size as isize).wrapping_neg());
        let bytecode = Bytecodes::from_byte(*cursor);
        if Bytecodes::is_debug_break(bytecode) {
            return;
        }
        let debugbreak = Bytecodes::get_debug_break(bytecode);
        *cursor.m() = Bytecodes::to_byte(debugbreak);
    }

    pub unsafe fn get_unsigned_operand(&self, operand_index: i32, operand_type: OperandType) -> u32 {
        rt::dcheck!(operand_index >= 0);
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.current_bytecode()));
        rt::dcheck!(operand_type == Bytecodes::get_operand_type(self.current_bytecode(), operand_index));
        rt::dcheck!(Bytecodes::is_unsigned_operand_type(operand_type));
        let operand_start = (self.cursor.raw() as usize).wrapping_add(Bytecodes::get_operand_offset(
            self.current_bytecode(),
            operand_index,
            self.current_operand_scale(),
        ) as usize);
        BytecodeDecoder::decode_unsigned_operand(operand_start, operand_type, self.current_operand_scale())
    }

    pub unsafe fn get_signed_operand(&self, operand_index: i32, operand_type: OperandType) -> i32 {
        rt::dcheck!(operand_index >= 0);
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.current_bytecode()));
        rt::dcheck!(operand_type == Bytecodes::get_operand_type(self.current_bytecode(), operand_index));
        rt::dcheck!(!Bytecodes::is_unsigned_operand_type(operand_type));
        let operand_start = (self.cursor.raw() as usize).wrapping_add(Bytecodes::get_operand_offset(
            self.current_bytecode(),
            operand_index,
            self.current_operand_scale(),
        ) as usize);
        BytecodeDecoder::decode_signed_operand(operand_start, operand_type, self.current_operand_scale())
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::Flag8);
    pub unsafe fn get_flag8_operand(&self, operand_index: i32) -> u32 {
        self.get_unsigned_operand(operand_index, OperandType::Flag8)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::Flag16);
    pub unsafe fn get_flag16_operand(&self, operand_index: i32) -> u32 {
        self.get_unsigned_operand(operand_index, OperandType::Flag16)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::UImm);
    pub unsafe fn get_unsigned_immediate_operand(&self, operand_index: i32) -> u32 {
        self.get_unsigned_operand(operand_index, OperandType::UImm)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::Imm);
    pub unsafe fn get_immediate_operand(&self, operand_index: i32) -> i32 {
        self.get_signed_operand(operand_index, OperandType::Imm)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::RegCount);
    pub unsafe fn get_register_count_operand(&self, operand_index: i32) -> u32 {
        self.get_unsigned_operand(operand_index, OperandType::RegCount)
    }

    pub unsafe fn get_constant_pool_index_operand(&self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::ConstantPoolIndex));
        self.get_unsigned_operand(operand_index, operand_type)
    }

    pub unsafe fn get_feedback_slot_operand(&self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::FeedbackSlot));
        self.get_unsigned_operand(operand_index, operand_type)
    }

    pub unsafe fn get_context_slot_operand(&self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::ContextSlot));
        self.get_unsigned_operand(operand_index, operand_type)
    }

    pub unsafe fn get_coverage_slot_operand(&self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::CoverageSlot));
        self.get_unsigned_operand(operand_index, operand_type)
    }

    pub unsafe fn get_slot_operand(&self, operand_index: i32) -> FeedbackSlot {
        let index = self.get_feedback_slot_operand(operand_index) as i32;
        FeedbackVector::to_slot(index as isize)
    }

    pub unsafe fn get_parameter(&self, parameter_index: i32) -> Register {
        rt::dcheck!(parameter_index >= 0);
        // The parameter indices are shifted by 1 (receiver is the
        // first entry).
        Register::from_parameter_index(parameter_index.wrapping_add(1))
    }

    pub unsafe fn get_register_operand(&self, operand_index: i32) -> Register {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        let operand_start = (self.cursor.raw() as usize).wrapping_add(Bytecodes::get_operand_offset(
            self.current_bytecode(),
            operand_index,
            self.current_operand_scale(),
        ) as usize);
        BytecodeDecoder::decode_register_operand(operand_start, operand_type, self.current_operand_scale())
    }

    pub unsafe fn get_star_target_register(&self) -> Register {
        let bytecode = self.current_bytecode();
        rt::dcheck!(Bytecodes::is_any_star(bytecode));
        if Bytecodes::is_short_star(bytecode) {
            Register::from_short_star(bytecode)
        } else {
            self.get_register_operand(0)
        }
    }

    pub unsafe fn get_register_pair_operand(&self, operand_index: i32) -> pair<Register, Register> {
        let first = self.get_register_operand(operand_index);
        let second = Register::new(first.index().wrapping_add(1));
        make_pair::<Ptr<Register>, Ptr<Register>, _, _, _, _>(first, second)
    }

    pub unsafe fn get_register_list_operand(&self, operand_index: i32) -> RegisterList {
        let first = self.get_register_operand(operand_index);
        let count = self.get_register_count_operand(operand_index.wrapping_add(1));
        RegisterList::with_first_reg_index(first.index(), count as i32)
    }

    pub unsafe fn get_register_operand_range(&self, operand_index: i32) -> u32 {
        rt::dcheck!(operand_index <= Bytecodes::number_of_operands(self.current_bytecode()));
        let operand_types = Bytecodes::get_operand_types(self.current_bytecode());
        let operand_type = *operand_types.offset(operand_index as isize);
        rt::dcheck!(Bytecodes::is_register_operand_type(operand_type));
        if matches!(operand_type, OperandType::RegList | OperandType::RegOutList) {
            self.get_register_count_operand(operand_index.wrapping_add(1))
        } else {
            Bytecodes::get_number_of_registers_represented_by(operand_type)
        }
    }

    pub unsafe fn get_runtime_id_operand(&self, operand_index: i32) -> FunctionId {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::RuntimeId));
        let raw_id = self.get_unsigned_operand(operand_index, operand_type);
        FunctionId::from_raw(raw_id as i32)
    }

    pub unsafe fn get_native_context_index_operand(&self, operand_index: i32) -> u32 {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::NativeContextIndex));
        self.get_unsigned_operand(operand_index, operand_type)
    }

    pub unsafe fn get_intrinsic_id_operand(&self, operand_index: i32) -> FunctionId {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::IntrinsicId));
        let raw_id = self.get_unsigned_operand(operand_index, operand_type);
        IntrinsicsHelper::to_runtime_id(IntrinsicId::from_raw(raw_id as i32))
    }

    pub unsafe fn get_abort_reason_operand(&self, operand_index: i32) -> AbortReason {
        let operand_type = Bytecodes::get_operand_type(self.current_bytecode(), operand_index);
        rt::dcheck!(matches!(operand_type, OperandType::AbortReason));
        AbortReason::from_raw(self.get_unsigned_operand(operand_index, operand_type) as u8)
    }

    pub unsafe fn get_constant_at_index(&self, index: i32) -> TaggedObject {
        let constant_pool = self.bytecode_array().constant_pool();
        check_with_msg!(
            is_in_half_open_range_u32(index, 0, *Ptr::to(&mut constant_pool.ulength()).value_move()),
            c"Constant pool index out of bounds"
        );
        constant_pool.get(index as u32)
    }

    pub unsafe fn get_constant_at_index_with_isolate(&self, index: i32, isolate: Ptr<Isolate>) -> Handle<Object> {
        handle(self.get_constant_at_index(index), isolate)
    }

    pub unsafe fn get_constant_at_index_with_isolate_local_isolate(
        &self,
        index: i32,
        isolate: Ptr<LocalIsolate>,
    ) -> Handle<Object> {
        handle_local_isolate(self.get_constant_at_index(index), isolate)
    }

    pub unsafe fn get_constant_at_index_as_smi(&self, index: i32) -> TaggedSmi {
        let object = self.get_constant_at_index(index);
        check_with_msg!(is_smi_object(object), c"Constant pool entry is not a Smi");
        cast::<Smi, Object, _, _>(object)
    }

    pub unsafe fn get_constant_for_operand(&self, operand_index: i32, isolate: Ptr<Isolate>) -> Handle<Object> {
        self.get_constant_at_index_with_isolate(self.get_constant_pool_index_operand(operand_index) as i32, isolate)
    }

    pub unsafe fn get_constant_for_operand_local_isolate(
        &self,
        operand_index: i32,
        isolate: Ptr<LocalIsolate>,
    ) -> Handle<Object> {
        self.get_constant_at_index_with_isolate_local_isolate(
            self.get_constant_pool_index_operand(operand_index) as i32,
            isolate,
        )
    }

    /// Returns the relative offset of the branch target at the current bytecode.
    /// It is an error to call this method if the bytecode is not for a jump or
    /// conditional jump. Returns a negative offset for backward jumps.
    pub unsafe fn get_relative_jump_target_offset(&self) -> i32 {
        let bytecode = self.current_bytecode();
        if Bytecodes::is_jump_immediate(bytecode) {
            let mut relative_offset = self.get_unsigned_immediate_operand(0) as i32;
            if matches!(bytecode, Bytecode::JumpLoop) {
                relative_offset = relative_offset.wrapping_neg();
            }
            relative_offset
        } else if Bytecodes::is_jump_constant(bytecode) {
            let smi = self.get_constant_at_index_as_smi(self.get_constant_pool_index_operand(0) as i32);
            smi.value()
        } else {
            unreachable!()
        }
    }

    /// Returns the absolute offset of the branch target at the current bytecode.
    /// It is an error to call this method if the bytecode is not for a jump or
    /// conditional jump.
    pub unsafe fn get_jump_target_offset(&self) -> i32 {
        self.get_absolute_offset(self.get_relative_jump_target_offset())
    }

    /// Returns an iterator over the absolute offsets of the targets of the current
    /// switch bytecode's jump table. It is an error to call this method if the
    /// bytecode is not a switch.
    pub unsafe fn get_jump_table_target_offsets(&self) -> JumpTableTargetOffsets {
        let table_start: u32;
        let table_size: u32;
        let case_value_base: i32;
        if matches!(self.current_bytecode(), Bytecode::SwitchOnGeneratorState) {
            table_start = self.get_constant_pool_index_operand(1);
            table_size = self.get_unsigned_immediate_operand(2);
            case_value_base = 0;
        } else {
            rt::dcheck!(matches!(self.current_bytecode(), Bytecode::SwitchOnSmiNoFeedback));
            table_start = self.get_constant_pool_index_operand(0);
            table_size = self.get_unsigned_immediate_operand(1);
            case_value_base = self.get_immediate_operand(2);
        }
        rt::local!(
            v = JumpTableTargetOffsets::construct(self.p(), table_start as i32, table_size as i32, case_value_base)
        );
        *v
    }

    /// Returns the absolute offset of the bytecode at the given relative offset
    /// from the current bytecode.
    pub unsafe fn get_absolute_offset(&self, relative_offset: i32) -> i32 {
        self.current_offset().wrapping_add(relative_offset).wrapping_add(self.prefix_size)
    }

    // DCHECK(!bytecode_array.is_null());
    pub unsafe fn print_current_bytecode_to(&self, os: Ptr<ostream>) -> Ptr<ostream> {
        BytecodeDecoder::decode(
            os,
            self.cursor.offset((self.prefix_size as isize).wrapping_neg()),
            self.bytecode_array.constant_pool(),
            true,
        )
    }

    pub unsafe fn update_pointers(&self) {
        rt::dcheck!(!self.bytecode_array.base.is_null());
        let start = Ptr::new(self.bytecode_array.get_first_bytecode_address() as *mut u8);
        if start != self.start {
            self.m().start = start;
            let end = start.offset(self.bytecode_array.length() as isize);
            if !self.cursor.is_null() {
                let distance_to_end = rt::ptr_diff(self.end, self.cursor) as usize;
                self.m().cursor = end.offset((distance_to_end as isize).wrapping_neg());
            }
            self.m().end = end;
        }
    }

    pub unsafe fn get_embedded_feedback(&self, operand_index: i32) -> u8 {
        rt::dcheck!(operand_index >= 0);
        rt::dcheck!(operand_index < Bytecodes::number_of_operands(self.current_bytecode()));
        rt::dcheck!(matches!(
            Bytecodes::get_operand_type(self.current_bytecode(), operand_index),
            OperandType::EmbeddedFeedback
        ));
        let embedded_feedback_start =
            (self.cursor.raw() as usize).wrapping_add(self.current_operand_offset(operand_index) as usize);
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
    pub unsafe fn get_embedded_operation_hint_binary_operation_feedback(&self) -> BinaryOperationHint {
        // DCHECK(Traits::IsWithEmbeddedFeedbackOp(current_bytecode()));
        let operand_index: i32 = if Bytecodes::is_unary_op_with_embedded_feedback(self.current_bytecode()) {
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX
        } else {
            EMBEDDED_FEEDBACK_OPERAND_INDEX
        };
        let type_feedback = BinaryOperationFeedback::decode_type_index(BinaryOperationFeedbackTypeIndex::from_raw(
            self.get_embedded_feedback(operand_index),
        )) as u32;
        EmbeddedFeedbackHintTraitsBinaryOperationFeedback::from_feedback(type_feedback)
    }

    pub unsafe fn get_embedded_operation_hint_compare_operation_feedback(&self) -> CompareOperationHint {
        // DCHECK(Traits::IsWithEmbeddedFeedbackOp(current_bytecode()));
        let operand_index: i32 = if Bytecodes::is_unary_op_with_embedded_feedback(self.current_bytecode()) {
            UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX
        } else {
            EMBEDDED_FEEDBACK_OPERAND_INDEX
        };
        let type_feedback = CompareOperationFeedback::decode_type_index(CompareOperationFeedbackTypeIndex::from_raw(
            self.get_embedded_feedback(operand_index),
        )) as u32;
        EmbeddedFeedbackHintTraitsCompareOperationFeedback::from_feedback(type_feedback)
    }

    // DCHECK_EQ(Bytecodes::get_operand_type(current_bytecode(), operand_index), OperandType::EmbeddedFeedback);
    pub unsafe fn get_embedded_feedback_offset(&self, operand_index: i32) -> i32 {
        (BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG)
            .wrapping_add(self.current_offset())
            .wrapping_add(self.prefix_size)
            .wrapping_add(self.current_operand_offset(operand_index))
    }
}

impl JumpTableTargetOffsets {
    pub unsafe fn construct(
        &self,
        iterator: Ptr<BytecodeArrayIterator>,
        table_start: i32,
        table_size: i32,
        case_value_base: i32,
    ) {
        self.m().iterator = iterator;
        self.m().table_start = table_start;
        self.m().table_size = table_size;
        self.m().case_value_base = case_value_base;
    }

    pub unsafe fn begin(&self) -> JumpTableTargetOffsetsIterator {
        rt::local!(
            v = JumpTableTargetOffsetsIterator::construct(
                self.case_value_base,
                self.table_start,
                self.table_start.wrapping_add(self.table_size),
                self.iterator
            )
        );
        *v
    }

    pub unsafe fn end(&self) -> JumpTableTargetOffsetsIterator {
        rt::local!(
            v = JumpTableTargetOffsetsIterator::construct(
                self.case_value_base.wrapping_add(self.table_size),
                self.table_start.wrapping_add(self.table_size),
                self.table_start.wrapping_add(self.table_size),
                self.iterator
            )
        );
        *v
    }

    pub unsafe fn size(&self) -> i32 { self.table_size }
}

impl JumpTableTargetOffsetsIterator {
    pub unsafe fn construct(
        &self,
        case_value: i32,
        table_offset: i32,
        table_end: i32,
        iterator: Ptr<BytecodeArrayIterator>,
    ) {
        self.m().iterator = iterator;
        self.m().current = TaggedSmi::new();
        self.m().index = case_value;
        self.m().table_offset = table_offset;
        self.m().table_end = table_end;
    }

    // DCHECK_LT(table_offset, table_end);
    pub unsafe fn deref(&self) -> JumpTableTargetOffset {
        JumpTableTargetOffset {
            case_value: self.index,
            target_offset: self.iterator.get_absolute_offset(Smi::to_int(TaggedObject::from_tagged_impl(
                self.iterator.get_constant_at_index_as_smi(self.table_offset).base,
            ))),
        }
    }

    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(self.table_offset < self.table_end);
        self.m().table_offset = self.table_offset.wrapping_add(1);
        self.m().index = self.index.wrapping_add(1);
        self.p()
    }

    // DCHECK_EQ(iterator, other.iterator);
    // DCHECK_EQ(table_end, other.table_end);
    // DCHECK_EQ(index - other.index, table_offset - other.table_offset);
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { self.index != other.index }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/interpreter/bytecode_array_iterator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
