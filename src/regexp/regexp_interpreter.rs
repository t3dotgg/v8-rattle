// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-interpreter.cc, src/regexp/regexp-interpreter.h

use crate::lib::algorithm::CallWithOps;
use crate::lib::memory::allocator;
use crate::lib::tuple::{
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable, TupleBytecodeOperandNamesOperandCpOffsetChar2,
    TupleBytecodeOperandNamesOperandCpOffsetMask, TupleBytecodeOperandNamesOperandCpOffsetTable,
    TupleBytecodeOperandNamesOperandIntegralConstant, TupleBytecodeOperandNamesOperandOnEqualCharacter,
    TupleBytecodeOperandNamesOperandOnEqualCharacters, TupleBytecodeOperandNamesOperandOnFailure,
    TupleBytecodeOperandNamesOperandOnFailure_2, TupleBytecodeOperandNamesOperandOnFailure_3,
    TupleBytecodeOperandNamesOperandOnGreaterOrEqual, TupleBytecodeOperandNamesOperandOnInRange,
    TupleBytecodeOperandNamesOperandOnLessThan, TupleBytecodeOperandNamesOperandOnNotEqualCharacter,
    TupleBytecodeOperandNamesOperandOnNotEqualCharacters, TupleBytecodeOperandNamesOperandOnNotInRange,
    TupleBytecodeOperandNamesOperand_2, TupleI16I32Str, TupleI16I32U16, TupleI16Str, TupleI16U16U32, TupleI16U32U32,
    TupleI32_2, TupleImplBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
    TupleImplBytecodeOperandNamesOperandCpOffsetChar2, TupleImplBytecodeOperandNamesOperandCpOffsetMask,
    TupleImplBytecodeOperandNamesOperandCpOffsetTable, TupleImplBytecodeOperandNamesOperandOnEqualCharacter,
    TupleImplBytecodeOperandNamesOperandOnEqualCharacters, TupleImplBytecodeOperandNamesOperandOnFailure,
    TupleImplBytecodeOperandNamesOperandOnFailure_2, TupleImplBytecodeOperandNamesOperandOnFailure_3,
    TupleImplBytecodeOperandNamesOperandOnGreaterOrEqual, TupleImplBytecodeOperandNamesOperandOnInRange,
    TupleImplBytecodeOperandNamesOperandOnLessThan, TupleImplBytecodeOperandNamesOperandOnNotEqualCharacter,
    TupleImplBytecodeOperandNamesOperandOnNotEqualCharacters, TupleImplBytecodeOperandNamesOperandOnNotInRange,
    TupleImplUsizeBytecodeOperandNamesOperand, apply, apply_4, apply_move, apply_move_2,
    apply_move_bytecode_operand_names_operand, apply_move_bytecode_operand_names_operand_2,
    apply_move_bytecode_operand_names_operand_3, apply_raw_match_closure, make_tuple, make_tuple_10, make_tuple_13,
    make_tuple_2, make_tuple_5, make_tuple_7, make_tuple_8, make_tuple_9, tuple, tuple_1_5, tuple_4,
};
use crate::lib::type_traits::{
    CallWith12Ops_2, CallWith3Args, CallWith4Ops, CallWith6Ops_2, CallWith7Ops, CallWithArgsAndArgs, integral_constant,
};
use crate::src::base::bounds::is_in_range_u32_i8;
use crate::src::base::logging::{check, cmp_le_impl, cmp_le_impl_i32, cmp_lt_impl_lhs, unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strings::UC16_SIZE;
use crate::src::base::vector::ConstVector;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{BITS_PER_BYTE, BITS_PER_BYTE_LOG2};
use crate::src::copies::base::logging::cmp_ge_impl_i32;
use crate::src::copies::base::small_vector::INLINE_SIZE_64;
use crate::src::copies::lib::tuple::{
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleI16, TupleI16U32,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleStandardCharacterSetU32, TupleU16,
    TupleU16I16, TupleU16I32, TupleU16StackCheckFlag, TupleU16U16, TupleU16U32, TupleU32Str, TupleU32U32,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::json::json_stringifier::GetCharVector;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{cast, sbx_cast, trusted_cast};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::objects::{CastTraitsIrRegExpData, Object};
use crate::src::objects::oddball_predicates::is_exception_hole_object;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::regexp::RegExpCallOrigin;
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecodes::{
    Bytecode, BytecodeOperandNamesOperandAdvanceCpAndGoto, BytecodeOperandNamesOperandAdvanceCurrentPosition,
    BytecodeOperandNamesOperandAdvanceRegister, BytecodeOperandNamesOperandAndCheck4Chars,
    BytecodeOperandNamesOperandAndCheckNot4Chars, BytecodeOperandNamesOperandBacktrack,
    BytecodeOperandNamesOperandCheck4Chars, BytecodeOperandNamesOperandCheckAtStart,
    BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesOperandCheckCharacter,
    BytecodeOperandNamesOperandCheckCharacterAfterAnd, BytecodeOperandNamesOperandCheckCharacterGT,
    BytecodeOperandNamesOperandCheckCharacterInRange, BytecodeOperandNamesOperandCheckCharacterLT,
    BytecodeOperandNamesOperandCheckCharacterNotInRange, BytecodeOperandNamesOperandCheckFixedLengthLoop,
    BytecodeOperandNamesOperandCheckNot4Chars, BytecodeOperandNamesOperandCheckNotAtStart,
    BytecodeOperandNamesOperandCheckNotBackRef, BytecodeOperandNamesOperandCheckNotBackRefBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCase, BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward, BytecodeOperandNamesOperandCheckNotCharacter,
    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd, BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd,
    BytecodeOperandNamesOperandCheckPosition, BytecodeOperandNamesOperandCheckSpecialClassRanges,
    BytecodeOperandNamesOperandClearRegisters, BytecodeOperandNamesOperandGoTo,
    BytecodeOperandNamesOperandIfRegisterEqPos, BytecodeOperandNamesOperandIfRegisterGE,
    BytecodeOperandNamesOperandIfRegisterLT, BytecodeOperandNamesOperandLoad2CurrentChars,
    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked, BytecodeOperandNamesOperandLoad4CurrentChars,
    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked, BytecodeOperandNamesOperandLoadCurrentCharacter,
    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked, BytecodeOperandNamesOperandPopRegister,
    BytecodeOperandNamesOperandPushBacktrack, BytecodeOperandNamesOperandPushRegister,
    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
    BytecodeOperandNamesOperandReadStackPointerFromRegister, BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
    BytecodeOperandNamesOperandSetRegister, BytecodeOperandNamesOperandSkipUntilBitInTable,
    BytecodeOperandNamesOperandSkipUntilChar, BytecodeOperandNamesOperandSkipUntilCharAnd,
    BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
    BytecodeOperandNamesOperandSkipUntilOneOfMasked, BytecodeOperandNamesOperandSkipUntilOneOfMasked3,
    BytecodeOperandNamesOperandWriteCurrentPositionToRegister, BytecodeOperandNamesOperandWriteStackPointerToRegister,
    BytecodeOperandType, BytecodeOperandsBase, BytecodeOperandsBase1, BytecodeOperandsBaseBitTable,
    BytecodeOperandsBaseChar, BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd, BytecodeOperandsBaseJumpTarget,
    BytecodeOperandsBaseUint32, BytecodeOperandsBase_2, Bytecodes,
};
use crate::src::regexp::regexp_flags::is_either_unicode;
use crate::src::regexp::regexp_macro_assembler::{RegExpMacroAssembler, StackCheckFlag};
use crate::src::regexp::regexp_stack::Stack;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::sandbox::check::{sbxcheck, sbxcheck_ge};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::utils::compare_chars_equal;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpInterpreter {
    pub _empty: u8,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IrregexpInterpreterResult {
    FAILURE,
    SUCCESS,
    EXCEPTION = -1,
    RETRY = -2,
    FALLBACK_TO_EXPERIMENTAL = -3,
}

impl IrregexpInterpreterResult {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::FALLBACK_TO_EXPERIMENTAL as i32 || number > Self::SUCCESS as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl IrregexpInterpreter {
    pub unsafe fn match_for_call_from_js_plain(
        p0: usize,
        p1: i32,
        p2: usize,
        p3: usize,
        p4: *mut i32,
        p5: i32,
        p6: i32,
        p7: *mut Isolate,
        p8: usize,
    ) -> i32 {
        Self::match_for_call_from_js(p0, p1, p2, p3, p4, p5, RegExpCallOrigin::from_raw(p6), p7, p8)
    }
}

pub unsafe fn back_ref_matches_no_case(
    isolate: *mut Isolate,
    from: i32,
    current: i32,
    len: i32,
    subject: ConstVector<u16>,
    unicode: bool,
) -> bool {
    let offset_a = subject.at(from as usize) as *mut u16 as usize;
    let offset_b = subject.at(current as usize) as *mut u16 as usize;
    let length = len.wrapping_mul(UC16_SIZE) as usize;
    let result = if unicode {
        RegExpMacroAssembler::case_insensitive_compare_unicode(offset_a, offset_b, length, isolate)
    } else {
        RegExpMacroAssembler::case_insensitive_compare_non_unicode(offset_a, offset_b, length, isolate)
    } != 0;
    result as i32 == 1
}

pub unsafe fn back_ref_matches_no_case_u8(
    isolate: *mut Isolate,
    mut from: i32,
    mut current: i32,
    len: i32,
    subject: ConstVector<u8>,
    unicode: bool,
) -> bool {
    // For Latin1 characters the unicode flag makes no difference.
    for _ in 0..len {
        let mut old_char = *subject.index(from as usize) as u32;
        from = from.wrapping_add(1);
        let mut new_char = *subject.index(current as usize) as u32;
        current = current.wrapping_add(1);
        if old_char == new_char {
            continue;
        }
        // Convert both characters to lower case.
        old_char |= 0x20;
        new_char |= 0x20;
        if old_char != new_char {
            return false;
        }
        // Not letters in the ASCII range and Latin-1 range.
        if old_char.wrapping_sub(b'a' as u32) > (b'z' as u32).wrapping_sub(b'a' as u32)
            && !(old_char.wrapping_sub(224) <= (254i32 - 224) as u32 && old_char != 247)
        {
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn bits_per_char<Char: Copy>() -> i32 { BITS_PER_BYTE.wrapping_mul(size_of::<Char>() as i32) }

pub unsafe fn load2_characters_u8(string: ConstVector<u8>, index: i32) -> u32 {
    (*string.index(index as usize) as i32
        | (*string.index(index.wrapping_add(1) as usize) as i32).wrapping_shl(bits_per_char::<u8>() as u32)) as u32
}

pub unsafe fn load2_characters_u16(string: ConstVector<u16>, index: i32) -> u32 {
    (*string.index(index as usize) as i32
        | (*string.index(index.wrapping_add(1) as usize) as i32).wrapping_shl(bits_per_char::<u16>() as u32)) as u32
}

pub unsafe fn load4_characters(string: ConstVector<u8>, index: i32) -> u32 {
    *string.index(index as usize) as u32
        | ((*string.index(index.wrapping_add(1) as usize) as u32) << 8)
        | ((*string.index(index.wrapping_add(2) as usize) as u32) << 16)
        | ((*string.index(index.wrapping_add(3) as usize) as u32) << 24)
}

pub unsafe fn load4_characters_u16(p1: *const ConstVector<u16>, p2: i32) -> u32 { unreachable!() }

/// A simple abstraction over the backtracking stack used by the interpreter.
///
/// Despite the name 'backtracking' stack, it's actually used as a generic stack
/// that stores both program counters (= offsets into the bytecode) and generic
/// integer values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BacktrackStack {
    pub data: SmallVector<i32, 64>,
}

impl BacktrackStack {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<i32, 64>>::destroy(&raw mut (*this).data); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <SmallVector<i32, 64>>::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).data);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, mut v: i32) -> bool {
        <SmallVector<i32, 64>>::emplace_back(&raw mut (*this).data, &raw mut v);
        <SmallVector<i32, 64>>::size(&raw const (*this).data) as i32 <= Self::MAX_SIZE
    }

    #[inline]
    pub unsafe fn peek(this: *const Self) -> i32 {
        sbxcheck!(!<SmallVector<i32, 64>>::empty(&raw const (*this).data), c"!data_.empty()");
        *<SmallVector<i32, 64>>::back(&raw const (*this).data)
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) -> i32 {
        let v = Self::peek(this);
        <SmallVector<i32, 64>>::pop_back(&raw mut (*this).data, 1);
        v
    }

    /// The 'sp' is the index of the first empty element in the stack.
    #[inline]
    pub unsafe fn sp(this: *const Self) -> i32 { <SmallVector<i32, 64>>::size(&raw const (*this).data) as i32 }

    #[inline]
    pub unsafe fn set_sp(this: *mut Self, new_sp: u32) {
        <SmallVector<i32, 64>>::resize(&raw mut (*this).data, new_sp as usize);
    }

    pub const MAX_SIZE: i32 = (Stack::MAXIMUM_STACK_SIZE / size_of::<i32>()) as i32;
}

impl rt::Destroy for BacktrackStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut BacktrackStack) { BacktrackStack::destroy(this) }
}

/// Registers used during interpreter execution. These consist of output
/// registers in indices [0, output_register_count[ which will contain matcher
/// results as a {start,end} index tuple for each capture (where the whole match
/// counts as implicit capture 0); and internal registers in indices
/// [output_register_count, total_register_count[.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterRegisters {
    pub registers: SmallVector<i32, 64>,
    pub output_registers: *mut i32,
    pub total_register_count: i32,
    pub output_register_count: i32,
}

impl InterpreterRegisters {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <SmallVector<i32, 64>>::destroy(&raw mut (*this).registers); }

    pub const NO_MATCH_VALUE: i32 = -1;
}

pub static NO_MATCH_VALUE_STATIC: rt::Const<i32> = rt::Const::new(InterpreterRegisters::NO_MATCH_VALUE);

impl InterpreterRegisters {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        total_register_count: i32,
        output_registers: *mut i32,
        output_register_count: i32,
    ) {
        <SmallVector<i32, 64>>::construct_with_size_and_initial_value::<{ INLINE_SIZE_64 }>(
            &raw mut (*this).registers,
            total_register_count as usize,
            NO_MATCH_VALUE_STATIC.p(),
            rt::zeroed!(allocator<i32>),
        );
        (*this).output_registers = output_registers;
        (*this).total_register_count = total_register_count;
        (*this).output_register_count = output_register_count;
        // TODO(jgruber): Use int32_t consistently for registers. Currently, CSA
        // uses int32_t while runtime uses int.
        // At least 2 for the match itself.
        let _cmp = cmp_ge_impl_i32(output_register_count, 2);
        rt::check!(_cmp, v8_fatal, c"output_register_count >= 2");
        sbxcheck_ge!(total_register_count, output_register_count, c"total_register_count >= output_register_count");
        let _cmp = cmp_le_impl_i32(total_register_count, RegExpMacroAssembler::MAX_REGISTER_COUNT);
        rt::check!(_cmp, v8_fatal, c"total_register_count <= RegExpMacroAssembler::kMaxRegisterCount");
    }

    #[inline]
    pub unsafe fn index(this: *mut Self, index: usize) -> *mut i32 {
        let _cmp = cmp_lt_impl_lhs::<usize>(index, (*this).total_register_count);
        rt::check!(_cmp, v8_fatal, c"index < total_register_count_");
        <SmallVector<i32, 64>>::index_mut(&raw mut (*this).registers, index)
    }

    #[inline]
    pub unsafe fn copy_to_output_registers(this: *mut Self) {
        mem_copy(
            (*this).output_registers as *mut rt::c_void,
            <SmallVector<i32, 64>>::data_mut(&raw mut (*this).registers) as *const rt::c_void,
            ((*this).output_register_count as usize).wrapping_mul(size_of::<i32>()),
        );
    }
}

impl rt::Destroy for InterpreterRegisters {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterRegisters) { InterpreterRegisters::destroy(this) }
}

pub unsafe fn throw_stack_overflow(isolate: *mut Isolate, call_origin: RegExpCallOrigin) -> IrregexpInterpreterResult {
    check!(matches!(call_origin, RegExpCallOrigin::FromRuntime), c"call_origin == RegExp::CallOrigin::kFromRuntime");
    // We abort interpreter execution after the stack overflow is thrown, and thus
    // allow allocation here despite the outer DisallowGarbageCollectionScope.
    Isolate::stack_overflow(isolate);
    IrregexpInterpreterResult::EXCEPTION
}

/// Only throws if called from the runtime, otherwise just returns the EXCEPTION
/// status code.
pub unsafe fn maybe_throw_stack_overflow(
    isolate: *mut Isolate,
    call_origin: RegExpCallOrigin,
) -> IrregexpInterpreterResult {
    if matches!(call_origin, RegExpCallOrigin::FromRuntime) {
        throw_stack_overflow(isolate, call_origin)
    } else {
        IrregexpInterpreterResult::EXCEPTION
    }
}

pub unsafe fn update_code_and_subject_references<Char: Copy>(
    isolate: *mut Isolate,
    code_array: DirectHandle<TrustedByteArray>,
    subject_string: DirectHandle<String>,
    code_array_out: *mut Tagged<TrustedByteArray>,
    code_base_out: *mut *const u8,
    pc_out: *mut *const u8,
    subject_string_out: *mut Tagged<String>,
    subject_string_vector_out: *mut ConstVector<Char>,
) where
    String: GetCharVector<Char>,
{
    let no_gc = DisallowGarbageCollection::new();
    if *code_base_out
        != PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            code_array.arrow().arrow().arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
        ) as *const u8
    {
        *code_array_out = code_array.deref();
        let pc_offset: isize = rt::ptr_diff(*pc_out, *code_base_out);
        *code_base_out = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
            code_array.arrow().arrow().arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>,
        );
        *pc_out = (*code_base_out).offset(pc_offset);
    }
    *subject_string_out = subject_string.deref();
    *subject_string_vector_out =
        <String as GetCharVector<Char>>::get_char_vector(subject_string.arrow().arrow().arrow(), &raw const no_gc);
}

/// Runs all pending interrupts and updates unhandlified object references if
/// necessary.
pub unsafe fn handle_interrupts<Char: Copy>(
    isolate: *mut Isolate,
    call_origin: RegExpCallOrigin,
    code_array_out: *mut Tagged<TrustedByteArray>,
    subject_string_out: *mut Tagged<String>,
    code_base_out: *mut *const u8,
    subject_string_vector_out: *mut ConstVector<Char>,
    pc_out: *mut *const u8,
) -> IrregexpInterpreterResult
where
    String: GetCharVector<Char>,
{
    let mut check = StackLimitCheck::new(isolate);
    let js_has_overflowed = StackLimitCheck::js_has_overflowed(&raw const check, 0);
    if matches!(call_origin, RegExpCallOrigin::FromJs) {
        // Direct calls from JavaScript can be interrupted in two ways:
        // 1. A real stack overflow, in which case we let the caller throw the
        //    exception.
        // 2. The stack guard was used to interrupt execution for another purpose,
        //    forcing the call through the runtime system.
        if js_has_overflowed {
            return IrregexpInterpreterResult::EXCEPTION;
        } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
            return IrregexpInterpreterResult::RETRY;
        }
    } else {
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = DirectHandle::<TrustedByteArray>::with_object(*code_array_out, isolate);
        let subject_handle = DirectHandle::<String>::with_object(*subject_string_out, isolate);
        if js_has_overflowed {
            return throw_stack_overflow(isolate, call_origin);
        } else if StackLimitCheck::interrupt_requested(&raw mut check, InterruptLevel::AnyEffect) {
            let was_one_byte = String::is_one_byte_representation_underneath(*subject_string_out);
            let result = StackGuard::handle_interrupts(Isolate::stack_guard(isolate), InterruptLevel::AnyEffect);
            if is_exception_hole_object(result) {
                return IrregexpInterpreterResult::EXCEPTION;
            }
            // If we changed between a LATIN1 and a UC16 string, we need to
            // restart regexp matching with the appropriate template instantiation of
            // raw_match.
            if String::is_one_byte_representation_underneath(subject_handle.deref()) != was_one_byte {
                return IrregexpInterpreterResult::RETRY;
            }
            update_code_and_subject_references::<Char>(
                isolate,
                code_handle,
                subject_handle,
                code_array_out,
                code_base_out,
                pc_out,
                subject_string_out,
                subject_string_vector_out,
            );
        }
    }
    IrregexpInterpreterResult::SUCCESS
}

pub unsafe fn check_bit_in_table(current_char: u32, table: *const u8) -> bool {
    let mask = RegExpMacroAssembler::TABLE_MASK;
    let b = *table.offset(((current_char & mask as u32) >> BITS_PER_BYTE_LOG2) as isize) as i32;
    let bit = current_char as i32 & (BITS_PER_BYTE - 1);
    (b & (1 << bit)) != 0
}

/// Returns true iff 0 <= index < length.
pub unsafe fn index_is_in_bounds(index: i32, length: i32) -> bool { (index as usize) < length as usize }

macro_rules! advance_current_position {
    ($by:expr, $current:expr) => {
        $current = $current.wrapping_add($by as i32);
    };
}
pub(crate) use advance_current_position;

pub unsafe fn check_special_class_ranges_u8(current_char: u32, character_set: StandardCharacterSet) -> bool {
    match character_set {
        standard_character_set::WHITESPACE => {
            if current_char == b' ' as u32 || is_in_range_u32_i8(current_char, 9, 13) || current_char == 0xA0 {
                return true;
            }
            return false;
        }
        standard_character_set::NOT_WHITESPACE => {
            unreachable!();
        }
        standard_character_set::WORD => {
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.index(current_char as usize) != 0;
        }
        standard_character_set::NOT_WORD => {
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.index(current_char as usize) == 0;
        }
        standard_character_set::DIGIT => {
            if is_in_range_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return true;
            }
            return false;
        }
        standard_character_set::NOT_DIGIT => {
            if is_in_range_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return false;
            }
            return true;
        }
        standard_character_set::LINE_TERMINATOR => {
            if current_char == b'\n' as u32 || current_char == 13 {
                return true;
            }
            return false;
        }
        standard_character_set::NOT_LINE_TERMINATOR => {
            let is_one_byte_match = current_char != b'\n' as u32 && current_char != 13;
            if is_one_byte_match {
                return true;
            }
            return false;
        }
        standard_character_set::EVERYTHING => return true,
        _ => {}
    }
    unreachable!()
}

pub unsafe fn check_special_class_ranges_u16(current_char: u32, character_set: StandardCharacterSet) -> bool {
    match character_set {
        standard_character_set::WHITESPACE => {
            if current_char == b' ' as u32 || is_in_range_u32_i8(current_char, 9, 13) || current_char == 0xA0 {
                return true;
            }
            return false;
        }
        standard_character_set::NOT_WHITESPACE => {
            unreachable!();
        }
        standard_character_set::WORD => {
            if current_char > b'z' as u32 {
                return false;
            }
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.index(current_char as usize) != 0;
        }
        standard_character_set::NOT_WORD => {
            if current_char > b'z' as u32 {
                return true;
            }
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.index(current_char as usize) == 0;
        }
        standard_character_set::DIGIT => {
            if is_in_range_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return true;
            }
            return false;
        }
        standard_character_set::NOT_DIGIT => {
            if is_in_range_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return false;
            }
            return true;
        }
        standard_character_set::LINE_TERMINATOR => {
            if current_char == b'\n' as u32 || current_char == 13 {
                return true;
            }
            if current_char == 0x2028 || current_char == 0x2029 {
                return true;
            }
            return false;
        }
        standard_character_set::NOT_LINE_TERMINATOR => {
            let is_one_byte_match = current_char != b'\n' as u32 && current_char != 13;
            if is_one_byte_match && current_char != 0x2028 && current_char != 0x2029 {
                return true;
            }
            return false;
        }
        standard_character_set::EVERYTHING => return true,
        _ => {}
    }
    unreachable!()
}

pub unsafe fn raw_match_u8(
    isolate: *mut Isolate,
    code_array: *mut Tagged<TrustedByteArray>,
    subject_string: *mut Tagged<String>,
    mut subject: ConstVector<u8>,
    output_registers: *mut i32,
    output_register_count: i32,
    total_register_count: i32,
    mut current: i32,
    mut current_char: u32,
    call_origin: RegExpCallOrigin,
    backtrack_limit: u32,
) -> IrregexpInterpreterResult {
    let mut no_gc = DisallowGarbageCollection::new();
    let mut pc = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
        (*code_array).arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
    ) as *const u8;
    let mut code_base = pc;
    rt::object!(
        registers = InterpreterRegisters::construct(total_register_count, output_registers, output_register_count)
    );
    rt::object!(backtrack_stack = BacktrackStack::construct());
    let mut backtrack_count: u32 = 0;
    loop {
        let mut next_pc = pc;
        'switch_dispatch_continuation: {
            match Bytecodes::from_ptr(pc as *const rt::c_void) {
                Bytecode::Break => {
                    unreachable!();
                }
                Bytecode::PushCurrentPosition => {
                    let current_bc = Bytecode::PushCurrentPosition;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, current) {
                        return maybe_throw_stack_overflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                Bytecode::PushBacktrack => {
                    let current_bc = Bytecode::PushBacktrack;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_27<u8>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPushBacktrack>>,
                        tuple_1_5,
                        integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                        integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                    >(
                        &mut RawMatchClosure_27::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let label = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, label as i32) {
                        return maybe_throw_stack_overflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                Bytecode::PushRegister => {
                    let current_bc = Bytecode::PushRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_3<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        >,
                        TupleU16StackCheckFlag,
                        RawMatchClosure_3<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_3::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandPushRegister>,
                                integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    // Unused in interpreter.
                    if !BacktrackStack::push(
                        backtrack_stack,
                        *InterpreterRegisters::index(registers, register_index as usize),
                    ) {
                        return maybe_throw_stack_overflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                Bytecode::SetRegister => {
                    let current_bc = Bytecode::SetRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_4<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        >,
                        TupleU16I32,
                        RawMatchClosure_4<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_4::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandSetRegister>,
                                integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, value) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) = value;
                    pc = next_pc;
                }
                Bytecode::ClearRegisters => {
                    let current_bc = Bytecode::ClearRegisters;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_5<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        >,
                        TupleU16U16,
                        RawMatchClosure_5<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_5::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                                integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (from_register, to_register) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let _cmp = cmp_le_impl(from_register, to_register);
                    rt::check!(_cmp, v8_fatal, c"from_register <= to_register");
                    let mut i = from_register;
                    while i <= to_register {
                        *InterpreterRegisters::index(registers, i as usize) = InterpreterRegisters::NO_MATCH_VALUE;
                        i = i.wrapping_add(1);
                    }
                    pc = next_pc;
                }
                Bytecode::AdvanceRegister => {
                    let current_bc = Bytecode::AdvanceRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_6<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        >,
                        TupleU16I16,
                        RawMatchClosure_6<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_6::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                                integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, by) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let p = InterpreterRegisters::index(registers, register_index as usize);
                    *p = (*p).wrapping_add(by as i32);
                    pc = next_pc;
                }
                Bytecode::WriteCurrentPositionToRegister => {
                    let current_bc = Bytecode::WriteCurrentPositionToRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_7<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        >,
                        TupleU16I16,
                        RawMatchClosure_7<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_7::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                                integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, cp_offset) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) =
                        current.wrapping_add(cp_offset as i32);
                    pc = next_pc;
                }
                Bytecode::ReadCurrentPositionFromRegister => {
                    let current_bc = Bytecode::ReadCurrentPositionFromRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_28<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                        >,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                        integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                    >(
                        &mut RawMatchClosure_28::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    current = *InterpreterRegisters::index(registers, register_index as usize);
                    pc = next_pc;
                }
                Bytecode::WriteStackPointerToRegister => {
                    let current_bc = Bytecode::WriteStackPointerToRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_29<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                        >,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                        integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                    >(
                        &mut RawMatchClosure_29::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) =
                        BacktrackStack::sp(backtrack_stack);
                    pc = next_pc;
                }
                Bytecode::ReadStackPointerFromRegister => {
                    let current_bc = Bytecode::ReadStackPointerFromRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_30<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                        >,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                        integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                    >(
                        &mut RawMatchClosure_30::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    BacktrackStack::set_sp(
                        backtrack_stack,
                        *InterpreterRegisters::index(registers, register_index as usize) as u32,
                    );
                    pc = next_pc;
                }
                Bytecode::PopCurrentPosition => {
                    let current_bc = Bytecode::PopCurrentPosition;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    current = BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                Bytecode::Backtrack => {
                    let argument_tuple = apply_move::<
                        RawMatchClosure_31<u8>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandBacktrack>>,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandBacktrack>,
                        integral_constant<BytecodeOperandNamesOperandBacktrack>,
                    >(
                        &mut RawMatchClosure_31::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandBacktrack>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandBacktrack>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let return_code = argument_tuple.parts().0;
                    backtrack_count = backtrack_count.wrapping_add(1);
                    if backtrack_count == backtrack_limit {
                        return IrregexpInterpreterResult::from_raw(return_code as i32);
                    }
                    let result = handle_interrupts::<u8>(
                        isolate,
                        call_origin,
                        code_array,
                        subject_string,
                        &raw mut code_base,
                        &raw mut subject,
                        &raw mut pc,
                    );
                    if !matches!(result, IrregexpInterpreterResult::SUCCESS) {
                        return result;
                    }
                    next_pc = code_base.offset(BacktrackStack::pop(backtrack_stack) as isize);
                    pc = next_pc;
                }
                Bytecode::PopRegister => {
                    let current_bc = Bytecode::PopRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_32<u8>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPopRegister>>,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandPopRegister>,
                        integral_constant<BytecodeOperandNamesOperandPopRegister>,
                    >(
                        &mut RawMatchClosure_32::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandPopRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandPopRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) =
                        BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                Bytecode::Fail => {
                    Histogram::add_sample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    return IrregexpInterpreterResult::FAILURE;
                }
                Bytecode::Succeed => {
                    Histogram::add_sample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    InterpreterRegisters::copy_to_output_registers(registers);
                    return IrregexpInterpreterResult::SUCCESS;
                }
                Bytecode::AdvanceCurrentPosition => {
                    let current_bc = Bytecode::AdvanceCurrentPosition;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_33<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                    >(
                        &mut RawMatchClosure_33::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let by = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    advance_current_position!(by, current);
                    pc = next_pc;
                }
                Bytecode::GoTo => {
                    let argument_tuple = apply_move::<
                        RawMatchClosure_34<u8>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandGoTo>>,
                        tuple_1_5,
                        integral_constant<BytecodeOperandNamesOperandGoTo>,
                        integral_constant<BytecodeOperandNamesOperandGoTo>,
                    >(
                        &mut RawMatchClosure_34::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<integral_constant<BytecodeOperandNamesOperandGoTo>> {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandGoTo>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let label = argument_tuple.parts().0;
                    next_pc = code_base.offset(label as isize);
                    pc = next_pc;
                }
                Bytecode::AdvanceCpAndGoto => {
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_8<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_8<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_8::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                                integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (by, on_goto) = argument_tuple.parts();
                    next_pc = code_base.offset(on_goto as isize);
                    advance_current_position!(by, current);
                    pc = next_pc;
                }
                Bytecode::CheckFixedLengthLoop => {
                    let current_bc = Bytecode::CheckFixedLengthLoop;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_35<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                        >,
                        tuple_1_5,
                        integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                        integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                    >(
                        &mut RawMatchClosure_35::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let on_tos_equals_current_position = argument_tuple.parts().0;
                    if current == BacktrackStack::peek(backtrack_stack) {
                        next_pc = code_base.offset(on_tos_equals_current_position as isize);
                        BacktrackStack::pop(backtrack_stack);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::LoadCurrentCharacter => {
                    let current_bc = Bytecode::LoadCurrentCharacter;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_36<u8>,
                        TupleBytecodeOperandNamesOperandOnFailure_3,
                        tuple<i16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                    >(
                        &mut RawMatchClosure_36::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnFailure_3 {
                            __base: TupleImplBytecodeOperandNamesOperandOnFailure_3 {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
                    if !index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                    }
                    pc = next_pc;
                }
                Bytecode::LoadCurrentCharacterUnchecked => {
                    let current_bc = Bytecode::LoadCurrentCharacterUnchecked;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_37<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                    >(
                        &mut RawMatchClosure_37::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let cp_offset = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    current_char = *subject.index(pos as usize) as u32;
                    pc = next_pc;
                }
                Bytecode::Load2CurrentChars => {
                    let current_bc = Bytecode::Load2CurrentChars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_38<u8>,
                        TupleBytecodeOperandNamesOperandOnFailure,
                        tuple<i16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                    >(
                        &mut RawMatchClosure_38::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnFailure {
                            __base: TupleImplBytecodeOperandNamesOperandOnFailure {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
                    if !index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                        current_char = load2_characters_u8(subject, current.wrapping_add(cp_offset as i32));
                    }
                    pc = next_pc;
                }
                Bytecode::Load2CurrentCharsUnchecked => {
                    let current_bc = Bytecode::Load2CurrentCharsUnchecked;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_39<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                    >(
                        &mut RawMatchClosure_39::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let cp_offset = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    current_char = load2_characters_u8(subject, pos);
                    pc = next_pc;
                }
                Bytecode::Load4CurrentChars => {
                    let current_bc = Bytecode::Load4CurrentChars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_40<u8>,
                        TupleBytecodeOperandNamesOperandOnFailure_2,
                        tuple<i16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                    >(
                        &mut RawMatchClosure_40::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnFailure_2 {
                            __base: TupleImplBytecodeOperandNamesOperandOnFailure_2 {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
                    if !index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                        current_char = load4_characters(subject, current.wrapping_add(cp_offset as i32));
                    }
                    pc = next_pc;
                }
                Bytecode::Load4CurrentCharsUnchecked => {
                    let current_bc = Bytecode::Load4CurrentCharsUnchecked;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_41<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                    >(
                        &mut RawMatchClosure_41::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let cp_offset = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    current_char = load4_characters(subject, pos);
                    pc = next_pc;
                }
                Bytecode::Check4Chars => {
                    let current_bc = Bytecode::Check4Chars;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_9<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        >,
                        TupleU32U32,
                        RawMatchClosure_9<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_9::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                                integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, on_equal) = argument_tuple.parts();
                    if characters == current_char {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacter => {
                    let current_bc = Bytecode::CheckCharacter;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_10<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_10<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_10::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                                integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, on_equal) = argument_tuple.parts();
                    if character as u32 == current_char {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNot4Chars => {
                    let current_bc = Bytecode::CheckNot4Chars;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_11<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        >,
                        TupleU32U32,
                        RawMatchClosure_11<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_11::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                                integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, on_not_equal) = argument_tuple.parts();
                    if characters != current_char {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotCharacter => {
                    let current_bc = Bytecode::CheckNotCharacter;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_12<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_12<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_12::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, on_not_equal) = argument_tuple.parts();
                    if character as u32 != current_char {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::AndCheck4Chars => {
                    let current_bc = Bytecode::AndCheck4Chars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_42<u8>,
                        TupleBytecodeOperandNamesOperandOnEqualCharacters,
                        tuple<u32, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                    >(
                        &mut RawMatchClosure_42::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnEqualCharacters {
                            __base: TupleImplBytecodeOperandNamesOperandOnEqualCharacters {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, mask, on_equal) = argument_tuple.parts();
                    if characters == (current_char & mask) {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterAfterAnd => {
                    let current_bc = Bytecode::CheckCharacterAfterAnd;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_43<u8>,
                        TupleBytecodeOperandNamesOperandOnEqualCharacter,
                        tuple<u16, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                    >(
                        &mut RawMatchClosure_43::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnEqualCharacter {
                            __base: TupleImplBytecodeOperandNamesOperandOnEqualCharacter {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, mask, on_equal) = argument_tuple.parts();
                    if character as u32 == (current_char & mask) {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::AndCheckNot4Chars => {
                    let current_bc = Bytecode::AndCheckNot4Chars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_44<u8>,
                        TupleBytecodeOperandNamesOperandOnNotEqualCharacters,
                        tuple<u32, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                    >(
                        &mut RawMatchClosure_44::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnNotEqualCharacters {
                            __base: TupleImplBytecodeOperandNamesOperandOnNotEqualCharacters {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, mask, on_not_equal) = argument_tuple.parts();
                    if characters != (current_char & mask) {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotCharacterAfterAnd => {
                    let current_bc = Bytecode::CheckNotCharacterAfterAnd;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_45<u8>,
                        TupleBytecodeOperandNamesOperandOnNotEqualCharacter,
                        tuple<u16, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                    >(
                        &mut RawMatchClosure_45::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnNotEqualCharacter {
                            __base: TupleImplBytecodeOperandNamesOperandOnNotEqualCharacter {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, mask, on_not_equal) = argument_tuple.parts();
                    if character as u32 != (current_char & mask) {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotCharacterAfterMinusAnd => {
                    let current_bc = Bytecode::CheckNotCharacterAfterMinusAnd;
                    let argument_tuple = apply_4::<
                        *mut RawMatchClosure<u8>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
                        tuple_4<u16, u16, u16, u32>,
                        RawMatchClosure<u8>,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
                        (),
                        (),
                        (),
                        (),
                        (),
                        0,
                        0,
                    >(
                        &mut RawMatchClosure::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
                            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
                                _empty: 0,
                            },
                        },
                    );
                    let (character, minus, mask, on_not_equal) = argument_tuple.parts();
                    if character as u32 != (current_char.wrapping_sub(minus as u32) & mask as u32) {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterInRange => {
                    let current_bc = Bytecode::CheckCharacterInRange;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_46<u8>,
                        TupleBytecodeOperandNamesOperandOnInRange,
                        tuple<u16, u16, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                    >(
                        &mut RawMatchClosure_46::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnInRange {
                            __base: TupleImplBytecodeOperandNamesOperandOnInRange {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (from, to, on_in_range) = argument_tuple.parts();
                    if from as u32 <= current_char && current_char <= to as u32 {
                        next_pc = code_base.offset(on_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterNotInRange => {
                    let current_bc = Bytecode::CheckCharacterNotInRange;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_47<u8>,
                        TupleBytecodeOperandNamesOperandOnNotInRange,
                        tuple<u16, u16, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                    >(
                        &mut RawMatchClosure_47::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnNotInRange {
                            __base: TupleImplBytecodeOperandNamesOperandOnNotInRange {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (from, to, on_not_in_range) = argument_tuple.parts();
                    if from as u32 > current_char || current_char > to as u32 {
                        next_pc = code_base.offset(on_not_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckBitInTable => {
                    let current_bc = Bytecode::CheckBitInTable;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_13<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        >,
                        TupleU32Str,
                        RawMatchClosure_13<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_13::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (on_bit_set, table) = argument_tuple.parts();
                    if check_bit_in_table(current_char, table) {
                        next_pc = code_base.offset(on_bit_set as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterLT => {
                    let current_bc = Bytecode::CheckCharacterLT;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_14<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_14<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_14::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (limit, on_less) = argument_tuple.parts();
                    if current_char < limit as u32 {
                        next_pc = code_base.offset(on_less as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterGT => {
                    let current_bc = Bytecode::CheckCharacterGT;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_15<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_15<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_15::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (limit, on_greater) = argument_tuple.parts();
                    if current_char > limit as u32 {
                        next_pc = code_base.offset(on_greater as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::IfRegisterLT => {
                    let current_bc = Bytecode::IfRegisterLT;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_48<u8>,
                        TupleBytecodeOperandNamesOperandOnLessThan,
                        tuple<u16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                    >(
                        &mut RawMatchClosure_48::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnLessThan {
                            __base: TupleImplBytecodeOperandNamesOperandOnLessThan {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, comparand, on_less_than) = argument_tuple.parts();
                    if *InterpreterRegisters::index(registers, register_index as usize) < comparand {
                        next_pc = code_base.offset(on_less_than as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::IfRegisterGE => {
                    let current_bc = Bytecode::IfRegisterGE;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_49<u8>,
                        TupleBytecodeOperandNamesOperandOnGreaterOrEqual,
                        tuple<u16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                    >(
                        &mut RawMatchClosure_49::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnGreaterOrEqual {
                            __base: TupleImplBytecodeOperandNamesOperandOnGreaterOrEqual {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, comparand, on_greater_or_equal) = argument_tuple.parts();
                    if *InterpreterRegisters::index(registers, register_index as usize) >= comparand {
                        next_pc = code_base.offset(on_greater_or_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::IfRegisterEqPos => {
                    let current_bc = Bytecode::IfRegisterEqPos;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_16<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_16<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_16::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                                integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, on_eq) = argument_tuple.parts();
                    if *InterpreterRegisters::index(registers, register_index as usize) == current {
                        next_pc = code_base.offset(on_eq as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRef => {
                    let current_bc = Bytecode::CheckNotBackRef;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_17<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_17<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_17::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !compare_chars_equal::<u8, u8>(
                                subject.index(from as usize),
                                subject.index(current as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefBackward => {
                    let current_bc = Bytecode::CheckNotBackRefBackward;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_18<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_18<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_18::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !compare_chars_equal::<u8, u8>(
                                subject.index(from as usize),
                                subject.index(current.wrapping_sub(len) as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCaseUnicode => {
                    let current_bc = Bytecode::CheckNotBackRefNoCaseUnicode;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_19<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_19<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_19::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !back_ref_matches_no_case_u8(isolate, from, current, len, subject, true)
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCase => {
                    let current_bc = Bytecode::CheckNotBackRefNoCase;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_20<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_20<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_20::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !back_ref_matches_no_case_u8(isolate, from, current, len, subject, false)
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCaseUnicodeBackward => {
                    let current_bc = Bytecode::CheckNotBackRefNoCaseUnicodeBackward;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_21<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_21<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_21::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !back_ref_matches_no_case_u8(
                                isolate,
                                from,
                                current.wrapping_sub(len),
                                len,
                                subject,
                                true,
                            )
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCaseBackward => {
                    let current_bc = Bytecode::CheckNotBackRefNoCaseBackward;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_22<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_22<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_22::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !back_ref_matches_no_case_u8(
                                isolate,
                                from,
                                current.wrapping_sub(len),
                                len,
                                subject,
                                false,
                            )
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckAtStart => {
                    let current_bc = Bytecode::CheckAtStart;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_23<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_23<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_23::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                                integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, on_at_start) = argument_tuple.parts();
                    if current.wrapping_add(cp_offset as i32) == 0 {
                        next_pc = code_base.offset(on_at_start as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotAtStart => {
                    let current_bc = Bytecode::CheckNotAtStart;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_24<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_24<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_24::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, on_not_at_start) = argument_tuple.parts();
                    if current.wrapping_add(cp_offset as i32) == 0 {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(on_not_at_start as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::SetCurrentPositionFromEnd => {
                    let current_bc = Bytecode::SetCurrentPositionFromEnd;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_50<u8>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                        integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                    >(
                        &mut RawMatchClosure_50::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let by = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    if subject.length().wrapping_sub(current) > by as i32 {
                        current = subject.length().wrapping_sub(by as i32);
                        current_char = *subject.index(current.wrapping_sub(1) as usize) as u32;
                    }
                    pc = next_pc;
                }
                Bytecode::CheckPosition => {
                    let current_bc = Bytecode::CheckPosition;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_25<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_25<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_25::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                                integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, on_failure) = argument_tuple.parts();
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    if pos >= subject.length() || pos < 0 {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckSpecialClassRanges => {
                    let current_bc = Bytecode::CheckSpecialClassRanges;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_26<u8>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        >,
                        TupleStandardCharacterSetU32,
                        RawMatchClosure_26<u8>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_26::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                                integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character_set, on_no_match) = argument_tuple.parts();
                    let match_ = check_special_class_ranges_u8(current_char, character_set);
                    if match_ {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(on_no_match as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::SkipUntilChar => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand_2::<
                        RawMatchClosure_51<u8>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
                        u16,
                        u32,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
                    >(
                        &mut RawMatchClosure_51::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
                            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if character as u32 == current_char {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilCharAnd => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand::<
                        RawMatchClosure_52<u8>,
                        *mut TupleBytecodeOperandNamesOperandCpOffsetMask,
                        u32,
                        u32,
                        TupleBytecodeOperandNamesOperandCpOffsetMask,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_52::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandCpOffsetMask {
                            __base: TupleImplBytecodeOperandNamesOperandCpOffsetMask {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if character as u32 == (current_char & mask) {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilBitInTable => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand_2::<
                        RawMatchClosure_53<u8>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
                        *const u8,
                        u32,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
                    >(
                        &mut RawMatchClosure_53::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
                            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if check_bit_in_table(current_char, table) {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilGtOrNotBitInTable => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand::<
                        RawMatchClosure_54<u8>,
                        *mut TupleBytecodeOperandNamesOperandCpOffsetTable,
                        *const u8,
                        u32,
                        TupleBytecodeOperandNamesOperandCpOffsetTable,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_54::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandCpOffsetTable {
                            __base: TupleImplBytecodeOperandNamesOperandCpOffsetTable {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if current_char > character as u32 {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if !check_bit_in_table(current_char, table) {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilCharOrChar => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand::<
                        RawMatchClosure_55<u8>,
                        *mut TupleBytecodeOperandNamesOperandCpOffsetChar2,
                        u16,
                        u32,
                        TupleBytecodeOperandNamesOperandCpOffsetChar2,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_55::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandCpOffsetChar2 {
                            __base: TupleImplBytecodeOperandNamesOperandCpOffsetChar2 {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        // The two if-statements below are split up intentionally, as combining
                        // them seems to result in register allocation behaving quite
                        // differently and slowing down the resulting code.
                        if char1 as u32 == current_char {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if char2 as u32 == current_char {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilOneOfMasked => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand_3::<
                        RawMatchClosure_2<u8>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
                        u32,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
                    >(
                        &mut RawMatchClosure_2::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant {
                            __base:
                                TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize {
                                    _empty: 0,
                                },
                        },
                    );
                    let (
                        cp_offset,
                        advance_by,
                        both_chars,
                        both_mask,
                        max_offset,
                        chars1,
                        mask1,
                        chars2,
                        mask2,
                        on_match1,
                        on_match2,
                        on_failure,
                    ) = argument_tuple.parts();
                    // We should only get here in 1-byte mode.
                    while index_is_in_bounds(current.wrapping_add(max_offset), subject.length()) {
                        let mut pos = current.wrapping_add(cp_offset as i32);
                        current_char = load4_characters(subject, pos);
                        if both_chars == (current_char & both_mask) {
                            if chars1 == (current_char & mask1) {
                                next_pc = code_base.offset(on_match1 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            if chars2 == (current_char & mask2) {
                                next_pc = code_base.offset(on_match2 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_failure as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilOneOfMasked3 => {
                    let argument_tuple = apply_raw_match_closure::<u8>(&mut RawMatchClosure_56::<u8> { pc: &raw mut pc, no_gc: &raw mut no_gc, _of: std::marker::PhantomData }, &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant { __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand { _empty: 0 } });
                    let (
                        bc0_cp_offset,
                        bc0_advance_by,
                        bc0_table,
                        bc1_bounds_check_offset,
                        bc1_on_failure,
                        bc1_cp_offset,
                        bc2_characters,
                        bc2_mask,
                        bc3_by,
                        bc4_bounds_check_offset,
                        bc4_cp_offset,
                        bc5_characters,
                        bc5_mask,
                        bc5_on_equal,
                        bc6_characters,
                        bc6_mask,
                        bc6_on_equal,
                        bc7_characters,
                        bc7_mask,
                        fallthrough_jump_target,
                    ) = argument_tuple.parts();
                    // We should only get here in 1-byte mode.
                    loop {
                        // bc0: SkipUntilBitInTable
                        // on_match and on_no_match are constrained to jump to bc1.
                        while index_is_in_bounds(current.wrapping_add(bc0_cp_offset as i32), subject.length()) {
                            current_char = *subject.index(current.wrapping_add(bc0_cp_offset as i32) as usize) as u32;
                            if check_bit_in_table(current_char, bc0_table) {
                                break;
                            }
                            advance_current_position!(bc0_advance_by, current);
                        }
                        // bc1: Load4CurrentChars
                        if !index_is_in_bounds(current.wrapping_add(bc1_bounds_check_offset), subject.length()) {
                            next_pc = code_base.offset(bc1_on_failure as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        // Load 4 characters
                        let mut pos = current.wrapping_add(bc1_cp_offset as i32);
                        current_char = load4_characters(subject, pos);
                        // bc2: AndCheck4Chars
                        // on_equal is constrained to jump to bc4.
                        if bc2_characters == (current_char & bc2_mask) {
                            // bc4: Load4CurrentChars
                            // on_failure is constrained to jump to bc3 (AdvanceCpAndGoto).
                            if !index_is_in_bounds(current.wrapping_add(bc4_bounds_check_offset), subject.length()) {
                                // bc3: AdvanceCpAndGoto
                                // on_goto is constrained to jump back to bc0.
                                advance_current_position!(bc3_by, current);
                                continue;
                            }
                            // TODO(jgruber): Usually we can reuse some of the bytes loaded above.
                            pos = current.wrapping_add(bc4_cp_offset as i32);
                            current_char = load4_characters(subject, pos);
                            // bc5: AndCheck4Chars
                            if bc5_characters == (current_char & bc5_mask) {
                                next_pc = code_base.offset(bc5_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc6: AndCheck4Chars
                            if bc6_characters == (current_char & bc6_mask) {
                                next_pc = code_base.offset(bc6_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc7: AndCheckNot4Chars
                            // on_not_equal is constrained to jump to bc3.
                            if bc7_characters == (current_char & bc7_mask) {
                                next_pc = code_base.offset(fallthrough_jump_target as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        // bc3: AdvanceCpAndGoto
                        // on_goto is constrained to jump back to bc0.
                        advance_current_position!(bc3_by, current);
                    }
                }
            }
        }
        // Label we jump to in DISPATCH(). There must be no instructions between the
        // end of the switch, this label and the end of the loop.
    }
}

pub unsafe fn raw_match_u16(
    isolate: *mut Isolate,
    code_array: *mut Tagged<TrustedByteArray>,
    subject_string: *mut Tagged<String>,
    mut subject: ConstVector<u16>,
    output_registers: *mut i32,
    output_register_count: i32,
    total_register_count: i32,
    mut current: i32,
    mut current_char: u32,
    call_origin: RegExpCallOrigin,
    backtrack_limit: u32,
) -> IrregexpInterpreterResult {
    let mut no_gc = DisallowGarbageCollection::new();
    let mut pc = PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
        (*code_array).arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
    ) as *const u8;
    let mut code_base = pc;
    rt::object!(
        registers = InterpreterRegisters::construct(total_register_count, output_registers, output_register_count)
    );
    rt::object!(backtrack_stack = BacktrackStack::construct());
    let mut backtrack_count: u32 = 0;
    loop {
        let mut next_pc = pc;
        'switch_dispatch_continuation: {
            match Bytecodes::from_ptr(pc as *const rt::c_void) {
                Bytecode::Break => {
                    unreachable!();
                }
                Bytecode::PushCurrentPosition => {
                    let current_bc = Bytecode::PushCurrentPosition;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, current) {
                        return maybe_throw_stack_overflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                Bytecode::PushBacktrack => {
                    let current_bc = Bytecode::PushBacktrack;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_27<u16>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPushBacktrack>>,
                        tuple_1_5,
                        integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                        integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                    >(
                        &mut RawMatchClosure_27::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let label = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, label as i32) {
                        return maybe_throw_stack_overflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                Bytecode::PushRegister => {
                    let current_bc = Bytecode::PushRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_3<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        >,
                        TupleU16StackCheckFlag,
                        RawMatchClosure_3<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_3::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            integral_constant<BytecodeOperandNamesOperandPushRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandPushRegister>,
                                integral_constant<BytecodeOperandNamesOperandPushRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    // Unused in interpreter.
                    if !BacktrackStack::push(
                        backtrack_stack,
                        *InterpreterRegisters::index(registers, register_index as usize),
                    ) {
                        return maybe_throw_stack_overflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                Bytecode::SetRegister => {
                    let current_bc = Bytecode::SetRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_4<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        >,
                        TupleU16I32,
                        RawMatchClosure_4<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_4::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            integral_constant<BytecodeOperandNamesOperandSetRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandSetRegister>,
                                integral_constant<BytecodeOperandNamesOperandSetRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, value) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) = value;
                    pc = next_pc;
                }
                Bytecode::ClearRegisters => {
                    let current_bc = Bytecode::ClearRegisters;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_5<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        >,
                        TupleU16U16,
                        RawMatchClosure_5<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_5::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                                integral_constant<BytecodeOperandNamesOperandClearRegisters>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (from_register, to_register) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let _cmp = cmp_le_impl(from_register, to_register);
                    rt::check!(_cmp, v8_fatal, c"from_register <= to_register");
                    let mut i = from_register;
                    while i <= to_register {
                        *InterpreterRegisters::index(registers, i as usize) = InterpreterRegisters::NO_MATCH_VALUE;
                        i = i.wrapping_add(1);
                    }
                    pc = next_pc;
                }
                Bytecode::AdvanceRegister => {
                    let current_bc = Bytecode::AdvanceRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_6<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        >,
                        TupleU16I16,
                        RawMatchClosure_6<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_6::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                                integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, by) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let p = InterpreterRegisters::index(registers, register_index as usize);
                    *p = (*p).wrapping_add(by as i32);
                    pc = next_pc;
                }
                Bytecode::WriteCurrentPositionToRegister => {
                    let current_bc = Bytecode::WriteCurrentPositionToRegister;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_7<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        >,
                        TupleU16I16,
                        RawMatchClosure_7<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_7::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                                integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, cp_offset) = argument_tuple.parts();
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) =
                        current.wrapping_add(cp_offset as i32);
                    pc = next_pc;
                }
                Bytecode::ReadCurrentPositionFromRegister => {
                    let current_bc = Bytecode::ReadCurrentPositionFromRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_28<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                        >,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                        integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                    >(
                        &mut RawMatchClosure_28::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    current = *InterpreterRegisters::index(registers, register_index as usize);
                    pc = next_pc;
                }
                Bytecode::WriteStackPointerToRegister => {
                    let current_bc = Bytecode::WriteStackPointerToRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_29<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                        >,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                        integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                    >(
                        &mut RawMatchClosure_29::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) =
                        BacktrackStack::sp(backtrack_stack);
                    pc = next_pc;
                }
                Bytecode::ReadStackPointerFromRegister => {
                    let current_bc = Bytecode::ReadStackPointerFromRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_30<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                        >,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                        integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                    >(
                        &mut RawMatchClosure_30::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    BacktrackStack::set_sp(
                        backtrack_stack,
                        *InterpreterRegisters::index(registers, register_index as usize) as u32,
                    );
                    pc = next_pc;
                }
                Bytecode::PopCurrentPosition => {
                    let current_bc = Bytecode::PopCurrentPosition;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    current = BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                Bytecode::Backtrack => {
                    let argument_tuple = apply_move::<
                        RawMatchClosure_31<u16>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandBacktrack>>,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandBacktrack>,
                        integral_constant<BytecodeOperandNamesOperandBacktrack>,
                    >(
                        &mut RawMatchClosure_31::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandBacktrack>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandBacktrack>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let return_code = argument_tuple.parts().0;
                    backtrack_count = backtrack_count.wrapping_add(1);
                    if backtrack_count == backtrack_limit {
                        return IrregexpInterpreterResult::from_raw(return_code as i32);
                    }
                    let result = handle_interrupts::<u16>(
                        isolate,
                        call_origin,
                        code_array,
                        subject_string,
                        &raw mut code_base,
                        &raw mut subject,
                        &raw mut pc,
                    );
                    if !matches!(result, IrregexpInterpreterResult::SUCCESS) {
                        return result;
                    }
                    next_pc = code_base.offset(BacktrackStack::pop(backtrack_stack) as isize);
                    pc = next_pc;
                }
                Bytecode::PopRegister => {
                    let current_bc = Bytecode::PopRegister;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_32<u16>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPopRegister>>,
                        TupleU16,
                        integral_constant<BytecodeOperandNamesOperandPopRegister>,
                        integral_constant<BytecodeOperandNamesOperandPopRegister>,
                    >(
                        &mut RawMatchClosure_32::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandPopRegister>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandPopRegister>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let register_index = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    *InterpreterRegisters::index(registers, register_index as usize) =
                        BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                Bytecode::Fail => {
                    Histogram::add_sample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    return IrregexpInterpreterResult::FAILURE;
                }
                Bytecode::Succeed => {
                    Histogram::add_sample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    InterpreterRegisters::copy_to_output_registers(registers);
                    return IrregexpInterpreterResult::SUCCESS;
                }
                Bytecode::AdvanceCurrentPosition => {
                    let current_bc = Bytecode::AdvanceCurrentPosition;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_33<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                    >(
                        &mut RawMatchClosure_33::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let by = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    advance_current_position!(by, current);
                    pc = next_pc;
                }
                Bytecode::GoTo => {
                    let argument_tuple = apply_move::<
                        RawMatchClosure_34<u16>,
                        TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandGoTo>>,
                        tuple_1_5,
                        integral_constant<BytecodeOperandNamesOperandGoTo>,
                        integral_constant<BytecodeOperandNamesOperandGoTo>,
                    >(
                        &mut RawMatchClosure_34::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<integral_constant<BytecodeOperandNamesOperandGoTo>> {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandGoTo>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let label = argument_tuple.parts().0;
                    next_pc = code_base.offset(label as isize);
                    pc = next_pc;
                }
                Bytecode::AdvanceCpAndGoto => {
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_8<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_8<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_8::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                                integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (by, on_goto) = argument_tuple.parts();
                    next_pc = code_base.offset(on_goto as isize);
                    advance_current_position!(by, current);
                    pc = next_pc;
                }
                Bytecode::CheckFixedLengthLoop => {
                    let current_bc = Bytecode::CheckFixedLengthLoop;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_35<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                        >,
                        tuple_1_5,
                        integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                        integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                    >(
                        &mut RawMatchClosure_35::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let on_tos_equals_current_position = argument_tuple.parts().0;
                    if current == BacktrackStack::peek(backtrack_stack) {
                        next_pc = code_base.offset(on_tos_equals_current_position as isize);
                        BacktrackStack::pop(backtrack_stack);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::LoadCurrentCharacter => {
                    let current_bc = Bytecode::LoadCurrentCharacter;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_36<u16>,
                        TupleBytecodeOperandNamesOperandOnFailure_3,
                        tuple<i16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
                    >(
                        &mut RawMatchClosure_36::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnFailure_3 {
                            __base: TupleImplBytecodeOperandNamesOperandOnFailure_3 {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
                    if !index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                    }
                    pc = next_pc;
                }
                Bytecode::LoadCurrentCharacterUnchecked => {
                    let current_bc = Bytecode::LoadCurrentCharacterUnchecked;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_37<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                    >(
                        &mut RawMatchClosure_37::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let cp_offset = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    current_char = *subject.index(pos as usize) as u32;
                    pc = next_pc;
                }
                Bytecode::Load2CurrentChars => {
                    let current_bc = Bytecode::Load2CurrentChars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_38<u16>,
                        TupleBytecodeOperandNamesOperandOnFailure,
                        tuple<i16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
                    >(
                        &mut RawMatchClosure_38::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnFailure {
                            __base: TupleImplBytecodeOperandNamesOperandOnFailure {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
                    if !index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                        current_char = load2_characters_u16(subject, current.wrapping_add(cp_offset as i32));
                    }
                    pc = next_pc;
                }
                Bytecode::Load2CurrentCharsUnchecked => {
                    let current_bc = Bytecode::Load2CurrentCharsUnchecked;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_39<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                        integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                    >(
                        &mut RawMatchClosure_39::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let cp_offset = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    current_char = load2_characters_u16(subject, pos);
                    pc = next_pc;
                }
                Bytecode::Load4CurrentChars => {
                    let current_bc = Bytecode::Load4CurrentChars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_40<u16>,
                        TupleBytecodeOperandNamesOperandOnFailure_2,
                        tuple<i16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
                    >(
                        &mut RawMatchClosure_40::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnFailure_2 {
                            __base: TupleImplBytecodeOperandNamesOperandOnFailure_2 {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, bounds_check_offset, on_failure) = argument_tuple.parts();
                    if !index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                        current_char = load4_characters_u16(&raw const subject, current.wrapping_add(cp_offset as i32));
                    }
                    pc = next_pc;
                }
                Bytecode::Load4CurrentCharsUnchecked => {
                    let current_bc = Bytecode::Load4CurrentCharsUnchecked;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_41<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                        integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                    >(
                        &mut RawMatchClosure_41::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let cp_offset = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    current_char = load4_characters_u16(&raw const subject, pos);
                    pc = next_pc;
                }
                Bytecode::Check4Chars => {
                    let current_bc = Bytecode::Check4Chars;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_9<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        >,
                        TupleU32U32,
                        RawMatchClosure_9<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_9::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                                integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, on_equal) = argument_tuple.parts();
                    if characters == current_char {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacter => {
                    let current_bc = Bytecode::CheckCharacter;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_10<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_10<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_10::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                                integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, on_equal) = argument_tuple.parts();
                    if character as u32 == current_char {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNot4Chars => {
                    let current_bc = Bytecode::CheckNot4Chars;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_11<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        >,
                        TupleU32U32,
                        RawMatchClosure_11<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_11::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                                integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, on_not_equal) = argument_tuple.parts();
                    if characters != current_char {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotCharacter => {
                    let current_bc = Bytecode::CheckNotCharacter;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_12<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_12<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_12::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, on_not_equal) = argument_tuple.parts();
                    if character as u32 != current_char {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::AndCheck4Chars => {
                    let current_bc = Bytecode::AndCheck4Chars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_42<u16>,
                        TupleBytecodeOperandNamesOperandOnEqualCharacters,
                        tuple<u32, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
                    >(
                        &mut RawMatchClosure_42::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnEqualCharacters {
                            __base: TupleImplBytecodeOperandNamesOperandOnEqualCharacters {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, mask, on_equal) = argument_tuple.parts();
                    if characters == (current_char & mask) {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterAfterAnd => {
                    let current_bc = Bytecode::CheckCharacterAfterAnd;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_43<u16>,
                        TupleBytecodeOperandNamesOperandOnEqualCharacter,
                        tuple<u16, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
                    >(
                        &mut RawMatchClosure_43::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnEqualCharacter {
                            __base: TupleImplBytecodeOperandNamesOperandOnEqualCharacter {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, mask, on_equal) = argument_tuple.parts();
                    if character as u32 == (current_char & mask) {
                        next_pc = code_base.offset(on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::AndCheckNot4Chars => {
                    let current_bc = Bytecode::AndCheckNot4Chars;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_44<u16>,
                        TupleBytecodeOperandNamesOperandOnNotEqualCharacters,
                        tuple<u32, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
                    >(
                        &mut RawMatchClosure_44::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnNotEqualCharacters {
                            __base: TupleImplBytecodeOperandNamesOperandOnNotEqualCharacters {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (characters, mask, on_not_equal) = argument_tuple.parts();
                    if characters != (current_char & mask) {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotCharacterAfterAnd => {
                    let current_bc = Bytecode::CheckNotCharacterAfterAnd;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_45<u16>,
                        TupleBytecodeOperandNamesOperandOnNotEqualCharacter,
                        tuple<u16, u32, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
                    >(
                        &mut RawMatchClosure_45::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnNotEqualCharacter {
                            __base: TupleImplBytecodeOperandNamesOperandOnNotEqualCharacter {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character, mask, on_not_equal) = argument_tuple.parts();
                    if character as u32 != (current_char & mask) {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotCharacterAfterMinusAnd => {
                    let current_bc = Bytecode::CheckNotCharacterAfterMinusAnd;
                    let argument_tuple = apply_4::<
                        *mut RawMatchClosure<u16>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
                        tuple_4<u16, u16, u16, u32>,
                        RawMatchClosure<u16>,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
                        (),
                        (),
                        (),
                        (),
                        (),
                        0,
                        0,
                    >(
                        &mut RawMatchClosure::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
                            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
                                _empty: 0,
                            },
                        },
                    );
                    let (character, minus, mask, on_not_equal) = argument_tuple.parts();
                    if character as u32 != (current_char.wrapping_sub(minus as u32) & mask as u32) {
                        next_pc = code_base.offset(on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterInRange => {
                    let current_bc = Bytecode::CheckCharacterInRange;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_46<u16>,
                        TupleBytecodeOperandNamesOperandOnInRange,
                        tuple<u16, u16, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
                    >(
                        &mut RawMatchClosure_46::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnInRange {
                            __base: TupleImplBytecodeOperandNamesOperandOnInRange {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (from, to, on_in_range) = argument_tuple.parts();
                    if from as u32 <= current_char && current_char <= to as u32 {
                        next_pc = code_base.offset(on_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterNotInRange => {
                    let current_bc = Bytecode::CheckCharacterNotInRange;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_47<u16>,
                        TupleBytecodeOperandNamesOperandOnNotInRange,
                        tuple<u16, u16, u32>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
                    >(
                        &mut RawMatchClosure_47::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnNotInRange {
                            __base: TupleImplBytecodeOperandNamesOperandOnNotInRange {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (from, to, on_not_in_range) = argument_tuple.parts();
                    if from as u32 > current_char || current_char > to as u32 {
                        next_pc = code_base.offset(on_not_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckBitInTable => {
                    let current_bc = Bytecode::CheckBitInTable;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_13<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        >,
                        TupleU32Str,
                        RawMatchClosure_13<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_13::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                                integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (on_bit_set, table) = argument_tuple.parts();
                    if check_bit_in_table(current_char, table) {
                        next_pc = code_base.offset(on_bit_set as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterLT => {
                    let current_bc = Bytecode::CheckCharacterLT;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_14<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_14<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_14::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (limit, on_less) = argument_tuple.parts();
                    if current_char < limit as u32 {
                        next_pc = code_base.offset(on_less as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckCharacterGT => {
                    let current_bc = Bytecode::CheckCharacterGT;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_15<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_15<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_15::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                                integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (limit, on_greater) = argument_tuple.parts();
                    if current_char > limit as u32 {
                        next_pc = code_base.offset(on_greater as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::IfRegisterLT => {
                    let current_bc = Bytecode::IfRegisterLT;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_48<u16>,
                        TupleBytecodeOperandNamesOperandOnLessThan,
                        tuple<u16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
                    >(
                        &mut RawMatchClosure_48::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnLessThan {
                            __base: TupleImplBytecodeOperandNamesOperandOnLessThan {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, comparand, on_less_than) = argument_tuple.parts();
                    if *InterpreterRegisters::index(registers, register_index as usize) < comparand {
                        next_pc = code_base.offset(on_less_than as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::IfRegisterGE => {
                    let current_bc = Bytecode::IfRegisterGE;
                    let argument_tuple = apply_move_2::<
                        RawMatchClosure_49<u16>,
                        TupleBytecodeOperandNamesOperandOnGreaterOrEqual,
                        tuple<u16, i32, u32>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
                    >(
                        &mut RawMatchClosure_49::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandOnGreaterOrEqual {
                            __base: TupleImplBytecodeOperandNamesOperandOnGreaterOrEqual {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, comparand, on_greater_or_equal) = argument_tuple.parts();
                    if *InterpreterRegisters::index(registers, register_index as usize) >= comparand {
                        next_pc = code_base.offset(on_greater_or_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::IfRegisterEqPos => {
                    let current_bc = Bytecode::IfRegisterEqPos;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_16<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_16<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_16::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                                integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (register_index, on_eq) = argument_tuple.parts();
                    if *InterpreterRegisters::index(registers, register_index as usize) == current {
                        next_pc = code_base.offset(on_eq as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRef => {
                    let current_bc = Bytecode::CheckNotBackRef;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_17<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_17<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_17::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !compare_chars_equal::<u16, u16>(
                                subject.index(from as usize),
                                subject.index(current as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefBackward => {
                    let current_bc = Bytecode::CheckNotBackRefBackward;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_18<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_18<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_18::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !compare_chars_equal::<u16, u16>(
                                subject.index(from as usize),
                                subject.index(current.wrapping_sub(len) as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCaseUnicode => {
                    let current_bc = Bytecode::CheckNotBackRefNoCaseUnicode;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_19<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_19<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_19::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !back_ref_matches_no_case(isolate, from, current, len, subject, true)
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCase => {
                    let current_bc = Bytecode::CheckNotBackRefNoCase;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_20<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_20<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_20::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !back_ref_matches_no_case(isolate, from, current, len, subject, false)
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCaseUnicodeBackward => {
                    let current_bc = Bytecode::CheckNotBackRefNoCaseUnicodeBackward;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_21<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_21<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_21::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !back_ref_matches_no_case(isolate, from, current.wrapping_sub(len), len, subject, true)
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckNotBackRefNoCaseBackward => {
                    let current_bc = Bytecode::CheckNotBackRefNoCaseBackward;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_22<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        >,
                        TupleU16U32,
                        RawMatchClosure_22<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_22::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (start_reg, on_not_equal) = argument_tuple.parts();
                    let from = *InterpreterRegisters::index(registers, start_reg as usize);
                    let len =
                        (*InterpreterRegisters::index(registers, (start_reg as i32 + 1) as usize)).wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !back_ref_matches_no_case(isolate, from, current.wrapping_sub(len), len, subject, false)
                        {
                            next_pc = code_base.offset(on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    pc = next_pc;
                }
                Bytecode::CheckAtStart => {
                    let current_bc = Bytecode::CheckAtStart;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_23<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_23<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_23::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                                integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, on_at_start) = argument_tuple.parts();
                    if current.wrapping_add(cp_offset as i32) == 0 {
                        next_pc = code_base.offset(on_at_start as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckNotAtStart => {
                    let current_bc = Bytecode::CheckNotAtStart;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_24<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_24<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_24::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                                integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, on_not_at_start) = argument_tuple.parts();
                    if current.wrapping_add(cp_offset as i32) == 0 {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(on_not_at_start as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::SetCurrentPositionFromEnd => {
                    let current_bc = Bytecode::SetCurrentPositionFromEnd;
                    let argument_tuple = apply_move::<
                        RawMatchClosure_50<u16>,
                        TupleBytecodeOperandNamesOperand_2<
                            integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                        >,
                        TupleI16,
                        integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                        integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                    >(
                        &mut RawMatchClosure_50::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperand_2::<
                            integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                        > {
                            __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let by = argument_tuple.parts().0;
                    next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    if subject.length().wrapping_sub(current) > by as i32 {
                        current = subject.length().wrapping_sub(by as i32);
                        current_char = *subject.index(current.wrapping_sub(1) as usize) as u32;
                    }
                    pc = next_pc;
                }
                Bytecode::CheckPosition => {
                    let current_bc = Bytecode::CheckPosition;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_25<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        >,
                        TupleI16U32,
                        RawMatchClosure_25<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_25::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                                integral_constant<BytecodeOperandNamesOperandCheckPosition>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, on_failure) = argument_tuple.parts();
                    let mut pos = current.wrapping_add(cp_offset as i32);
                    if pos >= subject.length() || pos < 0 {
                        next_pc = code_base.offset(on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::CheckSpecialClassRanges => {
                    let current_bc = Bytecode::CheckSpecialClassRanges;
                    let argument_tuple = apply::<
                        *mut RawMatchClosure_26<u16>,
                        *mut TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        >,
                        TupleStandardCharacterSetU32,
                        RawMatchClosure_26<u16>,
                        TupleBytecodeOperandNamesOperandIntegralConstant<
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        >,
                        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        (),
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_26::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandIntegralConstant::<
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                        > {
                            __base: TupleImplBytecodeOperandNamesOperand::<
                                integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                                integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
                            > {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (character_set, on_no_match) = argument_tuple.parts();
                    let match_ = check_special_class_ranges_u16(current_char, character_set);
                    if match_ {
                        next_pc = pc.offset(Bytecodes::size(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(on_no_match as isize);
                    }
                    pc = next_pc;
                }
                Bytecode::SkipUntilChar => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand_2::<
                        RawMatchClosure_51<u16>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
                        u16,
                        u32,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
                    >(
                        &mut RawMatchClosure_51::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
                            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if character as u32 == current_char {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilCharAnd => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand::<
                        RawMatchClosure_52<u16>,
                        *mut TupleBytecodeOperandNamesOperandCpOffsetMask,
                        u32,
                        u32,
                        TupleBytecodeOperandNamesOperandCpOffsetMask,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_52::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandCpOffsetMask {
                            __base: TupleImplBytecodeOperandNamesOperandCpOffsetMask {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if character as u32 == (current_char & mask) {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilBitInTable => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand_2::<
                        RawMatchClosure_53<u16>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
                        *const u8,
                        u32,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
                    >(
                        &mut RawMatchClosure_53::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
                            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if check_bit_in_table(current_char, table) {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilGtOrNotBitInTable => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand::<
                        RawMatchClosure_54<u16>,
                        *mut TupleBytecodeOperandNamesOperandCpOffsetTable,
                        *const u8,
                        u32,
                        TupleBytecodeOperandNamesOperandCpOffsetTable,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_54::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandCpOffsetTable {
                            __base: TupleImplBytecodeOperandNamesOperandCpOffsetTable {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        if current_char > character as u32 {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if !check_bit_in_table(current_char, table) {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilCharOrChar => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand::<
                        RawMatchClosure_55<u16>,
                        *mut TupleBytecodeOperandNamesOperandCpOffsetChar2,
                        u16,
                        u32,
                        TupleBytecodeOperandNamesOperandCpOffsetChar2,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                        0,
                    >(
                        &mut RawMatchClosure_55::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandCpOffsetChar2 {
                            __base: TupleImplBytecodeOperandNamesOperandCpOffsetChar2 {
                                _empty: 0,
                                _of: std::marker::PhantomData,
                            },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let (cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match) =
                        argument_tuple.parts();
                    while index_is_in_bounds(current.wrapping_add(bounds_check_offset), subject.length()) {
                        current_char = *subject.index(current.wrapping_add(cp_offset as i32) as usize) as u32;
                        // The two if-statements below are split up intentionally, as combining
                        // them seems to result in register allocation behaving quite
                        // differently and slowing down the resulting code.
                        if char1 as u32 == current_char {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if char2 as u32 == current_char {
                            next_pc = code_base.offset(on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_no_match as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilOneOfMasked => {
                    let argument_tuple = apply_move_bytecode_operand_names_operand_3::<
                        RawMatchClosure_2<u16>,
                        *mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
                        u32,
                        TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
                    >(
                        &mut RawMatchClosure_2::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant {
                            __base:
                                TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize {
                                    _empty: 0,
                                },
                        },
                    );
                    let (
                        cp_offset,
                        advance_by,
                        both_chars,
                        both_mask,
                        max_offset,
                        chars1,
                        mask1,
                        chars2,
                        mask2,
                        on_match1,
                        on_match2,
                        on_failure,
                    ) = argument_tuple.parts();
                    // We should only get here in 1-byte mode.
                    while index_is_in_bounds(current.wrapping_add(max_offset), subject.length()) {
                        let mut pos = current.wrapping_add(cp_offset as i32);
                        current_char = load4_characters_u16(&raw const subject, pos);
                        if both_chars == (current_char & both_mask) {
                            if chars1 == (current_char & mask1) {
                                next_pc = code_base.offset(on_match1 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            if chars2 == (current_char & mask2) {
                                next_pc = code_base.offset(on_match2 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        advance_current_position!(advance_by, current);
                    }
                    next_pc = code_base.offset(on_failure as isize);
                    pc = next_pc;
                }
                Bytecode::SkipUntilOneOfMasked3 => {
                    let argument_tuple = apply_raw_match_closure::<u16>(&mut RawMatchClosure_56::<u16> { pc: &raw mut pc, no_gc: &raw mut no_gc, _of: std::marker::PhantomData }, &mut TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant { __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand { _empty: 0 } });
                    let (
                        bc0_cp_offset,
                        bc0_advance_by,
                        bc0_table,
                        bc1_bounds_check_offset,
                        bc1_on_failure,
                        bc1_cp_offset,
                        bc2_characters,
                        bc2_mask,
                        bc3_by,
                        bc4_bounds_check_offset,
                        bc4_cp_offset,
                        bc5_characters,
                        bc5_mask,
                        bc5_on_equal,
                        bc6_characters,
                        bc6_mask,
                        bc6_on_equal,
                        bc7_characters,
                        bc7_mask,
                        fallthrough_jump_target,
                    ) = argument_tuple.parts();
                    // We should only get here in 1-byte mode.
                    loop {
                        // bc0: SkipUntilBitInTable
                        // on_match and on_no_match are constrained to jump to bc1.
                        while index_is_in_bounds(current.wrapping_add(bc0_cp_offset as i32), subject.length()) {
                            current_char = *subject.index(current.wrapping_add(bc0_cp_offset as i32) as usize) as u32;
                            if check_bit_in_table(current_char, bc0_table) {
                                break;
                            }
                            advance_current_position!(bc0_advance_by, current);
                        }
                        // bc1: Load4CurrentChars
                        if !index_is_in_bounds(current.wrapping_add(bc1_bounds_check_offset), subject.length()) {
                            next_pc = code_base.offset(bc1_on_failure as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        // Load 4 characters
                        let mut pos = current.wrapping_add(bc1_cp_offset as i32);
                        current_char = load4_characters_u16(&raw const subject, pos);
                        // bc2: AndCheck4Chars
                        // on_equal is constrained to jump to bc4.
                        if bc2_characters == (current_char & bc2_mask) {
                            // bc4: Load4CurrentChars
                            // on_failure is constrained to jump to bc3 (AdvanceCpAndGoto).
                            if !index_is_in_bounds(current.wrapping_add(bc4_bounds_check_offset), subject.length()) {
                                // bc3: AdvanceCpAndGoto
                                // on_goto is constrained to jump back to bc0.
                                advance_current_position!(bc3_by, current);
                                continue;
                            }
                            // TODO(jgruber): Usually we can reuse some of the bytes loaded above.
                            pos = current.wrapping_add(bc4_cp_offset as i32);
                            current_char = load4_characters_u16(&raw const subject, pos);
                            // bc5: AndCheck4Chars
                            if bc5_characters == (current_char & bc5_mask) {
                                next_pc = code_base.offset(bc5_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc6: AndCheck4Chars
                            if bc6_characters == (current_char & bc6_mask) {
                                next_pc = code_base.offset(bc6_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc7: AndCheckNot4Chars
                            // on_not_equal is constrained to jump to bc3.
                            if bc7_characters == (current_char & bc7_mask) {
                                next_pc = code_base.offset(fallthrough_jump_target as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        // bc3: AdvanceCpAndGoto
                        // on_goto is constrained to jump back to bc0.
                        advance_current_position!(bc3_by, current);
                    }
                }
            }
        }
        // Label we jump to in DISPATCH(). There must be no instructions between the
        // end of the switch, this label and the end of the loop.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_27<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_27<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
    ) -> tuple_1_5 {
        make_tuple_13::<u32, tuple_1_5, u32>(BytecodeOperandsBase1::<
            { Bytecode::PushBacktrack as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_3<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_3<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandPushRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandPushRegister>,
    ) -> TupleU16StackCheckFlag {
        make_tuple_2::<u16, StackCheckFlag, TupleU16StackCheckFlag, u16, StackCheckFlag>(
            BytecodeOperandsBase::<
                { Bytecode::PushRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::StackCheckFlag as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::PushRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::StackCheckFlag as u8 },
            >::get::<StackCheckFlag, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_4<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_4<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSetRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSetRegister>,
    ) -> TupleU16I32 {
        make_tuple_2::<u16, i32, TupleU16I32, u16, i32>(
            BytecodeOperandsBase::<
                { Bytecode::SetRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::SetRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<i32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_5<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_5<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        ops_2: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
    ) -> TupleU16U16 {
        make_tuple_2::<u16, u16, TupleU16U16, u16, u16>(
            BytecodeOperandsBase::<
                { Bytecode::ClearRegisters as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Register as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::ClearRegisters as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Register as u8 },
            >::get::<u16, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_6<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_6<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
    ) -> TupleU16I16 {
        make_tuple_2::<u16, i16, TupleU16I16, u16, i16>(
            BytecodeOperandsBase::<
                { Bytecode::AdvanceRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Offset as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::AdvanceRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Offset as u8 },
            >::get::<i16, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_7<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_7<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
    ) -> TupleU16I16 {
        make_tuple_2::<u16, i16, TupleU16I16, u16, i16>(
            BytecodeOperandsBase::<
                { Bytecode::WriteCurrentPositionToRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Offset as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::WriteCurrentPositionToRegister as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Offset as u8 },
            >::get::<i16, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_28<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_28<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
    ) -> TupleU16 {
        make_tuple_13::<u16, TupleU16, u16>(BytecodeOperandsBase1::<
            { Bytecode::ReadCurrentPositionFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_29<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_29<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
    ) -> TupleU16 {
        make_tuple_13::<u16, TupleU16, u16>(BytecodeOperandsBase1::<
            { Bytecode::WriteStackPointerToRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_30<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_30<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
    ) -> TupleU16 {
        make_tuple_13::<u16, TupleU16, u16>(BytecodeOperandsBase1::<
            { Bytecode::ReadStackPointerFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_31<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_31<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandBacktrack>) -> TupleI16 {
        make_tuple_13::<i16, TupleI16, i16>(BytecodeOperandsBase1::<
            { Bytecode::Backtrack as u8 },
            { BytecodeOperandType::Int16 as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_32<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_32<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandPopRegister>) -> TupleU16 {
        make_tuple_13::<u16, TupleU16, u16>(BytecodeOperandsBase1::<
            { Bytecode::PopRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_33<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_33<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
    ) -> TupleI16 {
        make_tuple_13::<i16, TupleI16, i16>(BytecodeOperandsBase1::<
            { Bytecode::AdvanceCurrentPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_34<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_34<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandGoTo>) -> tuple_1_5 {
        make_tuple_13::<u32, tuple_1_5, u32>(BytecodeOperandsBase1::<
            { Bytecode::GoTo as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_8<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_8<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
    ) -> TupleI16U32 {
        make_tuple_2::<i16, u32, TupleI16U32, i16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::AdvanceCpAndGoto as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::AdvanceCpAndGoto as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_35<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_35<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
    ) -> tuple_1_5 {
        make_tuple_13::<u32, tuple_1_5, u32>(BytecodeOperandsBase1::<
            { Bytecode::CheckFixedLengthLoop as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_36<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_36<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
    ) -> tuple<i16, i32, u32> {
        make_tuple::<i16, i32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::LoadCurrentCharacter as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::LoadCurrentCharacter as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::LoadCurrentCharacter as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_37<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_37<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
    ) -> TupleI16 {
        make_tuple_13::<i16, TupleI16, i16>(BytecodeOperandsBase1::<
            { Bytecode::LoadCurrentCharacterUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_38<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_38<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        make_tuple::<i16, i32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::Load2CurrentChars as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::Load2CurrentChars as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::Load2CurrentChars as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_39<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_39<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
    ) -> TupleI16 {
        make_tuple_13::<i16, TupleI16, i16>(BytecodeOperandsBase1::<
            { Bytecode::Load2CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_40<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_40<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        make_tuple::<i16, i32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::Load4CurrentChars as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::Load4CurrentChars as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::Load4CurrentChars as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::BoundsCheckOffset as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_41<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_41<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
    ) -> TupleI16 {
        make_tuple_13::<i16, TupleI16, i16>(BytecodeOperandsBase1::<
            { Bytecode::Load4CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_9<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_9<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
    ) -> TupleU32U32 {
        make_tuple_2::<u32, u32, TupleU32U32, u32, u32>(
            BytecodeOperandsBase::<
                { Bytecode::Check4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::Check4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_10<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_10<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckCharacter as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckCharacter as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_11<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_11<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
    ) -> TupleU32U32 {
        make_tuple_2::<u32, u32, TupleU32U32, u32, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNot4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNot4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_12<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_12<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotCharacter as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotCharacter as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_42<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_42<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
    ) -> tuple<u32, u32, u32> {
        make_tuple::<u32, u32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::AndCheck4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::AndCheck4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::AndCheck4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 12>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_43<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_43<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        make_tuple::<u16, u32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_44<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_44<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
    ) -> tuple<u32, u32, u32> {
        make_tuple::<u32, u32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::AndCheckNot4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::AndCheckNot4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::AndCheckNot4Chars as u8 },
                { BytecodeOperandType::Uint32 as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 12>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_45<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_45<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        make_tuple::<u16, u32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckNotCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckNotCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckNotCharacterAfterAnd as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Uint32 as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) -> tuple_4<u16, u16, u16, u32> {
        make_tuple_10::<u32>(
            BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get::<u16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get::<u16, 6>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_46<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_46<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
    ) -> tuple<u16, u16, u32> {
        make_tuple::<u16, u16, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterInRange as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Char as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterInRange as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Char as u8 },
            >::get::<u16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterInRange as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Char as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_47<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_47<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
    ) -> tuple<u16, u16, u32> {
        make_tuple::<u16, u16, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterNotInRange as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Char as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterNotInRange as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Char as u8 },
            >::get::<u16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::CheckCharacterNotInRange as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::Char as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_13<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_13<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    ) -> TupleU32Str {
        make_tuple_2::<u32, *const u8, TupleU32Str, u32, *const u8>(
            BytecodeOperandsBase::<
                { Bytecode::CheckBitInTable as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckBitInTable as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get_table(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_14<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_14<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckCharacterLT as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckCharacterLT as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_15<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_15<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckCharacterGT as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckCharacterGT as u8 },
                { BytecodeOperandType::Char as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_48<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_48<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        ops_3: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
    ) -> tuple<u16, i32, u32> {
        make_tuple::<u16, i32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::IfRegisterLT as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::IfRegisterLT as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::IfRegisterLT as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_49<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_49<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        ops_3: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
    ) -> tuple<u16, i32, u32> {
        make_tuple::<u16, i32, u32>(
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::IfRegisterGE as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::IfRegisterGE as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseJumpTarget::<
                { Bytecode::IfRegisterGE as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::Int32 as u8 },
            >::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_16<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_16<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::IfRegisterEqPos as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::IfRegisterEqPos as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_17<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_17<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRef as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRef as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_18<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_18<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefBackward as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefBackward as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_19<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_19<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_20<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_20<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCase as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCase as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_21<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_21<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_22<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_22<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
    ) -> TupleU16U32 {
        make_tuple_2::<u16, u32, TupleU16U32, u16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                { BytecodeOperandType::Register as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_23<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_23<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
    ) -> TupleI16U32 {
        make_tuple_2::<i16, u32, TupleI16U32, i16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckAtStart as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckAtStart as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_24<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_24<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
    ) -> TupleI16U32 {
        make_tuple_2::<i16, u32, TupleI16U32, i16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckNotAtStart as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckNotAtStart as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_50<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_50<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
    ) -> TupleI16 {
        make_tuple_13::<i16, TupleI16, i16>(BytecodeOperandsBase1::<
            { Bytecode::SetCurrentPositionFromEnd as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_25<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_25<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
    ) -> TupleI16U32 {
        make_tuple_2::<i16, u32, TupleI16U32, i16, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckPosition as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckPosition as u8 },
                { BytecodeOperandType::Offset as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_26<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_26<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
    ) -> TupleStandardCharacterSetU32 {
        make_tuple_2::<StandardCharacterSet, u32, TupleStandardCharacterSetU32, StandardCharacterSet, u32>(
            BytecodeOperandsBase::<
                { Bytecode::CheckSpecialClassRanges as u8 },
                { BytecodeOperandType::StandardCharacterSet as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<StandardCharacterSet, 1>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase::<
                { Bytecode::CheckSpecialClassRanges as u8 },
                { BytecodeOperandType::StandardCharacterSet as u8 },
                { BytecodeOperandType::JumpTarget as u8 },
            >::get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_51<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_51<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    ) -> TupleI16I32U16 {
        make_tuple_5::<i16, u16, u32>(
            BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
                i16,
                2,
            >(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
                i16,
                4,
            >(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
                u16,
                6,
            >(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
                i32,
                8,
            >(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
                u32,
                12,
            >(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
                u32,
                16,
            >(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_52<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_52<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    ) -> crate::lib::tuple::TupleI16U32 {
        make_tuple_8::<i16, u16, u32, u32>(BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<i16, 2>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<i16, 4>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u16, 6>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u32, 8>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<i32, 12>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u32, 16>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u32, 20>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_53<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_53<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    ) -> TupleI16I32Str {
        make_tuple_5::<i16, *const u8, u32>(BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get::<i16, 2>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get::<i16, 4>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get_table(*(*this).pc, *(*this).no_gc), BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get::<i32, 24>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get::<u32, 28>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get::<u32, 32>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_54<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_54<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    ) -> TupleI16Str {
        make_tuple_8::<i16, u16, *const u8, u32>(
            BytecodeOperandsBaseChar::<
                { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseChar::<
                { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseChar::<
                { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get::<u16, 6>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseChar::<
                { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get_table(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseChar::<
                { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get::<i32, 24>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseChar::<
                { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get::<u32, 28>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseChar::<
                { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                { BytecodeOperandType::BitTable as u8 },
            >::get::<u32, 32>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_55<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_55<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    ) -> TupleI16U16U32 {
        make_tuple_8::<i16, u16, u16, u32>(BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<i16, 2>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<i16, 4>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<u16, 6>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<u16, 8>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<i32, 12>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<u32, 16>(*(*this).pc, *(*this).no_gc), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<u32, 20>(*(*this).pc, *(*this).no_gc))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_2<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_2<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    ) -> TupleI16U32U32 {
        make_tuple_9::<i16, u32>(
            BytecodeOperandsBaseUint32::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 8>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 12>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<i32, 16>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 20>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 24>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 28>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 32>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 36>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 40>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseUint32::get::<u32, 44>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatchClosure_56<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatchClosure_56<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
        ops_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>,
    ) -> TupleI32_2<i16, *const u8, u32> {
        make_tuple_7::<i16, *const u8, u32>(
            BytecodeOperandsBaseBitTable::get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get_bc0_table(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<i32, 24>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 28>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<i16, 32>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 36>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 40>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<i16, 44>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<i32, 48>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<i16, 52>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 56>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 60>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 64>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 68>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 72>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 76>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 80>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 84>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBaseBitTable::get::<u32, 88>(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
        tuple_1_5,
        integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_27<Char>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandPushBacktrack>) -> tuple_1_5 {
        RawMatchClosure_27::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandPushRegister>,
        integral_constant<BytecodeOperandNamesOperandPushRegister>,
        TupleU16StackCheckFlag,
        integral_constant<BytecodeOperandNamesOperandPushRegister>,
        integral_constant<BytecodeOperandNamesOperandPushRegister>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_3<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandPushRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandPushRegister>,
    ) -> TupleU16StackCheckFlag {
        RawMatchClosure_3::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandSetRegister>,
        integral_constant<BytecodeOperandNamesOperandSetRegister>,
        TupleU16I32,
        integral_constant<BytecodeOperandNamesOperandSetRegister>,
        integral_constant<BytecodeOperandNamesOperandSetRegister>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_4<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSetRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSetRegister>,
    ) -> TupleU16I32 {
        RawMatchClosure_4::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        TupleU16U16,
        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_5<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
        ops_2: integral_constant<BytecodeOperandNamesOperandClearRegisters>,
    ) -> TupleU16U16 {
        RawMatchClosure_5::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
        TupleU16I16,
        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
        integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_6<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAdvanceRegister>,
    ) -> TupleU16I16 {
        RawMatchClosure_6::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
        TupleU16I16,
        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
        integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_7<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
        ops_2: integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>,
    ) -> TupleU16I16 {
        RawMatchClosure_7::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_28<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>,
    ) -> TupleU16 {
        RawMatchClosure_28::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_29<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>,
    ) -> TupleU16 {
        RawMatchClosure_29::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_30<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>,
    ) -> TupleU16 {
        RawMatchClosure_30::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandBacktrack>,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandBacktrack>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_31<Char>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandBacktrack>) -> TupleI16 {
        RawMatchClosure_31::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandPopRegister>,
        TupleU16,
        integral_constant<BytecodeOperandNamesOperandPopRegister>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_32<Char>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandPopRegister>) -> TupleU16 {
        RawMatchClosure_32::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_33<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>,
    ) -> TupleI16 {
        RawMatchClosure_33::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandGoTo>,
        tuple_1_5,
        integral_constant<BytecodeOperandNamesOperandGoTo>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_34<Char>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandGoTo>) -> tuple_1_5 {
        RawMatchClosure_34::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
        TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
        integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_8<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>,
    ) -> TupleI16U32 {
        RawMatchClosure_8::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
        tuple_1_5,
        integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_35<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>,
    ) -> tuple_1_5 {
        RawMatchClosure_35::<Char>::call(this, ops)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        tuple<i16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_36<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>,
    ) -> tuple<i16, i32, u32> {
        RawMatchClosure_36::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_37<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>,
    ) -> TupleI16 {
        RawMatchClosure_37::<Char>::call(this, ops)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        tuple<i16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_38<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        RawMatchClosure_38::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_39<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>,
    ) -> TupleI16 {
        RawMatchClosure_39::<Char>::call(this, ops)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        tuple<i16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_40<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>,
    ) -> tuple<i16, i32, u32> {
        RawMatchClosure_40::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_41<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>,
    ) -> TupleI16 {
        RawMatchClosure_41::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
        TupleU32U32,
        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_9<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheck4Chars>,
    ) -> TupleU32U32 {
        RawMatchClosure_9::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_10<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacter>,
    ) -> TupleU16U32 {
        RawMatchClosure_10::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
        TupleU32U32,
        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_11<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>,
    ) -> TupleU32U32 {
        RawMatchClosure_11::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_12<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>,
    ) -> TupleU16U32 {
        RawMatchClosure_12::<Char>::call(this, ops, ops_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        tuple<u32, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_42<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>,
    ) -> tuple<u32, u32, u32> {
        RawMatchClosure_42::<Char>::call(this, ops, ops_2, ops_3)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        tuple<u16, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_43<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        RawMatchClosure_43::<Char>::call(this, ops, ops_2, ops_3)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        tuple<u32, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_44<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        ops_2: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
        ops_3: integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>,
    ) -> tuple<u32, u32, u32> {
        RawMatchClosure_44::<Char>::call(this, ops, ops_2, ops_3)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        tuple<u16, u32, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_45<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>,
    ) -> tuple<u16, u32, u32> {
        RawMatchClosure_45::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWith4Ops<
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        tuple_4<u16, u16, u16, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    > for RawMatchClosure<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) -> tuple_4<u16, u16, u16, u32> {
        RawMatchClosure::<Char>::call(this, ops, ops_2, ops_3, ops_4)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        tuple<u16, u16, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_46<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>,
    ) -> tuple<u16, u16, u32> {
        RawMatchClosure_46::<Char>::call(this, ops, ops_2, ops_3)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        tuple<u16, u16, u32>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_47<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>,
    ) -> tuple<u16, u16, u32> {
        RawMatchClosure_47::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        TupleU32Str,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_13<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    ) -> TupleU32Str {
        RawMatchClosure_13::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_14<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>,
    ) -> TupleU16U32 {
        RawMatchClosure_14::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
        integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_15<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>,
    ) -> TupleU16U32 {
        RawMatchClosure_15::<Char>::call(this, ops, ops_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        tuple<u16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_48<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
        ops_3: integral_constant<BytecodeOperandNamesOperandIfRegisterLT>,
    ) -> tuple<u16, i32, u32> {
        RawMatchClosure_48::<Char>::call(this, ops, ops_2, ops_3)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Char: Copy>
    CallWith3Args<
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        tuple<u16, i32, u32>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        (),
        (),
        (),
        (),
    > for RawMatchClosure_49<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
        ops_3: integral_constant<BytecodeOperandNamesOperandIfRegisterGE>,
    ) -> tuple<u16, i32, u32> {
        RawMatchClosure_49::<Char>::call(this, ops, ops_2, ops_3)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
        integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_16<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
        ops_2: integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>,
    ) -> TupleU16U32 {
        RawMatchClosure_16::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_17<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>,
    ) -> TupleU16U32 {
        RawMatchClosure_17::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_18<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>,
    ) -> TupleU16U32 {
        RawMatchClosure_18::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_19<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>,
    ) -> TupleU16U32 {
        RawMatchClosure_19::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_20<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>,
    ) -> TupleU16U32 {
        RawMatchClosure_20::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_21<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>,
    ) -> TupleU16U32 {
        RawMatchClosure_21::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
        TupleU16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
        integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_22<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>,
    ) -> TupleU16U32 {
        RawMatchClosure_22::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
        TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
        integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_23<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckAtStart>,
    ) -> TupleI16U32 {
        RawMatchClosure_23::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
        TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
        integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_24<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>,
    ) -> TupleI16U32 {
        RawMatchClosure_24::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithArgsAndArgs<
        integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
        TupleI16,
        integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
        (),
        0,
        0,
        0,
    > for RawMatchClosure_50<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>,
    ) -> TupleI16 {
        RawMatchClosure_50::<Char>::call(this, ops)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
        TupleI16U32,
        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
        integral_constant<BytecodeOperandNamesOperandCheckPosition>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_25<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckPosition>,
    ) -> TupleI16U32 {
        RawMatchClosure_25::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWithOps<
        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
        TupleStandardCharacterSetU32,
        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
        integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    > for RawMatchClosure_26<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>,
    ) -> TupleStandardCharacterSetU32 {
        RawMatchClosure_26::<Char>::call(this, ops, ops_2)
    }
}

impl<Char: Copy>
    CallWith6Ops_2<
        BytecodeOperandNamesOperandSkipUntilChar,
        u16,
        u32,
        integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    > for RawMatchClosure_51<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilChar>,
    ) -> TupleI16I32U16 {
        RawMatchClosure_51::<Char>::call(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6)
    }
}

impl<Char: Copy>
    CallWith7Ops<
        BytecodeOperandNamesOperandSkipUntilCharAnd,
        u32,
        u32,
        integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    > for RawMatchClosure_52<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>,
    ) -> crate::lib::tuple::TupleI16U32 {
        RawMatchClosure_52::<Char>::call(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

impl<Char: Copy>
    CallWith6Ops_2<
        BytecodeOperandNamesOperandSkipUntilBitInTable,
        *const u8,
        u32,
        integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    > for RawMatchClosure_53<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>,
    ) -> TupleI16I32Str {
        RawMatchClosure_53::<Char>::call(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6)
    }
}

impl<Char: Copy>
    CallWith7Ops<
        BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
        *const u8,
        u32,
        integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    > for RawMatchClosure_54<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>,
    ) -> TupleI16Str {
        RawMatchClosure_54::<Char>::call(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

impl<Char: Copy>
    CallWith7Ops<
        BytecodeOperandNamesOperandSkipUntilCharOrChar,
        u16,
        u32,
        integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    > for RawMatchClosure_55<Char>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>,
    ) -> TupleI16U16U32 {
        RawMatchClosure_55::<Char>::call(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

impl<Char: Copy> CallWith12Ops_2<u32> for RawMatchClosure_2<Char> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    ) -> TupleI16U32U32 {
        RawMatchClosure_2::<Char>::call(
            this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7, ops_8, ops_9, ops_10, ops_11, ops_12,
        )
    }
}

impl IrregexpInterpreter {
    pub unsafe fn match_(
        isolate: *mut Isolate,
        regexp_data: Tagged<IrRegExpData>,
        mut subject_string: Tagged<String>,
        output_registers: *mut i32,
        output_register_count: i32,
        mut start_position: i32,
        call_origin: RegExpCallOrigin,
    ) -> i32 {
        if V8_FLAGS.regexp_tier_up.to_bool() {
            IrRegExpData::tier_up_tick(regexp_data.arrow());
        }
        let is_any_unicode =
            is_either_unicode(JSRegExp::as_regexp_flags(RegExpData::flags(regexp_data.arrow() as *const RegExpData)));
        let is_one_byte = String::is_one_byte_representation_underneath(subject_string);
        sbxcheck!(
            IrRegExpData::has_bytecode(regexp_data.arrow(), is_one_byte),
            c"regexp_data->has_bytecode(is_one_byte)"
        );
        let mut code_array = IrRegExpData::bytecode(regexp_data.arrow(), is_one_byte);
        let total_register_count = IrRegExpData::max_register_count(regexp_data.arrow());
        // match_internal only supports returning a single match per call. In global
        // mode, i.e. when output_registers has space for more than one match, we
        // need to keep running until all matches are filled in.
        let registers_per_match =
            JSRegExp::registers_for_capture_count(IrRegExpData::capture_count(regexp_data.arrow()));
        let number_of_matches_in_output_registers: i32 = rt::div(output_register_count, registers_per_match);
        let backtrack_limit = IrRegExpData::backtrack_limit(regexp_data.arrow());
        let mut num_matches: i32 = 0;
        let mut current_output_registers = output_registers;
        for _ in 0..number_of_matches_in_output_registers {
            let current_result = Self::match_internal(
                isolate,
                &raw mut code_array,
                &raw mut subject_string,
                current_output_registers,
                registers_per_match,
                total_register_count,
                start_position,
                call_origin,
                backtrack_limit as u32,
            );
            if matches!(current_result, IrregexpInterpreterResult::SUCCESS) {
                // Fall through.
            } else if matches!(current_result, IrregexpInterpreterResult::FAILURE) {
                break;
            } else {
                return current_result as i32;
            }
            // Found a match. Advance the index.

            num_matches = num_matches.wrapping_add(1);
            let mut next_start_position = *current_output_registers.add(1);
            if next_start_position == *current_output_registers.add(0) {
                // Zero-length matches.
                // TODO(jgruber): Use AdvanceStringIndex based on flat contents instead.
                next_start_position =
                    Utils::advance_string_index(subject_string, next_start_position as usize, is_any_unicode) as i32;
                if next_start_position > String::length(subject_string.arrow()) as i32 {
                    break;
                }
            }
            start_position = next_start_position;
            current_output_registers = current_output_registers.offset(registers_per_match as isize);
        }
        num_matches
    }

    pub unsafe fn match_internal(
        isolate: *mut Isolate,
        code_array: *mut Tagged<TrustedByteArray>,
        subject_string: *mut Tagged<String>,
        output_registers: *mut i32,
        output_register_count: i32,
        total_register_count: i32,
        start_position: i32,
        call_origin: RegExpCallOrigin,
        backtrack_limit: u32,
    ) -> IrregexpInterpreterResult {
        // Note: Heap allocation *is* allowed in two situations if calling from
        // Runtime:
        // 1. When creating & throwing a stack overflow exception. The interpreter
        //    aborts afterwards, and thus possible-moved objects are never used.
        // 2. When handling interrupts. We manually relocate unhandlified references
        //    after interrupts have run.
        let no_gc = DisallowGarbageCollection::new();
        let mut previous_char = b'\n' as u16;
        let mut subject_content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut subject_content, (*subject_string).arrow(), &raw const no_gc);
        // Because interrupts can result in GC and string content relocation, the
        // checksum verification in FlatContent may fail even though this code is
        // safe. See (2) above.
        if FlatContent::is_one_byte(&raw const subject_content) {
            let subject_vector = FlatContent::to_one_byte_vector(&raw const subject_content);
            if start_position != 0 {
                previous_char = *subject_vector.index(start_position.wrapping_sub(1) as usize) as u16;
            }
            raw_match_u8(
                isolate,
                code_array,
                subject_string,
                subject_vector,
                output_registers,
                output_register_count,
                total_register_count,
                start_position,
                previous_char as u32,
                call_origin,
                backtrack_limit,
            )
        } else {
            let subject_vector = FlatContent::to_uc16_vector(&raw const subject_content);
            if start_position != 0 {
                previous_char = *subject_vector.index(start_position.wrapping_sub(1) as usize);
            }
            raw_match_u16(
                isolate,
                code_array,
                subject_string,
                subject_vector,
                output_registers,
                output_register_count,
                total_register_count,
                start_position,
                previous_char as u32,
                call_origin,
                backtrack_limit,
            )
        }
    }

    /// In case a stack_overflow occurs, EXCEPTION is returned. The caller is
    /// responsible for creating the exception.
    ///
    /// RETRY is returned if a retry through the runtime is needed (e.g. when
    /// interrupts have been scheduled or the regexp is marked for tier-up).
    ///
    /// Arguments input_start and input_end are unused. They are only passed to
    /// match the signature of the native irregex code.
    ///
    /// Arguments output_registers and output_register_count describe the results
    /// array, which will contain register values of all captures if one or more
    /// matches were found. In this case, the return value is the number of
    /// matches. For all other return codes, the results array remains unmodified.
    pub unsafe fn match_for_call_from_js(
        subject: usize,
        start_position: i32,
        p3: usize,
        p4: usize,
        output_registers: *mut i32,
        output_register_count: i32,
        call_origin: RegExpCallOrigin,
        isolate: *mut Isolate,
        regexp_data: usize,
    ) -> i32 {
        // TODO(422992937): investigate running the interpreter in sandboxed mode.
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(isolate));
        let subject_string = cast::<TaggedObject, Tagged<String>, String, Object>(TaggedObject::with_o(subject));
        let regexp_data_obj = sbx_cast::<TrustedObject, IrRegExpData, CastTraitsIrRegExpData>(trusted_cast::<
            TaggedObject,
            Tagged<TrustedObject>,
            TrustedObject,
            Object,
        >(
            TaggedObject::with_o(regexp_data),
        ));
        if IrRegExpData::marked_for_tier_up(regexp_data_obj.arrow()) {
            // Returning RETRY will re-enter through runtime, where actual recompilation
            // for tier-up takes place.
            return IrregexpInterpreterResult::RETRY as i32;
        }
        Self::match_(
            isolate,
            regexp_data_obj,
            subject_string,
            output_registers,
            output_register_count,
            start_position,
            call_origin,
        )
    }

    /// In case a stack_overflow occurs, a StackOverflowException is created and
    /// EXCEPTION is returned.
    pub unsafe fn match_for_call_from_runtime(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject_string: DirectHandle<String>,
        output_registers: *mut i32,
        output_register_count: i32,
        start_position: i32,
    ) -> i32 {
        Self::match_(
            isolate,
            regexp_data.deref(),
            subject_string.deref(),
            output_registers,
            output_register_count,
            start_position,
            RegExpCallOrigin::FromRuntime,
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/regexp/regexp_interpreter.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
