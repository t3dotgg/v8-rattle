// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecodes-inl.h, src/regexp/regexp-bytecodes.cc, src/regexp/regexp-bytecodes.h

use crate::lib::array::array;
use crate::lib::ostream::{ostream, print_str, print_string_view};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleBytecodeOperandNamesOperand, TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand,
    TupleBytecodeOperandNamesOperandCpOffset, TupleBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperand_2, TupleImplBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperand, TupleImplBytecodeOperandNamesOperandCpOffset,
    TupleImplBytecodeOperandNamesOperand_2, TupleImplUsizeBytecodeOperandNamesOperand, apply_2, apply_3, apply_6,
    apply_for_each_operand_closure, apply_move_10, apply_move_8, apply_tuple, apply_tuple_2, tuple_1_2,
};
use crate::lib::type_traits::{
    CallWith12Ops, CallWith20Ops, CallWith2Ops_2, CallWith3Ops, CallWith4Args, CallWith6Ops, CallWith7Ops_2,
    CallWithAlt, integral_constant,
};
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_1, integer_sequence_2, integer_sequence_4,
    integer_sequence_7,
};
use crate::src::base::logging::unreachable;
use crate::src::codegen::label::Label;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::compiler::turboshaft::operations;
use crate::src::copies::lib::tuple;
use crate::src::copies::lib::tuple::{
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleI32I32, TupleI32StackCheckFlag,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual, TupleStandardCharacterSetLabel,
    TupleU16Label, TupleU32Label,
};
use crate::src::copies::lib::utility::{integer_sequence_12, integer_sequence_20, integer_sequence_6};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::regexp::regexp_code_generator;
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecode_generator::{
    BytecodeWriter, BytecodeWriterEmitClosure, BytecodeWriterEmitClosureByteArrayHandle,
    BytecodeWriterEmitClosureLabel, BytecodeWriterEmitClosureU16, BytecodeWriterEmitClosureU32,
    BytecodeWriterEmitClosureU32SkipUntilOneOfMasked, BytecodeWriterEmitClosure_2, BytecodeWriterEmitClosure_3,
    BytecodeWriterEmitClosure_4, EmitOperand, Get,
};
use crate::src::regexp::regexp_code_generator::{
    CodeGeneratorPreVisitBytecodesClosure, CodeGeneratorPreVisitBytecodesClosure_2, ForEachOperandOfType,
    GetWithBytecode, GetWithBytecode_2, VisitBytecodesClosure,
};
use crate::src::regexp::regexp_macro_assembler::{RegExpMacroAssembler, StackCheckFlag};
use crate::src::utils::ostreams::{AsHex, AsUC32, StdoutStream, print_as_hex, print_as_uc32};
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandType {
    Int16,
    Int32,
    Uint32,
    Char,
    JumpTarget,
    Offset,
    BoundsCheckOffset,
    Register,
    StackCheckFlag,
    StandardCharacterSet,
    BitTable,
}

impl BytecodeOperandType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::BitTable as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bytecode {
    Break,
    PushCurrentPosition,
    PushBacktrack,
    WriteCurrentPositionToRegister,
    ReadCurrentPositionFromRegister,
    WriteStackPointerToRegister,
    ReadStackPointerFromRegister,
    SetRegister,
    ClearRegisters,
    AdvanceRegister,
    PopCurrentPosition,
    PushRegister,
    PopRegister,
    Fail,
    Succeed,
    AdvanceCurrentPosition,
    GoTo,
    LoadCurrentCharacter,
    CheckPosition,
    CheckSpecialClassRanges,
    CheckCharacter,
    CheckNotCharacter,
    CheckCharacterAfterAnd,
    CheckNotCharacterAfterAnd,
    CheckNotCharacterAfterMinusAnd,
    CheckCharacterInRange,
    CheckCharacterNotInRange,
    CheckCharacterLT,
    CheckCharacterGT,
    IfRegisterLT,
    IfRegisterGE,
    IfRegisterEqPos,
    CheckAtStart,
    CheckNotAtStart,
    CheckFixedLengthLoop,
    SetCurrentPositionFromEnd,
    Backtrack,
    LoadCurrentCharacterUnchecked,
    CheckBitInTable,
    Load2CurrentChars,
    Load2CurrentCharsUnchecked,
    Load4CurrentChars,
    Load4CurrentCharsUnchecked,
    Check4Chars,
    CheckNot4Chars,
    AndCheck4Chars,
    AndCheckNot4Chars,
    AdvanceCpAndGoto,
    CheckNotBackRef,
    CheckNotBackRefNoCase,
    CheckNotBackRefNoCaseUnicode,
    CheckNotBackRefBackward,
    CheckNotBackRefNoCaseBackward,
    CheckNotBackRefNoCaseUnicodeBackward,
    SkipUntilBitInTable,
    SkipUntilCharAnd,
    SkipUntilChar,
    SkipUntilCharOrChar,
    SkipUntilGtOrNotBitInTable,
    SkipUntilOneOfMasked,
    SkipUntilOneOfMasked3,
}

impl Bytecode {
    /// The COUNT_BYTECODE macro will turn this into kLast = -1 +1 +1... which will
    /// evaluate to the same value as the last real bytecode.
    pub const LAST: Self = Self::SkipUntilOneOfMasked3;
}

impl Bytecode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bytecodes {
    pub _empty: u8,
}

impl Bytecodes {
    pub const COUNT: i32 = Bytecode::LAST as i32 + 1;

    #[inline]
    pub unsafe fn to_byte(bc: Bytecode) -> u8 { bc as u8 }

    #[inline]
    pub unsafe fn from_byte(byte: u8) -> Bytecode { Bytecode::from_raw(byte) }

    /// Extract the bytecode from the given `ptr`, which must point at the
    /// word32-aligned region containing the bytecode. Endian-ness independent.
    #[inline]
    pub unsafe fn from_ptr(ptr: *const rt::c_void) -> Bytecode { Self::from_byte(*(ptr as *const u8)) }

    #[inline]
    pub unsafe fn is_valid(byte: u8) -> bool { (byte as i32) < Self::COUNT }

    #[inline]
    pub unsafe fn is_valid_jump_target(byte: u8) -> bool {
        Self::is_valid(byte) && !matches!(Self::from_byte(byte), Bytecode::Break)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsChar {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsInt16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsInt32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsJumpTarget {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsUint32 {
    pub _empty: u8,
}

impl OperandTypeTraitsChar {
    pub const MAX_VALUE: u16 = u16::MAX;

    pub const SIZE: u8 = size_of::<u16>() as u8;
}

impl OperandTypeTraitsInt16 {
    pub const SIZE: u8 = size_of::<i16>() as u8;
}

impl OperandTypeTraitsInt32 {
    pub const SIZE: u8 = size_of::<i32>() as u8;
}

impl OperandTypeTraitsJumpTarget {
    pub const SIZE: u8 = size_of::<u32>() as u8;
}

impl OperandTypeTraitsUint32 {
    pub const SIZE: u8 = size_of::<u32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsBoundsCheckOffset {
    pub _empty: u8,
}
const _: () = assert!(RegExpMacroAssembler::MIN_CP_OFFSET >= i32::MIN);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsOffset {
    pub _empty: u8,
}
const _: () = assert!(RegExpMacroAssembler::MIN_CP_OFFSET >= i16::MIN as i32);
const _: () = assert!(RegExpMacroAssembler::MAX_CP_OFFSET <= i16::MAX as i32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsRegister {
    pub _empty: u8,
}
const _: () = assert!(RegExpMacroAssembler::MAX_REGISTER <= u16::MAX as i32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsStackCheckFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsStandardCharacterSet {
    pub _empty: u8,
}

impl OperandTypeTraitsBoundsCheckOffset {
    pub const SIZE: u8 = size_of::<i32>() as u8;
}

impl OperandTypeTraitsOffset {
    pub const SIZE: u8 = size_of::<i16>() as u8;
}

impl OperandTypeTraitsRegister {
    pub const SIZE: u8 = size_of::<u16>() as u8;
}

impl OperandTypeTraitsStackCheckFlag {
    pub const SIZE: u8 = size_of::<StackCheckFlag>() as u8;
}

impl OperandTypeTraitsStandardCharacterSet {
    pub const SIZE: u8 = size_of::<StandardCharacterSet>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraitsBitTable {
    pub _empty: u8,
}

impl OperandTypeTraitsBitTable {
    pub const SIZE: u8 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraitsCharChar {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraitsJumpTarget<const OPS0: u8, const OPS1: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits<const OPS0: u8, const OPS1: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits1<const OPS0: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_2<const OPS2: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraitsBitTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraitsCharOffset<const OPS3: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraitsUint32 {
    pub _empty: u8,
}

pub const BYTECODE_OPERANDS_TRAITS_SIZE: i32 = 4;

pub const BYTECODE_OPERANDS_TRAITS_SIZE_3: i32 = 12;

pub const BYTECODE_OPERANDS_TRAITS_SIZE_2: i32 = 8;

pub const BYTECODE_OPERANDS_TRAITS_SIZE_4: i32 = 24;

pub const BYTECODE_OPERANDS_TRAITS_SIZE_OFFSET: i32 = 36;

impl BytecodeOperandsTraitsBitTable {
    pub const SIZE: i32 = 92;
}

impl BytecodeOperandsTraits_2<{ BytecodeOperandType::Char as u8 }> {
    pub const SIZE: i32 = 20;
}

impl BytecodeOperandsTraitsUint32 {
    pub const SIZE: i32 = 48;
}

impl BytecodeOperandsTraitsJumpTarget<{ BytecodeOperandType::Uint32 as u8 }, { BytecodeOperandType::Uint32 as u8 }> {
    pub const SIZE: i32 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesAdvanceCpAndGoto {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesAdvanceCurrentPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesAdvanceRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesAndCheck4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesAndCheckNot4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesBacktrack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheck4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckAtStart {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckBitInTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckCharacter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckCharacterAfterAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckCharacterGT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckCharacterInRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckCharacterLT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckCharacterNotInRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckFixedLengthLoop {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNot4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotAtStart {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotBackRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotBackRefBackward {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotBackRefNoCase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotBackRefNoCaseBackward {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotBackRefNoCaseUnicode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotCharacter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotCharacterAfterAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckNotCharacterAfterMinusAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesCheckSpecialClassRanges {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesClearRegisters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesGoTo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesIfRegisterEqPos {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesIfRegisterGE {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesIfRegisterLT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesLoad2CurrentChars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesLoad2CurrentCharsUnchecked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesLoad4CurrentChars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesLoad4CurrentCharsUnchecked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesLoadCurrentCharacter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesLoadCurrentCharacterUnchecked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesPopRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesPushBacktrack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesPushRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesReadCurrentPositionFromRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesReadStackPointerFromRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSetCurrentPositionFromEnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSetRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSkipUntilBitInTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSkipUntilChar {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSkipUntilCharAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSkipUntilCharOrChar {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSkipUntilGtOrNotBitInTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSkipUntilOneOfMasked3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesSkipUntilOneOfMasked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesWriteCurrentPositionToRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesWriteStackPointerToRegister {
    pub _empty: u8,
}

rt::forward!(BytecodeOperandNamesAdvanceCpAndGoto as Name<BytecodeOperandNamesOperandAdvanceCpAndGoto>: name(op: BytecodeOperandNamesOperandAdvanceCpAndGoto) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesAdvanceCurrentPosition as Name_2<BytecodeOperandNamesOperandAdvanceCurrentPosition>: name(op: BytecodeOperandNamesOperandAdvanceCurrentPosition) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesAdvanceRegister as Name<BytecodeOperandNamesOperandAdvanceRegister>: name(op: BytecodeOperandNamesOperandAdvanceRegister) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesAndCheck4Chars as Name_3<BytecodeOperandNamesOperandAndCheck4Chars>: name(op: BytecodeOperandNamesOperandAndCheck4Chars) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesAndCheckNot4Chars as Name_3<BytecodeOperandNamesOperandAndCheckNot4Chars>: name(op: BytecodeOperandNamesOperandAndCheckNot4Chars) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesBacktrack as Name_2<BytecodeOperandNamesOperandBacktrack>: name(op: BytecodeOperandNamesOperandBacktrack) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheck4Chars as Name<BytecodeOperandNamesOperandCheck4Chars>: name(op: BytecodeOperandNamesOperandCheck4Chars) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckAtStart as Name<BytecodeOperandNamesOperandCheckAtStart>: name(op: BytecodeOperandNamesOperandCheckAtStart) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckBitInTable as Name<BytecodeOperandNamesOperandCheckBitInTable>: name(op: BytecodeOperandNamesOperandCheckBitInTable) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckCharacter as Name<BytecodeOperandNamesOperandCheckCharacter>: name(op: BytecodeOperandNamesOperandCheckCharacter) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckCharacterAfterAnd as Name_3<BytecodeOperandNamesOperandCheckCharacterAfterAnd>: name(op: BytecodeOperandNamesOperandCheckCharacterAfterAnd) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckCharacterGT as Name<BytecodeOperandNamesOperandCheckCharacterGT>: name(op: BytecodeOperandNamesOperandCheckCharacterGT) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckCharacterInRange as Name_3<BytecodeOperandNamesOperandCheckCharacterInRange>: name(op: BytecodeOperandNamesOperandCheckCharacterInRange) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckCharacterLT as Name<BytecodeOperandNamesOperandCheckCharacterLT>: name(op: BytecodeOperandNamesOperandCheckCharacterLT) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckCharacterNotInRange as Name_3<BytecodeOperandNamesOperandCheckCharacterNotInRange>: name(op: BytecodeOperandNamesOperandCheckCharacterNotInRange) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckFixedLengthLoop as Name_2<BytecodeOperandNamesOperandCheckFixedLengthLoop>: name(op: BytecodeOperandNamesOperandCheckFixedLengthLoop) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNot4Chars as Name<BytecodeOperandNamesOperandCheckNot4Chars>: name(op: BytecodeOperandNamesOperandCheckNot4Chars) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotAtStart as Name<BytecodeOperandNamesOperandCheckNotAtStart>: name(op: BytecodeOperandNamesOperandCheckNotAtStart) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotBackRef as Name<BytecodeOperandNamesOperandCheckNotBackRef>: name(op: BytecodeOperandNamesOperandCheckNotBackRef) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotBackRefBackward as Name<BytecodeOperandNamesOperandCheckNotBackRefBackward>: name(op: BytecodeOperandNamesOperandCheckNotBackRefBackward) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotBackRefNoCase as Name<BytecodeOperandNamesOperandCheckNotBackRefNoCase>: name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCase) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotBackRefNoCaseBackward as Name<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>: name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotBackRefNoCaseUnicode as Name<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>: name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward as Name<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>: name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotCharacter as Name<BytecodeOperandNamesOperandCheckNotCharacter>: name(op: BytecodeOperandNamesOperandCheckNotCharacter) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckNotCharacterAfterAnd as Name_3<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>: name(op: BytecodeOperandNamesOperandCheckNotCharacterAfterAnd) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckPosition as Name<BytecodeOperandNamesOperandCheckPosition>: name(op: BytecodeOperandNamesOperandCheckPosition) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesCheckSpecialClassRanges as Name<BytecodeOperandNamesOperandCheckSpecialClassRanges>: name(op: BytecodeOperandNamesOperandCheckSpecialClassRanges) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesClearRegisters as Name<BytecodeOperandNamesOperandClearRegisters>: name(op: BytecodeOperandNamesOperandClearRegisters) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesGoTo as Name_2<BytecodeOperandNamesOperandGoTo>: name(op: BytecodeOperandNamesOperandGoTo) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesIfRegisterEqPos as Name<BytecodeOperandNamesOperandIfRegisterEqPos>: name(op: BytecodeOperandNamesOperandIfRegisterEqPos) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesIfRegisterGE as Name_3<BytecodeOperandNamesOperandIfRegisterGE>: name(op: BytecodeOperandNamesOperandIfRegisterGE) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesIfRegisterLT as Name_3<BytecodeOperandNamesOperandIfRegisterLT>: name(op: BytecodeOperandNamesOperandIfRegisterLT) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesLoad2CurrentChars as Name_3<BytecodeOperandNamesOperandLoad2CurrentChars>: name(op: BytecodeOperandNamesOperandLoad2CurrentChars) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesLoad2CurrentCharsUnchecked as Name_2<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>: name(op: BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesLoad4CurrentChars as Name_3<BytecodeOperandNamesOperandLoad4CurrentChars>: name(op: BytecodeOperandNamesOperandLoad4CurrentChars) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesLoad4CurrentCharsUnchecked as Name_2<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>: name(op: BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesLoadCurrentCharacter as Name_3<BytecodeOperandNamesOperandLoadCurrentCharacter>: name(op: BytecodeOperandNamesOperandLoadCurrentCharacter) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesLoadCurrentCharacterUnchecked as Name_2<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>: name(op: BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesPopRegister as Name_2<BytecodeOperandNamesOperandPopRegister>: name(op: BytecodeOperandNamesOperandPopRegister) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesPushBacktrack as Name_2<BytecodeOperandNamesOperandPushBacktrack>: name(op: BytecodeOperandNamesOperandPushBacktrack) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesPushRegister as Name<BytecodeOperandNamesOperandPushRegister>: name(op: BytecodeOperandNamesOperandPushRegister) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesReadCurrentPositionFromRegister as Name_2<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>: name(op: BytecodeOperandNamesOperandReadCurrentPositionFromRegister) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesReadStackPointerFromRegister as Name_2<BytecodeOperandNamesOperandReadStackPointerFromRegister>: name(op: BytecodeOperandNamesOperandReadStackPointerFromRegister) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesSetCurrentPositionFromEnd as Name_2<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>: name(op: BytecodeOperandNamesOperandSetCurrentPositionFromEnd) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesSetRegister as Name<BytecodeOperandNamesOperandSetRegister>: name(op: BytecodeOperandNamesOperandSetRegister) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesSkipUntilBitInTable as Name_5<BytecodeOperandNamesOperandSkipUntilBitInTable>: name(op: BytecodeOperandNamesOperandSkipUntilBitInTable) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesSkipUntilChar as Name_5<BytecodeOperandNamesOperandSkipUntilChar>: name(op: BytecodeOperandNamesOperandSkipUntilChar) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesSkipUntilCharAnd as Name_4<BytecodeOperandNamesOperandSkipUntilCharAnd>: name(op: BytecodeOperandNamesOperandSkipUntilCharAnd) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesSkipUntilCharOrChar as Name_4<BytecodeOperandNamesOperandSkipUntilCharOrChar>: name(op: BytecodeOperandNamesOperandSkipUntilCharOrChar) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesSkipUntilGtOrNotBitInTable as Name_4<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>: name(op: BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesWriteCurrentPositionToRegister as Name<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>: name(op: BytecodeOperandNamesOperandWriteCurrentPositionToRegister) -> string_view = Self::name);
rt::forward!(BytecodeOperandNamesWriteStackPointerToRegister as Name_2<BytecodeOperandNamesOperandWriteStackPointerToRegister>: name(op: BytecodeOperandNamesOperandWriteStackPointerToRegister) -> string_view = Self::name);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAdvanceCpAndGoto {
    By,
    OnGoto,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAdvanceCurrentPosition {
    By,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAdvanceRegister {
    RegisterIndex,
    By,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAndCheck4Chars {
    Characters,
    Mask,
    OnEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAndCheckNot4Chars {
    Characters,
    Mask,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandBacktrack {
    ReturnCode,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheck4Chars {
    Characters,
    OnEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckAtStart {
    CpOffset,
    OnAtStart,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckBitInTable {
    OnBitSet,
    Table,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacter {
    Character,
    OnEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterAfterAnd {
    Character,
    Mask,
    OnEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterGT {
    Limit,
    OnGreater,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterInRange {
    From,
    To,
    OnInRange,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterLT {
    Limit,
    OnLess,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterNotInRange {
    From,
    To,
    OnNotInRange,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckFixedLengthLoop {
    OnTosEqualsCurrentPosition,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNot4Chars {
    Characters,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotAtStart {
    CpOffset,
    OnNotAtStart,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRef {
    StartReg,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefBackward {
    StartReg,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCase {
    StartReg,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward {
    StartReg,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode {
    StartReg,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward {
    StartReg,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotCharacter {
    Character,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotCharacterAfterAnd {
    Character,
    Mask,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd {
    Character,
    Minus,
    Mask,
    OnNotEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckPosition {
    CpOffset,
    OnFailure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckSpecialClassRanges {
    CharacterSet,
    OnNoMatch,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandClearRegisters {
    FromRegister,
    ToRegister,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandGoTo {
    Label,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandIfRegisterEqPos {
    RegisterIndex,
    OnEq,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandIfRegisterGE {
    RegisterIndex,
    Comparand,
    OnGreaterOrEqual,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandIfRegisterLT {
    RegisterIndex,
    Comparand,
    OnLessThan,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad2CurrentChars {
    CpOffset,
    BoundsCheckOffset,
    OnFailure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked {
    CpOffset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad4CurrentChars {
    CpOffset,
    BoundsCheckOffset,
    OnFailure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked {
    CpOffset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoadCurrentCharacter {
    CpOffset,
    BoundsCheckOffset,
    OnFailure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked {
    CpOffset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandPopRegister {
    RegisterIndex,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandPushBacktrack {
    Label,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandPushRegister {
    RegisterIndex,
    StackCheck,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandReadCurrentPositionFromRegister {
    RegisterIndex,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandReadStackPointerFromRegister {
    RegisterIndex,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSetCurrentPositionFromEnd {
    By,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSetRegister {
    RegisterIndex,
    Value,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilBitInTable {
    CpOffset,
    AdvanceBy,
    Table,
    BoundsCheckOffset,
    OnMatch,
    OnNoMatch,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilChar {
    CpOffset,
    AdvanceBy,
    Character,
    BoundsCheckOffset,
    OnMatch,
    OnNoMatch,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilCharAnd {
    CpOffset,
    AdvanceBy,
    Character,
    Mask,
    BoundsCheckOffset,
    OnMatch,
    OnNoMatch,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilCharOrChar {
    CpOffset,
    AdvanceBy,
    Char1,
    Char2,
    BoundsCheckOffset,
    OnMatch,
    OnNoMatch,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable {
    CpOffset,
    AdvanceBy,
    Character,
    Table,
    BoundsCheckOffset,
    OnMatch,
    OnNoMatch,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilOneOfMasked3 {
    Bc0CpOffset,
    Bc0AdvanceBy,
    Bc0Table,
    Bc1BoundsCheckOffset,
    Bc1OnFailure,
    Bc1CpOffset,
    Bc2Characters,
    Bc2Mask,
    Bc3By,
    Bc4BoundsCheckOffset,
    Bc4CpOffset,
    Bc5Characters,
    Bc5Mask,
    Bc5OnEqual,
    Bc6Characters,
    Bc6Mask,
    Bc6OnEqual,
    Bc7Characters,
    Bc7Mask,
    FallthroughJumpTarget,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilOneOfMasked {
    CpOffset,
    AdvanceBy,
    BothChars,
    BothMask,
    MaxOffset,
    Chars1,
    Mask1,
    Chars2,
    Mask2,
    OnMatch1,
    OnMatch2,
    OnFailure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandWriteCurrentPositionToRegister {
    RegisterIndex,
    CpOffset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandWriteStackPointerToRegister {
    RegisterIndex,
}

impl BytecodeOperandNamesAdvanceCpAndGoto {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAdvanceCpAndGoto) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CP_AND_GOTO.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CP_AND_GOTO: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view { __data: c"(by, on_goto)".as_ptr().add(1), __size: 2, _of: std::marker::PhantomData },
                string_view { __data: c"(by, on_goto)".as_ptr().add(5), __size: 7, _of: std::marker::PhantomData },
            ],
        }
    });

impl BytecodeOperandNamesAdvanceCurrentPosition {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAdvanceCurrentPosition) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CURRENT_POSITION.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CURRENT_POSITION: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view { __data: c"(by)".as_ptr().add(1), __size: 2, _of: std::marker::PhantomData }],
        }
    });

impl BytecodeOperandNamesAdvanceRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAdvanceRegister) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_REGISTER: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view { __data: c"(register_index, by)".as_ptr().add(1), __size: 14, _of: std::marker::PhantomData },
            string_view { __data: c"(register_index, by)".as_ptr().add(17), __size: 2, _of: std::marker::PhantomData },
        ],
    }
});

impl BytecodeOperandNamesAndCheck4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAndCheck4Chars) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandAndCheck4Chars {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Characters as i32 || number > Self::OnEqual as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK4_CHARS: rt::Const<array<string_view, 3>> = rt::Const::new(unsafe {
    array::<string_view, 3> {
        __elems: [
            string_view {
                __data: c"(characters, mask, on_equal)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(characters, mask, on_equal)".as_ptr().add(13),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(characters, mask, on_equal)".as_ptr().add(19),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesAndCheckNot4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAndCheckNot4Chars) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK_NOT4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandAndCheckNot4Chars {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Characters as i32 || number > Self::OnNotEqual as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK_NOT4_CHARS: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(characters, mask, on_not_equal)".as_ptr().add(1),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(characters, mask, on_not_equal)".as_ptr().add(13),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(characters, mask, on_not_equal)".as_ptr().add(19),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesBacktrack {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandBacktrack) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_BACKTRACK.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_BACKTRACK: rt::Const<array<string_view, 1>> = rt::Const::new(unsafe {
    array::<string_view, 1> {
        __elems: [string_view { __data: c"(return_code)".as_ptr().add(1), __size: 11, _of: std::marker::PhantomData }],
    }
});

impl BytecodeOperandNamesCheck4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheck4Chars) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheck4Chars {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Characters as i32 || number > Self::OnEqual as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK4_CHARS: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(characters, on_equal)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(characters, on_equal)".as_ptr().add(13),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckAtStart {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckAtStart) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_AT_START.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_AT_START: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(cp_offset, on_at_start)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, on_at_start)".as_ptr().add(12),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckBitInTable {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckBitInTable) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_BIT_IN_TABLE.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_BIT_IN_TABLE: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view { __data: c"(on_bit_set, table)".as_ptr().add(1), __size: 10, _of: std::marker::PhantomData },
            string_view { __data: c"(on_bit_set, table)".as_ptr().add(13), __size: 5, _of: std::marker::PhantomData },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacter {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacter) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view { __data: c"(character, on_equal)".as_ptr().add(1), __size: 9, _of: std::marker::PhantomData },
            string_view { __data: c"(character, on_equal)".as_ptr().add(12), __size: 8, _of: std::marker::PhantomData },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacterAfterAnd {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterAfterAnd) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_AFTER_AND.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckCharacterAfterAnd {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Character as i32 || number > Self::OnEqual as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_AFTER_AND: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(character, mask, on_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, mask, on_equal)".as_ptr().add(12),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, mask, on_equal)".as_ptr().add(18),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckCharacterGT {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterGT) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_GT.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_GT: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view { __data: c"(limit, on_greater)".as_ptr().add(1), __size: 5, _of: std::marker::PhantomData },
            string_view { __data: c"(limit, on_greater)".as_ptr().add(8), __size: 10, _of: std::marker::PhantomData },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacterInRange {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterInRange) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_IN_RANGE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckCharacterInRange {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::From as i32 || number > Self::OnInRange as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_IN_RANGE: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(from, to, on_in_range)".as_ptr().add(1),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(from, to, on_in_range)".as_ptr().add(7),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(from, to, on_in_range)".as_ptr().add(11),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckCharacterLT {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterLT) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_LT.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_LT: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view { __data: c"(limit, on_less)".as_ptr().add(1), __size: 5, _of: std::marker::PhantomData },
            string_view { __data: c"(limit, on_less)".as_ptr().add(8), __size: 7, _of: std::marker::PhantomData },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacterNotInRange {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterNotInRange) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_NOT_IN_RANGE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckCharacterNotInRange {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::From as i32 || number > Self::OnNotInRange as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_NOT_IN_RANGE: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(from, to, on_not_in_range)".as_ptr().add(1),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(from, to, on_not_in_range)".as_ptr().add(7),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(from, to, on_not_in_range)".as_ptr().add(11),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckFixedLengthLoop {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckFixedLengthLoop) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_FIXED_LENGTH_LOOP.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_FIXED_LENGTH_LOOP: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view {
                __data: c"(on_tos_equals_current_position)".as_ptr().add(1),
                __size: 30,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesCheckNot4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNot4Chars) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckNot4Chars {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Characters as i32 || number > Self::OnNotEqual as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT4_CHARS: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(characters, on_not_equal)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(characters, on_not_equal)".as_ptr().add(13),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckNotAtStart {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotAtStart) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_AT_START.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_AT_START: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(cp_offset, on_not_at_start)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, on_not_at_start)".as_ptr().add(12),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckNotBackRef {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRef) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckNotBackRefBackward {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefBackward) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_BACKWARD.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_BACKWARD: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCase {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCase) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCaseBackward {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward) -> string_view {
        *array::<string_view, 2>::index(
            BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_BACKWARD.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_BACKWARD: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCaseUnicode {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode) -> string_view {
        *array::<string_view, 2>::index(
            BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward) -> string_view {
        *array::<string_view, 2>::index(
            BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE_BACKWARD.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE_BACKWARD: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotCharacter {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotCharacter) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(character, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotCharacterAfterAnd {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotCharacterAfterAnd) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_AND.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckNotCharacterAfterAnd {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Character as i32 || number > Self::OnNotEqual as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_AND: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(character, mask, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, mask, on_not_equal)".as_ptr().add(12),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, mask, on_not_equal)".as_ptr().add(18),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd) -> string_view {
        *array::<string_view, 4>::index(
            BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_MINUS_AND.p(),
            op as usize,
        )
    }
}

impl BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Character as i32 || number > Self::OnNotEqual as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_MINUS_AND: rt::Const<array<string_view, 4>> =
    rt::Const::new(unsafe {
        array::<string_view, 4> {
            __elems: [
                string_view {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(12),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(19),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(25),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckPosition {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckPosition) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_POSITION.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_POSITION: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(cp_offset, on_failure)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, on_failure)".as_ptr().add(12),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckSpecialClassRanges {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckSpecialClassRanges) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CHECK_SPECIAL_CLASS_RANGES.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_SPECIAL_CLASS_RANGES: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(character_set, on_no_match)".as_ptr().add(1),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(character_set, on_no_match)".as_ptr().add(16),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesClearRegisters {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandClearRegisters) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_CLEAR_REGISTERS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandClearRegisters {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::FromRegister as i32 || number > Self::ToRegister as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CLEAR_REGISTERS: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(from_register, to_register)".as_ptr().add(1),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(from_register, to_register)".as_ptr().add(16),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesGoTo {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandGoTo) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_GO_TO.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_GO_TO: rt::Const<array<string_view, 1>> = rt::Const::new(unsafe {
    array::<string_view, 1> {
        __elems: [string_view { __data: c"(label)".as_ptr().add(1), __size: 5, _of: std::marker::PhantomData }],
    }
});

impl BytecodeOperandNamesIfRegisterEqPos {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterEqPos) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_EQ_POS.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_EQ_POS: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(register_index, on_eq)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(register_index, on_eq)".as_ptr().add(17),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesIfRegisterGE {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterGE) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_GE.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_GE: rt::Const<array<string_view, 3>> = rt::Const::new(unsafe {
    array::<string_view, 3> {
        __elems: [
            string_view {
                __data: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(17),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(28),
                __size: 19,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesIfRegisterLT {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterLT) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_LT.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_LT: rt::Const<array<string_view, 3>> = rt::Const::new(unsafe {
    array::<string_view, 3> {
        __elems: [
            string_view {
                __data: c"(register_index, comparand, on_less_than)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(register_index, comparand, on_less_than)".as_ptr().add(17),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(register_index, comparand, on_less_than)".as_ptr().add(28),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesLoad2CurrentChars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoad2CurrentChars) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesLoad2CurrentCharsUnchecked {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS_UNCHECKED.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS_UNCHECKED: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view { __data: c"(cp_offset)".as_ptr().add(1), __size: 9, _of: std::marker::PhantomData }],
        }
    });

impl BytecodeOperandNamesLoad4CurrentChars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoad4CurrentChars) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesLoad4CurrentCharsUnchecked {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS_UNCHECKED.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS_UNCHECKED: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view { __data: c"(cp_offset)".as_ptr().add(1), __size: 9, _of: std::marker::PhantomData }],
        }
    });

impl BytecodeOperandNamesLoadCurrentCharacter {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoadCurrentCharacter) -> string_view {
        *array::<string_view, 3>::index(BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER: rt::Const<array<string_view, 3>> =
    rt::Const::new(unsafe {
        array::<string_view, 3> {
            __elems: [
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesLoadCurrentCharacterUnchecked {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER_UNCHECKED.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER_UNCHECKED: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view { __data: c"(cp_offset)".as_ptr().add(1), __size: 9, _of: std::marker::PhantomData }],
        }
    });

impl BytecodeOperandNamesPopRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandPopRegister) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_POP_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_POP_REGISTER: rt::Const<array<string_view, 1>> = rt::Const::new(unsafe {
    array::<string_view, 1> {
        __elems: [string_view {
            __data: c"(register_index)".as_ptr().add(1),
            __size: 14,
            _of: std::marker::PhantomData,
        }],
    }
});

impl BytecodeOperandNamesPushBacktrack {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandPushBacktrack) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_PUSH_BACKTRACK.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_PUSH_BACKTRACK: rt::Const<array<string_view, 1>> = rt::Const::new(unsafe {
    array::<string_view, 1> {
        __elems: [string_view { __data: c"(label)".as_ptr().add(1), __size: 5, _of: std::marker::PhantomData }],
    }
});

impl BytecodeOperandNamesPushRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandPushRegister) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_PUSH_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_PUSH_REGISTER: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(register_index, stack_check)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(register_index, stack_check)".as_ptr().add(17),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesReadCurrentPositionFromRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandReadCurrentPositionFromRegister) -> string_view {
        *array::<string_view, 1>::index(
            BYTECODE_OPERAND_NAMES_NAMES_READ_CURRENT_POSITION_FROM_REGISTER.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_READ_CURRENT_POSITION_FROM_REGISTER: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view {
                __data: c"(register_index)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesReadStackPointerFromRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandReadStackPointerFromRegister) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_READ_STACK_POINTER_FROM_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_READ_STACK_POINTER_FROM_REGISTER: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view {
                __data: c"(register_index)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesSetCurrentPositionFromEnd {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSetCurrentPositionFromEnd) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_SET_CURRENT_POSITION_FROM_END.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SET_CURRENT_POSITION_FROM_END: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view { __data: c"(by)".as_ptr().add(1), __size: 2, _of: std::marker::PhantomData }],
        }
    });

impl BytecodeOperandNamesSetRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSetRegister) -> string_view {
        *array::<string_view, 2>::index(BYTECODE_OPERAND_NAMES_NAMES_SET_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SET_REGISTER: rt::Const<array<string_view, 2>> = rt::Const::new(unsafe {
    array::<string_view, 2> {
        __elems: [
            string_view {
                __data: c"(register_index, value)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(register_index, value)".as_ptr().add(17),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesSkipUntilBitInTable {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilBitInTable) -> string_view {
        *array::<string_view, 6>::index(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_BIT_IN_TABLE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilBitInTable {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CpOffset as i32 || number > Self::OnNoMatch as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_BIT_IN_TABLE: rt::Const<array<string_view, 6>> =
    rt::Const::new(unsafe {
        array::<string_view, 6> {
            __elems: [
                string_view {
                    __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(12),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(24),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(31),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(52),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(62),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesSkipUntilChar {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilChar) -> string_view {
        *array::<string_view, 6>::index(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilChar {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CpOffset as i32 || number > Self::OnNoMatch as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR: rt::Const<array<string_view, 6>> = rt::Const::new(unsafe {
    array::<string_view, 6> {
        __elems: [
            string_view {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(56),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            string_view {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(66),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesSkipUntilCharAnd {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilCharAnd) -> string_view {
        *array::<string_view, 7>::index(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_AND.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilCharAnd {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CpOffset as i32 || number > Self::OnNoMatch as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_AND: rt::Const<array<string_view, 7>> =
    rt::Const::new(unsafe {
        array::<string_view, 7> {
            __elems: [
                string_view {
                    __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(12),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(24),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(35),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(41),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(62),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(72),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesSkipUntilCharOrChar {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilCharOrChar) -> string_view {
        *array::<string_view, 7>::index(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_OR_CHAR.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilCharOrChar {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CpOffset as i32 || number > Self::OnNoMatch as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_OR_CHAR: rt::Const<array<string_view, 7>> =
    rt::Const::new(unsafe {
        array::<string_view, 7> {
            __elems: [
                string_view {
                    __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(12),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(24),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(31),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(38),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(59),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(69),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesSkipUntilGtOrNotBitInTable {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable) -> string_view {
        *array::<string_view, 7>::index(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CpOffset as i32 || number > Self::OnNoMatch as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE: rt::Const<array<string_view, 7>> =
    rt::Const::new(unsafe {
        array::<string_view, 7> {
            __elems: [
                string_view {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(12),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(24),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(35),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(42),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(63),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(73),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesSkipUntilOneOfMasked3 {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked3) -> string_view {
        *array::<string_view, 20>::index(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED3.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilOneOfMasked3 {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Bc0CpOffset as i32 || number > Self::FallthroughJumpTarget as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED3: rt::Const<array<string_view, 20>> = rt::Const::new(
    unsafe {
        array::<string_view, 20> { __elems: [
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(1), __size: 13, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(16), __size: 14, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(32), __size: 9, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(43), __size: 23, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(68), __size: 14, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(84), __size: 13, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(99), __size: 14, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(115), __size: 8, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(125), __size: 6, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(133), __size: 23, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(158), __size: 13, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(173), __size: 14, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(189), __size: 8, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(199), __size: 12, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(213), __size: 14, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(229), __size: 8, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(239), __size: 12, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(253), __size: 14, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(269), __size: 8, _of: std::marker::PhantomData },
    string_view { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(279), __size: 23, _of: std::marker::PhantomData },
] }
    },
);

impl BytecodeOperandNamesSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked) -> string_view {
        *array::<string_view, 12>::index(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilOneOfMasked {
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::CpOffset as i32 || number > Self::OnFailure as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED: rt::Const<array<string_view, 12>> = rt::Const::new(
    unsafe {
        array::<string_view, 12> { __elems: [string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(1), __size: 9, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(12), __size: 10, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(24), __size: 10, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(36), __size: 9, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(47), __size: 10, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(59), __size: 6, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(67), __size: 5, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(74), __size: 6, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(82), __size: 5, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(89), __size: 9, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(100), __size: 9, _of: std::marker::PhantomData }, string_view { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(111), __size: 10, _of: std::marker::PhantomData }] }
    },
);

impl BytecodeOperandNamesWriteCurrentPositionToRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandWriteCurrentPositionToRegister) -> string_view {
        *array::<string_view, 2>::index(
            BYTECODE_OPERAND_NAMES_NAMES_WRITE_CURRENT_POSITION_TO_REGISTER.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_WRITE_CURRENT_POSITION_TO_REGISTER: rt::Const<array<string_view, 2>> =
    rt::Const::new(unsafe {
        array::<string_view, 2> {
            __elems: [
                string_view {
                    __data: c"(register_index, cp_offset)".as_ptr().add(1),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                string_view {
                    __data: c"(register_index, cp_offset)".as_ptr().add(17),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesWriteStackPointerToRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandWriteStackPointerToRegister) -> string_view {
        *array::<string_view, 1>::index(BYTECODE_OPERAND_NAMES_NAMES_WRITE_STACK_POINTER_TO_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_WRITE_STACK_POINTER_TO_REGISTER: rt::Const<array<string_view, 1>> =
    rt::Const::new(unsafe {
        array::<string_view, 1> {
            __elems: [string_view {
                __data: c"(register_index)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            }],
        }
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase1<const BC: u8, const OP_TYPES0: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseJumpTarget<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase0<const BC: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_2<const BC: u8, const OP_TYPES2: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseChar<const BC: u8, const OP_TYPES3: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseUint32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseBitTable {
    pub _empty: u8,
}

pub const TOTAL_SIZE_JUMP_TARGET_OFFSET: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;

pub const TOTAL_SIZE_OFFSET: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;

pub const TOTAL_SIZE_OFFSET_2: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;

pub const TOTAL_SIZE_UINT32_UINT32: i32 = BytecodeOperandsTraitsJumpTarget::<
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::Uint32 as u8 },
>::SIZE;

impl BytecodeOperandsBase1<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }> {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;
}

pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;

pub const TOTAL_SIZE_JUMP_TARGET_UINT32: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

impl
    BytecodeOperandsBase<
        { Bytecode::CheckBitInTable as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        { BytecodeOperandType::BitTable as u8 },
    >
{
    pub const TOTAL_SIZE_CHECK_BIT_IN_TABLE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_4;

    #[inline]
    pub unsafe fn get_table(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array_table(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start =
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize)
            .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::with_first_str(start, end, zone);
    }
}

pub const TOTAL_SIZE_JUMP_TARGET_CHAR: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;

pub const TOTAL_SIZE_UINT32_CHAR: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

pub const TOTAL_SIZE_CHAR: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

pub const TOTAL_SIZE_JUMP_TARGET: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;

pub const TOTAL_SIZE_JUMP_TARGET_REGISTER: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;

impl BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd) -> string_view {
        BytecodeOperandNamesCheckNotCharacterAfterMinusAnd::name(op)
    }

    /// Calls |f| templatized by Operand for each Operand in the Operands list.
    /// Example:
    /// using Operands = BytecodeOperands<Bytecode::...>;
    /// size_t op_sizes = 0;
    /// Operands::ForEachOperand([]<auto op>() {
    ///   op_sizes += Operands::Size(op);
    /// });
    /// Note that this gets evaluated at compile time, so op_sizes in the example
    /// above is essentially a constant.
    #[inline]
    pub unsafe fn for_each_operand<Func: Copy>(f: *mut Func)
    where
        ForEachOperandClosure<Func>: CallWith4Args<
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            >,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual { _empty: 0 },
        };
        apply_3::<
            *mut ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
            ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
        >(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    /// Similar to ForEachOperand, but additionally provides the current index as
    /// a template argument. The index is a sequential index of operands.
    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureU16) {
        ForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd::call(
            &ForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd { f },
            integer_sequence_4::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Similar to above, but calls |f| only for operands of a given type.
    #[inline]
    pub unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
    ) {
        Self::for_each_operand::<ForEachOperandOfTypeClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>>(
            &mut ForEachOperandOfTypeClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }> { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl
    BytecodeOperandsBase<
        { Bytecode::CheckSpecialClassRanges as u8 },
        { BytecodeOperandType::StandardCharacterSet as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >
{
    pub const TOTAL_SIZE_CHECK_SPECIAL_CLASS_RANGES: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

impl
    BytecodeOperandsBase<
        { Bytecode::ClearRegisters as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Register as u8 },
    >
{
    pub const TOTAL_SIZE_CLEAR_REGISTERS: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

pub const TOTAL_SIZE_INT32: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

pub const TOTAL_SIZE_BOUNDS_CHECK_OFFSET: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

pub const TOTAL_SIZE_REGISTER: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;

impl
    BytecodeOperandsBase<
        { Bytecode::PushRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::StackCheckFlag as u8 },
    >
{
    pub const TOTAL_SIZE_PUSH_REGISTER: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

impl
    BytecodeOperandsBase<
        { Bytecode::SetRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
    >
{
    pub const TOTAL_SIZE_SET_REGISTER: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

impl BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }> {
    pub const TOTAL_SIZE_SKIP_UNTIL_BIT_IN_TABLE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_OFFSET;

    #[inline]
    pub unsafe fn get_table(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array_table(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start =
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize)
            .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::with_first_str(start, end, zone);
    }
}

impl BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }> {
    pub const TOTAL_SIZE_SKIP_UNTIL_CHAR: i32 = BytecodeOperandsTraits_2::<{ BytecodeOperandType::Char as u8 }>::SIZE;
}

impl BytecodeOperandsBaseChar<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }> {
    pub const TOTAL_SIZE_SKIP_UNTIL_CHAR_AND: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_4;
}

impl BytecodeOperandsBaseChar<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }> {
    pub const TOTAL_SIZE_SKIP_UNTIL_CHAR_OR_CHAR: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_4;
}

impl BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }> {
    pub const TOTAL_SIZE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_OFFSET;

    #[inline]
    pub unsafe fn get_table(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array_table(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start =
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize)
            .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::with_first_str(start, end, zone);
    }
}

impl BytecodeOperandsBaseUint32 {
    pub const TOTAL_SIZE: i32 = BytecodeOperandsTraitsUint32::SIZE;

    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked) -> string_view {
        BytecodeOperandNamesSkipUntilOneOfMasked::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<Func: Copy>(f: *mut Func)
    where
        ForEachOperandClosure<Func>: CallWith12Ops<
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            >,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize { _empty: 0 },
        };
        apply_move_10::<
            ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
        >(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureU32SkipUntilOneOfMasked) {
        ForEachOperandWithIndexClosureSkipUntilOneOfMasked::call(
            &ForEachOperandWithIndexClosureSkipUntilOneOfMasked { f },
            integer_sequence_12 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
    ) {
        Self::for_each_operand::<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>>(
            &mut ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }> { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBaseBitTable {
    pub const TOTAL_SIZE: i32 = BytecodeOperandsTraitsBitTable::SIZE;

    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked3) -> string_view {
        BytecodeOperandNamesSkipUntilOneOfMasked3::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<Func: Copy>(f: *mut Func)
    where
        ForEachOperandClosure<Func>: CallWith20Ops,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant { __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand { _empty: 0 } };
        apply_for_each_operand_closure::<Func>(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureByteArrayHandle) {
        ForEachOperandWithIndexClosureSkipUntilOneOfMasked3::call(
            &ForEachOperandWithIndexClosureSkipUntilOneOfMasked3 { f },
            integer_sequence_20 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
    ) {
        Self::for_each_operand::<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>>(
            &mut ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }> { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn get_bc0_table(pc: *const u8, no_gc: DisallowGarbageCollection) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array_bc0_table(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start =
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize)
            .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::with_first_str(start, end, zone);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> string_view
    where
        U: Name<T>,
    {
        <U as Name<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<
        Func: Copy,
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: u8,
        const N2_2: u8,
    >(
        f: *mut Func,
    ) where
        ForEachOperandClosure<Func>: CallWith2Ops_2<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                N,
                M,
                K,
                L,
                N2,
                N2_2,
                (),
            >,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandIntegralConstant::<integral_constant<T>, integral_constant<T>> {
                __base: TupleImplBytecodeOperandNamesOperand::<integral_constant<T>, integral_constant<T>> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            };
        apply_2::<
            *mut ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandIntegralConstant<integral_constant<T>, integral_constant<T>>,
            ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandIntegralConstant<integral_constant<T>, integral_constant<T>>,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            (),
            (),
            (),
            (),
        >(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, U: Copy, V: Copy, const N: i32, const M: i32>(
        f: *mut BytecodeWriterEmitClosure<BC, T, U, V>,
    ) where
        *mut V: Get<T, 0, T, U> + Get<U, 1, T, U>,
        BytecodeWriter: EmitOperand<T, OP_TYPES0> + EmitOperand<U, OP_TYPES1>,
    {
        ForEachOperandWithIndexClosure::<BC, OP_TYPES0, OP_TYPES1, BytecodeWriterEmitClosure<BC, T, U, V>>::call::<N, M>(
            &ForEachOperandWithIndexClosure::<BC, OP_TYPES0, OP_TYPES1, BytecodeWriterEmitClosure<BC, T, U, V>> { f },
            integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>,
    ) {
        Self::for_each_operand::<ForEachOperandOfTypeClosure<BC>, T, N, M, 0, 0, OP_TYPES0, OP_TYPES1>(
            &mut ForEachOperandOfTypeClosure::<BC> { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES0: u8> BytecodeOperandsBase1<BC, OP_TYPES0> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> string_view
    where
        U: Name_2<T>,
    {
        <U as Name_2<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<Func: Copy, T: Copy, const N: i32, U: Copy, const M: i32>(f: *mut Func)
    where
        Func: Call_4<N, U, M>,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperand_2::<integral_constant<T>> {
            __base: TupleImplUsizeBytecodeOperandNamesOperand::<integral_constant<T>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_move_8::<
            ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperand_2<integral_constant<T>>,
            N,
            U,
            M,
            0,
        >(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, U: Copy, const N: i32>(
        f: *mut BytecodeWriterEmitClosure_2<BC, T, U>,
    ) where
        *mut U: operations::Get<T>,
        BytecodeWriter: EmitOperand<T, OP_TYPES0>,
    {
        ForEachOperandWithIndexClosure_2::<BC, OP_TYPES0, BytecodeWriterEmitClosure_2<BC, T, U>>::call::<N>(
            &ForEachOperandWithIndexClosure_2::<BC, OP_TYPES0, BytecodeWriterEmitClosure_2<BC, T, U>> { f },
            integer_sequence_1 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> string_view
    where
        U: Name_3<T>,
    {
        <U as Name_3<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<
        Func: Copy,
        T: Copy,
        const N: u8,
        const M: u8,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
    >(
        f: *mut Func,
    ) where
        ForEachOperandClosure<Func>: CallWith3Ops<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                N,
                M,
                K,
                L,
                N2,
                N2_2,
                N2_3,
                N2_4,
            >,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperand::<integral_constant<T>, integral_constant<T>, integral_constant<T>> {
                __base: TupleImplBytecodeOperandNamesOperand_2::<
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            };
        apply_6::<
            *mut ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperand<integral_constant<T>, integral_constant<T>, integral_constant<T>>,
            ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperand<integral_constant<T>, integral_constant<T>, integral_constant<T>>,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
        >(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, const N: i32, const M: i32, const K: i32>(
        f: *mut BytecodeWriterEmitClosureLabel<BC, T>,
    ) where
        BytecodeWriter: EmitOperand<T, OP_TYPES0> + EmitOperand<T, OP_TYPES1>,
    {
        ForEachOperandWithIndexClosureJumpTarget::<BC, OP_TYPES0, OP_TYPES1, BytecodeWriterEmitClosureLabel<BC, T>>::call::<N, M, K>(&ForEachOperandWithIndexClosureJumpTarget::<BC, OP_TYPES0, OP_TYPES1, BytecodeWriterEmitClosureLabel<BC, T>> { f }, integer_sequence::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>,
    ) {
        Self::for_each_operand::<ForEachOperandOfTypeClosure<BC>, T, OP_TYPES0, OP_TYPES1, N, M, 0, 0, 0, 0>(
            &mut ForEachOperandOfTypeClosure::<BC> { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES2: u8> BytecodeOperandsBase_2<BC, OP_TYPES2> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> string_view
    where
        U: Name_5<T>,
    {
        <U as Name_5<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<
        Func: Copy,
        T: Copy,
        const N: u8,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
        const N2_5: i32,
    >(
        f: *mut Func,
    ) where
        ForEachOperandClosure<Func>: CallWith6Ops<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand::<
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
        > {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperand::<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_tuple::<
            *mut ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            >,
            ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            >,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
            N2_5,
        >(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        f: *mut BytecodeWriterEmitClosure_3<BC, T>,
    ) where
        BytecodeWriter: EmitOperand<T, OP_TYPES2>,
    {
        ForEachOperandWithIndexClosure_3::<BC, OP_TYPES2, BytecodeWriterEmitClosure_3<BC, T>>::call::<N, M, K, L>(
            &ForEachOperandWithIndexClosure_3::<BC, OP_TYPES2, BytecodeWriterEmitClosure_3<BC, T>> { f },
            integer_sequence_6 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>,
    ) {
        Self::for_each_operand::<ForEachOperandOfTypeClosure<BC>, T, OP_TYPES2, N, M, K, L, 0, 0, 0, 0>(
            &mut ForEachOperandOfTypeClosure::<BC> { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES3: u8> BytecodeOperandsBaseChar<BC, OP_TYPES3> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> string_view
    where
        U: Name_4<T>,
    {
        <U as Name_4<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<
        Func: Copy,
        T: Copy,
        const N: u8,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
    >(
        f: *mut Func,
    ) where
        ForEachOperandClosure<Func>: CallWith7Ops_2<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperandCpOffset::<
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
        > {
            __base: TupleImplBytecodeOperandNamesOperandCpOffset::<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_tuple_2::<
            *mut ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandCpOffset<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            >,
            ForEachOperandClosure<Func>,
            *const TupleBytecodeOperandNamesOperandCpOffset<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            >,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
        >(&mut ForEachOperandClosure::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureU32<BC>)
    where
        BytecodeWriter: EmitOperand<u32, OP_TYPES3>,
    {
        ForEachOperandWithIndexClosureChar::<BC, OP_TYPES3>::call(
            &ForEachOperandWithIndexClosureChar::<BC, OP_TYPES3> { f },
            integer_sequence_7::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>,
    ) {
        Self::for_each_operand::<ForEachOperandOfTypeClosure<BC>, T, OP_TYPES3, N, M, K, L, 0, 0, 0>(
            &mut ForEachOperandOfTypeClosure::<BC> { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn get_trusted_byte_array<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = DisallowGarbageCollection::new();
        Self::get::<T, N>(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(bytecode.arrow().arrow().arrow()
                as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>)
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase1<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }> {
    #[inline]
    pub unsafe fn for_each_operand_for_each_operand_of_type_closure(
        f: *mut ForEachOperandOfTypeClosure<{ Bytecode::PushBacktrack as u8 }>,
    ) {
        let filtered_ops =
            TupleBytecodeOperandNamesOperand_2::<integral_constant<BytecodeOperandNamesOperandPushBacktrack>> {
                __base: TupleImplUsizeBytecodeOperandNamesOperand::<
                    integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            };
        tuple::apply_for_each_operand_closure(
            &mut ForEachOperandClosure::<ForEachOperandOfTypeClosure<{ Bytecode::PushBacktrack as u8 }>> { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type_push_backtrack(
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::PushBacktrack as u8 }>,
    ) {
        Self::for_each_operand_for_each_operand_of_type_closure(&mut ForEachOperandOfTypeClosure::<
            { Bytecode::PushBacktrack as u8 },
        > {
            f,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandClosure<T> {
    pub f: *mut T,
}

impl<const BC: u8> ForEachOperandClosure<ForEachOperandOfTypeClosure<BC>> {
    #[inline]
    pub unsafe fn call<T: Copy, const OP_TYPES0: u8, const OP_TYPES1: u8, const N: i32, const M: i32>(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) {
        ForEachOperandOfTypeClosure::<BC>::call::<BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>, N, M>((*this).f);
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand<
        T: Copy,
        const OP_TYPES0: u8,
        const OP_TYPES1: u8,
        const N: i32,
        const M: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) {
        ForEachOperandOfTypeClosure::<BC>::call::<BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>, N, M>(
            (*this).f,
        );
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_2<
        T: Copy,
        const OP_TYPES2: u8,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
    ) {
        ForEachOperandOfTypeClosure::<BC>::call::<BytecodeOperandsBase_2<BC, OP_TYPES2>, N, M>((*this).f);
        ForEachOperandOfTypeClosure::<BC>::call::<BytecodeOperandsBase_2<BC, OP_TYPES2>, K, L>((*this).f);
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_3<
        T: Copy,
        const OP_TYPES3: u8,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) {
        ForEachOperandOfTypeClosure::<BC>::call::<BytecodeOperandsBaseChar<BC, OP_TYPES3>, N, M>((*this).f);
        ForEachOperandOfTypeClosure::<BC>::call::<BytecodeOperandsBaseChar<BC, OP_TYPES3>, K, L>((*this).f);
    }
}

impl<const BC: u8> ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<BC>> {
    #[inline]
    pub unsafe fn call<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) where
        RegExpBytecodeDisassembleSingleClosure<BC>: Call<N, M> + Call<K, L>,
    {
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call<N, M>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call<K, L>>::call((*this).f);
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) where
        RegExpBytecodeDisassembleSingleClosure<BC>: Call_2<N, M> + Call_2<K, L> + Call_2<N2, N2_2>,
    {
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_2<N, M>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_2<K, L>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_2<N2, N2_2>>::call((*this).f);
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_2<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
    ) where
        RegExpBytecodeDisassembleSingleClosure<BC>:
            Call_6<N, 2> + Call_6<M, 4> + Call_10<K> + Call_9<L> + Call_7<N2, N2_2> + Call_7<N2_3, N2_4>,
    {
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_6<N, 2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_6<M, 4>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_10<K>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_9<L>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_7<N2, N2_2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_7<N2_3, N2_4>>::call((*this).f);
    }

    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_3<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) where
        RegExpBytecodeDisassembleSingleClosure<BC>:
            Call_5<N, 2> + Call_5<M, 4> + Call_3<K> + Call_3<L> + Call_8<N2> + Call_3<N2_2> + Call_3<N2_3>,
    {
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_5<N, 2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_5<M, 4>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<K>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<L>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_8<N2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<N2_2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<N2_3>>::call((*this).f);
    }
}

impl<Func: Copy> ForEachOperandClosure<Func> {
    #[inline]
    pub unsafe fn call_2<T: Copy, const N: i32, U: Copy, const M: i32>(this: *const Self, ops: integral_constant<T>)
    where
        Func: Call_4<N, U, M>,
    {
        <Func as Call_4<N, U, M>>::call((*this).f);
    }
}

impl ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>> {
    #[inline]
    pub unsafe fn call_for_each_operand_of_type_closure(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) {
        ForEachOperandOfTypeClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call::<
            BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::OnNotEqual as i32 },
            8,
        >((*this).f);
    }
}

impl ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>> {
    #[inline]
    pub unsafe fn call_regexp_bytecode_disassemble_single_closure(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call_4::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Character as i32 },
            2,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call_4::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Minus as i32 },
            4,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call_4::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::Mask as i32 },
            6,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call_check_not_character_after_minus_and((*this).f);
    }
}

impl ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::PushBacktrack as u8 }>> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_for_each_operand_of_type_closure(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
    ) {
        ForEachOperandOfTypeClosure::<{ Bytecode::PushBacktrack as u8 }>::call_label((*this).f);
    }
}

impl ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_for_each_operand_of_type_closure_2(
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
    ) {
        ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call::<
            BytecodeOperandsBaseUint32,
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch1 as i32 },
            36,
        >((*this).f);
        ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call::<
            BytecodeOperandsBaseUint32,
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch2 as i32 },
            40,
        >((*this).f);
        ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call::<
            BytecodeOperandsBaseUint32,
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnFailure as i32 },
            44,
        >((*this).f);
    }
}

impl ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_regexp_bytecode_disassemble_single_closure(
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
    ) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_14::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::CpOffset as i32 },
            2,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_14::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::AdvanceBy as i32 },
            4,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::BothChars as i32 },
            8,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::BothMask as i32 },
            12,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_skip_until_one_of_masked((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Chars1 as i32 },
            20,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Mask1 as i32 },
            24,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Chars2 as i32 },
            28,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::Mask2 as i32 },
            32,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch1 as i32 },
            36,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnMatch2 as i32 },
            40,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::OnFailure as i32 },
            44,
        >((*this).f);
    }
}

impl ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_for_each_operand_of_type_closure(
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
    ) {
        ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            BytecodeOperandsBaseBitTable,
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1OnFailure as i32 },
            28,
        >((*this).f);
        ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            BytecodeOperandsBaseBitTable,
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5OnEqual as i32 },
            64,
        >((*this).f);
        ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            BytecodeOperandsBaseBitTable,
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6OnEqual as i32 },
            76,
        >((*this).f);
        ForEachOperandOfTypeClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            BytecodeOperandsBaseBitTable,
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::FallthroughJumpTarget as i32 },
            88,
        >((*this).f);
    }
}

impl ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>> {
    #[inline]
    pub unsafe fn call_bytecode_operand_names_operand_bytecode_operand_names_operand_regexp_bytecode_disassemble_single_closure(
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
    ) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0CpOffset as i32 },
            2,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0AdvanceBy as i32 },
            4,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_skip_until_one_of_masked3((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_13::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1BoundsCheckOffset as i32 },
            24,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1OnFailure as i32 },
            28,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc1CpOffset as i32 },
            32,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc2Characters as i32 },
            36,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc2Mask as i32 },
            40,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc3By as i32 },
            44,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_13::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc4BoundsCheckOffset as i32 },
            48,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc4CpOffset as i32 },
            52,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5Characters as i32 },
            56,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5Mask as i32 },
            60,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc5OnEqual as i32 },
            64,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6Characters as i32 },
            68,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6Mask as i32 },
            72,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc6OnEqual as i32 },
            76,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc7Characters as i32 },
            80,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc7Mask as i32 },
            84,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::FallthroughJumpTarget as i32 },
            88,
        >((*this).f);
    }
}

impl<const BC: u8> BytecodeOperandsBase0<BC> {
    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosure_4<BC>) {
        ForEachOperandWithIndexClosure_4::<BC>::call(
            &ForEachOperandWithIndexClosure_4::<BC> { f },
            integer_sequence_0::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosure<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosure_3<const BC: u8, const OP_TYPES2: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosureJumpTarget<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosure_2<const BC: u8, const OP_TYPES0: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosure_4<const BC: u8> {
    pub f: *mut BytecodeWriterEmitClosure_4<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosureChar<const BC: u8, const OP_TYPES3: u8> {
    pub f: *mut BytecodeWriterEmitClosureU32<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosureSkipUntilOneOfMasked3 {
    pub f: *mut BytecodeWriterEmitClosureByteArrayHandle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosureSkipUntilOneOfMasked {
    pub f: *mut BytecodeWriterEmitClosureU32SkipUntilOneOfMasked,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd {
    pub f: *mut BytecodeWriterEmitClosureU16,
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy, U: Copy, V: Copy>
    ForEachOperandWithIndexClosure<BC, OP_TYPES0, OP_TYPES1, BytecodeWriterEmitClosure<BC, T, U, V>>
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32>(this: *const Self, p1: integer_sequence_2<usize>)
    where
        *mut V: Get<T, 0, T, U> + Get<U, 1, T, U>,
        BytecodeWriter: EmitOperand<T, OP_TYPES0> + EmitOperand<U, OP_TYPES1>,
    {
        // Operand
        // Index
        BytecodeWriterEmitClosure::<BC, T, U, V>::call::<N, T, 0, OP_TYPES0>((*this).f);
        BytecodeWriterEmitClosure::<BC, T, U, V>::call::<M, U, 1, OP_TYPES1>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, T: Copy, U: Copy>
    ForEachOperandWithIndexClosure_2<BC, OP_TYPES0, BytecodeWriterEmitClosure_2<BC, T, U>>
{
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self, p1: integer_sequence_1)
    where
        *mut U: operations::Get<T>,
        BytecodeWriter: EmitOperand<T, OP_TYPES0>,
    {
        // Operand
        // Index
        BytecodeWriterEmitClosure_2::<BC, T, U>::call::<N, OP_TYPES0>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy>
    ForEachOperandWithIndexClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1, BytecodeWriterEmitClosureLabel<BC, T>>
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32, const K: i32>(this: *const Self, p1: integer_sequence<usize>)
    where
        BytecodeWriter: EmitOperand<T, OP_TYPES0> + EmitOperand<T, OP_TYPES1>,
    {
        // Operand
        // Index
        BytecodeWriterEmitClosureLabel::<BC, T>::call::<N, T, 0, OP_TYPES0>((*this).f);
        BytecodeWriterEmitClosureLabel::<BC, T>::call::<M, T, 1, OP_TYPES1>((*this).f);
        BytecodeWriterEmitClosureLabel::<BC, T>::call::<K, *mut Label, 2, { BytecodeOperandType::JumpTarget as u8 }>(
            (*this).f,
        );
    }
}

impl ForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_4<usize>) {
        // Operand
        // Index
        BytecodeWriterEmitClosureU16::call::<2, u16, 0, { BytecodeOperandType::Char as u8 }>((*this).f);
        BytecodeWriterEmitClosureU16::call::<4, u16, 1, { BytecodeOperandType::Char as u8 }>((*this).f);
        BytecodeWriterEmitClosureU16::call::<6, u16, 2, { BytecodeOperandType::Char as u8 }>((*this).f);
        BytecodeWriterEmitClosureU16::call::<8, *mut Label, 3, { BytecodeOperandType::JumpTarget as u8 }>((*this).f);
    }
}

impl<const BC: u8> ForEachOperandWithIndexClosure_4<BC> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_0<usize>) {}
}

impl<const BC: u8, const OP_TYPES2: u8, T: Copy>
    ForEachOperandWithIndexClosure_3<BC, OP_TYPES2, BytecodeWriterEmitClosure_3<BC, T>>
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32, const K: i32, const L: i32>(
        this: *const Self,
        p1: integer_sequence_6,
    ) where
        BytecodeWriter: EmitOperand<T, OP_TYPES2>,
    {
        // Operand
        // Index
        BytecodeWriterEmitClosure_3::<BC, T>::call::<2, i32, 0, { BytecodeOperandType::Offset as u8 }>((*this).f);
        BytecodeWriterEmitClosure_3::<BC, T>::call::<4, i32, 1, { BytecodeOperandType::Offset as u8 }>((*this).f);
        BytecodeWriterEmitClosure_3::<BC, T>::call::<N, T, 2, OP_TYPES2>((*this).f);
        BytecodeWriterEmitClosure_3::<BC, T>::call::<M, i32, 3, { BytecodeOperandType::BoundsCheckOffset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosure_3::<BC, T>::call::<K, *mut Label, 4, { BytecodeOperandType::JumpTarget as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosure_3::<BC, T>::call::<L, *mut Label, 5, { BytecodeOperandType::JumpTarget as u8 }>(
            (*this).f,
        );
    }
}

impl<const BC: u8, const OP_TYPES3: u8> ForEachOperandWithIndexClosureChar<BC, OP_TYPES3> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_7<usize>)
    where
        BytecodeWriter: EmitOperand<u32, OP_TYPES3>,
    {
        // Operand
        // Index
        BytecodeWriterEmitClosureU32::<BC>::call::<2, i32, 0, { BytecodeOperandType::Offset as u8 }>((*this).f);
        BytecodeWriterEmitClosureU32::<BC>::call::<4, i32, 1, { BytecodeOperandType::Offset as u8 }>((*this).f);
        BytecodeWriterEmitClosureU32::<BC>::call::<6, u32, 2, { BytecodeOperandType::Char as u8 }>((*this).f);
        BytecodeWriterEmitClosureU32::<BC>::call::<8, u32, 3, OP_TYPES3>((*this).f);
        BytecodeWriterEmitClosureU32::<BC>::call::<12, i32, 4, { BytecodeOperandType::BoundsCheckOffset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32::<BC>::call::<16, *mut Label, 5, { BytecodeOperandType::JumpTarget as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32::<BC>::call::<20, *mut Label, 6, { BytecodeOperandType::JumpTarget as u8 }>(
            (*this).f,
        );
    }
}

impl ForEachOperandWithIndexClosureSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_12) {
        // Operand
        // Index
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<2, i32, 0, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<4, i32, 1, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<8, u32, 2, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<12, u32, 3, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<
            16,
            i32,
            4,
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<20, u32, 5, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<24, u32, 6, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<28, u32, 7, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<32, u32, 8, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<
            36,
            *mut Label,
            9,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<
            40,
            *mut Label,
            10,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureU32SkipUntilOneOfMasked::call::<
            44,
            *mut Label,
            11,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
    }
}

impl ForEachOperandWithIndexClosureSkipUntilOneOfMasked3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_20) {
        // Operand
        // Index
        BytecodeWriterEmitClosureByteArrayHandle::call_bc0_cp_offset((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call_bc0_advance_by((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call::<
            8,
            Handle<ByteArray>,
            2,
            8,
            { BytecodeOperandType::BitTable as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call::<
            24,
            i32,
            3,
            16,
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call::<
            28,
            *mut Label,
            4,
            24,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call::<32, i32, 5, 32, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<36, u32, 6, 36, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<40, u32, 7, 40, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<44, i32, 8, 44, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<
            48,
            i32,
            9,
            48,
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call::<52, i32, 10, 52, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<56, u32, 11, 56, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<60, u32, 12, 60, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<
            64,
            *mut Label,
            13,
            64,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call::<68, u32, 14, 72, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<72, u32, 15, 76, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<
            76,
            *mut Label,
            16,
            80,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureByteArrayHandle::call::<80, u32, 17, 88, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<84, u32, 18, 92, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureByteArrayHandle::call::<
            88,
            *mut Label,
            19,
            96,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
    }
}

impl<const BC: u8> BytecodeOperandsBase1<BC, { BytecodeOperandType::JumpTarget as u8 }> {
    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32>(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>) {
        Self::for_each_operand::<
            ForEachOperandOfTypeClosure<BC>,
            T,
            N,
            BytecodeOperandsBase1<BC, { BytecodeOperandType::JumpTarget as u8 }>,
            4,
        >(&mut ForEachOperandOfTypeClosure::<BC> { f });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachOperandOfTypeClosure<const BC: u8> {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>,
}

impl<const BC: u8> ForEachOperandOfTypeClosure<BC> {
    #[inline]
    pub unsafe fn call<T: Copy, const N: i32, const M: i32>(this: *const Self)
    where
        T: regexp_code_generator::Get<u32, N, M>,
    {
        CodeGeneratorPreVisitBytecodesClosure_2::<BC>::call::<T, N, M>((*this).f);
    }
}

impl ForEachOperandOfTypeClosure<{ Bytecode::PushBacktrack as u8 }> {
    #[inline]
    pub unsafe fn call_label(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure_2::<{ Bytecode::PushBacktrack as u8 }>::call_label((*this).f);
    }
}

pub trait Name<T>: Sized {
    unsafe fn name(op: T) -> string_view;
}

pub trait Name_2<T>: Sized {
    unsafe fn name(op: T) -> string_view;
}

pub trait Name_3<T>: Sized {
    unsafe fn name(op: T) -> string_view;
}

pub trait Name_5<T>: Sized {
    unsafe fn name(op: T) -> string_view;
}

pub trait Name_4<T>: Sized {
    unsafe fn name(op: T) -> string_view;
}

impl<
    Func: Copy,
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: u8,
    const N2_2: u8,
> ForEachOperand<Func, T, N, M, K, L, N2, N2_2, 0, 0, (), 0, 0> for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
where
    ForEachOperandClosure<Func>: CallWith2Ops_2<
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            (),
        >,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand::<Func, T, N, M, K, L, N2, N2_2>(f)
    }
}

impl<Func: Copy, const BC: u8, const OP_TYPES0: u8, T: Copy, const N: i32, U: Copy, const M: i32>
    ForEachOperand<Func, T, N, M, 0, 0, 0, 0, 0, 0, U, 0, 0> for BytecodeOperandsBase1<BC, OP_TYPES0>
where
    Func: Call_4<N, U, M>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBase1::<BC, OP_TYPES0>::for_each_operand::<Func, T, N, U, M>(f)
    }
}

impl<
    Func: Copy,
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
    T: Copy,
    const N: u8,
    const M: u8,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
> ForEachOperand<Func, T, K, L, N2, N2_2, N, M, N2_3, N2_4, (), 0, 0>
    for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
where
    ForEachOperandClosure<Func>: CallWith3Ops<integral_constant<T>, integral_constant<T>, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand::<
            Func,
            T,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
        >(f)
    }
}

impl<Func: Copy> ForEachOperand<Func, (), 0, 0, 0, 0, 0, 0, 0, 0, (), 0, 0>
    for BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd
where
    ForEachOperandClosure<Func>: CallWith4Args<
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        >,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::for_each_operand::<Func>(f)
    }
}

impl<
    Func: Copy,
    const BC: u8,
    const OP_TYPES2: u8,
    T: Copy,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
    const N2_5: i32,
> ForEachOperand<Func, T, M, K, L, N2, N, 0, N2_2, N2_3, (), N2_4, N2_5> for BytecodeOperandsBase_2<BC, OP_TYPES2>
where
    ForEachOperandClosure<Func>: CallWith6Ops<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBase_2::<BC, OP_TYPES2>::for_each_operand::<Func, T, N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5>(f)
    }
}

impl<
    Func: Copy,
    const BC: u8,
    const OP_TYPES3: u8,
    T: Copy,
    const N: u8,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
> ForEachOperand<Func, T, M, K, L, N2, N, 0, N2_2, N2_3, (), N2_4, 0> for BytecodeOperandsBaseChar<BC, OP_TYPES3>
where
    ForEachOperandClosure<Func>: CallWith7Ops_2<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::for_each_operand::<Func, T, N, M, K, L, N2, N2_2, N2_3, N2_4>(f)
    }
}

impl<Func: Copy> ForEachOperand<Func, (), 0, 0, 0, 0, 0, 0, 0, 0, (), 0, 0> for BytecodeOperandsBaseUint32
where
    ForEachOperandClosure<Func>: CallWith12Ops<
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        >,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) { BytecodeOperandsBaseUint32::for_each_operand::<Func>(f) }
}

impl<Func: Copy> ForEachOperand<Func, (), 0, 0, 0, 0, 0, 0, 0, 0, (), 0, 0> for BytecodeOperandsBaseBitTable
where
    ForEachOperandClosure<Func>: CallWith20Ops,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) { BytecodeOperandsBaseBitTable::for_each_operand::<Func>(f) }
}

pub trait Call_4<const OPERAND: i32, T, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_2<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_6<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_9<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_7<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_10<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_5<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_8<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_3<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

impl<T: Copy, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N: i32, const M: i32>
    CallWith2Ops_2<
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        N,
        M,
        0,
        0,
        OP_TYPES0,
        OP_TYPES1,
        (),
    > for ForEachOperandClosure<ForEachOperandOfTypeClosure<BC>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>, ops_2: integral_constant<T>) {
        ForEachOperandClosure::<ForEachOperandOfTypeClosure<BC>>::call::<T, OP_TYPES0, OP_TYPES1, N, M>(
            this, ops, ops_2,
        )
    }
}

impl<T: Copy, const BC: u8, const N: i32, const M: i32, const K: i32, const L: i32>
    CallWith2Ops_2<
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        N,
        M,
        K,
        L,
        0,
        0,
        (),
    > for ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<BC>>
where
    RegExpBytecodeDisassembleSingleClosure<BC>: Call<N, M> + Call<K, L>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>, ops_2: integral_constant<T>) {
        ForEachOperandClosure::<RegExpBytecodeDisassembleSingleClosure<BC>>::call::<T, N, M, K, L>(this, ops, ops_2)
    }
}

impl<T: Copy, Func: Copy, const N: i32, U: Copy, const M: i32>
    CallWithAlt<integral_constant<T>, integral_constant<T>, N, U, M, 0> for ForEachOperandClosure<Func>
where
    Func: Call_4<N, U, M>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>) {
        ForEachOperandClosure::<Func>::call_2::<T, N, U, M>(this, ops)
    }
}

impl<T: Copy, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N: i32, const M: i32>
    CallWith3Ops<
        integral_constant<T>,
        integral_constant<T>,
        integral_constant<T>,
        OP_TYPES0,
        OP_TYPES1,
        N,
        M,
        0,
        0,
        0,
        0,
    > for ForEachOperandClosure<ForEachOperandOfTypeClosure<BC>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) {
        ForEachOperandClosure::<ForEachOperandOfTypeClosure<BC>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand::<T, OP_TYPES0, OP_TYPES1, N, M>(this, ops, ops_2, ops_3)
    }
}

impl<T: Copy, const BC: u8, const N: i32, const M: i32, const K: i32, const L: i32, const N2: i32, const N2_2: i32>
    CallWith3Ops<integral_constant<T>, integral_constant<T>, integral_constant<T>, 0, 0, N, M, K, L, N2, N2_2>
    for ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<BC>>
where
    RegExpBytecodeDisassembleSingleClosure<BC>: Call_2<N, M> + Call_2<K, L> + Call_2<N2, N2_2>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) {
        ForEachOperandClosure::<RegExpBytecodeDisassembleSingleClosure<BC>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand::<T, N, M, K, L, N2, N2_2>(this, ops, ops_2, ops_3)
    }
}

rt::forward!(ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>> as CallWith4Args<integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>>: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>) = ForEachOperandClosure::<ForEachOperandOfTypeClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>>::call_for_each_operand_of_type_closure);
rt::forward!(ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>> as CallWith4Args<integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>>: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>, ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>) = ForEachOperandClosure::<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>>::call_regexp_bytecode_disassemble_single_closure);

impl<T: Copy, const BC: u8, const OP_TYPES2: u8, const N: i32, const M: i32, const K: i32, const L: i32>
    CallWith6Ops<T, integral_constant<T>, OP_TYPES2, N, M, K, L, 0, 0, 0, 0>
    for ForEachOperandClosure<ForEachOperandOfTypeClosure<BC>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
    ) {
        ForEachOperandClosure::<ForEachOperandOfTypeClosure<BC>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<T, OP_TYPES2, N, M, K, L>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6)
    }
}

impl<
    T: Copy,
    const BC: u8,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
> CallWith6Ops<T, integral_constant<T>, 0, N, M, K, L, N2, N2_2, N2_3, N2_4>
    for ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<BC>>
where
    RegExpBytecodeDisassembleSingleClosure<BC>:
        Call_6<N, 2> + Call_6<M, 4> + Call_10<K> + Call_9<L> + Call_7<N2, N2_2> + Call_7<N2_3, N2_4>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
    ) {
        ForEachOperandClosure::<RegExpBytecodeDisassembleSingleClosure<BC>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<T, N, M, K, L, N2, N2_2, N2_3, N2_4>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6)
    }
}

impl<T: Copy, const BC: u8, const OP_TYPES3: u8, const N: i32, const M: i32, const K: i32, const L: i32>
    CallWith7Ops_2<T, integral_constant<T>, OP_TYPES3, N, M, K, L, 0, 0, 0>
    for ForEachOperandClosure<ForEachOperandOfTypeClosure<BC>>
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) {
        ForEachOperandClosure::<ForEachOperandOfTypeClosure<BC>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<T, OP_TYPES3, N, M, K, L>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

impl<
    T: Copy,
    const BC: u8,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
> CallWith7Ops_2<T, integral_constant<T>, 0, N, M, K, L, N2, N2_2, N2_3>
    for ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<BC>>
where
    RegExpBytecodeDisassembleSingleClosure<BC>:
        Call_5<N, 2> + Call_5<M, 4> + Call_3<K> + Call_3<L> + Call_8<N2> + Call_3<N2_2> + Call_3<N2_3>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) {
        ForEachOperandClosure::<RegExpBytecodeDisassembleSingleClosure<BC>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<T, N, M, K, L, N2, N2_2, N2_3>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

rt::forward!(ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>> as CallWith12Ops<integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>>: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>) = ForEachOperandClosure::<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>>::call_bytecode_operand_names_operand_for_each_operand_of_type_closure_2);
rt::forward!(ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>> as CallWith12Ops<integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>>: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>, ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>) = ForEachOperandClosure::<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>>::call_bytecode_operand_names_operand_regexp_bytecode_disassemble_single_closure);
rt::forward!(ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>> as CallWith20Ops: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>) = ForEachOperandClosure::<ForEachOperandOfTypeClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_for_each_operand_of_type_closure);
rt::forward!(ForEachOperandClosure<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>> as CallWith20Ops: call(this: *const Self, ops: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_2: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_3: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_4: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_5: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_6: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_7: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_8: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_9: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_10: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_11: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_12: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_13: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_14: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_15: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_16: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_17: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_18: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_19: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>, ops_20: integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>) = ForEachOperandClosure::<RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>>::call_bytecode_operand_names_operand_bytecode_operand_names_operand_regexp_bytecode_disassemble_single_closure);

pub type ForEachOperandWithIndexClosureCheckNotBackRefNoCaseUnicodeBackward = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureSkipUntilChar = ForEachOperandWithIndexClosure_3<
    { Bytecode::SkipUntilChar as u8 },
    { BytecodeOperandType::Char as u8 },
    BytecodeWriterEmitClosure_3<{ Bytecode::SkipUntilChar as u8 }, u32>,
>;

pub type ForEachOperandWithIndexClosureCheckCharacterNotInRange = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::CheckCharacterNotInRange as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Char as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::CheckCharacterNotInRange as u8 }, u16>,
>;

pub type ForEachOperandWithIndexClosureWriteCurrentPositionToRegister = ForEachOperandWithIndexClosure<
    { Bytecode::WriteCurrentPositionToRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Offset as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }, i32, i32, TupleI32I32>,
>;

pub type ForEachOperandWithIndexClosureIfRegisterLT = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::IfRegisterLT as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Int32 as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::IfRegisterLT as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureSetRegister = ForEachOperandWithIndexClosure<
    { Bytecode::SetRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Int32 as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::SetRegister as u8 }, i32, i32, TupleI32I32>,
>;

pub type ForEachOperandWithIndexClosureClearRegisters = ForEachOperandWithIndexClosure<
    { Bytecode::ClearRegisters as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Register as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::ClearRegisters as u8 }, i32, i32, TupleI32I32>,
>;

pub type ForEachOperandWithIndexClosureIfRegisterGE = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::IfRegisterGE as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Int32 as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::IfRegisterGE as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureLoadCurrentCharacter = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::LoadCurrentCharacter as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::BoundsCheckOffset as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::LoadCurrentCharacter as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureGoTo = ForEachOperandWithIndexClosure_2<
    { Bytecode::GoTo as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::GoTo as u8 }, *mut Label, tuple_1_2<*mut Label>>,
>;

pub type ForEachOperandWithIndexClosureCheckNotCharacterAfterAnd = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::CheckNotCharacterAfterAnd as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::CheckNotCharacterAfterAnd as u8 }, u32>,
>;

pub type ForEachOperandWithIndexClosureCheckCharacterInRange = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::CheckCharacterInRange as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Char as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::CheckCharacterInRange as u8 }, u16>,
>;

pub type ForEachOperandWithIndexClosureCheckNotBackRefNoCase = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotBackRefNoCase as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureLoad4CurrentCharsUnchecked = ForEachOperandWithIndexClosure_2<
    { Bytecode::Load4CurrentCharsUnchecked as u8 },
    { BytecodeOperandType::Offset as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::Load4CurrentCharsUnchecked as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureCheckNotCharacter = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotCharacter as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotCharacter as u8 }, u32, *mut Label, TupleU32Label>,
>;

pub type ForEachOperandWithIndexClosureCheckFixedLengthLoop = ForEachOperandWithIndexClosure_2<
    { Bytecode::CheckFixedLengthLoop as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::CheckFixedLengthLoop as u8 }, *mut Label, tuple_1_2<*mut Label>>,
>;

pub type ForEachOperandWithIndexClosureAndCheckNot4Chars = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::AndCheckNot4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::AndCheckNot4Chars as u8 }, u32>,
>;

pub type ForEachOperandWithIndexClosureCheck4Chars = ForEachOperandWithIndexClosure<
    { Bytecode::Check4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::Check4Chars as u8 }, u32, *mut Label, TupleU32Label>,
>;

pub type ForEachOperandWithIndexClosureLoad2CurrentChars = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::Load2CurrentChars as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::BoundsCheckOffset as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::Load2CurrentChars as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureCheckCharacterAfterAnd = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::CheckCharacterAfterAnd as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::CheckCharacterAfterAnd as u8 }, u32>,
>;

pub type ForEachOperandWithIndexClosureCheckNot4Chars = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNot4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNot4Chars as u8 }, u32, *mut Label, TupleU32Label>,
>;

pub type ForEachOperandWithIndexClosureLoad4CurrentChars = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::Load4CurrentChars as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::BoundsCheckOffset as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::Load4CurrentChars as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosurePopRegister = ForEachOperandWithIndexClosure_2<
    { Bytecode::PopRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::PopRegister as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureCheckAtStart = ForEachOperandWithIndexClosure<
    { Bytecode::CheckAtStart as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckAtStart as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureCheckSpecialClassRanges = ForEachOperandWithIndexClosure<
    { Bytecode::CheckSpecialClassRanges as u8 },
    { BytecodeOperandType::StandardCharacterSet as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<
        { Bytecode::CheckSpecialClassRanges as u8 },
        StandardCharacterSet,
        *mut Label,
        TupleStandardCharacterSetLabel,
    >,
>;

pub type ForEachOperandWithIndexClosureLoad2CurrentCharsUnchecked = ForEachOperandWithIndexClosure_2<
    { Bytecode::Load2CurrentCharsUnchecked as u8 },
    { BytecodeOperandType::Offset as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::Load2CurrentCharsUnchecked as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureWriteStackPointerToRegister = ForEachOperandWithIndexClosure_2<
    { Bytecode::WriteStackPointerToRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::WriteStackPointerToRegister as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureCheckNotBackRefNoCaseBackward = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosurePushRegister = ForEachOperandWithIndexClosure<
    { Bytecode::PushRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::StackCheckFlag as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::PushRegister as u8 }, i32, StackCheckFlag, TupleI32StackCheckFlag>,
>;

pub type ForEachOperandWithIndexClosureReadStackPointerFromRegister = ForEachOperandWithIndexClosure_2<
    { Bytecode::ReadStackPointerFromRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::ReadStackPointerFromRegister as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureCheckPosition = ForEachOperandWithIndexClosure<
    { Bytecode::CheckPosition as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckPosition as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureSetCurrentPositionFromEnd = ForEachOperandWithIndexClosure_2<
    { Bytecode::SetCurrentPositionFromEnd as u8 },
    { BytecodeOperandType::Offset as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::SetCurrentPositionFromEnd as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureIfRegisterEqPos = ForEachOperandWithIndexClosure<
    { Bytecode::IfRegisterEqPos as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::IfRegisterEqPos as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureCheckCharacterLT = ForEachOperandWithIndexClosure<
    { Bytecode::CheckCharacterLT as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckCharacterLT as u8 }, u16, *mut Label, TupleU16Label>,
>;

pub type ForEachOperandWithIndexClosureAdvanceCpAndGoto = ForEachOperandWithIndexClosure<
    { Bytecode::AdvanceCpAndGoto as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::AdvanceCpAndGoto as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureCheckNotBackRefNoCaseUnicode = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureAdvanceRegister = ForEachOperandWithIndexClosure<
    { Bytecode::AdvanceRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Offset as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::AdvanceRegister as u8 }, i32, i32, TupleI32I32>,
>;

pub type ForEachOperandWithIndexClosureAdvanceCurrentPosition = ForEachOperandWithIndexClosure_2<
    { Bytecode::AdvanceCurrentPosition as u8 },
    { BytecodeOperandType::Offset as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::AdvanceCurrentPosition as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosurePushBacktrack = ForEachOperandWithIndexClosure_2<
    { Bytecode::PushBacktrack as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::PushBacktrack as u8 }, *mut Label, tuple_1_2<*mut Label>>,
>;

pub type ForEachOperandWithIndexClosureCheckNotAtStart = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotAtStart as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotAtStart as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureCheckNotBackRefBackward = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotBackRefBackward as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRefBackward as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureAndCheck4Chars = ForEachOperandWithIndexClosureJumpTarget<
    { Bytecode::AndCheck4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    BytecodeWriterEmitClosureLabel<{ Bytecode::AndCheck4Chars as u8 }, u32>,
>;

pub type ForEachOperandWithIndexClosureCheckCharacter = ForEachOperandWithIndexClosure<
    { Bytecode::CheckCharacter as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckCharacter as u8 }, u32, *mut Label, TupleU32Label>,
>;

pub type ForEachOperandWithIndexClosureLoadCurrentCharacterUnchecked = ForEachOperandWithIndexClosure_2<
    { Bytecode::LoadCurrentCharacterUnchecked as u8 },
    { BytecodeOperandType::Offset as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureReadCurrentPositionFromRegister = ForEachOperandWithIndexClosure_2<
    { Bytecode::ReadCurrentPositionFromRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::ReadCurrentPositionFromRegister as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureBacktrack = ForEachOperandWithIndexClosure_2<
    { Bytecode::Backtrack as u8 },
    { BytecodeOperandType::Int16 as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::Backtrack as u8 }, i32>,
>;

pub type ForEachOperandWithIndexClosureCheckCharacterGT = ForEachOperandWithIndexClosure<
    { Bytecode::CheckCharacterGT as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckCharacterGT as u8 }, u16, *mut Label, TupleU16Label>,
>;

pub type ForEachOperandWithIndexClosureCheckNotBackRef = ForEachOperandWithIndexClosure<
    { Bytecode::CheckNotBackRef as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure<{ Bytecode::CheckNotBackRef as u8 }, i32, *mut Label>,
>;

pub type ForEachOperandWithIndexClosureSkipUntilBitInTable = ForEachOperandWithIndexClosure_3<
    { Bytecode::SkipUntilBitInTable as u8 },
    { BytecodeOperandType::BitTable as u8 },
    BytecodeWriterEmitClosure_3<{ Bytecode::SkipUntilBitInTable as u8 }, Handle<ByteArray>>,
>;

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy, const N: i32, const M: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>, T, N, M, 0, 0>
    for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>) {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand_of_type::<T, N, M>(f)
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy, const N: i32, const M: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>, T, N, M, 0, 0>
    for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>) {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand_of_type::<T, N, M>(f)
    }
}

rt::forward!(BytecodeOperandsBase1<{ Bytecode::CheckFixedLengthLoop as u8 }, { BytecodeOperandType::JumpTarget as u8 }> as ForEachOperandOfType<{ Bytecode::CheckFixedLengthLoop as u8 }, *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::CheckFixedLengthLoop as u8 }>, (), 0, 0, 0, 0>: for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::CheckFixedLengthLoop as u8 }>) = Self::for_each_operand_of_type::<BytecodeOperandNamesOperandCheckFixedLengthLoop, { BytecodeOperandNamesOperandCheckFixedLengthLoop::OnTosEqualsCurrentPosition as i32 }>);
rt::forward!(BytecodeOperandsBase1<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }> as ForEachOperandOfType<{ Bytecode::GoTo as u8 }, *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::GoTo as u8 }>, (), 0, 0, 0, 0>: for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::GoTo as u8 }>) = Self::for_each_operand_of_type::<BytecodeOperandNamesOperandGoTo, { BytecodeOperandNamesOperandGoTo::Label as i32 }>);
rt::forward!(BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd as ForEachOperandOfType<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }, *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>, (), 0, 0, 0, 0>: for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>) = Self::for_each_operand_of_type);
rt::forward!(BytecodeOperandsBase1<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }> as ForEachOperandOfType<{ Bytecode::PushBacktrack as u8 }, *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::PushBacktrack as u8 }>, (), 0, 0, 0, 0>: for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::PushBacktrack as u8 }>) = BytecodeOperandsBase1::<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::for_each_operand_of_type_push_backtrack);

impl<const BC: u8, const OP_TYPES2: u8, T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>, T, N, M, K, L>
    for BytecodeOperandsBase_2<BC, OP_TYPES2>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>) {
        BytecodeOperandsBase_2::<BC, OP_TYPES2>::for_each_operand_of_type::<T, N, M, K, L>(f)
    }
}

impl<const BC: u8, const OP_TYPES3: u8, T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>, T, N, M, K, L>
    for BytecodeOperandsBaseChar<BC, OP_TYPES3>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<BC>) {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::for_each_operand_of_type::<T, N, M, K, L>(f)
    }
}

rt::forward!(BytecodeOperandsBaseUint32 as ForEachOperandOfType<{ Bytecode::SkipUntilOneOfMasked as u8 }, *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::SkipUntilOneOfMasked as u8 }>, (), 0, 0, 0, 0>: for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::SkipUntilOneOfMasked as u8 }>) = Self::for_each_operand_of_type);
rt::forward!(BytecodeOperandsBaseBitTable as ForEachOperandOfType<{ Bytecode::SkipUntilOneOfMasked3 as u8 }, *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>, (), 0, 0, 0, 0>: for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure_2<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>) = Self::for_each_operand_of_type);

impl<const N: i32, const BC: u8, T: Copy, const M: i32> Call_4<N, T, M> for ForEachOperandOfTypeClosure<BC>
where
    T: regexp_code_generator::Get<u32, N, M>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { ForEachOperandOfTypeClosure::<BC>::call::<T, N, M>(this) }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32>
    regexp_code_generator::Get<T, N, N_2> for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const N_2: i32> regexp_code_generator::Get<T, N, N_2>
    for BytecodeOperandsBase1<BC, OP_TYPES0>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBase1::<BC, OP_TYPES0>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32>
    regexp_code_generator::Get<T, N, N_2> for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> regexp_code_generator::Get<T, N, N_2>
    for BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES2: u8, const N_2: i32> regexp_code_generator::Get<T, N, N_2>
    for BytecodeOperandsBase_2<BC, OP_TYPES2>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBase_2::<BC, OP_TYPES2>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES3: u8, const N_2: i32> regexp_code_generator::Get<T, N, N_2>
    for BytecodeOperandsBaseChar<BC, OP_TYPES3>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> regexp_code_generator::Get<T, N, N_2> for BytecodeOperandsBaseUint32 {
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBaseUint32::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> regexp_code_generator::Get<T, N, N_2> for BytecodeOperandsBaseBitTable {
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: DisallowGarbageCollection) -> T {
        BytecodeOperandsBaseBitTable::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32>
    GetWithBytecode<T, N, N_2> for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const N_2: i32> GetWithBytecode<T, N, N_2>
    for BytecodeOperandsBase1<BC, OP_TYPES0>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBase1::<BC, OP_TYPES0>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32>
    GetWithBytecode<T, N, N_2> for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::get_trusted_byte_array::<T, N_2>(
            bytecode, offset, zone,
        )
    }
}

impl<T: Copy, const N: i32, const N_2: i32> GetWithBytecode<T, N, N_2>
    for BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES2: u8, const N_2: i32> GetWithBytecode<T, N, N_2>
    for BytecodeOperandsBase_2<BC, OP_TYPES2>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBase_2::<BC, OP_TYPES2>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES3: u8, const N_2: i32> GetWithBytecode<T, N, N_2>
    for BytecodeOperandsBaseChar<BC, OP_TYPES3>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> GetWithBytecode<T, N, N_2> for BytecodeOperandsBaseUint32 {
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseUint32::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> GetWithBytecode<T, N, N_2> for BytecodeOperandsBaseBitTable {
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseBitTable::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

rt::forward!(BytecodeOperandsBase<{ Bytecode::CheckBitInTable as u8 }, { BytecodeOperandType::JumpTarget as u8 }, { BytecodeOperandType::BitTable as u8 }> as GetWithBytecode_2<{ BytecodeOperandNamesOperandCheckBitInTable::Table as i32 }>: get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) = BytecodeOperandsBase::<{ Bytecode::CheckBitInTable as u8 }, { BytecodeOperandType::JumpTarget as u8 }, { BytecodeOperandType::BitTable as u8 }>::get_trusted_byte_array_table);
rt::forward!(BytecodeOperandsBase_2<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }> as GetWithBytecode_2<{ BytecodeOperandNamesOperandSkipUntilBitInTable::Table as i32 }>: get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) = BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get_trusted_byte_array_table);
rt::forward!(BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }> as GetWithBytecode_2<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Table as i32 }>: get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get_trusted_byte_array_table);
rt::forward!(BytecodeOperandsBaseBitTable as GetWithBytecode_2<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0Table as i32 }>: get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) = Self::get_trusted_byte_array_bc0_table);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsAdvanceCpAndGoto {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsAdvanceCurrentPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsAdvanceRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsAndCheck4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsAndCheckNot4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBacktrack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheck4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckAtStart {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckBitInTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckCharacter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckCharacterAfterAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckCharacterGT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckCharacterInRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckCharacterLT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckCharacterNotInRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckFixedLengthLoop {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNot4Chars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotAtStart {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotBackRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotBackRefBackward {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotBackRefNoCase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotBackRefNoCaseBackward {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotBackRefNoCaseUnicode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotBackRefNoCaseUnicodeBackward {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotCharacter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotCharacterAfterAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckNotCharacterAfterMinusAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckPosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsCheckSpecialClassRanges {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsClearRegisters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsGoTo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsIfRegisterEqPos {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsIfRegisterGE {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsIfRegisterLT {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsLoad2CurrentChars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsLoad2CurrentCharsUnchecked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsLoad4CurrentChars {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsLoad4CurrentCharsUnchecked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsLoadCurrentCharacter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsLoadCurrentCharacterUnchecked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsPopRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsPushBacktrack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsPushRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsReadCurrentPositionFromRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsReadStackPointerFromRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSetCurrentPositionFromEnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSetRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSkipUntilBitInTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSkipUntilChar {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSkipUntilCharAnd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSkipUntilCharOrChar {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSkipUntilGtOrNotBitInTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSkipUntilOneOfMasked3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsSkipUntilOneOfMasked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsWriteCurrentPositionToRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsWriteStackPointerToRegister {
    pub _empty: u8,
}

pub static BYTECODE_NAMES: rt::Const<[*const i8; 61]> = rt::Const::new([
    c"Break".as_ptr(),
    c"PushCurrentPosition".as_ptr(),
    c"PushBacktrack".as_ptr(),
    c"WriteCurrentPositionToRegister".as_ptr(),
    c"ReadCurrentPositionFromRegister".as_ptr(),
    c"WriteStackPointerToRegister".as_ptr(),
    c"ReadStackPointerFromRegister".as_ptr(),
    c"SetRegister".as_ptr(),
    c"ClearRegisters".as_ptr(),
    c"AdvanceRegister".as_ptr(),
    c"PopCurrentPosition".as_ptr(),
    c"PushRegister".as_ptr(),
    c"PopRegister".as_ptr(),
    c"Fail".as_ptr(),
    c"Succeed".as_ptr(),
    c"AdvanceCurrentPosition".as_ptr(),
    c"GoTo".as_ptr(),
    c"LoadCurrentCharacter".as_ptr(),
    c"CheckPosition".as_ptr(),
    c"CheckSpecialClassRanges".as_ptr(),
    c"CheckCharacter".as_ptr(),
    c"CheckNotCharacter".as_ptr(),
    c"CheckCharacterAfterAnd".as_ptr(),
    c"CheckNotCharacterAfterAnd".as_ptr(),
    c"CheckNotCharacterAfterMinusAnd".as_ptr(),
    c"CheckCharacterInRange".as_ptr(),
    c"CheckCharacterNotInRange".as_ptr(),
    c"CheckCharacterLT".as_ptr(),
    c"CheckCharacterGT".as_ptr(),
    c"IfRegisterLT".as_ptr(),
    c"IfRegisterGE".as_ptr(),
    c"IfRegisterEqPos".as_ptr(),
    c"CheckAtStart".as_ptr(),
    c"CheckNotAtStart".as_ptr(),
    c"CheckFixedLengthLoop".as_ptr(),
    c"SetCurrentPositionFromEnd".as_ptr(),
    c"Backtrack".as_ptr(),
    c"LoadCurrentCharacterUnchecked".as_ptr(),
    c"CheckBitInTable".as_ptr(),
    c"Load2CurrentChars".as_ptr(),
    c"Load2CurrentCharsUnchecked".as_ptr(),
    c"Load4CurrentChars".as_ptr(),
    c"Load4CurrentCharsUnchecked".as_ptr(),
    c"Check4Chars".as_ptr(),
    c"CheckNot4Chars".as_ptr(),
    c"AndCheck4Chars".as_ptr(),
    c"AndCheckNot4Chars".as_ptr(),
    c"AdvanceCpAndGoto".as_ptr(),
    c"CheckNotBackRef".as_ptr(),
    c"CheckNotBackRefNoCase".as_ptr(),
    c"CheckNotBackRefNoCaseUnicode".as_ptr(),
    c"CheckNotBackRefBackward".as_ptr(),
    c"CheckNotBackRefNoCaseBackward".as_ptr(),
    c"CheckNotBackRefNoCaseUnicodeBackward".as_ptr(),
    c"SkipUntilBitInTable".as_ptr(),
    c"SkipUntilCharAnd".as_ptr(),
    c"SkipUntilChar".as_ptr(),
    c"SkipUntilCharOrChar".as_ptr(),
    c"SkipUntilGtOrNotBitInTable".as_ptr(),
    c"SkipUntilOneOfMasked".as_ptr(),
    c"SkipUntilOneOfMasked3".as_ptr(),
]);

pub static BYTECODE_SIZES: rt::Const<[u8; 61]> = rt::Const::new([
    TOTAL_SIZE as u8,
    TOTAL_SIZE as u8,
    TOTAL_SIZE_JUMP_TARGET as u8,
    TOTAL_SIZE_OFFSET_2 as u8,
    TOTAL_SIZE_REGISTER as u8,
    TOTAL_SIZE_REGISTER as u8,
    TOTAL_SIZE_REGISTER as u8,
    BytecodeOperandsBase::<{ Bytecode::SetRegister as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandType::Int32 as u8 }>::TOTAL_SIZE_SET_REGISTER as u8,
    BytecodeOperandsBase::<{ Bytecode::ClearRegisters as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandType::Register as u8 }>::TOTAL_SIZE_CLEAR_REGISTERS as u8,
    TOTAL_SIZE_OFFSET_2 as u8,
    TOTAL_SIZE as u8,
    BytecodeOperandsBase::<{ Bytecode::PushRegister as u8 }, { BytecodeOperandType::Register as u8 }, { BytecodeOperandType::StackCheckFlag as u8 }>::TOTAL_SIZE_PUSH_REGISTER as u8,
    TOTAL_SIZE_REGISTER as u8,
    TOTAL_SIZE as u8,
    TOTAL_SIZE as u8,
    TOTAL_SIZE_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET as u8,
    TOTAL_SIZE_BOUNDS_CHECK_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET_OFFSET as u8,
    BytecodeOperandsBase::<{ Bytecode::CheckSpecialClassRanges as u8 }, { BytecodeOperandType::StandardCharacterSet as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::TOTAL_SIZE_CHECK_SPECIAL_CLASS_RANGES as u8,
    TOTAL_SIZE_JUMP_TARGET_CHAR as u8,
    TOTAL_SIZE_JUMP_TARGET_CHAR as u8,
    TOTAL_SIZE_UINT32_CHAR as u8,
    TOTAL_SIZE_UINT32_CHAR as u8,
    BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::TOTAL_SIZE as u8,
    TOTAL_SIZE_CHAR as u8,
    TOTAL_SIZE_CHAR as u8,
    TOTAL_SIZE_JUMP_TARGET_CHAR as u8,
    TOTAL_SIZE_JUMP_TARGET_CHAR as u8,
    TOTAL_SIZE_INT32 as u8,
    TOTAL_SIZE_INT32 as u8,
    TOTAL_SIZE_JUMP_TARGET_REGISTER as u8,
    TOTAL_SIZE_JUMP_TARGET_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET as u8,
    TOTAL_SIZE_OFFSET as u8,
    BytecodeOperandsBase1::<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>::TOTAL_SIZE as u8,
    TOTAL_SIZE_OFFSET as u8,
    BytecodeOperandsBase::<{ Bytecode::CheckBitInTable as u8 }, { BytecodeOperandType::JumpTarget as u8 }, { BytecodeOperandType::BitTable as u8 }>::TOTAL_SIZE_CHECK_BIT_IN_TABLE as u8,
    TOTAL_SIZE_BOUNDS_CHECK_OFFSET as u8,
    TOTAL_SIZE_OFFSET as u8,
    TOTAL_SIZE_BOUNDS_CHECK_OFFSET as u8,
    TOTAL_SIZE_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET_UINT32 as u8,
    TOTAL_SIZE_JUMP_TARGET_UINT32 as u8,
    TOTAL_SIZE_UINT32_UINT32 as u8,
    TOTAL_SIZE_UINT32_UINT32 as u8,
    TOTAL_SIZE_JUMP_TARGET_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET_REGISTER as u8,
    TOTAL_SIZE_JUMP_TARGET_REGISTER as u8,
    TOTAL_SIZE_JUMP_TARGET_REGISTER as u8,
    TOTAL_SIZE_JUMP_TARGET_REGISTER as u8,
    TOTAL_SIZE_JUMP_TARGET_REGISTER as u8,
    TOTAL_SIZE_JUMP_TARGET_REGISTER as u8,
    BytecodeOperandsBase_2::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::TOTAL_SIZE_SKIP_UNTIL_BIT_IN_TABLE as u8,
    BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::TOTAL_SIZE_SKIP_UNTIL_CHAR_AND as u8,
    BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::TOTAL_SIZE_SKIP_UNTIL_CHAR as u8,
    BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::TOTAL_SIZE_SKIP_UNTIL_CHAR_OR_CHAR as u8,
    BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::TOTAL_SIZE_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE as u8,
    BytecodeOperandsBaseUint32::TOTAL_SIZE as u8,
    BytecodeOperandsBaseBitTable::TOTAL_SIZE as u8,
]);

pub static OPERAND_TYPE_SIZES: rt::Const<[u8; 11]> = rt::Const::new([
    OperandTypeTraitsInt16::SIZE,
    OperandTypeTraitsInt32::SIZE,
    OperandTypeTraitsUint32::SIZE,
    OperandTypeTraitsChar::SIZE,
    OperandTypeTraitsJumpTarget::SIZE,
    OperandTypeTraitsOffset::SIZE,
    OperandTypeTraitsBoundsCheckOffset::SIZE,
    OperandTypeTraitsRegister::SIZE,
    OperandTypeTraitsStackCheckFlag::SIZE,
    OperandTypeTraitsStandardCharacterSet::SIZE,
    OperandTypeTraitsBitTable::SIZE,
]);

impl Bytecodes {
    /// Calls |f| templatized by Bytecode. This allows the usage of the
    /// functions template argument in other templates.
    /// Example:
    /// Bytecode bc = <runtime value>;
    /// dispatch_on_bytecode(bc, []<Bytecode bc>() { DoFancyStuff<bc>(); });
    pub unsafe fn dispatch_on_bytecode_regexp_bytecode_disassemble_single_closure(
        bytecode: Bytecode,
        f: *mut RegExpBytecodeDisassembleSingleClosure_2,
    ) {
        match bytecode {
            Bytecode::Break => {}
            Bytecode::PushCurrentPosition => {}
            Bytecode::PushBacktrack => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>,
                    { Bytecode::PushBacktrack as u8 },
                    BytecodeOperandNamesOperandPushBacktrack,
                    { BytecodeOperandNamesOperandPushBacktrack::Label as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::WriteCurrentPositionToRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::WriteCurrentPositionToRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::WriteCurrentPositionToRegister as u8 },
                    BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
                    { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::RegisterIndex as i32 },
                    0,
                    { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::CpOffset as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::ReadCurrentPositionFromRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::ReadCurrentPositionFromRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                    >,
                    { Bytecode::ReadCurrentPositionFromRegister as u8 },
                    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
                    { BytecodeOperandNamesOperandReadCurrentPositionFromRegister::RegisterIndex as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::WriteStackPointerToRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::WriteStackPointerToRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                    >,
                    { Bytecode::WriteStackPointerToRegister as u8 },
                    BytecodeOperandNamesOperandWriteStackPointerToRegister,
                    { BytecodeOperandNamesOperandWriteStackPointerToRegister::RegisterIndex as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::ReadStackPointerFromRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::ReadStackPointerFromRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                    >,
                    { Bytecode::ReadStackPointerFromRegister as u8 },
                    BytecodeOperandNamesOperandReadStackPointerFromRegister,
                    { BytecodeOperandNamesOperandReadStackPointerFromRegister::RegisterIndex as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SetRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::SetRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Int32 as u8 },
                    >,
                    { Bytecode::SetRegister as u8 },
                    BytecodeOperandNamesOperandSetRegister,
                    { BytecodeOperandNamesOperandSetRegister::RegisterIndex as i32 },
                    0,
                    { BytecodeOperandNamesOperandSetRegister::Value as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::ClearRegisters => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::ClearRegisters as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Register as u8 },
                    >,
                    { Bytecode::ClearRegisters as u8 },
                    BytecodeOperandNamesOperandClearRegisters,
                    { BytecodeOperandNamesOperandClearRegisters::FromRegister as i32 },
                    2,
                    { BytecodeOperandNamesOperandClearRegisters::ToRegister as i32 },
                    4,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::AdvanceRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::AdvanceRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::AdvanceRegister as u8 },
                    BytecodeOperandNamesOperandAdvanceRegister,
                    { BytecodeOperandNamesOperandAdvanceRegister::RegisterIndex as i32 },
                    0,
                    { BytecodeOperandNamesOperandAdvanceRegister::By as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::PopCurrentPosition => {}
            Bytecode::PushRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::PushRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::StackCheckFlag as u8 },
                    >,
                    { Bytecode::PushRegister as u8 },
                    BytecodeOperandNamesOperandPushRegister,
                    { BytecodeOperandNamesOperandPushRegister::RegisterIndex as i32 },
                    0,
                    { BytecodeOperandNamesOperandPushRegister::StackCheck as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::PopRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<{ Bytecode::PopRegister as u8 }, { BytecodeOperandType::Register as u8 }>,
                    { Bytecode::PopRegister as u8 },
                    BytecodeOperandNamesOperandPopRegister,
                    { BytecodeOperandNamesOperandPopRegister::RegisterIndex as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Fail => {}
            Bytecode::Succeed => {}
            Bytecode::AdvanceCurrentPosition => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::AdvanceCurrentPosition as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::AdvanceCurrentPosition as u8 },
                    BytecodeOperandNamesOperandAdvanceCurrentPosition,
                    { BytecodeOperandNamesOperandAdvanceCurrentPosition::By as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::GoTo => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>,
                    { Bytecode::GoTo as u8 },
                    BytecodeOperandNamesOperandGoTo,
                    { BytecodeOperandNamesOperandGoTo::Label as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::LoadCurrentCharacter => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::LoadCurrentCharacter as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::BoundsCheckOffset as u8 },
                    >,
                    { Bytecode::LoadCurrentCharacter as u8 },
                    BytecodeOperandNamesOperandLoadCurrentCharacter,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::CpOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::BoundsCheckOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::OnFailure as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckPosition => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckPosition as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckPosition as u8 },
                    BytecodeOperandNamesOperandCheckPosition,
                    { BytecodeOperandNamesOperandCheckPosition::CpOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckPosition::OnFailure as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckSpecialClassRanges => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckSpecialClassRanges as u8 },
                        { BytecodeOperandType::StandardCharacterSet as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckSpecialClassRanges as u8 },
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    { BytecodeOperandNamesOperandCheckSpecialClassRanges::CharacterSet as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckSpecialClassRanges::OnNoMatch as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacter => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckCharacter as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckCharacter as u8 },
                    BytecodeOperandNamesOperandCheckCharacter,
                    { BytecodeOperandNamesOperandCheckCharacter::Character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacter::OnEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacter => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotCharacter as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotCharacter as u8 },
                    BytecodeOperandNamesOperandCheckNotCharacter,
                    { BytecodeOperandNamesOperandCheckNotCharacter::Character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotCharacter::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckCharacterAfterAnd as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    { Bytecode::CheckCharacterAfterAnd as u8 },
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::Character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::Mask as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::OnEqual as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckNotCharacterAfterAnd as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    { Bytecode::CheckNotCharacterAfterAnd as u8 },
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Mask as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterMinusAnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
                    { Bytecode::CheckNotCharacterAfterMinusAnd as u8 },
                    (),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterInRange => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckCharacterInRange as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Char as u8 },
                    >,
                    { Bytecode::CheckCharacterInRange as u8 },
                    BytecodeOperandNamesOperandCheckCharacterInRange,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::From as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::To as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::OnInRange as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterNotInRange => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckCharacterNotInRange as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Char as u8 },
                    >,
                    { Bytecode::CheckCharacterNotInRange as u8 },
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::From as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::To as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::OnNotInRange as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterLT => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckCharacterLT as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckCharacterLT as u8 },
                    BytecodeOperandNamesOperandCheckCharacterLT,
                    { BytecodeOperandNamesOperandCheckCharacterLT::Limit as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterLT::OnLess as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterGT => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckCharacterGT as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckCharacterGT as u8 },
                    BytecodeOperandNamesOperandCheckCharacterGT,
                    { BytecodeOperandNamesOperandCheckCharacterGT::Limit as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterGT::OnGreater as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterLT => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::IfRegisterLT as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Int32 as u8 },
                    >,
                    { Bytecode::IfRegisterLT as u8 },
                    BytecodeOperandNamesOperandIfRegisterLT,
                    { BytecodeOperandNamesOperandIfRegisterLT::RegisterIndex as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterLT::Comparand as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterLT::OnLessThan as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterGE => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::IfRegisterGE as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Int32 as u8 },
                    >,
                    { Bytecode::IfRegisterGE as u8 },
                    BytecodeOperandNamesOperandIfRegisterGE,
                    { BytecodeOperandNamesOperandIfRegisterGE::RegisterIndex as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterGE::Comparand as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterGE::OnGreaterOrEqual as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterEqPos => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::IfRegisterEqPos as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::IfRegisterEqPos as u8 },
                    BytecodeOperandNamesOperandIfRegisterEqPos,
                    { BytecodeOperandNamesOperandIfRegisterEqPos::RegisterIndex as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterEqPos::OnEq as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckAtStart => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckAtStart as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckAtStart as u8 },
                    BytecodeOperandNamesOperandCheckAtStart,
                    { BytecodeOperandNamesOperandCheckAtStart::CpOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckAtStart::OnAtStart as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotAtStart => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotAtStart as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotAtStart as u8 },
                    BytecodeOperandNamesOperandCheckNotAtStart,
                    { BytecodeOperandNamesOperandCheckNotAtStart::CpOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotAtStart::OnNotAtStart as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckFixedLengthLoop => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::CheckFixedLengthLoop as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckFixedLengthLoop as u8 },
                    BytecodeOperandNamesOperandCheckFixedLengthLoop,
                    { BytecodeOperandNamesOperandCheckFixedLengthLoop::OnTosEqualsCurrentPosition as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SetCurrentPositionFromEnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::SetCurrentPositionFromEnd as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::SetCurrentPositionFromEnd as u8 },
                    BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
                    { BytecodeOperandNamesOperandSetCurrentPositionFromEnd::By as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Backtrack => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>,
                    { Bytecode::Backtrack as u8 },
                    BytecodeOperandNamesOperandBacktrack,
                    { BytecodeOperandNamesOperandBacktrack::ReturnCode as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::LoadCurrentCharacterUnchecked => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::LoadCurrentCharacterUnchecked as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::LoadCurrentCharacterUnchecked as u8 },
                    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
                    { BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::CpOffset as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckBitInTable => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckBitInTable as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { Bytecode::CheckBitInTable as u8 },
                    BytecodeOperandNamesOperandCheckBitInTable,
                    { BytecodeOperandNamesOperandCheckBitInTable::OnBitSet as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckBitInTable::Table as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentChars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::Load2CurrentChars as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::BoundsCheckOffset as u8 },
                    >,
                    { Bytecode::Load2CurrentChars as u8 },
                    BytecodeOperandNamesOperandLoad2CurrentChars,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::CpOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::BoundsCheckOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::OnFailure as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::Load2CurrentCharsUnchecked as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::Load2CurrentCharsUnchecked as u8 },
                    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
                    { BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::CpOffset as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load4CurrentChars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::Load4CurrentChars as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::BoundsCheckOffset as u8 },
                    >,
                    { Bytecode::Load4CurrentChars as u8 },
                    BytecodeOperandNamesOperandLoad4CurrentChars,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::CpOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::BoundsCheckOffset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::OnFailure as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load4CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase1<
                        { Bytecode::Load4CurrentCharsUnchecked as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::Load4CurrentCharsUnchecked as u8 },
                    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
                    { BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::CpOffset as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Check4Chars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::Check4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::Check4Chars as u8 },
                    BytecodeOperandNamesOperandCheck4Chars,
                    { BytecodeOperandNamesOperandCheck4Chars::Characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandCheck4Chars::OnEqual as i32 },
                    8,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNot4Chars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNot4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNot4Chars as u8 },
                    BytecodeOperandNamesOperandCheckNot4Chars,
                    { BytecodeOperandNamesOperandCheckNot4Chars::Characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandCheckNot4Chars::OnNotEqual as i32 },
                    8,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheck4Chars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::AndCheck4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    { Bytecode::AndCheck4Chars as u8 },
                    BytecodeOperandNamesOperandAndCheck4Chars,
                    { BytecodeOperandNamesOperandAndCheck4Chars::Characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandAndCheck4Chars::Mask as i32 },
                    8,
                    { BytecodeOperandNamesOperandAndCheck4Chars::OnEqual as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheckNot4Chars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::AndCheckNot4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    { Bytecode::AndCheckNot4Chars as u8 },
                    BytecodeOperandNamesOperandAndCheckNot4Chars,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::Characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::Mask as i32 },
                    8,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::OnNotEqual as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AdvanceCpAndGoto => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::AdvanceCpAndGoto as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::AdvanceCpAndGoto as u8 },
                    BytecodeOperandNamesOperandAdvanceCpAndGoto,
                    { BytecodeOperandNamesOperandAdvanceCpAndGoto::By as i32 },
                    0,
                    { BytecodeOperandNamesOperandAdvanceCpAndGoto::OnGoto as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRef => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRef as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotBackRef as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRef,
                    { BytecodeOperandNamesOperandCheckNotBackRef::StartReg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRef::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCase => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCase as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotBackRefNoCase as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCase::StartReg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCase::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicode => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::StartReg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefBackward => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefBackward as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotBackRefBackward as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefBackward::StartReg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefBackward::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseBackward => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::StartReg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicodeBackward => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::StartReg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::OnNotEqual as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SkipUntilBitInTable => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_2<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { Bytecode::SkipUntilBitInTable as u8 },
                    BytecodeOperandNamesOperandSkipUntilBitInTable,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::CpOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::AdvanceBy as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::Table as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::BoundsCheckOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::OnMatch as i32 },
                    28,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::OnNoMatch as i32 },
                    32,
                >(f);
            }
            Bytecode::SkipUntilCharAnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilCharAnd as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    { Bytecode::SkipUntilCharAnd as u8 },
                    BytecodeOperandNamesOperandSkipUntilCharAnd,
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::CpOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::AdvanceBy as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::Character as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::Mask as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::BoundsCheckOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::OnMatch as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::OnNoMatch as i32 },
                    0,
                >(f);
            }
            Bytecode::SkipUntilChar => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                    { Bytecode::SkipUntilChar as u8 },
                    BytecodeOperandNamesOperandSkipUntilChar,
                    { BytecodeOperandNamesOperandSkipUntilChar::CpOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::AdvanceBy as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::Character as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::BoundsCheckOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::OnMatch as i32 },
                    12,
                    { BytecodeOperandNamesOperandSkipUntilChar::OnNoMatch as i32 },
                    16,
                >(f);
            }
            Bytecode::SkipUntilCharOrChar => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilCharOrChar as u8 },
                        { BytecodeOperandType::Char as u8 },
                    >,
                    { Bytecode::SkipUntilCharOrChar as u8 },
                    BytecodeOperandNamesOperandSkipUntilCharOrChar,
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::CpOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::AdvanceBy as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::Char1 as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::Char2 as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::BoundsCheckOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnMatch as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnNoMatch as i32 },
                    0,
                >(f);
            }
            Bytecode::SkipUntilGtOrNotBitInTable => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::CpOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::AdvanceBy as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Character as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Table as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::BoundsCheckOffset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnMatch as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnNoMatch as i32 },
                    0,
                >(f);
            }
            Bytecode::SkipUntilOneOfMasked => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseUint32,
                    { Bytecode::SkipUntilOneOfMasked as u8 },
                    (),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SkipUntilOneOfMasked3 => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseBitTable,
                    { Bytecode::SkipUntilOneOfMasked3 as u8 },
                    (),
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
        }
    }

    pub unsafe fn dispatch_on_bytecode_pre_visit_bytecodes_closure(
        bytecode: Bytecode,
        f: *mut CodeGeneratorPreVisitBytecodesClosure,
    ) {
        match bytecode {
            Bytecode::Break => {}
            Bytecode::PushCurrentPosition => {}
            Bytecode::PushBacktrack => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::PushBacktrack as u8 },
                    BytecodeOperandsBase1<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::WriteCurrentPositionToRegister => {}
            Bytecode::ReadCurrentPositionFromRegister => {}
            Bytecode::WriteStackPointerToRegister => {}
            Bytecode::ReadStackPointerFromRegister => {}
            Bytecode::SetRegister => {}
            Bytecode::ClearRegisters => {}
            Bytecode::AdvanceRegister => {}
            Bytecode::PopCurrentPosition => {}
            Bytecode::PushRegister => {}
            Bytecode::PopRegister => {}
            Bytecode::Fail => {}
            Bytecode::Succeed => {}
            Bytecode::AdvanceCurrentPosition => {}
            Bytecode::GoTo => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::GoTo as u8 },
                    BytecodeOperandsBase1<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::LoadCurrentCharacter => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::LoadCurrentCharacter as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::LoadCurrentCharacter as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::BoundsCheckOffset as u8 },
                    >,
                    BytecodeOperandNamesOperandLoadCurrentCharacter,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::OnFailure as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckPosition => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckPosition as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckPosition as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckPosition,
                    { BytecodeOperandNamesOperandCheckPosition::OnFailure as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckSpecialClassRanges => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckSpecialClassRanges as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckSpecialClassRanges as u8 },
                        { BytecodeOperandType::StandardCharacterSet as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    { BytecodeOperandNamesOperandCheckSpecialClassRanges::OnNoMatch as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacter => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckCharacter as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckCharacter as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckCharacter,
                    { BytecodeOperandNamesOperandCheckCharacter::OnEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacter => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotCharacter as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotCharacter as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotCharacter,
                    { BytecodeOperandNamesOperandCheckNotCharacter::OnNotEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterAfterAnd => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckCharacterAfterAnd as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckCharacterAfterAnd as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::OnEqual as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterAnd => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotCharacterAfterAnd as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckNotCharacterAfterAnd as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::OnNotEqual as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterMinusAnd => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotCharacterAfterMinusAnd as u8 },
                    BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterInRange => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckCharacterInRange as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckCharacterInRange as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Char as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckCharacterInRange,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::OnInRange as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterNotInRange => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckCharacterNotInRange as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::CheckCharacterNotInRange as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::Char as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::OnNotInRange as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterLT => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckCharacterLT as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckCharacterLT as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckCharacterLT,
                    { BytecodeOperandNamesOperandCheckCharacterLT::OnLess as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterGT => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckCharacterGT as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckCharacterGT as u8 },
                        { BytecodeOperandType::Char as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckCharacterGT,
                    { BytecodeOperandNamesOperandCheckCharacterGT::OnGreater as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterLT => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::IfRegisterLT as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::IfRegisterLT as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Int32 as u8 },
                    >,
                    BytecodeOperandNamesOperandIfRegisterLT,
                    { BytecodeOperandNamesOperandIfRegisterLT::OnLessThan as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterGE => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::IfRegisterGE as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::IfRegisterGE as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::Int32 as u8 },
                    >,
                    BytecodeOperandNamesOperandIfRegisterGE,
                    { BytecodeOperandNamesOperandIfRegisterGE::OnGreaterOrEqual as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterEqPos => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::IfRegisterEqPos as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::IfRegisterEqPos as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandIfRegisterEqPos,
                    { BytecodeOperandNamesOperandIfRegisterEqPos::OnEq as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckAtStart => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckAtStart as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckAtStart as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckAtStart,
                    { BytecodeOperandNamesOperandCheckAtStart::OnAtStart as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotAtStart => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotAtStart as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotAtStart as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotAtStart,
                    { BytecodeOperandNamesOperandCheckNotAtStart::OnNotAtStart as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckFixedLengthLoop => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckFixedLengthLoop as u8 },
                    BytecodeOperandsBase1<
                        { Bytecode::CheckFixedLengthLoop as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SetCurrentPositionFromEnd => {}
            Bytecode::Backtrack => {}
            Bytecode::LoadCurrentCharacterUnchecked => {}
            Bytecode::CheckBitInTable => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckBitInTable as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckBitInTable as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckBitInTable,
                    { BytecodeOperandNamesOperandCheckBitInTable::OnBitSet as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentChars => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::Load2CurrentChars as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::Load2CurrentChars as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::BoundsCheckOffset as u8 },
                    >,
                    BytecodeOperandNamesOperandLoad2CurrentChars,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::OnFailure as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentCharsUnchecked => {}
            Bytecode::Load4CurrentChars => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::Load4CurrentChars as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::Load4CurrentChars as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::BoundsCheckOffset as u8 },
                    >,
                    BytecodeOperandNamesOperandLoad4CurrentChars,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::OnFailure as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load4CurrentCharsUnchecked => {}
            Bytecode::Check4Chars => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::Check4Chars as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::Check4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheck4Chars,
                    { BytecodeOperandNamesOperandCheck4Chars::OnEqual as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNot4Chars => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNot4Chars as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNot4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNot4Chars,
                    { BytecodeOperandNamesOperandCheckNot4Chars::OnNotEqual as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheck4Chars => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::AndCheck4Chars as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::AndCheck4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    BytecodeOperandNamesOperandAndCheck4Chars,
                    { BytecodeOperandNamesOperandAndCheck4Chars::OnEqual as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheckNot4Chars => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::AndCheckNot4Chars as u8 },
                    BytecodeOperandsBaseJumpTarget<
                        { Bytecode::AndCheckNot4Chars as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    BytecodeOperandNamesOperandAndCheckNot4Chars,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::OnNotEqual as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AdvanceCpAndGoto => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::AdvanceCpAndGoto as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::AdvanceCpAndGoto as u8 },
                        { BytecodeOperandType::Offset as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandAdvanceCpAndGoto,
                    { BytecodeOperandNamesOperandAdvanceCpAndGoto::OnGoto as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRef => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotBackRef as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRef as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotBackRef,
                    { BytecodeOperandNamesOperandCheckNotBackRef::OnNotEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCase => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotBackRefNoCase as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCase as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCase::OnNotEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicode => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::OnNotEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefBackward => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotBackRefBackward as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefBackward as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefBackward::OnNotEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseBackward => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::OnNotEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicodeBackward => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                    BytecodeOperandsBase<
                        { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                        { BytecodeOperandType::Register as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::OnNotEqual as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::SkipUntilBitInTable => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    BytecodeOperandsBase_2<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilBitInTable,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::OnMatch as i32 },
                    28,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::OnNoMatch as i32 },
                    32,
                >(f);
            }
            Bytecode::SkipUntilCharAnd => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::SkipUntilCharAnd as u8 },
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilCharAnd as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilCharAnd,
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::OnMatch as i32 },
                    16,
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::OnNoMatch as i32 },
                    20,
                >(f);
            }
            Bytecode::SkipUntilChar => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::SkipUntilChar as u8 },
                    BytecodeOperandsBase_2<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                    BytecodeOperandNamesOperandSkipUntilChar,
                    { BytecodeOperandNamesOperandSkipUntilChar::OnMatch as i32 },
                    12,
                    { BytecodeOperandNamesOperandSkipUntilChar::OnNoMatch as i32 },
                    16,
                >(f);
            }
            Bytecode::SkipUntilCharOrChar => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::SkipUntilCharOrChar as u8 },
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilCharOrChar as u8 },
                        { BytecodeOperandType::Char as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilCharOrChar,
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnMatch as i32 },
                    16,
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::OnNoMatch as i32 },
                    20,
                >(f);
            }
            Bytecode::SkipUntilGtOrNotBitInTable => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnMatch as i32 },
                    28,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnNoMatch as i32 },
                    32,
                >(f);
            }
            Bytecode::SkipUntilOneOfMasked => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::SkipUntilOneOfMasked as u8 },
                    BytecodeOperandsBaseUint32,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SkipUntilOneOfMasked3 => {
                CodeGeneratorPreVisitBytecodesClosure::call::<
                    { Bytecode::SkipUntilOneOfMasked3 as u8 },
                    BytecodeOperandsBaseBitTable,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
        }
    }

    pub unsafe fn dispatch_on_bytecode_visit_bytecodes_closure(bytecode: Bytecode, f: *mut VisitBytecodesClosure) {
        match bytecode {
            Bytecode::Break => {
                VisitBytecodesClosure::call::<{ Bytecode::Break as u8 }>(f);
            }
            Bytecode::PushCurrentPosition => {
                VisitBytecodesClosure::call::<{ Bytecode::PushCurrentPosition as u8 }>(f);
            }
            Bytecode::PushBacktrack => {
                VisitBytecodesClosure::call::<{ Bytecode::PushBacktrack as u8 }>(f);
            }
            Bytecode::WriteCurrentPositionToRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::WriteCurrentPositionToRegister as u8 }>(f);
            }
            Bytecode::ReadCurrentPositionFromRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::ReadCurrentPositionFromRegister as u8 }>(f);
            }
            Bytecode::WriteStackPointerToRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::WriteStackPointerToRegister as u8 }>(f);
            }
            Bytecode::ReadStackPointerFromRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::ReadStackPointerFromRegister as u8 }>(f);
            }
            Bytecode::SetRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::SetRegister as u8 }>(f);
            }
            Bytecode::ClearRegisters => {
                VisitBytecodesClosure::call::<{ Bytecode::ClearRegisters as u8 }>(f);
            }
            Bytecode::AdvanceRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::AdvanceRegister as u8 }>(f);
            }
            Bytecode::PopCurrentPosition => {
                VisitBytecodesClosure::call::<{ Bytecode::PopCurrentPosition as u8 }>(f);
            }
            Bytecode::PushRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::PushRegister as u8 }>(f);
            }
            Bytecode::PopRegister => {
                VisitBytecodesClosure::call::<{ Bytecode::PopRegister as u8 }>(f);
            }
            Bytecode::Fail => {
                VisitBytecodesClosure::call::<{ Bytecode::Fail as u8 }>(f);
            }
            Bytecode::Succeed => {
                VisitBytecodesClosure::call::<{ Bytecode::Succeed as u8 }>(f);
            }
            Bytecode::AdvanceCurrentPosition => {
                VisitBytecodesClosure::call::<{ Bytecode::AdvanceCurrentPosition as u8 }>(f);
            }
            Bytecode::GoTo => {
                VisitBytecodesClosure::call::<{ Bytecode::GoTo as u8 }>(f);
            }
            Bytecode::LoadCurrentCharacter => {
                VisitBytecodesClosure::call::<{ Bytecode::LoadCurrentCharacter as u8 }>(f);
            }
            Bytecode::CheckPosition => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckPosition as u8 }>(f);
            }
            Bytecode::CheckSpecialClassRanges => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckSpecialClassRanges as u8 }>(f);
            }
            Bytecode::CheckCharacter => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckCharacter as u8 }>(f);
            }
            Bytecode::CheckNotCharacter => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotCharacter as u8 }>(f);
            }
            Bytecode::CheckCharacterAfterAnd => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckCharacterAfterAnd as u8 }>(f);
            }
            Bytecode::CheckNotCharacterAfterAnd => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>(f);
            }
            Bytecode::CheckNotCharacterAfterMinusAnd => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>(f);
            }
            Bytecode::CheckCharacterInRange => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckCharacterInRange as u8 }>(f);
            }
            Bytecode::CheckCharacterNotInRange => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckCharacterNotInRange as u8 }>(f);
            }
            Bytecode::CheckCharacterLT => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckCharacterLT as u8 }>(f);
            }
            Bytecode::CheckCharacterGT => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckCharacterGT as u8 }>(f);
            }
            Bytecode::IfRegisterLT => {
                VisitBytecodesClosure::call::<{ Bytecode::IfRegisterLT as u8 }>(f);
            }
            Bytecode::IfRegisterGE => {
                VisitBytecodesClosure::call::<{ Bytecode::IfRegisterGE as u8 }>(f);
            }
            Bytecode::IfRegisterEqPos => {
                VisitBytecodesClosure::call::<{ Bytecode::IfRegisterEqPos as u8 }>(f);
            }
            Bytecode::CheckAtStart => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckAtStart as u8 }>(f);
            }
            Bytecode::CheckNotAtStart => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotAtStart as u8 }>(f);
            }
            Bytecode::CheckFixedLengthLoop => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckFixedLengthLoop as u8 }>(f);
            }
            Bytecode::SetCurrentPositionFromEnd => {
                VisitBytecodesClosure::call::<{ Bytecode::SetCurrentPositionFromEnd as u8 }>(f);
            }
            Bytecode::Backtrack => {
                VisitBytecodesClosure::call::<{ Bytecode::Backtrack as u8 }>(f);
            }
            Bytecode::LoadCurrentCharacterUnchecked => {
                VisitBytecodesClosure::call::<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }>(f);
            }
            Bytecode::CheckBitInTable => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckBitInTable as u8 }>(f);
            }
            Bytecode::Load2CurrentChars => {
                VisitBytecodesClosure::call::<{ Bytecode::Load2CurrentChars as u8 }>(f);
            }
            Bytecode::Load2CurrentCharsUnchecked => {
                VisitBytecodesClosure::call::<{ Bytecode::Load2CurrentCharsUnchecked as u8 }>(f);
            }
            Bytecode::Load4CurrentChars => {
                VisitBytecodesClosure::call::<{ Bytecode::Load4CurrentChars as u8 }>(f);
            }
            Bytecode::Load4CurrentCharsUnchecked => {
                VisitBytecodesClosure::call::<{ Bytecode::Load4CurrentCharsUnchecked as u8 }>(f);
            }
            Bytecode::Check4Chars => {
                VisitBytecodesClosure::call::<{ Bytecode::Check4Chars as u8 }>(f);
            }
            Bytecode::CheckNot4Chars => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNot4Chars as u8 }>(f);
            }
            Bytecode::AndCheck4Chars => {
                VisitBytecodesClosure::call::<{ Bytecode::AndCheck4Chars as u8 }>(f);
            }
            Bytecode::AndCheckNot4Chars => {
                VisitBytecodesClosure::call::<{ Bytecode::AndCheckNot4Chars as u8 }>(f);
            }
            Bytecode::AdvanceCpAndGoto => {
                VisitBytecodesClosure::call::<{ Bytecode::AdvanceCpAndGoto as u8 }>(f);
            }
            Bytecode::CheckNotBackRef => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotBackRef as u8 }>(f);
            }
            Bytecode::CheckNotBackRefNoCase => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotBackRefNoCase as u8 }>(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicode => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>(f);
            }
            Bytecode::CheckNotBackRefBackward => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotBackRefBackward as u8 }>(f);
            }
            Bytecode::CheckNotBackRefNoCaseBackward => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicodeBackward => {
                VisitBytecodesClosure::call::<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>(f);
            }
            Bytecode::SkipUntilBitInTable => {
                VisitBytecodesClosure::call::<{ Bytecode::SkipUntilBitInTable as u8 }>(f);
            }
            Bytecode::SkipUntilCharAnd => {
                VisitBytecodesClosure::call::<{ Bytecode::SkipUntilCharAnd as u8 }>(f);
            }
            Bytecode::SkipUntilChar => {
                VisitBytecodesClosure::call::<{ Bytecode::SkipUntilChar as u8 }>(f);
            }
            Bytecode::SkipUntilCharOrChar => {
                VisitBytecodesClosure::call::<{ Bytecode::SkipUntilCharOrChar as u8 }>(f);
            }
            Bytecode::SkipUntilGtOrNotBitInTable => {
                VisitBytecodesClosure::call::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>(f);
            }
            Bytecode::SkipUntilOneOfMasked => {
                VisitBytecodesClosure::call::<{ Bytecode::SkipUntilOneOfMasked as u8 }>(f);
            }
            Bytecode::SkipUntilOneOfMasked3 => {
                VisitBytecodesClosure::call::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>(f);
            }
        }
    }

    #[inline]
    pub unsafe fn name(bytecode: Bytecode) -> *const i8 { Self::name_u8(Self::to_byte(bytecode)) }

    #[inline]
    pub unsafe fn name_u8(bytecode: u8) -> *const i8 {
        *(BYTECODE_NAMES.p() as *const *const i8).offset(bytecode as isize)
    }

    #[inline]
    pub unsafe fn size(bytecode: Bytecode) -> u8 { Self::size_u8(Self::to_byte(bytecode)) }

    // The interpreter asks this of bytecodes that it knows. By an index Rattle takes the number out of the table then, by a pointer that the bytecode is added to it doesn't.
    #[inline(always)]
    pub unsafe fn size_u8(bytecode: u8) -> u8 { (*BYTECODE_SIZES.p())[bytecode as usize] }

    #[inline]
    pub unsafe fn size_bytecode_operand_type(type_: BytecodeOperandType) -> u8 {
        *(OPERAND_TYPE_SIZES.p() as *const u8).offset(type_ as isize)
    }
}

pub unsafe fn print_stack_check_flag(os: *mut ostream, val: StackCheckFlag) -> *mut ostream {
    match val {
        StackCheckFlag::NoStackLimitCheck => print_str(os, c"NoCheck".as_ptr()),
        StackCheckFlag::CheckStackLimit => print_str(os, c"Check".as_ptr()),
    }
}

pub unsafe fn print_standard_character_set(os: *mut ostream, val: StandardCharacterSet) -> *mut ostream {
    match val {
        standard_character_set::WHITESPACE => return print_str(os, c"Whitespace".as_ptr()),
        standard_character_set::NOT_WHITESPACE => return print_str(os, c"NotWhitespace".as_ptr()),
        standard_character_set::DIGIT => return print_str(os, c"Digit".as_ptr()),
        standard_character_set::NOT_DIGIT => return print_str(os, c"NotDigit".as_ptr()),
        standard_character_set::LINE_TERMINATOR => return print_str(os, c"LineTerminator".as_ptr()),
        standard_character_set::NOT_LINE_TERMINATOR => return print_str(os, c"NotLineTerminator".as_ptr()),
        standard_character_set::WORD => return print_str(os, c"Word".as_ptr()),
        standard_character_set::NOT_WORD => return print_str(os, c"NotWord".as_ptr()),
        standard_character_set::EVERYTHING => return print_str(os, c"Everything".as_ptr()),
        _ => {}
    }
    unreachable!()
}

pub unsafe fn regexp_bytecode_disassemble_single(code_base: *const u8, mut pc: *const u8) {
    rt::object!(os = StdoutStream::construct());
    let mut no_gc = DisallowGarbageCollection::new();
    let bytecode = Bytecodes::from_ptr(pc as *const rt::c_void);
    print_str(os as *mut ostream, Bytecodes::name(bytecode));
    Bytecodes::dispatch_on_bytecode_regexp_bytecode_disassemble_single_closure(
        bytecode,
        &mut RegExpBytecodeDisassembleSingleClosure_2 { os, pc: &raw mut pc, no_gc: &raw mut no_gc },
    );
    print_str(os as *mut ostream, c"\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingleClosure_2 {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RegExpBytecodeDisassembleSingleClosure_2 {
    #[inline]
    pub unsafe fn call<
        T: Copy,
        const BC: u8,
        U: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
        const N2_4: i32,
    >(
        this: *const Self,
    ) where
        T: ForEachOperand<RegExpBytecodeDisassembleSingleClosure<BC>, U, N, M, K, L, 0, 0, N2, N2_2, (), N2_3, N2_4>,
    {
        <T as ForEachOperand<
            RegExpBytecodeDisassembleSingleClosure<BC>,
            U,
            N,
            M,
            K,
            L,
            0,
            0,
            N2,
            N2_2,
            (),
            N2_3,
            N2_4,
        >>::for_each_operand(&mut RegExpBytecodeDisassembleSingleClosure::<BC> {
            os: (*this).os,
            pc: (*this).pc,
            no_gc: (*this).no_gc,
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingleClosure<const BC: u8> {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCpAndGoto as u8 }> {
    #[inline]
    pub unsafe fn call_advance_cp_and_goto_by(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::AdvanceCpAndGoto as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandAdvanceCpAndGoto, BytecodeOperandNamesAdvanceCpAndGoto>(
                    BytecodeOperandNamesOperandAdvanceCpAndGoto::By,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::AdvanceCpAndGoto as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_advance_cp_and_goto_on_goto(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::AdvanceCpAndGoto as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandAdvanceCpAndGoto, BytecodeOperandNamesAdvanceCpAndGoto>(
                    BytecodeOperandNamesOperandAdvanceCpAndGoto::OnGoto,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::AdvanceCpAndGoto as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCurrentPosition as u8 }> {
    #[inline]
    pub unsafe fn call_advance_current_position(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::AdvanceCurrentPosition as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<BytecodeOperandNamesOperandAdvanceCurrentPosition, BytecodeOperandNamesAdvanceCurrentPosition>(
                    BytecodeOperandNamesOperandAdvanceCurrentPosition::By,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::AdvanceCurrentPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceRegister as u8 }> {
    #[inline]
    pub unsafe fn call_advance_register_by(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::AdvanceRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<BytecodeOperandNamesOperandAdvanceRegister, BytecodeOperandNamesAdvanceRegister>(
                    BytecodeOperandNamesOperandAdvanceRegister::By,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::AdvanceRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_advance_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::AdvanceRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<BytecodeOperandNamesOperandAdvanceRegister, BytecodeOperandNamesAdvanceRegister>(
                    BytecodeOperandNamesOperandAdvanceRegister::RegisterIndex,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::AdvanceRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheck4Chars as u8 }> {
    #[inline]
    pub unsafe fn call_15<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::AndCheck4Chars as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                >::name::<BytecodeOperandNamesOperandAndCheck4Chars, BytecodeOperandNamesAndCheck4Chars>(
                    BytecodeOperandNamesOperandAndCheck4Chars::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::AndCheck4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::Uint32 as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheckNot4Chars as u8 }> {
    #[inline]
    pub unsafe fn call_16<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::AndCheckNot4Chars as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                >::name::<BytecodeOperandNamesOperandAndCheckNot4Chars, BytecodeOperandNamesAndCheckNot4Chars>(
                    BytecodeOperandNamesOperandAndCheckNot4Chars::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::AndCheckNot4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::Uint32 as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Backtrack as u8 }> {
    #[inline]
    pub unsafe fn call_backtrack(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>::name::<
                    BytecodeOperandNamesOperandBacktrack,
                    BytecodeOperandNamesBacktrack,
                >(BytecodeOperandNamesOperandBacktrack::ReturnCode),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>::get::<
            i16,
            2,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Check4Chars as u8 }> {
    #[inline]
    pub unsafe fn call_17<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::Check4Chars as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheck4Chars, BytecodeOperandNamesCheck4Chars>(
                    BytecodeOperandNamesOperandCheck4Chars::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::Check4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckAtStart as u8 }> {
    #[inline]
    pub unsafe fn call_check_at_start_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckAtStart as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckAtStart, BytecodeOperandNamesCheckAtStart>(
                    BytecodeOperandNamesOperandCheckAtStart::CpOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_at_start_on_at_start(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckAtStart as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckAtStart, BytecodeOperandNamesCheckAtStart>(
                    BytecodeOperandNamesOperandCheckAtStart::OnAtStart,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckBitInTable as u8 }> {
    #[inline]
    pub unsafe fn call_check_bit_in_table_on_bit_set(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckBitInTable as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesCheckBitInTable>(
                    BytecodeOperandNamesOperandCheckBitInTable::OnBitSet,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckBitInTable as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_bit_in_table_table(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckBitInTable as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesCheckBitInTable>(
                    BytecodeOperandNamesOperandCheckBitInTable::Table,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckBitInTable as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacter as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckCharacter as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacter, BytecodeOperandNamesCheckCharacter>(
                    BytecodeOperandNamesOperandCheckCharacter::Character,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_on_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckCharacter as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacter, BytecodeOperandNamesCheckCharacter>(
                    BytecodeOperandNamesOperandCheckCharacter::OnEqual,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_after_and(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckCharacterAfterAnd as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterAfterAnd, BytecodeOperandNamesCheckCharacterAfterAnd>(
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd::Character,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_6<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckCharacterAfterAnd as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterAfterAnd, BytecodeOperandNamesCheckCharacterAfterAnd>(
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterGT as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_gt_limit(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckCharacterGT as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterGT, BytecodeOperandNamesCheckCharacterGT>(
                    BytecodeOperandNamesOperandCheckCharacterGT::Limit,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckCharacterGT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_gt_on_greater(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckCharacterGT as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterGT, BytecodeOperandNamesCheckCharacterGT>(
                    BytecodeOperandNamesOperandCheckCharacterGT::OnGreater,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckCharacterGT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }> {
    #[inline]
    pub unsafe fn call_7<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckCharacterInRange as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Char as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterInRange, BytecodeOperandNamesCheckCharacterInRange>(
                    BytecodeOperandNamesOperandCheckCharacterInRange::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckCharacterInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_in_range(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckCharacterInRange as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Char as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterInRange, BytecodeOperandNamesCheckCharacterInRange>(
                    BytecodeOperandNamesOperandCheckCharacterInRange::OnInRange,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckCharacterInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterLT as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_lt_limit(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckCharacterLT as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterLT, BytecodeOperandNamesCheckCharacterLT>(
                    BytecodeOperandNamesOperandCheckCharacterLT::Limit,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckCharacterLT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_lt_on_less(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckCharacterLT as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckCharacterLT, BytecodeOperandNamesCheckCharacterLT>(
                    BytecodeOperandNamesOperandCheckCharacterLT::OnLess,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckCharacterLT as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }> {
    #[inline]
    pub unsafe fn call_8<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckCharacterNotInRange as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Char as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    BytecodeOperandNamesCheckCharacterNotInRange,
                >(BytecodeOperandNamesOperandCheckCharacterNotInRange::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckCharacterNotInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_not_in_range(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckCharacterNotInRange as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Char as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    BytecodeOperandNamesCheckCharacterNotInRange,
                >(BytecodeOperandNamesOperandCheckCharacterNotInRange::OnNotInRange),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckCharacterNotInRange as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckFixedLengthLoop as u8 }> {
    #[inline]
    pub unsafe fn call_check_fixed_length_loop(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::CheckFixedLengthLoop as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckFixedLengthLoop, BytecodeOperandNamesCheckFixedLengthLoop>(
                    BytecodeOperandNamesOperandCheckFixedLengthLoop::OnTosEqualsCurrentPosition,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::CheckFixedLengthLoop as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNot4Chars as u8 }> {
    #[inline]
    pub unsafe fn call_18<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNot4Chars as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNot4Chars, BytecodeOperandNamesCheckNot4Chars>(
                    BytecodeOperandNamesOperandCheckNot4Chars::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNot4Chars as u8 },
            { BytecodeOperandType::Uint32 as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotAtStart as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_at_start_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotAtStart as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotAtStart, BytecodeOperandNamesCheckNotAtStart>(
                    BytecodeOperandNamesOperandCheckNotAtStart::CpOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_at_start_on_not_at_start(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotAtStart as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotAtStart, BytecodeOperandNamesCheckNotAtStart>(
                    BytecodeOperandNamesOperandCheckNotAtStart::OnNotAtStart,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotAtStart as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRef as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRef as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotBackRef, BytecodeOperandNamesCheckNotBackRef>(
                    BytecodeOperandNamesOperandCheckNotBackRef::OnNotEqual,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRef as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRef as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotBackRef, BytecodeOperandNamesCheckNotBackRef>(
                    BytecodeOperandNamesOperandCheckNotBackRef::StartReg,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRef as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefBackward as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_backward_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    BytecodeOperandNamesCheckNotBackRefBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefBackward::OnNotEqual),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_backward_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    BytecodeOperandNamesCheckNotBackRefBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefBackward::StartReg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCase as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotBackRefNoCase, BytecodeOperandNamesCheckNotBackRefNoCase>(
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase::OnNotEqual,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCase as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCase as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotBackRefNoCase, BytecodeOperandNamesCheckNotBackRefNoCase>(
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase::StartReg,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCase as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_backward_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::OnNotEqual),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_backward_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::StartReg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicode,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::OnNotEqual),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicode,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::StartReg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_backward_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::OnNotEqual),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_backward_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::StartReg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacter as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_character_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotCharacter as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotCharacter, BytecodeOperandNamesCheckNotCharacter>(
                    BytecodeOperandNamesOperandCheckNotCharacter::Character,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_not_character_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckNotCharacter as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckNotCharacter, BytecodeOperandNamesCheckNotCharacter>(
                    BytecodeOperandNamesOperandCheckNotCharacter::OnNotEqual,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckNotCharacter as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_character_after_and(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckNotCharacterAfterAnd as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    BytecodeOperandNamesCheckNotCharacterAfterAnd,
                >(BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckNotCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_9<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::CheckNotCharacterAfterAnd as u8 },
                    { BytecodeOperandType::Char as u8 },
                    { BytecodeOperandType::Uint32 as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    BytecodeOperandNamesCheckNotCharacterAfterAnd,
                >(BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::CheckNotCharacterAfterAnd as u8 },
            { BytecodeOperandType::Char as u8 },
            { BytecodeOperandType::Uint32 as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }> {
    #[inline]
    pub unsafe fn call_4<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::name(
                    BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_not_character_after_minus_and(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::name(
                    BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::OnNotEqual,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCharCheckNotCharacterAfterMinusAnd::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckPosition as u8 }> {
    #[inline]
    pub unsafe fn call_check_position_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckPosition as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckPosition, BytecodeOperandNamesCheckPosition>(
                    BytecodeOperandNamesOperandCheckPosition::CpOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_position_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckPosition as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckPosition, BytecodeOperandNamesCheckPosition>(
                    BytecodeOperandNamesOperandCheckPosition::OnFailure,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckSpecialClassRanges as u8 }> {
    #[inline]
    pub unsafe fn call_check_special_class_ranges_character_set(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckSpecialClassRanges as u8 },
                    { BytecodeOperandType::StandardCharacterSet as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    BytecodeOperandNamesCheckSpecialClassRanges,
                >(BytecodeOperandNamesOperandCheckSpecialClassRanges::CharacterSet),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckSpecialClassRanges as u8 },
            { BytecodeOperandType::StandardCharacterSet as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<StandardCharacterSet, 1>(*(*this).pc, *(*this).no_gc);
        print_standard_character_set((*this).os as *mut ostream, val);
    }

    #[inline]
    pub unsafe fn call_check_special_class_ranges_on_no_match(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::CheckSpecialClassRanges as u8 },
                    { BytecodeOperandType::StandardCharacterSet as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    BytecodeOperandNamesCheckSpecialClassRanges,
                >(BytecodeOperandNamesOperandCheckSpecialClassRanges::OnNoMatch),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::CheckSpecialClassRanges as u8 },
            { BytecodeOperandType::StandardCharacterSet as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ClearRegisters as u8 }> {
    #[inline]
    pub unsafe fn call_19<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::ClearRegisters as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Register as u8 },
                >::name::<BytecodeOperandNamesOperandClearRegisters, BytecodeOperandNamesClearRegisters>(
                    BytecodeOperandNamesOperandClearRegisters::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::ClearRegisters as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::GoTo as u8 }> {
    #[inline]
    pub unsafe fn call_go_to(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::name::<
                    BytecodeOperandNamesOperandGoTo,
                    BytecodeOperandNamesGoTo,
                >(BytecodeOperandNamesOperandGoTo::Label),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::get::<
            u32,
            4,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterEqPos as u8 }> {
    #[inline]
    pub unsafe fn call_if_register_eq_pos_on_eq(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::IfRegisterEqPos as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterEqPos, BytecodeOperandNamesIfRegisterEqPos>(
                    BytecodeOperandNamesOperandIfRegisterEqPos::OnEq,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::IfRegisterEqPos as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_eq_pos_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::IfRegisterEqPos as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterEqPos, BytecodeOperandNamesIfRegisterEqPos>(
                    BytecodeOperandNamesOperandIfRegisterEqPos::RegisterIndex,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::IfRegisterEqPos as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }> {
    #[inline]
    pub unsafe fn call_if_register_ge_comparand(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::IfRegisterGE as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterGE, BytecodeOperandNamesIfRegisterGE>(
                    BytecodeOperandNamesOperandIfRegisterGE::Comparand,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::IfRegisterGE as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_ge_on_greater_or_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::IfRegisterGE as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterGE, BytecodeOperandNamesIfRegisterGE>(
                    BytecodeOperandNamesOperandIfRegisterGE::OnGreaterOrEqual,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::IfRegisterGE as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_ge_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::IfRegisterGE as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterGE, BytecodeOperandNamesIfRegisterGE>(
                    BytecodeOperandNamesOperandIfRegisterGE::RegisterIndex,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::IfRegisterGE as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }> {
    #[inline]
    pub unsafe fn call_if_register_lt_comparand(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::IfRegisterLT as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterLT, BytecodeOperandNamesIfRegisterLT>(
                    BytecodeOperandNamesOperandIfRegisterLT::Comparand,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::IfRegisterLT as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_lt_on_less_than(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::IfRegisterLT as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterLT, BytecodeOperandNamesIfRegisterLT>(
                    BytecodeOperandNamesOperandIfRegisterLT::OnLessThan,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::IfRegisterLT as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_lt_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::IfRegisterLT as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandIfRegisterLT, BytecodeOperandNamesIfRegisterLT>(
                    BytecodeOperandNamesOperandIfRegisterLT::RegisterIndex,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::IfRegisterLT as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }> {
    #[inline]
    pub unsafe fn call_load2_current_chars_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::Load2CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoad2CurrentChars, BytecodeOperandNamesLoad2CurrentChars>(
                    BytecodeOperandNamesOperandLoad2CurrentChars::BoundsCheckOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::Load2CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load2_current_chars_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::Load2CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoad2CurrentChars, BytecodeOperandNamesLoad2CurrentChars>(
                    BytecodeOperandNamesOperandLoad2CurrentChars::CpOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::Load2CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load2_current_chars_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::Load2CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoad2CurrentChars, BytecodeOperandNamesLoad2CurrentChars>(
                    BytecodeOperandNamesOperandLoad2CurrentChars::OnFailure,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::Load2CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentCharsUnchecked as u8 }> {
    #[inline]
    pub unsafe fn call_load2_current_chars_unchecked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::Load2CurrentCharsUnchecked as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
                    BytecodeOperandNamesLoad2CurrentCharsUnchecked,
                >(BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::CpOffset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::Load2CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }> {
    #[inline]
    pub unsafe fn call_load4_current_chars_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::Load4CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoad4CurrentChars, BytecodeOperandNamesLoad4CurrentChars>(
                    BytecodeOperandNamesOperandLoad4CurrentChars::BoundsCheckOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::Load4CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load4_current_chars_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::Load4CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoad4CurrentChars, BytecodeOperandNamesLoad4CurrentChars>(
                    BytecodeOperandNamesOperandLoad4CurrentChars::CpOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::Load4CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load4_current_chars_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::Load4CurrentChars as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoad4CurrentChars, BytecodeOperandNamesLoad4CurrentChars>(
                    BytecodeOperandNamesOperandLoad4CurrentChars::OnFailure,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::Load4CurrentChars as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentCharsUnchecked as u8 }> {
    #[inline]
    pub unsafe fn call_load4_current_chars_unchecked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::Load4CurrentCharsUnchecked as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
                    BytecodeOperandNamesLoad4CurrentCharsUnchecked,
                >(BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::CpOffset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::Load4CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }> {
    #[inline]
    pub unsafe fn call_load_current_character_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::LoadCurrentCharacter as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoadCurrentCharacter, BytecodeOperandNamesLoadCurrentCharacter>(
                    BytecodeOperandNamesOperandLoadCurrentCharacter::BoundsCheckOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::LoadCurrentCharacter as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load_current_character_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::LoadCurrentCharacter as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoadCurrentCharacter, BytecodeOperandNamesLoadCurrentCharacter>(
                    BytecodeOperandNamesOperandLoadCurrentCharacter::CpOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::LoadCurrentCharacter as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load_current_character_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseJumpTarget::<
                    { Bytecode::LoadCurrentCharacter as u8 },
                    { BytecodeOperandType::Offset as u8 },
                    { BytecodeOperandType::BoundsCheckOffset as u8 },
                >::name::<BytecodeOperandNamesOperandLoadCurrentCharacter, BytecodeOperandNamesLoadCurrentCharacter>(
                    BytecodeOperandNamesOperandLoadCurrentCharacter::OnFailure,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseJumpTarget::<
            { Bytecode::LoadCurrentCharacter as u8 },
            { BytecodeOperandType::Offset as u8 },
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }> {
    #[inline]
    pub unsafe fn call_load_current_character_unchecked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::LoadCurrentCharacterUnchecked as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
                    BytecodeOperandNamesLoadCurrentCharacterUnchecked,
                >(BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::CpOffset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::LoadCurrentCharacterUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PopRegister as u8 }> {
    #[inline]
    pub unsafe fn call_pop_register(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<{ Bytecode::PopRegister as u8 }, { BytecodeOperandType::Register as u8 }>::name::<
                    BytecodeOperandNamesOperandPopRegister,
                    BytecodeOperandNamesPopRegister,
                >(BytecodeOperandNamesOperandPopRegister::RegisterIndex),
            ),
            c": ".as_ptr(),
        );
        let val =
            BytecodeOperandsBase1::<{ Bytecode::PopRegister as u8 }, { BytecodeOperandType::Register as u8 }>::get::<
                u16,
                2,
            >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushBacktrack as u8 }> {
    #[inline]
    pub unsafe fn call_push_backtrack(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBase1::<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::name::<BytecodeOperandNamesOperandPushBacktrack, BytecodeOperandNamesPushBacktrack>(BytecodeOperandNamesOperandPushBacktrack::Label)), c": ".as_ptr());
        let val =
            BytecodeOperandsBase1::<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::get::<
                u32,
                4,
            >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushRegister as u8 }> {
    #[inline]
    pub unsafe fn call_push_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::PushRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::StackCheckFlag as u8 },
                >::name::<BytecodeOperandNamesOperandPushRegister, BytecodeOperandNamesPushRegister>(
                    BytecodeOperandNamesOperandPushRegister::RegisterIndex,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::PushRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::StackCheckFlag as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_push_register_stack_check(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::PushRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::StackCheckFlag as u8 },
                >::name::<BytecodeOperandNamesOperandPushRegister, BytecodeOperandNamesPushRegister>(
                    BytecodeOperandNamesOperandPushRegister::StackCheck,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::PushRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::StackCheckFlag as u8 },
        >::get::<StackCheckFlag, 4>(*(*this).pc, *(*this).no_gc);
        print_stack_check_flag((*this).os as *mut ostream, val);
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadCurrentPositionFromRegister as u8 }> {
    #[inline]
    pub unsafe fn call_read_current_position_from_register(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::ReadCurrentPositionFromRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                >::name::<
                    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
                    BytecodeOperandNamesReadCurrentPositionFromRegister,
                >(BytecodeOperandNamesOperandReadCurrentPositionFromRegister::RegisterIndex),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::ReadCurrentPositionFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadStackPointerFromRegister as u8 }> {
    #[inline]
    pub unsafe fn call_read_stack_pointer_from_register(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::ReadStackPointerFromRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                >::name::<
                    BytecodeOperandNamesOperandReadStackPointerFromRegister,
                    BytecodeOperandNamesReadStackPointerFromRegister,
                >(BytecodeOperandNamesOperandReadStackPointerFromRegister::RegisterIndex),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::ReadStackPointerFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetCurrentPositionFromEnd as u8 }> {
    #[inline]
    pub unsafe fn call_set_current_position_from_end(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::SetCurrentPositionFromEnd as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
                    BytecodeOperandNamesSetCurrentPositionFromEnd,
                >(BytecodeOperandNamesOperandSetCurrentPositionFromEnd::By),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::SetCurrentPositionFromEnd as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetRegister as u8 }> {
    #[inline]
    pub unsafe fn call_set_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::SetRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandSetRegister, BytecodeOperandNamesSetRegister>(
                    BytecodeOperandNamesOperandSetRegister::RegisterIndex,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::SetRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_set_register_value(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::SetRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Int32 as u8 },
                >::name::<BytecodeOperandNamesOperandSetRegister, BytecodeOperandNamesSetRegister>(
                    BytecodeOperandNamesOperandSetRegister::Value,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::SetRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Int32 as u8 },
        >::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }> {
    #[inline]
    pub unsafe fn call_20<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_21<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::from_raw(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_bit_in_table_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::BoundsCheckOffset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i32, 24>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_bit_in_table_table(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::Table,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }> {
    #[inline]
    pub unsafe fn call_22<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            i16,
            N,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_23<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            u32,
            N,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::BoundsCheckOffset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            i32,
            8,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::Character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            u16,
            6,
        >(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }> {
    #[inline]
    pub unsafe fn call_24<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::from_raw(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_5<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::from_raw(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_and_bounds_check_offset(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::BoundsCheckOffset)), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<i32, 12>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_and_character(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::Character)), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u16, 6>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }> {
    #[inline]
    pub unsafe fn call_25<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::from_raw(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_10<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::from_raw(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_11<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::from_raw(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_or_char(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::BoundsCheckOffset)), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<i32, 12>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> {
    #[inline]
    pub unsafe fn call_26<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_12<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_gt_or_not_bit_in_table_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::BoundsCheckOffset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i32, 24>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_gt_or_not_bit_in_table_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<u16, 6>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_skip_until_gt_or_not_bit_in_table_table(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Table),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }> {
    #[inline]
    pub unsafe fn call_3<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseBitTable::name(BytecodeOperandNamesOperandSkipUntilOneOfMasked3::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseBitTable::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_13<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseBitTable::name(BytecodeOperandNamesOperandSkipUntilOneOfMasked3::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseBitTable::get::<i32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseBitTable::name(BytecodeOperandNamesOperandSkipUntilOneOfMasked3::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseBitTable::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_one_of_masked3(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseBitTable::name(BytecodeOperandNamesOperandSkipUntilOneOfMasked3::Bc0Table),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseBitTable::get_bc0_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }> {
    #[inline]
    pub unsafe fn call_14<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseUint32::name(BytecodeOperandNamesOperandSkipUntilOneOfMasked::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseUint32::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseUint32::name(BytecodeOperandNamesOperandSkipUntilOneOfMasked::from_raw(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseUint32::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_one_of_masked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBaseUint32::name(BytecodeOperandNamesOperandSkipUntilOneOfMasked::MaxOffset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseUint32::get::<i32, 16>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }> {
    #[inline]
    pub unsafe fn call_write_current_position_to_register_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::WriteCurrentPositionToRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
                    BytecodeOperandNamesWriteCurrentPositionToRegister,
                >(BytecodeOperandNamesOperandWriteCurrentPositionToRegister::CpOffset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::WriteCurrentPositionToRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_write_current_position_to_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase::<
                    { Bytecode::WriteCurrentPositionToRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
                    BytecodeOperandNamesWriteCurrentPositionToRegister,
                >(BytecodeOperandNamesOperandWriteCurrentPositionToRegister::RegisterIndex),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase::<
            { Bytecode::WriteCurrentPositionToRegister as u8 },
            { BytecodeOperandType::Register as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteStackPointerToRegister as u8 }> {
    #[inline]
    pub unsafe fn call_write_stack_pointer_to_register(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase1::<
                    { Bytecode::WriteStackPointerToRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                >::name::<
                    BytecodeOperandNamesOperandWriteStackPointerToRegister,
                    BytecodeOperandNamesWriteStackPointerToRegister,
                >(BytecodeOperandNamesOperandWriteStackPointerToRegister::RegisterIndex),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase1::<
            { Bytecode::WriteStackPointerToRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

pub trait ForEachOperand<
    T,
    U,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: u8,
    const N2_2: u8,
    const N2_3: i32,
    const N2_4: i32,
    V,
    const N2_5: i32,
    const N2_6: i32,
>: Sized
{
    unsafe fn for_each_operand(f: *mut T);
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCpAndGoto as u8 }> as Call<{ BytecodeOperandNamesOperandAdvanceCpAndGoto::By as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceCpAndGoto as u8 }>::call_advance_cp_and_goto_by);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCpAndGoto as u8 }> as Call<{ BytecodeOperandNamesOperandAdvanceCpAndGoto::OnGoto as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceCpAndGoto as u8 }>::call_advance_cp_and_goto_on_goto);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCurrentPosition as u8 }> as Call_4<{ BytecodeOperandNamesOperandAdvanceCurrentPosition::By as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceCurrentPosition as u8 }>::call_advance_current_position);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceRegister as u8 }> as Call<{ BytecodeOperandNamesOperandAdvanceRegister::By as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceRegister as u8 }>::call_advance_register_by);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceRegister as u8 }> as Call<{ BytecodeOperandNamesOperandAdvanceRegister::RegisterIndex as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceRegister as u8 }>::call_advance_register_register_index);

impl<const OP: i32, const N: i32> Call_2<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheck4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AndCheck4Chars as u8 }>::call_15::<OP, N>(this)
    }
}

impl<const OP: i32, const N: i32> Call_2<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheckNot4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AndCheckNot4Chars as u8 }>::call_16::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Backtrack as u8 }> as Call_4<{ BytecodeOperandNamesOperandBacktrack::ReturnCode as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Backtrack as u8 }>::call_backtrack);

impl<const OP: i32, const N: i32> Call<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Check4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Check4Chars as u8 }>::call_17::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckAtStart as u8 }> as Call<{ BytecodeOperandNamesOperandCheckAtStart::CpOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckAtStart as u8 }>::call_check_at_start_cp_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckAtStart as u8 }> as Call<{ BytecodeOperandNamesOperandCheckAtStart::OnAtStart as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckAtStart as u8 }>::call_check_at_start_on_at_start);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckBitInTable as u8 }> as Call<{ BytecodeOperandNamesOperandCheckBitInTable::OnBitSet as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckBitInTable as u8 }>::call_check_bit_in_table_on_bit_set);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckBitInTable as u8 }> as Call<{ BytecodeOperandNamesOperandCheckBitInTable::Table as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckBitInTable as u8 }>::call_check_bit_in_table_table);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacter as u8 }> as Call<{ BytecodeOperandNamesOperandCheckCharacter::Character as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacter as u8 }>::call_check_character_character);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacter as u8 }> as Call<{ BytecodeOperandNamesOperandCheckCharacter::OnEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacter as u8 }>::call_check_character_on_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::Character as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterAfterAnd as u8 }>::call_check_character_after_and);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::Mask as i32 }, 0>: call(this: *const Self) = Self::call_6::<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::Mask as i32 }, 4>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::OnEqual as i32 }, 0>: call(this: *const Self) = Self::call_6::<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::OnEqual as i32 }, 8>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterGT as u8 }> as Call<{ BytecodeOperandNamesOperandCheckCharacterGT::Limit as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterGT as u8 }>::call_check_character_gt_limit);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterGT as u8 }> as Call<{ BytecodeOperandNamesOperandCheckCharacterGT::OnGreater as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterGT as u8 }>::call_check_character_gt_on_greater);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterInRange::From as i32 }, 0>: call(this: *const Self) = Self::call_7::<{ BytecodeOperandNamesOperandCheckCharacterInRange::From as i32 }, 2>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterInRange::To as i32 }, 0>: call(this: *const Self) = Self::call_7::<{ BytecodeOperandNamesOperandCheckCharacterInRange::To as i32 }, 4>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterInRange::OnInRange as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterInRange as u8 }>::call_check_character_in_range);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterLT as u8 }> as Call<{ BytecodeOperandNamesOperandCheckCharacterLT::Limit as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterLT as u8 }>::call_check_character_lt_limit);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterLT as u8 }> as Call<{ BytecodeOperandNamesOperandCheckCharacterLT::OnLess as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterLT as u8 }>::call_check_character_lt_on_less);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::From as i32 }, 0>: call(this: *const Self) = Self::call_8::<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::From as i32 }, 2>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::To as i32 }, 0>: call(this: *const Self) = Self::call_8::<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::To as i32 }, 4>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::OnNotInRange as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterNotInRange as u8 }>::call_check_character_not_in_range);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckFixedLengthLoop as u8 }> as Call_4<{ BytecodeOperandNamesOperandCheckFixedLengthLoop::OnTosEqualsCurrentPosition as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckFixedLengthLoop as u8 }>::call_check_fixed_length_loop);

impl<const OP: i32, const N: i32> Call<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNot4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNot4Chars as u8 }>::call_18::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotAtStart as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotAtStart::CpOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotAtStart as u8 }>::call_check_not_at_start_cp_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotAtStart as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotAtStart::OnNotAtStart as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotAtStart as u8 }>::call_check_not_at_start_on_not_at_start);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRef as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRef::OnNotEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRef as u8 }>::call_check_not_back_ref_on_not_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRef as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRef::StartReg as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRef as u8 }>::call_check_not_back_ref_start_reg);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefBackward as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefBackward::OnNotEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefBackward as u8 }>::call_check_not_back_ref_backward_on_not_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefBackward as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefBackward::StartReg as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefBackward as u8 }>::call_check_not_back_ref_backward_start_reg);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCase::OnNotEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCase as u8 }>::call_check_not_back_ref_no_case_on_not_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCase::StartReg as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCase as u8 }>::call_check_not_back_ref_no_case_start_reg);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::OnNotEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>::call_check_not_back_ref_no_case_backward_on_not_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::StartReg as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>::call_check_not_back_ref_no_case_backward_start_reg);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::OnNotEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>::call_check_not_back_ref_no_case_unicode_on_not_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::StartReg as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>::call_check_not_back_ref_no_case_unicode_start_reg);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::OnNotEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>::call_check_not_back_ref_no_case_unicode_backward_on_not_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::StartReg as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>::call_check_not_back_ref_no_case_unicode_backward_start_reg);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacter as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotCharacter::Character as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacter as u8 }>::call_check_not_character_character);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacter as u8 }> as Call<{ BytecodeOperandNamesOperandCheckNotCharacter::OnNotEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacter as u8 }>::call_check_not_character_on_not_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Character as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>::call_check_not_character_after_and);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Mask as i32 }, 0>: call(this: *const Self) = Self::call_9::<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::Mask as i32 }, 4>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }> as Call_2<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::OnNotEqual as i32 }, 0>: call(this: *const Self) = Self::call_9::<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::OnNotEqual as i32 }, 8>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckPosition as u8 }> as Call<{ BytecodeOperandNamesOperandCheckPosition::CpOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckPosition as u8 }>::call_check_position_cp_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckPosition as u8 }> as Call<{ BytecodeOperandNamesOperandCheckPosition::OnFailure as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckPosition as u8 }>::call_check_position_on_failure);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckSpecialClassRanges as u8 }> as Call<{ BytecodeOperandNamesOperandCheckSpecialClassRanges::CharacterSet as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckSpecialClassRanges as u8 }>::call_check_special_class_ranges_character_set);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckSpecialClassRanges as u8 }> as Call<{ BytecodeOperandNamesOperandCheckSpecialClassRanges::OnNoMatch as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckSpecialClassRanges as u8 }>::call_check_special_class_ranges_on_no_match);

impl<const OP: i32, const N: i32> Call<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ClearRegisters as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::ClearRegisters as u8 }>::call_19::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::GoTo as u8 }> as Call_4<{ BytecodeOperandNamesOperandGoTo::Label as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::GoTo as u8 }>::call_go_to);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterEqPos as u8 }> as Call<{ BytecodeOperandNamesOperandIfRegisterEqPos::OnEq as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterEqPos as u8 }>::call_if_register_eq_pos_on_eq);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterEqPos as u8 }> as Call<{ BytecodeOperandNamesOperandIfRegisterEqPos::RegisterIndex as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterEqPos as u8 }>::call_if_register_eq_pos_register_index);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }> as Call_2<{ BytecodeOperandNamesOperandIfRegisterGE::Comparand as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterGE as u8 }>::call_if_register_ge_comparand);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }> as Call_2<{ BytecodeOperandNamesOperandIfRegisterGE::OnGreaterOrEqual as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterGE as u8 }>::call_if_register_ge_on_greater_or_equal);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }> as Call_2<{ BytecodeOperandNamesOperandIfRegisterGE::RegisterIndex as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterGE as u8 }>::call_if_register_ge_register_index);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }> as Call_2<{ BytecodeOperandNamesOperandIfRegisterLT::Comparand as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterLT as u8 }>::call_if_register_lt_comparand);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }> as Call_2<{ BytecodeOperandNamesOperandIfRegisterLT::OnLessThan as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterLT as u8 }>::call_if_register_lt_on_less_than);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }> as Call_2<{ BytecodeOperandNamesOperandIfRegisterLT::RegisterIndex as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterLT as u8 }>::call_if_register_lt_register_index);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoad2CurrentChars::BoundsCheckOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentChars as u8 }>::call_load2_current_chars_bounds_check_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoad2CurrentChars::CpOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentChars as u8 }>::call_load2_current_chars_cp_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoad2CurrentChars::OnFailure as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentChars as u8 }>::call_load2_current_chars_on_failure);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentCharsUnchecked as u8 }> as Call_4<{ BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::CpOffset as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentCharsUnchecked as u8 }>::call_load2_current_chars_unchecked);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoad4CurrentChars::BoundsCheckOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentChars as u8 }>::call_load4_current_chars_bounds_check_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoad4CurrentChars::CpOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentChars as u8 }>::call_load4_current_chars_cp_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoad4CurrentChars::OnFailure as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentChars as u8 }>::call_load4_current_chars_on_failure);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentCharsUnchecked as u8 }> as Call_4<{ BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::CpOffset as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentCharsUnchecked as u8 }>::call_load4_current_chars_unchecked);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoadCurrentCharacter::BoundsCheckOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacter as u8 }>::call_load_current_character_bounds_check_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoadCurrentCharacter::CpOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacter as u8 }>::call_load_current_character_cp_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }> as Call_2<{ BytecodeOperandNamesOperandLoadCurrentCharacter::OnFailure as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacter as u8 }>::call_load_current_character_on_failure);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }> as Call_4<{ BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::CpOffset as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }>::call_load_current_character_unchecked);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PopRegister as u8 }> as Call_4<{ BytecodeOperandNamesOperandPopRegister::RegisterIndex as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PopRegister as u8 }>::call_pop_register);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushBacktrack as u8 }> as Call_4<{ BytecodeOperandNamesOperandPushBacktrack::Label as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PushBacktrack as u8 }>::call_push_backtrack);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushRegister as u8 }> as Call<{ BytecodeOperandNamesOperandPushRegister::RegisterIndex as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PushRegister as u8 }>::call_push_register_register_index);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushRegister as u8 }> as Call<{ BytecodeOperandNamesOperandPushRegister::StackCheck as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PushRegister as u8 }>::call_push_register_stack_check);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadCurrentPositionFromRegister as u8 }> as Call_4<{ BytecodeOperandNamesOperandReadCurrentPositionFromRegister::RegisterIndex as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::ReadCurrentPositionFromRegister as u8 }>::call_read_current_position_from_register);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadStackPointerFromRegister as u8 }> as Call_4<{ BytecodeOperandNamesOperandReadStackPointerFromRegister::RegisterIndex as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::ReadStackPointerFromRegister as u8 }>::call_read_stack_pointer_from_register);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetCurrentPositionFromEnd as u8 }> as Call_4<{ BytecodeOperandNamesOperandSetCurrentPositionFromEnd::By as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SetCurrentPositionFromEnd as u8 }>::call_set_current_position_from_end);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetRegister as u8 }> as Call<{ BytecodeOperandNamesOperandSetRegister::RegisterIndex as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SetRegister as u8 }>::call_set_register_register_index);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetRegister as u8 }> as Call<{ BytecodeOperandNamesOperandSetRegister::Value as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SetRegister as u8 }>::call_set_register_value);

impl<const OP: i32, const N: i32> Call_6<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call_20::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }> as Call_9<{ BytecodeOperandNamesOperandSkipUntilBitInTable::BoundsCheckOffset as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call_skip_until_bit_in_table_bounds_check_offset);

impl<const OP: i32, const N: i32> Call_7<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call_21::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }> as Call_10<{ BytecodeOperandNamesOperandSkipUntilBitInTable::Table as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call_skip_until_bit_in_table_table);

impl<const OP: i32, const N: i32> Call_6<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call_22::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }> as Call_9<{ BytecodeOperandNamesOperandSkipUntilChar::BoundsCheckOffset as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call_skip_until_char_bounds_check_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }> as Call_10<{ BytecodeOperandNamesOperandSkipUntilChar::Character as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call_skip_until_char_character);

impl<const OP: i32, const N: i32> Call_7<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call_23::<OP, N>(this)
    }
}

impl<const OP: i32, const N: i32> Call_5<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_24::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }> as Call_8<{ BytecodeOperandNamesOperandSkipUntilCharAnd::BoundsCheckOffset as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_skip_until_char_and_bounds_check_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::Character as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_skip_until_char_and_character);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::Mask as i32 }>: call(this: *const Self) = Self::call_5::<{ BytecodeOperandNamesOperandSkipUntilCharAnd::Mask as i32 }, 8>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::OnMatch as i32 }>: call(this: *const Self) = Self::call_5::<{ BytecodeOperandNamesOperandSkipUntilCharAnd::OnMatch as i32 }, 16>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::OnNoMatch as i32 }>: call(this: *const Self) = Self::call_5::<{ BytecodeOperandNamesOperandSkipUntilCharAnd::OnNoMatch as i32 }, 20>);

impl<const OP: i32, const N: i32> Call_5<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call_25::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }> as Call_8<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::BoundsCheckOffset as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call_skip_until_char_or_char);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::Char1 as i32 }>: call(this: *const Self) = Self::call_10::<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::Char1 as i32 }, 6>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::Char2 as i32 }>: call(this: *const Self) = Self::call_10::<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::Char2 as i32 }, 8>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::OnMatch as i32 }>: call(this: *const Self) = Self::call_11::<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::OnMatch as i32 }, 16>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::OnNoMatch as i32 }>: call(this: *const Self) = Self::call_11::<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::OnNoMatch as i32 }, 20>);

impl<const OP: i32, const N: i32> Call_5<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_26::<OP, N>(this)
    }
}

rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> as Call_8<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::BoundsCheckOffset as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_skip_until_gt_or_not_bit_in_table_bounds_check_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Character as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_skip_until_gt_or_not_bit_in_table_character);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnMatch as i32 }>: call(this: *const Self) = Self::call_12::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnMatch as i32 }, 28>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnNoMatch as i32 }>: call(this: *const Self) = Self::call_12::<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::OnNoMatch as i32 }, 32>);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> as Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::Table as i32 }>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_skip_until_gt_or_not_bit_in_table_table);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }> as Call<{ BytecodeOperandNamesOperandWriteCurrentPositionToRegister::CpOffset as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::WriteCurrentPositionToRegister as u8 }>::call_write_current_position_to_register_cp_offset);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }> as Call<{ BytecodeOperandNamesOperandWriteCurrentPositionToRegister::RegisterIndex as i32 }, 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::WriteCurrentPositionToRegister as u8 }>::call_write_current_position_to_register_register_index);
rt::forward!(RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteStackPointerToRegister as u8 }> as Call_4<{ BytecodeOperandNamesOperandWriteStackPointerToRegister::RegisterIndex as i32 }, (), 0>: call(this: *const Self) = RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::WriteStackPointerToRegister as u8 }>::call_write_stack_pointer_to_register);

pub unsafe fn regexp_bytecode_disassemble(code_base: *const u8, length: u32, pattern: *const i8) {
    print_f(c"[generated bytecode for regexp pattern: '%s']\n".as_ptr(), rt::va!(pattern));
    let mut offset: u32 = 0;
    // TODO(pthier): Consider using the BytecodeIterator.
    while offset < length {
        let pc = code_base.offset(offset as isize);
        print_f(c"%p  %4x  ".as_ptr(), rt::va!(pc, offset));
        regexp_bytecode_disassemble_single(code_base, pc);
        offset = offset.wrapping_add(Bytecodes::size(Bytecodes::from_ptr(pc as *const rt::c_void)) as u32);
    }
}
