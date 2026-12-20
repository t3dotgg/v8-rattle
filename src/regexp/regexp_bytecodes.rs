// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecodes-inl.h, src/regexp/regexp-bytecodes.cc, src/regexp/regexp-bytecodes.h

use crate::lib::array::{
    ArrayStringView1, ArrayStringView12, ArrayStringView2, ArrayStringView20, ArrayStringView3, ArrayStringView4,
    ArrayStringView6, ArrayStringView7,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string_view};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleBytecodeOperandNamesOperand, TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperand_2, TupleImplBytecodeOperandNamesOperand0, TupleImplBytecodeOperandNamesOperand1,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandIntegerSequence, TupleImplIntegerSequenceBytecodeOperandNamesOperand, apply_2,
    apply_3, apply_4, apply_for_each_operand_closure, apply_move_3, apply_move_5, apply_tuple, apply_tuple_2, tuple_10,
    tuple_9,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_2, IntegerSequence0_2_2, IntegerSequenceUsize, integer_sequence,
    integer_sequence_2,
};
use crate::src::base::iterator;
use crate::src::base::logging::unreachable;
use crate::src::codegen::label::Label;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::compiler::js_operator;
use crate::src::copies::lib::tuple;
use crate::src::copies::lib::tuple::{
    TupleBytecodeOperandNamesOperandCharacter, TupleImplBytecodeOperandNamesOperand3,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandBytecodeOperandNamesOperand,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegerSequence,
};
use crate::src::copies::lib::utility::{IntegerSequenceUsize1, IntegerSequenceUsize1_6, IntegerSequenceUsize1_6_3};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBaseTrustedByteArray, TrustedByteArray};
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecode_generator::{
    BytecodeWriter, BytecodeWriterEmitClosure, BytecodeWriterEmitClosureAdvanceCpAndGoto,
    BytecodeWriterEmitClosureAdvanceRegister, BytecodeWriterEmitClosureCheck4Chars,
    BytecodeWriterEmitClosureCheckAtStart, BytecodeWriterEmitClosureCheckBitInTable,
    BytecodeWriterEmitClosureCheckCharacter, BytecodeWriterEmitClosureCheckCharacterGT,
    BytecodeWriterEmitClosureCheckCharacterLT, BytecodeWriterEmitClosureCheckNot4Chars,
    BytecodeWriterEmitClosureCheckNotAtStart, BytecodeWriterEmitClosureCheckNotBackRef,
    BytecodeWriterEmitClosureCheckNotBackRefBackward, BytecodeWriterEmitClosureCheckNotBackRefNoCase,
    BytecodeWriterEmitClosureCheckNotBackRefNoCaseBackward, BytecodeWriterEmitClosureCheckNotBackRefNoCaseUnicode,
    BytecodeWriterEmitClosureCheckNotBackRefNoCaseUnicodeBackward, BytecodeWriterEmitClosureCheckNotCharacter,
    BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd, BytecodeWriterEmitClosureCheckPosition,
    BytecodeWriterEmitClosureCheckSpecialClassRanges, BytecodeWriterEmitClosureClearRegisters,
    BytecodeWriterEmitClosureIfRegisterEqPos, BytecodeWriterEmitClosureLabel, BytecodeWriterEmitClosurePushRegister,
    BytecodeWriterEmitClosureSetRegister, BytecodeWriterEmitClosureSkipUntilBitInTable,
    BytecodeWriterEmitClosureSkipUntilOneOfMasked, BytecodeWriterEmitClosureSkipUntilOneOfMasked3,
    BytecodeWriterEmitClosureU32, BytecodeWriterEmitClosureWriteCurrentPositionToRegister, BytecodeWriterEmitClosure_2,
    BytecodeWriterEmitClosure_3, BytecodeWriterEmitClosure_4, EmitOperand,
};
use crate::src::regexp::regexp_code_generator::{
    CodeGeneratorPreVisitBytecodesClosure, CodeGeneratorPreVisitBytecodesClosure_2, VisitBytecodesClosure,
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
    pub const fn bytecode_operand_type(number: u8) -> Self {
        if !matches!(number, 0..=10) {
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
    pub const Last: Self = Self::SkipUntilOneOfMasked3;
}

impl Bytecode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn bytecode(number: u8) -> Self {
        if !matches!(number, 0..=60) {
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
    pub const COUNT: i32 = Bytecode::Last as i32 + 1;

    #[inline]
    pub unsafe fn to_byte(bc: Bytecode) -> u8 { bc as u8 }

    #[inline]
    pub unsafe fn from_byte(byte: u8) -> Bytecode { Bytecode::bytecode(byte) }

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
pub struct BytecodeOperandsTraits {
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
pub struct BytecodeOperandsTraits_2<const OPS0: u8, const OPS1: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_3<const OPS0: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_4<const OPS2: u8> {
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

impl BytecodeOperandsTraits_4<{ BytecodeOperandType::Char as u8 }> {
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

pub trait Name<T>: Sized {
    unsafe fn name(op: T) -> basic_string_view<i8, CharTraitsI8>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNamesAdvanceCurrentPosition {
    pub _empty: u8,
}

pub trait Name_2<T>: Sized {
    unsafe fn name(op: T) -> basic_string_view<i8, CharTraitsI8>;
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

pub trait Name_3<T>: Sized {
    unsafe fn name(op: T) -> basic_string_view<i8, CharTraitsI8>;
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

pub trait Name_5<T>: Sized {
    unsafe fn name(op: T) -> basic_string_view<i8, CharTraitsI8>;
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

pub trait Name_4<T>: Sized {
    unsafe fn name(op: T) -> basic_string_view<i8, CharTraitsI8>;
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

impl Name<BytecodeOperandNamesOperandAdvanceCpAndGoto> for BytecodeOperandNamesAdvanceCpAndGoto {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandAdvanceCpAndGoto) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesAdvanceCpAndGoto::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandAdvanceCurrentPosition> for BytecodeOperandNamesAdvanceCurrentPosition {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandAdvanceCurrentPosition) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesAdvanceCurrentPosition::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandAdvanceRegister> for BytecodeOperandNamesAdvanceRegister {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandAdvanceRegister) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesAdvanceRegister::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandAndCheck4Chars> for BytecodeOperandNamesAndCheck4Chars {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandAndCheck4Chars) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesAndCheck4Chars::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandAndCheckNot4Chars> for BytecodeOperandNamesAndCheckNot4Chars {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandAndCheckNot4Chars) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesAndCheckNot4Chars::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandBacktrack> for BytecodeOperandNamesBacktrack {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandBacktrack) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesBacktrack::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheck4Chars> for BytecodeOperandNamesCheck4Chars {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheck4Chars) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheck4Chars::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckAtStart> for BytecodeOperandNamesCheckAtStart {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckAtStart) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckAtStart::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckBitInTable> for BytecodeOperandNamesCheckBitInTable {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckBitInTable) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckBitInTable::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckCharacter> for BytecodeOperandNamesCheckCharacter {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacter) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckCharacter::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandCheckCharacterAfterAnd> for BytecodeOperandNamesCheckCharacterAfterAnd {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterAfterAnd) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckCharacterAfterAnd::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckCharacterGT> for BytecodeOperandNamesCheckCharacterGT {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterGT) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckCharacterGT::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandCheckCharacterInRange> for BytecodeOperandNamesCheckCharacterInRange {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterInRange) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckCharacterInRange::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckCharacterLT> for BytecodeOperandNamesCheckCharacterLT {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterLT) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckCharacterLT::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandCheckCharacterNotInRange> for BytecodeOperandNamesCheckCharacterNotInRange {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterNotInRange) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckCharacterNotInRange::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandCheckFixedLengthLoop> for BytecodeOperandNamesCheckFixedLengthLoop {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckFixedLengthLoop) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckFixedLengthLoop::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNot4Chars> for BytecodeOperandNamesCheckNot4Chars {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNot4Chars) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNot4Chars::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotAtStart> for BytecodeOperandNamesCheckNotAtStart {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNotAtStart) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotAtStart::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotBackRef> for BytecodeOperandNamesCheckNotBackRef {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRef) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotBackRef::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotBackRefBackward> for BytecodeOperandNamesCheckNotBackRefBackward {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefBackward) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotBackRefBackward::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotBackRefNoCase> for BytecodeOperandNamesCheckNotBackRefNoCase {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCase) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotBackRefNoCase::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>
    for BytecodeOperandNamesCheckNotBackRefNoCaseBackward
{
    #[inline(always)]
    unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
    ) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotBackRefNoCaseBackward::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>
    for BytecodeOperandNamesCheckNotBackRefNoCaseUnicode
{
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotBackRefNoCaseUnicode::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>
    for BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward
{
    #[inline(always)]
    unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
    ) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckNotCharacter> for BytecodeOperandNamesCheckNotCharacter {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNotCharacter) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotCharacter::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd> for BytecodeOperandNamesCheckNotCharacterAfterAnd {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckNotCharacterAfterAnd) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckNotCharacterAfterAnd::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckPosition> for BytecodeOperandNamesCheckPosition {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckPosition) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckPosition::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandCheckSpecialClassRanges> for BytecodeOperandNamesCheckSpecialClassRanges {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandCheckSpecialClassRanges) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesCheckSpecialClassRanges::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandClearRegisters> for BytecodeOperandNamesClearRegisters {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandClearRegisters) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesClearRegisters::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandGoTo> for BytecodeOperandNamesGoTo {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandGoTo) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesGoTo::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandIfRegisterEqPos> for BytecodeOperandNamesIfRegisterEqPos {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterEqPos) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesIfRegisterEqPos::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandIfRegisterGE> for BytecodeOperandNamesIfRegisterGE {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterGE) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesIfRegisterGE::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandIfRegisterLT> for BytecodeOperandNamesIfRegisterLT {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterLT) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesIfRegisterLT::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandLoad2CurrentChars> for BytecodeOperandNamesLoad2CurrentChars {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandLoad2CurrentChars) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesLoad2CurrentChars::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked> for BytecodeOperandNamesLoad2CurrentCharsUnchecked {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesLoad2CurrentCharsUnchecked::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandLoad4CurrentChars> for BytecodeOperandNamesLoad4CurrentChars {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandLoad4CurrentChars) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesLoad4CurrentChars::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked> for BytecodeOperandNamesLoad4CurrentCharsUnchecked {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesLoad4CurrentCharsUnchecked::name(op)
    }
}

impl Name_3<BytecodeOperandNamesOperandLoadCurrentCharacter> for BytecodeOperandNamesLoadCurrentCharacter {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandLoadCurrentCharacter) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesLoadCurrentCharacter::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>
    for BytecodeOperandNamesLoadCurrentCharacterUnchecked
{
    #[inline(always)]
    unsafe fn name(
        op: BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
    ) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesLoadCurrentCharacterUnchecked::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandPopRegister> for BytecodeOperandNamesPopRegister {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandPopRegister) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesPopRegister::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandPushBacktrack> for BytecodeOperandNamesPushBacktrack {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandPushBacktrack) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesPushBacktrack::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandPushRegister> for BytecodeOperandNamesPushRegister {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandPushRegister) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesPushRegister::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>
    for BytecodeOperandNamesReadCurrentPositionFromRegister
{
    #[inline(always)]
    unsafe fn name(
        op: BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
    ) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesReadCurrentPositionFromRegister::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandReadStackPointerFromRegister>
    for BytecodeOperandNamesReadStackPointerFromRegister
{
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandReadStackPointerFromRegister) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesReadStackPointerFromRegister::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandSetCurrentPositionFromEnd> for BytecodeOperandNamesSetCurrentPositionFromEnd {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandSetCurrentPositionFromEnd) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSetCurrentPositionFromEnd::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandSetRegister> for BytecodeOperandNamesSetRegister {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandSetRegister) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSetRegister::name(op)
    }
}

impl Name_5<BytecodeOperandNamesOperandSkipUntilBitInTable> for BytecodeOperandNamesSkipUntilBitInTable {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilBitInTable) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSkipUntilBitInTable::name(op)
    }
}

impl Name_5<BytecodeOperandNamesOperandSkipUntilChar> for BytecodeOperandNamesSkipUntilChar {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilChar) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSkipUntilChar::name(op)
    }
}

impl Name_4<BytecodeOperandNamesOperandSkipUntilCharAnd> for BytecodeOperandNamesSkipUntilCharAnd {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilCharAnd) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSkipUntilCharAnd::name(op)
    }
}

impl Name_4<BytecodeOperandNamesOperandSkipUntilCharOrChar> for BytecodeOperandNamesSkipUntilCharOrChar {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilCharOrChar) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSkipUntilCharOrChar::name(op)
    }
}

impl Name_4<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable> for BytecodeOperandNamesSkipUntilGtOrNotBitInTable {
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSkipUntilGtOrNotBitInTable::name(op)
    }
}

impl Name<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>
    for BytecodeOperandNamesWriteCurrentPositionToRegister
{
    #[inline(always)]
    unsafe fn name(
        op: BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
    ) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesWriteCurrentPositionToRegister::name(op)
    }
}

impl Name_2<BytecodeOperandNamesOperandWriteStackPointerToRegister>
    for BytecodeOperandNamesWriteStackPointerToRegister
{
    #[inline(always)]
    unsafe fn name(op: BytecodeOperandNamesOperandWriteStackPointerToRegister) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesWriteStackPointerToRegister::name(op)
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAdvanceCpAndGoto {
    by,
    on_goto,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAdvanceCurrentPosition {
    by,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAdvanceRegister {
    register_index,
    by,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAndCheck4Chars {
    characters,
    mask,
    on_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandAndCheckNot4Chars {
    characters,
    mask,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandBacktrack {
    return_code,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheck4Chars {
    characters,
    on_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckAtStart {
    cp_offset,
    on_at_start,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckBitInTable {
    on_bit_set,
    table,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacter {
    character,
    on_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterAfterAnd {
    character,
    mask,
    on_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterGT {
    limit,
    on_greater,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterInRange {
    from,
    to,
    on_in_range,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterLT {
    limit,
    on_less,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckCharacterNotInRange {
    from,
    to,
    on_not_in_range,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckFixedLengthLoop {
    on_tos_equals_current_position,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNot4Chars {
    characters,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotAtStart {
    cp_offset,
    on_not_at_start,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRef {
    start_reg,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefBackward {
    start_reg,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCase {
    start_reg,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward {
    start_reg,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode {
    start_reg,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward {
    start_reg,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotCharacter {
    character,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotCharacterAfterAnd {
    character,
    mask,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd {
    character,
    minus,
    mask,
    on_not_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckPosition {
    cp_offset,
    on_failure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandCheckSpecialClassRanges {
    character_set,
    on_no_match,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandClearRegisters {
    from_register,
    to_register,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandGoTo {
    label,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandIfRegisterEqPos {
    register_index,
    on_eq,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandIfRegisterGE {
    register_index,
    comparand,
    on_greater_or_equal,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandIfRegisterLT {
    register_index,
    comparand,
    on_less_than,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad2CurrentChars {
    cp_offset,
    bounds_check_offset,
    on_failure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked {
    cp_offset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad4CurrentChars {
    cp_offset,
    bounds_check_offset,
    on_failure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked {
    cp_offset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoadCurrentCharacter {
    cp_offset,
    bounds_check_offset,
    on_failure,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked {
    cp_offset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandPopRegister {
    register_index,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandPushBacktrack {
    label,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandPushRegister {
    register_index,
    stack_check,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandReadCurrentPositionFromRegister {
    register_index,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandReadStackPointerFromRegister {
    register_index,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSetCurrentPositionFromEnd {
    by,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSetRegister {
    register_index,
    value,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilBitInTable {
    cp_offset,
    advance_by,
    table,
    bounds_check_offset,
    on_match,
    on_no_match,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilChar {
    cp_offset,
    advance_by,
    character,
    bounds_check_offset,
    on_match,
    on_no_match,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilCharAnd {
    cp_offset,
    advance_by,
    character,
    mask,
    bounds_check_offset,
    on_match,
    on_no_match,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilCharOrChar {
    cp_offset,
    advance_by,
    char1,
    char2,
    bounds_check_offset,
    on_match,
    on_no_match,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable {
    cp_offset,
    advance_by,
    character,
    table,
    bounds_check_offset,
    on_match,
    on_no_match,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilOneOfMasked3 {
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
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandSkipUntilOneOfMasked {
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
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandWriteCurrentPositionToRegister {
    register_index,
    cp_offset,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BytecodeOperandNamesOperandWriteStackPointerToRegister {
    register_index,
}

impl BytecodeOperandNamesAdvanceCpAndGoto {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAdvanceCpAndGoto) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CP_AND_GOTO.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CP_AND_GOTO: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(by, on_goto)".as_ptr().add(1),
                __size: 2,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(by, on_goto)".as_ptr().add(5),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesAdvanceCurrentPosition {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAdvanceCurrentPosition) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CURRENT_POSITION.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_CURRENT_POSITION: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
                __data: c"(by)".as_ptr().add(1),
                __size: 2,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesAdvanceRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAdvanceRegister) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_ADVANCE_REGISTER: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, by)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, by)".as_ptr().add(17),
                __size: 2,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesAndCheck4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAndCheck4Chars) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandAndCheck4Chars {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK4_CHARS: rt::Const<ArrayStringView3> = rt::Const::new(unsafe {
    ArrayStringView3 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, mask, on_equal)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, mask, on_equal)".as_ptr().add(13),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, mask, on_equal)".as_ptr().add(19),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesAndCheckNot4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandAndCheckNot4Chars) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK_NOT4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandAndCheckNot4Chars {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_AND_CHECK_NOT4_CHARS: rt::Const<ArrayStringView3> = rt::Const::new(unsafe {
    ArrayStringView3 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, mask, on_not_equal)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, mask, on_not_equal)".as_ptr().add(13),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, mask, on_not_equal)".as_ptr().add(19),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesBacktrack {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandBacktrack) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_BACKTRACK.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_BACKTRACK: rt::Const<ArrayStringView1> = rt::Const::new(unsafe {
    ArrayStringView1 {
        __elems: [basic_string_view::<i8, CharTraitsI8> {
            __data: c"(return_code)".as_ptr().add(1),
            __size: 11,
            _of: std::marker::PhantomData,
        }],
    }
});

impl BytecodeOperandNamesCheck4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheck4Chars) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheck4Chars {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK4_CHARS: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, on_equal)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, on_equal)".as_ptr().add(13),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckAtStart {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckAtStart) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_AT_START.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_AT_START: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, on_at_start)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, on_at_start)".as_ptr().add(12),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckBitInTable {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckBitInTable) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_BIT_IN_TABLE.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_BIT_IN_TABLE: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(on_bit_set, table)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(on_bit_set, table)".as_ptr().add(13),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacter {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacter) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(character, on_equal)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(character, on_equal)".as_ptr().add(12),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacterAfterAnd {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterAfterAnd) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_AFTER_AND.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckCharacterAfterAnd {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_AFTER_AND: rt::Const<ArrayStringView3> =
    rt::Const::new(unsafe {
        ArrayStringView3 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, mask, on_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, mask, on_equal)".as_ptr().add(12),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, mask, on_equal)".as_ptr().add(18),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckCharacterGT {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterGT) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_GT.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_GT: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(limit, on_greater)".as_ptr().add(1),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(limit, on_greater)".as_ptr().add(8),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacterInRange {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterInRange) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_IN_RANGE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckCharacterInRange {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_IN_RANGE: rt::Const<ArrayStringView3> =
    rt::Const::new(unsafe {
        ArrayStringView3 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(from, to, on_in_range)".as_ptr().add(1),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(from, to, on_in_range)".as_ptr().add(7),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(from, to, on_in_range)".as_ptr().add(11),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckCharacterLT {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterLT) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_LT.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_LT: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(limit, on_less)".as_ptr().add(1),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(limit, on_less)".as_ptr().add(8),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckCharacterNotInRange {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckCharacterNotInRange) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_NOT_IN_RANGE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckCharacterNotInRange {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_CHARACTER_NOT_IN_RANGE: rt::Const<ArrayStringView3> =
    rt::Const::new(unsafe {
        ArrayStringView3 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(from, to, on_not_in_range)".as_ptr().add(1),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(from, to, on_not_in_range)".as_ptr().add(7),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(from, to, on_not_in_range)".as_ptr().add(11),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckFixedLengthLoop {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckFixedLengthLoop) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_FIXED_LENGTH_LOOP.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_FIXED_LENGTH_LOOP: rt::Const<ArrayStringView1> = rt::Const::new(unsafe {
    ArrayStringView1 {
        __elems: [basic_string_view::<i8, CharTraitsI8> {
            __data: c"(on_tos_equals_current_position)".as_ptr().add(1),
            __size: 30,
            _of: std::marker::PhantomData,
        }],
    }
});

impl BytecodeOperandNamesCheckNot4Chars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNot4Chars) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT4_CHARS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckNot4Chars {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT4_CHARS: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, on_not_equal)".as_ptr().add(1),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(characters, on_not_equal)".as_ptr().add(13),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckNotAtStart {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotAtStart) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_AT_START.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_AT_START: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, on_not_at_start)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, on_not_at_start)".as_ptr().add(12),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckNotBackRef {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRef) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckNotBackRefBackward {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefBackward) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_BACKWARD.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_BACKWARD: rt::Const<ArrayStringView2> =
    rt::Const::new(unsafe {
        ArrayStringView2 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCase {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotBackRefNoCase) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE: rt::Const<ArrayStringView2> =
    rt::Const::new(unsafe {
        ArrayStringView2 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCaseBackward {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(
            BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_BACKWARD.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_BACKWARD: rt::Const<ArrayStringView2> =
    rt::Const::new(unsafe {
        ArrayStringView2 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCaseUnicode {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE: rt::Const<ArrayStringView2> =
    rt::Const::new(unsafe {
        ArrayStringView2 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(
            BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE_BACKWARD.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_BACK_REF_NO_CASE_UNICODE_BACKWARD: rt::Const<ArrayStringView2> =
    rt::Const::new(unsafe {
        ArrayStringView2 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(start_reg, on_not_equal)".as_ptr().add(12),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotCharacter {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckNotCharacter) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(character, on_not_equal)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(character, on_not_equal)".as_ptr().add(12),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckNotCharacterAfterAnd {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_AND.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandCheckNotCharacterAfterAnd {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_AND: rt::Const<ArrayStringView3> =
    rt::Const::new(unsafe {
        ArrayStringView3 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, mask, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, mask, on_not_equal)".as_ptr().add(12),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, mask, on_not_equal)".as_ptr().add(18),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView4::index_const(
            BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_MINUS_AND.p(),
            op as usize,
        )
    }
}

impl BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_NOT_CHARACTER_AFTER_MINUS_AND: rt::Const<ArrayStringView4> =
    rt::Const::new(unsafe {
        ArrayStringView4 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(12),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(19),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character, minus, mask, on_not_equal)".as_ptr().add(25),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesCheckPosition {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckPosition) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_POSITION.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_POSITION: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, on_failure)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, on_failure)".as_ptr().add(12),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesCheckSpecialClassRanges {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandCheckSpecialClassRanges) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CHECK_SPECIAL_CLASS_RANGES.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CHECK_SPECIAL_CLASS_RANGES: rt::Const<ArrayStringView2> =
    rt::Const::new(unsafe {
        ArrayStringView2 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character_set, on_no_match)".as_ptr().add(1),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(character_set, on_no_match)".as_ptr().add(16),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesClearRegisters {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandClearRegisters) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_CLEAR_REGISTERS.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandClearRegisters {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_CLEAR_REGISTERS: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(from_register, to_register)".as_ptr().add(1),
                __size: 13,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(from_register, to_register)".as_ptr().add(16),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesGoTo {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandGoTo) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_GO_TO.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_GO_TO: rt::Const<ArrayStringView1> = rt::Const::new(unsafe {
    ArrayStringView1 {
        __elems: [basic_string_view::<i8, CharTraitsI8> {
            __data: c"(label)".as_ptr().add(1),
            __size: 5,
            _of: std::marker::PhantomData,
        }],
    }
});

impl BytecodeOperandNamesIfRegisterEqPos {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterEqPos) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_EQ_POS.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_EQ_POS: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, on_eq)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, on_eq)".as_ptr().add(17),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesIfRegisterGE {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterGE) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_GE.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_GE: rt::Const<ArrayStringView3> = rt::Const::new(unsafe {
    ArrayStringView3 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(17),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(28),
                __size: 19,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesIfRegisterLT {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandIfRegisterLT) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_LT.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_IF_REGISTER_LT: rt::Const<ArrayStringView3> = rt::Const::new(unsafe {
    ArrayStringView3 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, comparand, on_less_than)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, comparand, on_less_than)".as_ptr().add(17),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, comparand, on_less_than)".as_ptr().add(28),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesLoad2CurrentChars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoad2CurrentChars) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS: rt::Const<ArrayStringView3> = rt::Const::new(unsafe {
    ArrayStringView3 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesLoad2CurrentCharsUnchecked {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS_UNCHECKED.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD2_CURRENT_CHARS_UNCHECKED: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesLoad4CurrentChars {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoad4CurrentChars) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS: rt::Const<ArrayStringView3> = rt::Const::new(unsafe {
    ArrayStringView3 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesLoad4CurrentCharsUnchecked {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS_UNCHECKED.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD4_CURRENT_CHARS_UNCHECKED: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesLoadCurrentCharacter {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandLoadCurrentCharacter) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView3::index_const(BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER: rt::Const<ArrayStringView3> = rt::Const::new(unsafe {
    ArrayStringView3 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                __size: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesLoadCurrentCharacterUnchecked {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER_UNCHECKED.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_LOAD_CURRENT_CHARACTER_UNCHECKED: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesPopRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandPopRegister) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_POP_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_POP_REGISTER: rt::Const<ArrayStringView1> = rt::Const::new(unsafe {
    ArrayStringView1 {
        __elems: [basic_string_view::<i8, CharTraitsI8> {
            __data: c"(register_index)".as_ptr().add(1),
            __size: 14,
            _of: std::marker::PhantomData,
        }],
    }
});

impl BytecodeOperandNamesPushBacktrack {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandPushBacktrack) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_PUSH_BACKTRACK.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_PUSH_BACKTRACK: rt::Const<ArrayStringView1> = rt::Const::new(unsafe {
    ArrayStringView1 {
        __elems: [basic_string_view::<i8, CharTraitsI8> {
            __data: c"(label)".as_ptr().add(1),
            __size: 5,
            _of: std::marker::PhantomData,
        }],
    }
});

impl BytecodeOperandNamesPushRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandPushRegister) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_PUSH_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_PUSH_REGISTER: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, stack_check)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, stack_check)".as_ptr().add(17),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesReadCurrentPositionFromRegister {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(
            BYTECODE_OPERAND_NAMES_NAMES_READ_CURRENT_POSITION_FROM_REGISTER.p(),
            op as usize,
        )
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_READ_CURRENT_POSITION_FROM_REGISTER: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesReadStackPointerFromRegister {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandReadStackPointerFromRegister,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_READ_STACK_POINTER_FROM_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_READ_STACK_POINTER_FROM_REGISTER: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesSetCurrentPositionFromEnd {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_SET_CURRENT_POSITION_FROM_END.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SET_CURRENT_POSITION_FROM_END: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
                __data: c"(by)".as_ptr().add(1),
                __size: 2,
                _of: std::marker::PhantomData,
            }],
        }
    });

impl BytecodeOperandNamesSetRegister {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSetRegister) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_SET_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SET_REGISTER: rt::Const<ArrayStringView2> = rt::Const::new(unsafe {
    ArrayStringView2 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, value)".as_ptr().add(1),
                __size: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(register_index, value)".as_ptr().add(17),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesSkipUntilBitInTable {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilBitInTable) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView6::index_const(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_BIT_IN_TABLE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilBitInTable {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=5) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_BIT_IN_TABLE: rt::Const<ArrayStringView6> = rt::Const::new(unsafe {
    ArrayStringView6 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(12),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(24),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(31),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(52),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(62),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

impl BytecodeOperandNamesSkipUntilChar {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilChar) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView6::index_const(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilChar {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=5) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR: rt::Const<ArrayStringView6> = rt::Const::new(unsafe {
    ArrayStringView6 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(56),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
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
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilCharAnd) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView7::index_const(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_AND.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilCharAnd {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_AND: rt::Const<ArrayStringView7> = rt::Const::new(unsafe {
    ArrayStringView7 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(41),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(62),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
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
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilCharOrChar) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView7::index_const(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_OR_CHAR.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilCharOrChar {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_CHAR_OR_CHAR: rt::Const<ArrayStringView7> = rt::Const::new(unsafe {
    ArrayStringView7 {
        __elems: [
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(31),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(38),
                __size: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(59),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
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
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView7::index_const(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_GT_OR_NOT_BIT_IN_TABLE: rt::Const<ArrayStringView7> =
    rt::Const::new(unsafe {
        ArrayStringView7 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(1),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(12),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(24),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(35),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(42),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                        .as_ptr()
                        .add(63),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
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
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked3) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView20::index_const(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED3.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilOneOfMasked3 {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=19) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED3: rt::Const<ArrayStringView20> = rt::Const::new(
    unsafe {
        ArrayStringView20 { __elems: [
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(1), __size: 13, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(16), __size: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(32), __size: 9, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(43), __size: 23, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(68), __size: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(84), __size: 13, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(99), __size: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(115), __size: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(125), __size: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(133), __size: 23, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(158), __size: 13, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(173), __size: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(189), __size: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(199), __size: 12, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(213), __size: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(229), __size: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(239), __size: 12, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(253), __size: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(269), __size: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, CharTraitsI8> { __data: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(279), __size: 23, _of: std::marker::PhantomData },
] }
    },
);

impl BytecodeOperandNamesSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView12::index_const(BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED.p(), op as usize)
    }
}

impl BytecodeOperandNamesOperandSkipUntilOneOfMasked {
    #[inline(always)]
    pub const fn operand(number: i32) -> Self {
        if !matches!(number, 0..=11) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_SKIP_UNTIL_ONE_OF_MASKED: rt::Const<ArrayStringView12> = rt::Const::new(
    unsafe {
        ArrayStringView12 { __elems: [basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(1), __size: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(12), __size: 10, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(24), __size: 10, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(36), __size: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(47), __size: 10, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(59), __size: 6, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(67), __size: 5, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(74), __size: 6, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(82), __size: 5, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(89), __size: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(100), __size: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, CharTraitsI8> { __data: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(111), __size: 10, _of: std::marker::PhantomData }] }
    },
);

impl BytecodeOperandNamesWriteCurrentPositionToRegister {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView2::index_const(BYTECODE_OPERAND_NAMES_NAMES_WRITE_CURRENT_POSITION_TO_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_WRITE_CURRENT_POSITION_TO_REGISTER: rt::Const<ArrayStringView2> =
    rt::Const::new(unsafe {
        ArrayStringView2 {
            __elems: [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(register_index, cp_offset)".as_ptr().add(1),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"(register_index, cp_offset)".as_ptr().add(17),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ],
        }
    });

impl BytecodeOperandNamesWriteStackPointerToRegister {
    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandWriteStackPointerToRegister,
    ) -> basic_string_view<i8, CharTraitsI8> {
        *ArrayStringView1::index_const(BYTECODE_OPERAND_NAMES_NAMES_WRITE_STACK_POINTER_TO_REGISTER.p(), op as usize)
    }
}

pub static BYTECODE_OPERAND_NAMES_NAMES_WRITE_STACK_POINTER_TO_REGISTER: rt::Const<ArrayStringView1> =
    rt::Const::new(unsafe {
        ArrayStringView1 {
            __elems: [basic_string_view::<i8, CharTraitsI8> {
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

pub type BytecodeOperandsBaseAdvanceCpAndGoto = BytecodeOperandsBase<
    { Bytecode::AdvanceCpAndGoto as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_2<const BC: u8, const OP_TYPES0: u8> {
    pub _empty: u8,
}

pub type BytecodeOperandsBaseAdvanceRegister = BytecodeOperandsBase<
    { Bytecode::AdvanceRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Offset as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseJumpTarget<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> {
    pub _empty: u8,
}

pub type BytecodeOperandsBaseAndCheck4Chars = BytecodeOperandsBaseJumpTarget<
    { Bytecode::AndCheck4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::Uint32 as u8 },
>;

pub type BytecodeOperandsBaseAndCheckNot4Chars = BytecodeOperandsBaseJumpTarget<
    { Bytecode::AndCheckNot4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::Uint32 as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_4<const BC: u8> {
    pub _empty: u8,
}

pub type BytecodeOperandsBaseCheck4Chars = BytecodeOperandsBase<
    { Bytecode::Check4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckAtStart = BytecodeOperandsBase<
    { Bytecode::CheckAtStart as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckBitInTable = BytecodeOperandsBase<
    { Bytecode::CheckBitInTable as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    { BytecodeOperandType::BitTable as u8 },
>;

pub type BytecodeOperandsBaseCheckCharacter = BytecodeOperandsBase<
    { Bytecode::CheckCharacter as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckCharacterAfterAnd = BytecodeOperandsBaseJumpTarget<
    { Bytecode::CheckCharacterAfterAnd as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Uint32 as u8 },
>;

pub type BytecodeOperandsBaseCheckCharacterGT = BytecodeOperandsBase<
    { Bytecode::CheckCharacterGT as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckCharacterInRange = BytecodeOperandsBaseJumpTarget<
    { Bytecode::CheckCharacterInRange as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Char as u8 },
>;

pub type BytecodeOperandsBaseCheckCharacterLT = BytecodeOperandsBase<
    { Bytecode::CheckCharacterLT as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckCharacterNotInRange = BytecodeOperandsBaseJumpTarget<
    { Bytecode::CheckCharacterNotInRange as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Char as u8 },
>;

pub type BytecodeOperandsBaseCheckNot4Chars = BytecodeOperandsBase<
    { Bytecode::CheckNot4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotAtStart = BytecodeOperandsBase<
    { Bytecode::CheckNotAtStart as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotBackRef = BytecodeOperandsBase<
    { Bytecode::CheckNotBackRef as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotBackRefBackward = BytecodeOperandsBase<
    { Bytecode::CheckNotBackRefBackward as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotBackRefNoCase = BytecodeOperandsBase<
    { Bytecode::CheckNotBackRefNoCase as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotBackRefNoCaseBackward = BytecodeOperandsBase<
    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotBackRefNoCaseUnicode = BytecodeOperandsBase<
    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotBackRefNoCaseUnicodeBackward = BytecodeOperandsBase<
    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotCharacter = BytecodeOperandsBase<
    { Bytecode::CheckNotCharacter as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckNotCharacterAfterAnd = BytecodeOperandsBaseJumpTarget<
    { Bytecode::CheckNotCharacterAfterAnd as u8 },
    { BytecodeOperandType::Char as u8 },
    { BytecodeOperandType::Uint32 as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd {
    pub _empty: u8,
}

pub type BytecodeOperandsBaseCheckPosition = BytecodeOperandsBase<
    { Bytecode::CheckPosition as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseCheckSpecialClassRanges = BytecodeOperandsBase<
    { Bytecode::CheckSpecialClassRanges as u8 },
    { BytecodeOperandType::StandardCharacterSet as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseClearRegisters = BytecodeOperandsBase<
    { Bytecode::ClearRegisters as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Register as u8 },
>;

pub type BytecodeOperandsBaseIfRegisterEqPos = BytecodeOperandsBase<
    { Bytecode::IfRegisterEqPos as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseIfRegisterGE = BytecodeOperandsBaseJumpTarget<
    { Bytecode::IfRegisterGE as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Int32 as u8 },
>;

pub type BytecodeOperandsBaseIfRegisterLT = BytecodeOperandsBaseJumpTarget<
    { Bytecode::IfRegisterLT as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Int32 as u8 },
>;

pub type BytecodeOperandsBaseLoad2CurrentChars = BytecodeOperandsBaseJumpTarget<
    { Bytecode::Load2CurrentChars as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::BoundsCheckOffset as u8 },
>;

pub type BytecodeOperandsBaseLoad4CurrentChars = BytecodeOperandsBaseJumpTarget<
    { Bytecode::Load4CurrentChars as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::BoundsCheckOffset as u8 },
>;

pub type BytecodeOperandsBaseLoadCurrentCharacter = BytecodeOperandsBaseJumpTarget<
    { Bytecode::LoadCurrentCharacter as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::BoundsCheckOffset as u8 },
>;

pub type BytecodeOperandsBasePushRegister = BytecodeOperandsBase<
    { Bytecode::PushRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::StackCheckFlag as u8 },
>;

pub type BytecodeOperandsBaseSetRegister = BytecodeOperandsBase<
    { Bytecode::SetRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Int32 as u8 },
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_3<const BC: u8, const OP_TYPES2: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseChar<const BC: u8, const OP_TYPES3: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseSkipUntilOneOfMasked {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseSkipUntilOneOfMasked3 {
    pub _empty: u8,
}

pub type BytecodeOperandsBaseWriteCurrentPositionToRegister = BytecodeOperandsBase<
    { Bytecode::WriteCurrentPositionToRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Offset as u8 },
>;

pub const TOTAL_SIZE_JUMP_TARGET_OFFSET: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;

pub const TOTAL_SIZE_OFFSET: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;

pub const TOTAL_SIZE_OFFSET_2: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;

pub const TOTAL_SIZE_UINT32_UINT32: i32 = BytecodeOperandsTraitsJumpTarget::<
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::Uint32 as u8 },
>::SIZE;

impl BytecodeOperandsBase_2<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }> {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;
}

pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;

pub const TOTAL_SIZE_JUMP_TARGET_UINT32: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

impl BytecodeOperandsBaseCheckBitInTable {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_4;

    #[inline]
    pub unsafe fn get_table(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> *const u8 {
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
        let start = PrimitiveArrayBaseTrustedByteArray::begin(
            bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
        )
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

impl BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

    #[inline]
    pub unsafe fn name(
        op: BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd,
    ) -> basic_string_view<i8, CharTraitsI8> {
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
        BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<Func>: Call_5<
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
                integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            >,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandCharacter { __base: TupleImplBytecodeOperandNamesOperand3 { _empty: 0 } };
        apply_4::<
            *mut BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<Func>,
            *const TupleBytecodeOperandNamesOperandCharacter,
            BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<Func>,
            *const TupleBytecodeOperandNamesOperandCharacter,
        >(
            &mut BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd::<Func> { f },
            &raw const filtered_ops,
        );
    }

    /// Similar to ForEachOperand, but additionally provides the current index as
    /// a template argument. The index is a sequential index of operands.
    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd) {
        BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd::call(
            &BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd { f },
            IntegerSequence0_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Similar to above, but calls |f| only for operands of a given type.
    #[inline]
    pub unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
    ) {
        Self::for_each_operand::<BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd>(
            &mut BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBaseCheckSpecialClassRanges {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

impl BytecodeOperandsBaseClearRegisters {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

pub const TOTAL_SIZE_INT32: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

pub const TOTAL_SIZE_BOUNDS_CHECK_OFFSET: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_3;

pub const TOTAL_SIZE_REGISTER: i32 = BYTECODE_OPERANDS_TRAITS_SIZE;

impl BytecodeOperandsBasePushRegister {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

impl BytecodeOperandsBaseSetRegister {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_2;
}

impl BytecodeOperandsBase_3<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }> {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_OFFSET;

    #[inline]
    pub unsafe fn get_table(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> *const u8 {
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
        let start = PrimitiveArrayBaseTrustedByteArray::begin(
            bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::with_first_str(start, end, zone);
    }
}

impl BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }> {
    pub const TOTAL_SIZE: i32 = BytecodeOperandsTraits_4::<{ BytecodeOperandType::Char as u8 }>::SIZE;
}

impl BytecodeOperandsBaseChar<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }> {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_4;
}

impl BytecodeOperandsBaseChar<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }> {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_4;
}

impl BytecodeOperandsBaseChar<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }> {
    pub const TOTAL_SIZE: i32 = BYTECODE_OPERANDS_TRAITS_SIZE_OFFSET;

    #[inline]
    pub unsafe fn get_table(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> *const u8 {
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
        let start = PrimitiveArrayBaseTrustedByteArray::begin(
            bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::with_first_str(start, end, zone);
    }
}

impl BytecodeOperandsBaseSkipUntilOneOfMasked {
    pub const TOTAL_SIZE: i32 = BytecodeOperandsTraitsUint32::SIZE;

    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSkipUntilOneOfMasked::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<Func: Copy>(f: *mut Func)
    where
        BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<Func>: Call_7<
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
                integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            >,
    {
        let filtered_ops =
            TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand {
                __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegerSequence { _empty: 0 },
                _of: std::marker::PhantomData,
            };
        apply_move_5::<BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<Func>, *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand>(&mut BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked::<Func> { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureSkipUntilOneOfMasked) {
        BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked::call(
            &BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked { f },
            IntegerSequenceUsize1_6 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
    ) {
        Self::for_each_operand::<BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked>(
            &mut BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBaseSkipUntilOneOfMasked3 {
    pub const TOTAL_SIZE: i32 = BytecodeOperandsTraitsBitTable::SIZE;

    #[inline]
    pub unsafe fn name(op: BytecodeOperandNamesOperandSkipUntilOneOfMasked3) -> basic_string_view<i8, CharTraitsI8> {
        BytecodeOperandNamesSkipUntilOneOfMasked3::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<Func: Copy>(f: *mut Func)
    where
        BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<Func>: Call_11,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperandIntegralConstant { __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandBytecodeOperandNamesOperand { _empty: 0 }, _of: std::marker::PhantomData };
        apply_for_each_operand_closure::<Func>(
            &mut BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3::<Func> { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureSkipUntilOneOfMasked3) {
        BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked3::call(
            &BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked3 { f },
            IntegerSequenceUsize1_6_3 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
    ) {
        Self::for_each_operand::<BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3>(
            &mut BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3 { f },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn get_bc0_table(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> *const u8 {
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
        let start = PrimitiveArrayBaseTrustedByteArray::begin(
            bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::with_first_str(start, end, zone);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> basic_string_view<i8, CharTraitsI8>
    where
        U: Name<T>,
    {
        <U as Name<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<Func: Copy, T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        f: *mut Func,
    ) where
        BytecodeOperandsBaseForEachOperandClosure<BC, OP_TYPES0, OP_TYPES1, Func>: iterator::Call<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                N,
                M,
                K,
                L,
            >,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperand::<integral_constant<T>, integral_constant<T>> {
            __base: TupleImplBytecodeOperandNamesOperandIntegerSequence::<integral_constant<T>, integral_constant<T>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_2::<
            *mut BytecodeOperandsBaseForEachOperandClosure<BC, OP_TYPES0, OP_TYPES1, Func>,
            *const TupleBytecodeOperandNamesOperand<integral_constant<T>, integral_constant<T>>,
            BytecodeOperandsBaseForEachOperandClosure<BC, OP_TYPES0, OP_TYPES1, Func>,
            *const TupleBytecodeOperandNamesOperand<integral_constant<T>, integral_constant<T>>,
            N,
            M,
            K,
            L,
            (),
            (),
        >(
            &mut BytecodeOperandsBaseForEachOperandClosure::<BC, OP_TYPES0, OP_TYPES1, Func> { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, U: Copy, const N: i32, const M: i32>(
        f: *mut BytecodeWriterEmitClosure<BC, T, U>,
    ) where
        BytecodeWriter: EmitOperand<T, OP_TYPES0> + EmitOperand<U, OP_TYPES1>,
    {
        BytecodeOperandsBaseForEachOperandWithIndexClosure::<
            BC,
            OP_TYPES0,
            OP_TYPES1,
            BytecodeWriterEmitClosure<BC, T, U>,
        >::call::<N, M>(
            &BytecodeOperandsBaseForEachOperandWithIndexClosure::<
                BC,
                OP_TYPES0,
                OP_TYPES1,
                BytecodeWriterEmitClosure<BC, T, U>,
            > {
                f,
            },
            IntegerSequence0::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
    ) {
        Self::for_each_operand::<
            BytecodeOperandsBaseForEachOperandOfTypeClosure<BC, OP_TYPES0, OP_TYPES1>,
            T,
            N,
            M,
            0,
            0,
        >(&mut BytecodeOperandsBaseForEachOperandOfTypeClosure::<BC, OP_TYPES0, OP_TYPES1> { f });
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES0: u8> BytecodeOperandsBase_2<BC, OP_TYPES0> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> basic_string_view<i8, CharTraitsI8>
    where
        U: Name_2<T>,
    {
        <U as Name_2<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<Func: Copy, T: Copy, const N: i32>(f: *mut Func)
    where
        Func: Call_4<N>,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperand_2::<integral_constant<T>> {
            __base: TupleImplIntegerSequenceBytecodeOperandNamesOperand::<integral_constant<T>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_move_3::<
            BytecodeOperandsBaseForEachOperandClosure_2<BC, OP_TYPES0, Func>,
            *const TupleBytecodeOperandNamesOperand_2<integral_constant<T>>,
            N,
            0,
        >(
            &mut BytecodeOperandsBaseForEachOperandClosure_2::<BC, OP_TYPES0, Func> { f }, &raw const filtered_ops
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, const N: i32>(f: *mut BytecodeWriterEmitClosure_2<BC, T>)
    where
        BytecodeWriter: EmitOperand<T, OP_TYPES0>,
    {
        BytecodeOperandsBaseForEachOperandWithIndexClosure_2::<BC, OP_TYPES0, BytecodeWriterEmitClosure_2<BC, T>>::call::<
            N,
        >(
            &BytecodeOperandsBaseForEachOperandWithIndexClosure_2::<BC, OP_TYPES0, BytecodeWriterEmitClosure_2<BC, T>> {
                f,
            },
            IntegerSequenceUsize { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> basic_string_view<i8, CharTraitsI8>
    where
        U: Name_3<T>,
    {
        <U as Name_3<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<
        Func: Copy,
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
    >(
        f: *mut Func,
    ) where
        BytecodeOperandsBaseForEachOperandClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1, Func>:
            Call_6<integral_constant<T>, integral_constant<T>, integral_constant<T>, N, M, K, L, N2, N2_2>,
    {
        let filtered_ops = TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand::<
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
        > {
            __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperand::<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        };
        apply_3::<
            *mut BytecodeOperandsBaseForEachOperandClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1, Func>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            >,
            BytecodeOperandsBaseForEachOperandClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1, Func>,
            *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperand<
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
        >(
            &mut BytecodeOperandsBaseForEachOperandClosureJumpTarget::<BC, OP_TYPES0, OP_TYPES1, Func> { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, const N: i32, const M: i32, const K: i32>(
        f: *mut BytecodeWriterEmitClosureLabel<BC, T>,
    ) where
        BytecodeWriter: EmitOperand<T, OP_TYPES0> + EmitOperand<T, OP_TYPES1>,
    {
        BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget::<
            BC,
            OP_TYPES0,
            OP_TYPES1,
            BytecodeWriterEmitClosureLabel<BC, T>,
        >::call::<N, M, K>(
            &BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget::<
                BC,
                OP_TYPES0,
                OP_TYPES1,
                BytecodeWriterEmitClosureLabel<BC, T>,
            > {
                f,
            },
            integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
    ) {
        Self::for_each_operand::<
            BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1>,
            T,
            N,
            M,
            0,
            0,
            0,
            0,
        >(&mut BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget::<BC, OP_TYPES0, OP_TYPES1> { f });
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES2: u8> BytecodeOperandsBase_3<BC, OP_TYPES2> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> basic_string_view<i8, CharTraitsI8>
    where
        U: Name_5<T>,
    {
        <U as Name_5<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<
        Func: Copy,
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
        f: *mut Func,
    ) where
        BytecodeOperandsBaseForEachOperandClosure_3<BC, OP_TYPES2, Func>:
            Call_9<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
    {
        let filtered_ops = tuple_9::<
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            TupleImplBytecodeOperandNamesOperand1<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            >,
        > {
            __base: TupleImplBytecodeOperandNamesOperand1::<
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
            *mut BytecodeOperandsBaseForEachOperandClosure_3<BC, OP_TYPES2, Func>,
            *const tuple_9<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                TupleImplBytecodeOperandNamesOperand1<
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                >,
            >,
            BytecodeOperandsBaseForEachOperandClosure_3<BC, OP_TYPES2, Func>,
            *const tuple_9<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                TupleImplBytecodeOperandNamesOperand1<
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                >,
            >,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
        >(
            &mut BytecodeOperandsBaseForEachOperandClosure_3::<BC, OP_TYPES2, Func> { f }, &raw const filtered_ops
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        f: *mut BytecodeWriterEmitClosure_3<BC, T>,
    ) where
        BytecodeWriter: EmitOperand<T, OP_TYPES2>,
    {
        BytecodeOperandsBaseForEachOperandWithIndexClosure_3::<BC, OP_TYPES2, BytecodeWriterEmitClosure_3<BC, T>>::call::<
            N,
            M,
            K,
            L,
        >(
            &BytecodeOperandsBaseForEachOperandWithIndexClosure_3::<BC, OP_TYPES2, BytecodeWriterEmitClosure_3<BC, T>> {
                f,
            },
            IntegerSequenceUsize1 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
    ) {
        Self::for_each_operand::<
            BytecodeOperandsBaseForEachOperandOfTypeClosure_2<BC, OP_TYPES2>,
            T,
            N,
            M,
            K,
            L,
            0,
            0,
            0,
            0,
        >(&mut BytecodeOperandsBaseForEachOperandOfTypeClosure_2::<BC, OP_TYPES2> { f });
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OP_TYPES3: u8> BytecodeOperandsBaseChar<BC, OP_TYPES3> {
    #[inline]
    pub unsafe fn name<T: Copy, U: Copy>(op: T) -> basic_string_view<i8, CharTraitsI8>
    where
        U: Name_4<T>,
    {
        <U as Name_4<T>>::name(op)
    }

    #[inline]
    pub unsafe fn for_each_operand<
        Func: Copy,
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        f: *mut Func,
    ) where
        BytecodeOperandsBaseForEachOperandClosureChar<BC, OP_TYPES3, Func>:
            Call_10<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3>,
    {
        let filtered_ops = tuple_10::<
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            TupleImplBytecodeOperandNamesOperand0<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
            >,
        > {
            __base: TupleImplBytecodeOperandNamesOperand0::<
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
            *mut BytecodeOperandsBaseForEachOperandClosureChar<BC, OP_TYPES3, Func>,
            *const tuple_10<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                TupleImplBytecodeOperandNamesOperand0<
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                >,
            >,
            BytecodeOperandsBaseForEachOperandClosureChar<BC, OP_TYPES3, Func>,
            *const tuple_10<
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                integral_constant<T>,
                TupleImplBytecodeOperandNamesOperand0<
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                    integral_constant<T>,
                >,
            >,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
        >(
            &mut BytecodeOperandsBaseForEachOperandClosureChar::<BC, OP_TYPES3, Func> { f }, &raw const filtered_ops
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosureU32<BC>)
    where
        BytecodeWriter: EmitOperand<u32, OP_TYPES3>,
    {
        BytecodeOperandsBaseForEachOperandWithIndexClosureChar::<BC, OP_TYPES3>::call(
            &BytecodeOperandsBaseForEachOperandWithIndexClosureChar::<BC, OP_TYPES3> { f },
            IntegerSequence0_2_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
    ) {
        Self::for_each_operand::<
            BytecodeOperandsBaseForEachOperandOfTypeClosureChar<BC, OP_TYPES3>,
            T,
            N,
            M,
            K,
            L,
            0,
            0,
            0,
        >(&mut BytecodeOperandsBaseForEachOperandOfTypeClosureChar::<BC, OP_TYPES3> { f });
    }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32>(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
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
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::get::<T, N>(
            PrimitiveArrayBaseTrustedByteArray::begin(
                bytecode.arrow().arrow().arrow() as *mut PrimitiveArrayBaseTrustedByteArray
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_2<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }> {
    #[inline]
    pub unsafe fn for_each_operand_for_each_operand_of_type_closure(
        f: *mut BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<{ Bytecode::PushBacktrack as u8 }>,
    ) {
        let filtered_ops =
            TupleBytecodeOperandNamesOperand_2::<integral_constant<BytecodeOperandNamesOperandPushBacktrack>> {
                __base: TupleImplIntegerSequenceBytecodeOperandNamesOperand::<
                    integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            };
        tuple::apply_for_each_operand_closure(
            &mut BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn for_each_operand_of_type_push_backtrack(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::PushBacktrack as u8 }>,
    ) {
        Self::for_each_operand_for_each_operand_of_type_closure(
            &mut BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2::<{ Bytecode::PushBacktrack as u8 }> { f },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosure_2<const BC: u8, const OP_TYPES0: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosure<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosureJumpTarget<
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
    Func,
> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosureChar<const BC: u8, const OP_TYPES3: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosure_3<const BC: u8, const OP_TYPES2: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<Func> {
    pub f: *mut Func,
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8>
    BytecodeOperandsBaseForEachOperandClosure<
        BC,
        OP_TYPES0,
        OP_TYPES1,
        BytecodeOperandsBaseForEachOperandOfTypeClosure<BC, OP_TYPES0, OP_TYPES1>,
    >
{
    #[inline]
    pub unsafe fn call_2<T: Copy, const N: i32, const M: i32>(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosure::<BC, OP_TYPES0, OP_TYPES1>::call::<N, M>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8>
    BytecodeOperandsBaseForEachOperandClosure<BC, OP_TYPES0, OP_TYPES1, RegExpBytecodeDisassembleSingleClosure<BC>>
{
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
}

impl<const BC: u8, const OP_TYPES0: u8, Func: Copy> BytecodeOperandsBaseForEachOperandClosure_2<BC, OP_TYPES0, Func> {
    #[inline]
    pub unsafe fn call<T: Copy, const N: i32>(this: *const Self, ops: integral_constant<T>)
    where
        Func: Call_4<N>,
    {
        <Func as Call_4<N>>::call((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8>
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        BC,
        OP_TYPES0,
        OP_TYPES1,
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1>,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: i32, const M: i32>(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::call::<N, M>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8>
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        BC,
        OP_TYPES0,
        OP_TYPES1,
        RegExpBytecodeDisassembleSingleClosure<BC>,
    >
{
    #[inline]
    pub unsafe fn call_2<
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
}

impl
    BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd::call((*this).f);
    }
}

impl
    BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::character as i32 },
            2,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::minus as i32 },
            4,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::mask as i32 },
            6,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call_check_not_character_after_minus_and((*this).f);
    }
}

impl BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure {
    #[inline]
    pub unsafe fn call_for_each_operand_of_type_closure(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandPushBacktrack>,
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2::<{ Bytecode::PushBacktrack as u8 }>::call_label(
            (*this).f,
        );
    }
}

impl<const BC: u8, const OP_TYPES2: u8>
    BytecodeOperandsBaseForEachOperandClosure_3<
        BC,
        OP_TYPES2,
        BytecodeOperandsBaseForEachOperandOfTypeClosure_2<BC, OP_TYPES2>,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosure_2::<BC, OP_TYPES2>::call::<N, M>((*this).f);
        BytecodeOperandsBaseForEachOperandOfTypeClosure_2::<BC, OP_TYPES2>::call::<K, L>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES2: u8>
    BytecodeOperandsBaseForEachOperandClosure_3<BC, OP_TYPES2, RegExpBytecodeDisassembleSingleClosure<BC>>
{
    #[inline]
    pub unsafe fn call_2<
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
            Call_12<N, 2> + Call_12<M, 4> + Call_16<K> + Call_15<L> + Call_13<N2, N2_2> + Call_13<N2_3, N2_4>,
    {
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_12<N, 2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_12<M, 4>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_16<K>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_15<L>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_13<N2, N2_2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_13<N2_3, N2_4>>::call((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES3: u8>
    BytecodeOperandsBaseForEachOperandClosureChar<
        BC,
        OP_TYPES3,
        BytecodeOperandsBaseForEachOperandOfTypeClosureChar<BC, OP_TYPES3>,
    >
{
    #[inline]
    pub unsafe fn call<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
        ops_4: integral_constant<T>,
        ops_5: integral_constant<T>,
        ops_6: integral_constant<T>,
        ops_7: integral_constant<T>,
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosureChar::<BC, OP_TYPES3>::call::<N, M>((*this).f);
        BytecodeOperandsBaseForEachOperandOfTypeClosureChar::<BC, OP_TYPES3>::call::<K, L>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES3: u8>
    BytecodeOperandsBaseForEachOperandClosureChar<BC, OP_TYPES3, RegExpBytecodeDisassembleSingleClosure<BC>>
{
    #[inline]
    pub unsafe fn call_2<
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
            Call_8<N, 2> + Call_8<M, 4> + Call_3<K> + Call_3<L> + Call_14<N2> + Call_3<N2_2> + Call_3<N2_3>,
    {
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_8<N, 2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_8<M, 4>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<K>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<L>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_14<N2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<N2_2>>::call((*this).f);
        <RegExpBytecodeDisassembleSingleClosure<BC> as Call_3<N2_3>>::call((*this).f);
    }
}

impl
    BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked,
    >
{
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
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_match1 as i32 },
            36,
        >((*this).f);
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_match2 as i32 },
            40,
        >((*this).f);
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_failure as i32 },
            44,
        >((*this).f);
    }
}

impl
    BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
    >
{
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
    ) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::cp_offset as i32 },
            2,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::advance_by as i32 },
            4,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::both_chars as i32 },
            8,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::both_mask as i32 },
            12,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_skip_until_one_of_masked((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::chars1 as i32 },
            20,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::mask1 as i32 },
            24,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::chars2 as i32 },
            28,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::mask2 as i32 },
            32,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_match1 as i32 },
            36,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_match2 as i32 },
            40,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked::on_failure as i32 },
            44,
        >((*this).f);
    }
}

impl
    BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3,
    >
{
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
    ) {
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc1_on_failure as i32 },
            28,
        >((*this).f);
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc5_on_equal as i32 },
            64,
        >((*this).f);
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc6_on_equal as i32 },
            76,
        >((*this).f);
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::fallthrough_jump_target as i32 },
            88,
        >((*this).f);
    }
}

impl
    BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
    >
{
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
    ) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc0_cp_offset as i32 },
            2,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc0_advance_by as i32 },
            4,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_skip_until_one_of_masked3((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc1_bounds_check_offset as i32 },
            24,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc1_on_failure as i32 },
            28,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc1_cp_offset as i32 },
            32,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc2_characters as i32 },
            36,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc2_mask as i32 },
            40,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc3_by as i32 },
            44,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc4_bounds_check_offset as i32 },
            48,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc4_cp_offset as i32 },
            52,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc5_characters as i32 },
            56,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc5_mask as i32 },
            60,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc5_on_equal as i32 },
            64,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc6_characters as i32 },
            68,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc6_mask as i32 },
            72,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc6_on_equal as i32 },
            76,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc7_characters as i32 },
            80,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc7_mask as i32 },
            84,
        >((*this).f);
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            { BytecodeOperandNamesOperandSkipUntilOneOfMasked3::fallthrough_jump_target as i32 },
            88,
        >((*this).f);
    }
}

impl<const BC: u8> BytecodeOperandsBase_4<BC> {
    #[inline]
    pub unsafe fn for_each_operand_with_index(f: *mut BytecodeWriterEmitClosure_4<BC>) {
        BytecodeOperandsBaseForEachOperandWithIndexClosure_4::<BC>::call(
            &BytecodeOperandsBaseForEachOperandWithIndexClosure_4::<BC> { f },
            integer_sequence::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosure<
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
    Func,
> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosure_3<const BC: u8, const OP_TYPES2: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
    Func,
> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosure_2<const BC: u8, const OP_TYPES0: u8, Func> {
    pub f: *mut Func,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosure_4<const BC: u8> {
    pub f: *mut BytecodeWriterEmitClosure_4<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosureChar<const BC: u8, const OP_TYPES3: u8> {
    pub f: *mut BytecodeWriterEmitClosureU32<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked3 {
    pub f: *mut BytecodeWriterEmitClosureSkipUntilOneOfMasked3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked {
    pub f: *mut BytecodeWriterEmitClosureSkipUntilOneOfMasked,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd {
    pub f: *mut BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd,
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy, U: Copy>
    BytecodeOperandsBaseForEachOperandWithIndexClosure<BC, OP_TYPES0, OP_TYPES1, BytecodeWriterEmitClosure<BC, T, U>>
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32>(this: *const Self, p1: IntegerSequence0<usize>)
    where
        BytecodeWriter: EmitOperand<T, OP_TYPES0> + EmitOperand<U, OP_TYPES1>,
    {
        // Operand
        // Index
        BytecodeWriterEmitClosure::<BC, T, U>::call::<N, T, 0, OP_TYPES0>((*this).f);
        BytecodeWriterEmitClosure::<BC, T, U>::call::<M, U, 1, OP_TYPES1>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, T: Copy>
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<BC, OP_TYPES0, BytecodeWriterEmitClosure_2<BC, T>>
{
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self, p1: IntegerSequenceUsize)
    where
        BytecodeWriter: EmitOperand<T, OP_TYPES0>,
    {
        // Operand
        // Index
        BytecodeWriterEmitClosure_2::<BC, T>::call::<N, OP_TYPES0>((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy>
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        BC,
        OP_TYPES0,
        OP_TYPES1,
        BytecodeWriterEmitClosureLabel<BC, T>,
    >
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32, const K: i32>(this: *const Self, p1: integer_sequence_2<usize>)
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

impl BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: IntegerSequence0_2<usize>) {
        // Operand
        // Index
        BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd::call::<2, u16, 0, { BytecodeOperandType::Char as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd::call::<4, u16, 1, { BytecodeOperandType::Char as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd::call::<6, u16, 2, { BytecodeOperandType::Char as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureCheckNotCharacterAfterMinusAnd::call::<
            8,
            *mut Label,
            3,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
    }
}

impl<const BC: u8> BytecodeOperandsBaseForEachOperandWithIndexClosure_4<BC> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: integer_sequence<usize>) {}
}

impl<const BC: u8, const OP_TYPES2: u8, T: Copy>
    BytecodeOperandsBaseForEachOperandWithIndexClosure_3<BC, OP_TYPES2, BytecodeWriterEmitClosure_3<BC, T>>
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32, const K: i32, const L: i32>(
        this: *const Self,
        p1: IntegerSequenceUsize1,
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

impl<const BC: u8, const OP_TYPES3: u8> BytecodeOperandsBaseForEachOperandWithIndexClosureChar<BC, OP_TYPES3> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: IntegerSequence0_2_2<usize>)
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

impl BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: IntegerSequenceUsize1_6) {
        // Operand
        // Index
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<2, i32, 0, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<4, i32, 1, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<8, u32, 2, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<12, u32, 3, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<
            16,
            i32,
            4,
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<20, u32, 5, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<24, u32, 6, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<28, u32, 7, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<32, u32, 8, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<
            36,
            *mut Label,
            9,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<
            40,
            *mut Label,
            10,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked::call::<
            44,
            *mut Label,
            11,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
    }
}

impl BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilOneOfMasked3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: IntegerSequenceUsize1_6_3) {
        // Operand
        // Index
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<2, i32, 0, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<4, i32, 1, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<
            8,
            Handle<ByteArray>,
            2,
            { BytecodeOperandType::BitTable as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<
            24,
            i32,
            3,
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<
            28,
            *mut Label,
            4,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<32, i32, 5, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<36, u32, 6, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<40, u32, 7, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<44, i32, 8, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<
            48,
            i32,
            9,
            { BytecodeOperandType::BoundsCheckOffset as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<52, i32, 10, { BytecodeOperandType::Offset as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<56, u32, 11, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<60, u32, 12, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<
            64,
            *mut Label,
            13,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<68, u32, 14, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<72, u32, 15, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<
            76,
            *mut Label,
            16,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<80, u32, 17, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<84, u32, 18, { BytecodeOperandType::Uint32 as u8 }>(
            (*this).f,
        );
        BytecodeWriterEmitClosureSkipUntilOneOfMasked3::call::<
            88,
            *mut Label,
            19,
            { BytecodeOperandType::JumpTarget as u8 },
        >((*this).f);
    }
}

impl<const BC: u8> BytecodeOperandsBase_2<BC, { BytecodeOperandType::JumpTarget as u8 }> {
    #[inline]
    pub unsafe fn for_each_operand_of_type<T: Copy, const N: i32>(f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>) {
        Self::for_each_operand::<BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<BC>, T, N>(
            &mut BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2::<BC> { f },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosure<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8> {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
> {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3 {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosureChar<const BC: u8, const OP_TYPES3: u8> {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosure_2<const BC: u8, const OP_TYPES2: u8> {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<const BC: u8> {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked {
    pub f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8>
    BytecodeOperandsBaseForEachOperandOfTypeClosure<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline]
    pub unsafe fn call<const OPERAND: i32, const N: i32>(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<BC>::call::<BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>, OPERAND, N>(
            (*this).f,
        );
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8>
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline]
    pub unsafe fn call<const OPERAND: i32, const N: i32>(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<BC>::call::<
            BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>,
            OPERAND,
            N,
        >((*this).f);
    }
}

impl<const BC: u8> BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<BC> {
    #[inline]
    pub unsafe fn call<const OPERAND: i32>(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<BC>::call::<
            BytecodeOperandsBase_2<BC, { BytecodeOperandType::JumpTarget as u8 }>,
            OPERAND,
            4,
        >((*this).f);
    }
}

impl BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>::call::<
            BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd,
            { BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::on_not_equal as i32 },
            8,
        >((*this).f);
    }
}

impl BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<{ Bytecode::PushBacktrack as u8 }> {
    #[inline]
    pub unsafe fn call_label(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<{ Bytecode::PushBacktrack as u8 }>::call_label((*this).f);
    }
}

impl<const BC: u8, const OP_TYPES2: u8> BytecodeOperandsBaseForEachOperandOfTypeClosure_2<BC, OP_TYPES2> {
    #[inline]
    pub unsafe fn call<const OPERAND: i32, const N: i32>(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<BC>::call::<BytecodeOperandsBase_3<BC, OP_TYPES2>, OPERAND, N>(
            (*this).f,
        );
    }
}

impl<const BC: u8, const OP_TYPES3: u8> BytecodeOperandsBaseForEachOperandOfTypeClosureChar<BC, OP_TYPES3> {
    #[inline]
    pub unsafe fn call<const OPERAND: i32, const N: i32>(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<BC>::call::<BytecodeOperandsBaseChar<BC, OP_TYPES3>, OPERAND, N>(
            (*this).f,
        );
    }
}

impl BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked {
    #[inline]
    pub unsafe fn call<const OPERAND: i32, const N: i32>(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<{ Bytecode::SkipUntilOneOfMasked as u8 }>::call::<
            BytecodeOperandsBaseSkipUntilOneOfMasked,
            OPERAND,
            N,
        >((*this).f);
    }
}

impl BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3 {
    #[inline]
    pub unsafe fn call<const OPERAND: i32, const N: i32>(this: *const Self) {
        CodeGeneratorPreVisitBytecodesClosure::<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>::call::<
            BytecodeOperandsBaseSkipUntilOneOfMasked3,
            OPERAND,
            N,
        >((*this).f);
    }
}

pub trait ForEachOperand<
    T,
    U,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
>: Sized
{
    unsafe fn for_each_operand(f: *mut T);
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
> ForEachOperand<Func, T, N, M, K, L, 0, 0, 0, 0> for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
where
    BytecodeOperandsBaseForEachOperandClosure<BC, OP_TYPES0, OP_TYPES1, Func>: iterator::Call<
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            integral_constant<T>,
            N,
            M,
            K,
            L,
        >,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand::<Func, T, N, M, K, L>(f)
    }
}

impl<Func: Copy, const BC: u8, const OP_TYPES0: u8, T: Copy, const N: i32>
    ForEachOperand<Func, T, N, 0, 0, 0, 0, 0, 0, 0> for BytecodeOperandsBase_2<BC, OP_TYPES0>
where
    Func: Call_4<N>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBase_2::<BC, OP_TYPES0>::for_each_operand::<Func, T, N>(f)
    }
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
    const N2: i32,
    const N2_2: i32,
> ForEachOperand<Func, T, N, M, K, L, N2, N2_2, 0, 0> for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
where
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1, Func>:
        Call_6<integral_constant<T>, integral_constant<T>, integral_constant<T>, N, M, K, L, N2, N2_2>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand::<Func, T, N, M, K, L, N2, N2_2>(f)
    }
}

impl<Func: Copy> ForEachOperand<Func, (), 0, 0, 0, 0, 0, 0, 0, 0> for BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd
where
    BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<Func>: Call_5<
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
            integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        >,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::for_each_operand::<Func>(f)
    }
}

impl<
    Func: Copy,
    const BC: u8,
    const OP_TYPES2: u8,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
> ForEachOperand<Func, T, N, M, K, L, N2, N2_2, N2_3, N2_4> for BytecodeOperandsBase_3<BC, OP_TYPES2>
where
    BytecodeOperandsBaseForEachOperandClosure_3<BC, OP_TYPES2, Func>:
        Call_9<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBase_3::<BC, OP_TYPES2>::for_each_operand::<Func, T, N, M, K, L, N2, N2_2, N2_3, N2_4>(f)
    }
}

impl<
    Func: Copy,
    const BC: u8,
    const OP_TYPES3: u8,
    T: Copy,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
> ForEachOperand<Func, T, N, M, K, L, N2, N2_2, N2_3, 0> for BytecodeOperandsBaseChar<BC, OP_TYPES3>
where
    BytecodeOperandsBaseForEachOperandClosureChar<BC, OP_TYPES3, Func>:
        Call_10<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3>,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::for_each_operand::<Func, T, N, M, K, L, N2, N2_2, N2_3>(f)
    }
}

impl<Func: Copy> ForEachOperand<Func, (), 0, 0, 0, 0, 0, 0, 0, 0> for BytecodeOperandsBaseSkipUntilOneOfMasked
where
    BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<Func>: Call_7<
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
            integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        >,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) { BytecodeOperandsBaseSkipUntilOneOfMasked::for_each_operand::<Func>(f) }
}

impl<Func: Copy> ForEachOperand<Func, (), 0, 0, 0, 0, 0, 0, 0, 0> for BytecodeOperandsBaseSkipUntilOneOfMasked3
where
    BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<Func>: Call_11,
{
    #[inline(always)]
    unsafe fn for_each_operand(f: *mut Func) { BytecodeOperandsBaseSkipUntilOneOfMasked3::for_each_operand::<Func>(f) }
}

pub type BytecodeOperandsBaseForEachOperandClosureWriteStackPointerToRegister =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::WriteStackPointerToRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteStackPointerToRegister as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureIfRegisterEqPosForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::IfRegisterEqPos as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureIfRegisterEqPos,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureLoad2CurrentCharsForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::Load2CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureLoad2CurrentChars,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRef as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRef,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterNotInRangeForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckCharacterNotInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterNotInRange,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAndCheck4CharsRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::AndCheck4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheck4Chars as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilGtOrNotBitInTableForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureChar<
        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
        { BytecodeOperandType::BitTable as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureChar<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterGTRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckCharacterGT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterGT as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosurePopRegister = BytecodeOperandsBaseForEachOperandClosure_2<
    { Bytecode::PopRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PopRegister as u8 }>,
>;

pub type BytecodeOperandsBaseForEachOperandClosureLoadCurrentCharacterUnchecked =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::LoadCurrentCharacterUnchecked as u8 },
        { BytecodeOperandType::Offset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterAfterAndForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterAfterAnd,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureBacktrack = BytecodeOperandsBaseForEachOperandClosure_2<
    { Bytecode::Backtrack as u8 },
    { BytecodeOperandType::Int16 as u8 },
    RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Backtrack as u8 }>,
>;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCase as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCase,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckSpecialClassRangesRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckSpecialClassRanges as u8 },
        { BytecodeOperandType::StandardCharacterSet as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckSpecialClassRanges as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterLTRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckCharacterLT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterLT as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterGTForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckCharacterGT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterGT,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilCharOrCharForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureChar<
        { Bytecode::SkipUntilCharOrChar as u8 },
        { BytecodeOperandType::Char as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureChar<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckAtStartForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckAtStart as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckAtStart,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckPositionRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckPosition as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckPosition as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckSpecialClassRangesForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckSpecialClassRanges as u8 },
        { BytecodeOperandType::StandardCharacterSet as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckSpecialClassRanges,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilBitInTableRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure_3<
        { Bytecode::SkipUntilBitInTable as u8 },
        { BytecodeOperandType::BitTable as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureReadStackPointerFromRegister =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::ReadStackPointerFromRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadStackPointerFromRegister as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckFixedLengthLoopForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::CheckFixedLengthLoop as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<{ Bytecode::CheckFixedLengthLoop as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilBitInTableForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure_3<
        { Bytecode::SkipUntilBitInTable as u8 },
        { BytecodeOperandType::BitTable as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosure_2<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterInRangeRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckCharacterInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterAfterAndRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureLoad2CurrentCharsUnchecked =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::Load2CurrentCharsUnchecked as u8 },
        { BytecodeOperandType::Offset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentCharsUnchecked as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAdvanceCpAndGotoRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::AdvanceCpAndGoto as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCpAndGoto as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAndCheckNot4CharsForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::AndCheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureAndCheckNot4Chars,
    >;

pub type BytecodeOperandsBaseForEachOperandClosurePushRegister = BytecodeOperandsBaseForEachOperandClosure<
    { Bytecode::PushRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::StackCheckFlag as u8 },
    RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushRegister as u8 }>,
>;

pub type BytecodeOperandsBaseForEachOperandClosureLoad4CurrentCharsForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::Load4CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureLoad4CurrentChars,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseUnicodeRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSetCurrentPositionFromEnd =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::SetCurrentPositionFromEnd as u8 },
        { BytecodeOperandType::Offset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetCurrentPositionFromEnd as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAdvanceCurrentPosition = BytecodeOperandsBaseForEachOperandClosure_2<
    { Bytecode::AdvanceCurrentPosition as u8 },
    { BytecodeOperandType::Offset as u8 },
    RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCurrentPosition as u8 }>,
>;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterAndRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckNotCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheck4CharsRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::Check4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Check4Chars as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilCharAndForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureChar<
        { Bytecode::SkipUntilCharAnd as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureChar<
            { Bytecode::SkipUntilCharAnd as u8 },
            { BytecodeOperandType::Uint32 as u8 },
        >,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckBitInTableRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckBitInTable as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        { BytecodeOperandType::BitTable as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckBitInTable as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterAndForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckNotCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterAnd,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureWriteCurrentPositionToRegister =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::WriteCurrentPositionToRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Offset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckPositionForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckPosition as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckPosition,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilCharForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure_3<
        { Bytecode::SkipUntilChar as u8 },
        { BytecodeOperandType::Char as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosure_2<
            { Bytecode::SkipUntilChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilCharRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure_3<
        { Bytecode::SkipUntilChar as u8 },
        { BytecodeOperandType::Char as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureLoad4CurrentCharsUnchecked =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::Load4CurrentCharsUnchecked as u8 },
        { BytecodeOperandType::Offset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentCharsUnchecked as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureIfRegisterEqPosRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::IfRegisterEqPos as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterEqPos as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAdvanceCpAndGotoForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::AdvanceCpAndGoto as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureAdvanceCpAndGoto,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRef as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRef as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacter as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterInRangeForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckCharacterInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterInRange,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckFixedLengthLoopRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::CheckFixedLengthLoop as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckFixedLengthLoop as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureIfRegisterGERegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::IfRegisterGE as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureIfRegisterLTRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::IfRegisterLT as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureReadCurrentPositionFromRegister =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::ReadCurrentPositionFromRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadCurrentPositionFromRegister as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureLoad2CurrentCharsRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::Load2CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseUnicodeBackwardRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheck4CharsForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::Check4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheck4Chars,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilCharOrCharRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureChar<
        { Bytecode::SkipUntilCharOrChar as u8 },
        { BytecodeOperandType::Char as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilGtOrNotBitInTableRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureChar<
        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
        { BytecodeOperandType::BitTable as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureIfRegisterGEForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::IfRegisterGE as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureIfRegisterGE,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureLoad4CurrentCharsRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::Load4CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureGoToForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::GoTo as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<{ Bytecode::GoTo as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseUnicodeForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCaseUnicode,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseBackwardRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacter,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureLoadCurrentCharacterForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::LoadCurrentCharacter as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureLoadCurrentCharacter,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckBitInTableForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckBitInTable as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        { BytecodeOperandType::BitTable as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckBitInTable,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSkipUntilCharAndRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureChar<
        { Bytecode::SkipUntilCharAnd as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterNotInRangeRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::CheckCharacterNotInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureGoToRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::GoTo as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::GoTo as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterLTForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckCharacterLT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterLT,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacter,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureClearRegisters = BytecodeOperandsBaseForEachOperandClosure<
    { Bytecode::ClearRegisters as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Register as u8 },
    RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ClearRegisters as u8 }>,
>;

pub type BytecodeOperandsBaseForEachOperandClosureCheckCharacterRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacter as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefBackwardRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefBackward as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAdvanceRegister = BytecodeOperandsBaseForEachOperandClosure<
    { Bytecode::AdvanceRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Offset as u8 },
    RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceRegister as u8 }>,
>;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotAtStartRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotAtStart as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotAtStart as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefBackwardForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefBackward,
    >;

pub type BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::PushBacktrack as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<{ Bytecode::PushBacktrack as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotAtStartForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotAtStart as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotAtStart,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureSetRegister = BytecodeOperandsBaseForEachOperandClosure<
    { Bytecode::SetRegister as u8 },
    { BytecodeOperandType::Register as u8 },
    { BytecodeOperandType::Int32 as u8 },
    RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetRegister as u8 }>,
>;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseUnicodeBackwardForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCaseUnicodeBackward,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNot4CharsRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNot4Chars as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckAtStartRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckAtStart as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckAtStart as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosurePushBacktrackRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure_2<
        { Bytecode::PushBacktrack as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushBacktrack as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAndCheckNot4CharsRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::AndCheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheckNot4Chars as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureAndCheck4CharsForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::AndCheck4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureAndCheck4Chars,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCase as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }>,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureIfRegisterLTForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::IfRegisterLT as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureIfRegisterLT,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNotBackRefNoCaseBackwardForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCaseBackward,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureCheckNot4CharsForEachOperandOfTypeClosure =
    BytecodeOperandsBaseForEachOperandClosure<
        { Bytecode::CheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNot4Chars,
    >;

pub type BytecodeOperandsBaseForEachOperandClosureLoadCurrentCharacterRegExpBytecodeDisassembleSingleClosure =
    BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        { Bytecode::LoadCurrentCharacter as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }>,
    >;

pub trait Call_6<
    T,
    ops_auto0,
    ops_auto1,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
>: Sized
{
    unsafe fn call(this: *const Self, ops: T, ops_2: ops_auto0, ops_3: ops_auto1);
}

pub trait Call_5<T, U, args_auto2, args_auto3>: Sized {
    unsafe fn call(this: *const Self, args: T, args_2: U, args_3: args_auto2, args_4: args_auto3);
}

pub trait Call_9<
    T,
    ops_auto0,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
>: Sized
{
    unsafe fn call(
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
    );
}

pub trait Call_10<
    T,
    ops_auto0,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
>: Sized
{
    unsafe fn call(
        this: *const Self,
        ops: ops_auto0,
        ops_2: ops_auto0,
        ops_3: ops_auto0,
        ops_4: ops_auto0,
        ops_5: ops_auto0,
        ops_6: ops_auto0,
        ops_7: ops_auto0,
    );
}

pub trait Call_7<T, U, V, ops_auto0, ops_auto1>: Sized {
    unsafe fn call(
        this: *const Self,
        ops: T,
        ops_2: T,
        ops_3: T,
        ops_4: U,
        ops_5: V,
        ops_6: V,
        ops_7: V,
        ops_8: V,
        ops_9: V,
        ops_10: V,
        ops_11: ops_auto0,
        ops_12: ops_auto1,
    );
}

pub trait Call_11: Sized {
    unsafe fn call(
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
    );
}

impl<T: Copy, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N: i32, const M: i32>
    iterator::Call<integral_constant<T>, integral_constant<T>, integral_constant<T>, integral_constant<T>, N, M, 0, 0>
    for BytecodeOperandsBaseForEachOperandClosure<
        BC,
        OP_TYPES0,
        OP_TYPES1,
        BytecodeOperandsBaseForEachOperandOfTypeClosure<BC, OP_TYPES0, OP_TYPES1>,
    >
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>, ops_2: integral_constant<T>) {
        BytecodeOperandsBaseForEachOperandClosure::<
            BC,
            OP_TYPES0,
            OP_TYPES1,
            BytecodeOperandsBaseForEachOperandOfTypeClosure<BC, OP_TYPES0, OP_TYPES1>,
        >::call_2::<T, N, M>(this, ops, ops_2)
    }
}

impl<
    T: Copy,
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
> iterator::Call<integral_constant<T>, integral_constant<T>, integral_constant<T>, integral_constant<T>, N, M, K, L>
    for BytecodeOperandsBaseForEachOperandClosure<BC, OP_TYPES0, OP_TYPES1, RegExpBytecodeDisassembleSingleClosure<BC>>
where
    RegExpBytecodeDisassembleSingleClosure<BC>: Call<N, M> + Call<K, L>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>, ops_2: integral_constant<T>) {
        BytecodeOperandsBaseForEachOperandClosure::<BC, OP_TYPES0, OP_TYPES1, RegExpBytecodeDisassembleSingleClosure<BC>>::call::<T, N, M, K, L>(this, ops, ops_2)
    }
}

impl<T: Copy, const BC: u8, const OP_TYPES0: u8, Func: Copy, const N: i32>
    js_operator::Call<integral_constant<T>, integral_constant<T>, N, 0, ()>
    for BytecodeOperandsBaseForEachOperandClosure_2<BC, OP_TYPES0, Func>
where
    Func: Call_4<N>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, ops: integral_constant<T>) {
        BytecodeOperandsBaseForEachOperandClosure_2::<BC, OP_TYPES0, Func>::call::<T, N>(this, ops)
    }
}

impl<T: Copy, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N: i32, const M: i32>
    Call_6<integral_constant<T>, integral_constant<T>, integral_constant<T>, N, M, 0, 0, 0, 0>
    for BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        BC,
        OP_TYPES0,
        OP_TYPES1,
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<T>,
        ops_2: integral_constant<T>,
        ops_3: integral_constant<T>,
    ) {
        BytecodeOperandsBaseForEachOperandClosureJumpTarget::<
            BC,
            OP_TYPES0,
            OP_TYPES1,
            BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<BC, OP_TYPES0, OP_TYPES1>,
        >::call::<T, N, M>(this, ops, ops_2, ops_3)
    }
}

impl<
    T: Copy,
    const BC: u8,
    const OP_TYPES0: u8,
    const OP_TYPES1: u8,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
> Call_6<integral_constant<T>, integral_constant<T>, integral_constant<T>, N, M, K, L, N2, N2_2>
    for BytecodeOperandsBaseForEachOperandClosureJumpTarget<
        BC,
        OP_TYPES0,
        OP_TYPES1,
        RegExpBytecodeDisassembleSingleClosure<BC>,
    >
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
        BytecodeOperandsBaseForEachOperandClosureJumpTarget::<
            BC,
            OP_TYPES0,
            OP_TYPES1,
            RegExpBytecodeDisassembleSingleClosure<BC>,
        >::call_2::<T, N, M, K, L, N2, N2_2>(this, ops, ops_2, ops_3)
    }
}

impl
    Call_5<
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    >
    for BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<
        BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) {
        BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd::<
            BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterMinusAnd,
        >::call(this, ops, ops_2, ops_3, ops_4)
    }
}

impl
    Call_5<
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    >
    for BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd<
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        ops: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_2: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_3: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
        ops_4: integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>,
    ) {
        BytecodeOperandsBaseForEachOperandClosureCheckNotCharacterAfterMinusAnd::<
            RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
        >::call(this, ops, ops_2, ops_3, ops_4)
    }
}

impl<T: Copy, const BC: u8, const OP_TYPES2: u8, const N: i32, const M: i32, const K: i32, const L: i32>
    Call_9<T, integral_constant<T>, N, M, K, L, 0, 0, 0, 0>
    for BytecodeOperandsBaseForEachOperandClosure_3<
        BC,
        OP_TYPES2,
        BytecodeOperandsBaseForEachOperandOfTypeClosure_2<BC, OP_TYPES2>,
    >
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
        BytecodeOperandsBaseForEachOperandClosure_3::<
            BC,
            OP_TYPES2,
            BytecodeOperandsBaseForEachOperandOfTypeClosure_2<BC, OP_TYPES2>,
        >::call::<T, N, M, K, L>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6)
    }
}

impl<
    T: Copy,
    const BC: u8,
    const OP_TYPES2: u8,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
    const N2_4: i32,
> Call_9<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3, N2_4>
    for BytecodeOperandsBaseForEachOperandClosure_3<BC, OP_TYPES2, RegExpBytecodeDisassembleSingleClosure<BC>>
where
    RegExpBytecodeDisassembleSingleClosure<BC>:
        Call_12<N, 2> + Call_12<M, 4> + Call_16<K> + Call_15<L> + Call_13<N2, N2_2> + Call_13<N2_3, N2_4>,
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
        BytecodeOperandsBaseForEachOperandClosure_3::<BC, OP_TYPES2, RegExpBytecodeDisassembleSingleClosure<BC>>::call_2::<
            T,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            N2_3,
            N2_4,
        >(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6)
    }
}

impl<T: Copy, const BC: u8, const OP_TYPES3: u8, const N: i32, const M: i32, const K: i32, const L: i32>
    Call_10<T, integral_constant<T>, N, M, K, L, 0, 0, 0>
    for BytecodeOperandsBaseForEachOperandClosureChar<
        BC,
        OP_TYPES3,
        BytecodeOperandsBaseForEachOperandOfTypeClosureChar<BC, OP_TYPES3>,
    >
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
        BytecodeOperandsBaseForEachOperandClosureChar::<
            BC,
            OP_TYPES3,
            BytecodeOperandsBaseForEachOperandOfTypeClosureChar<BC, OP_TYPES3>,
        >::call::<T, N, M, K, L>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

impl<
    T: Copy,
    const BC: u8,
    const OP_TYPES3: u8,
    const N: i32,
    const M: i32,
    const K: i32,
    const L: i32,
    const N2: i32,
    const N2_2: i32,
    const N2_3: i32,
> Call_10<T, integral_constant<T>, N, M, K, L, N2, N2_2, N2_3>
    for BytecodeOperandsBaseForEachOperandClosureChar<BC, OP_TYPES3, RegExpBytecodeDisassembleSingleClosure<BC>>
where
    RegExpBytecodeDisassembleSingleClosure<BC>:
        Call_8<N, 2> + Call_8<M, 4> + Call_3<K> + Call_3<L> + Call_14<N2> + Call_3<N2_2> + Call_3<N2_3>,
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
        BytecodeOperandsBaseForEachOperandClosureChar::<BC, OP_TYPES3, RegExpBytecodeDisassembleSingleClosure<BC>>::call_2::<T, N, M, K, L, N2, N2_2, N2_3>(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7)
    }
}

impl
    Call_7<
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    >
    for BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked,
    >
{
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
    ) {
        BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked::<
            BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked,
        >::call(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7, ops_8, ops_9, ops_10, ops_11, ops_12)
    }
}

impl
    Call_7<
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
        integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>,
    >
    for BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked<
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
    >
{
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
    ) {
        BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked::<
            RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
        >::call(this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7, ops_8, ops_9, ops_10, ops_11, ops_12)
    }
}

impl Call_11
    for BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<
        BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3,
    >
{
    #[inline(always)]
    unsafe fn call(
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
        BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3::<
            BytecodeOperandsBaseForEachOperandOfTypeClosureSkipUntilOneOfMasked3,
        >::call(
            this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7, ops_8, ops_9, ops_10, ops_11, ops_12, ops_13, ops_14,
            ops_15, ops_16, ops_17, ops_18, ops_19, ops_20,
        )
    }
}

impl Call_11
    for BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3<
        RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
    >
{
    #[inline(always)]
    unsafe fn call(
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
        BytecodeOperandsBaseForEachOperandClosureSkipUntilOneOfMasked3::<
            RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
        >::call(
            this, ops, ops_2, ops_3, ops_4, ops_5, ops_6, ops_7, ops_8, ops_9, ops_10, ops_11, ops_12, ops_13, ops_14,
            ops_15, ops_16, ops_17, ops_18, ops_19, ops_20,
        )
    }
}

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotBackRefNoCaseUnicodeBackward =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotBackRefNoCaseUnicodeBackward,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilChar =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_3<
        { Bytecode::SkipUntilChar as u8 },
        { BytecodeOperandType::Char as u8 },
        BytecodeWriterEmitClosure_3<{ Bytecode::SkipUntilChar as u8 }, u32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckCharacterNotInRange =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::CheckCharacterNotInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::CheckCharacterNotInRange as u8 }, u16>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureWriteCurrentPositionToRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::WriteCurrentPositionToRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Offset as u8 },
        BytecodeWriterEmitClosureWriteCurrentPositionToRegister,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureIfRegisterLT =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::IfRegisterLT as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::IfRegisterLT as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureSetRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::SetRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
        BytecodeWriterEmitClosureSetRegister,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureClearRegisters =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::ClearRegisters as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Register as u8 },
        BytecodeWriterEmitClosureClearRegisters,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureIfRegisterGE =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::IfRegisterGE as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::IfRegisterGE as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureLoadCurrentCharacter =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::LoadCurrentCharacter as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::LoadCurrentCharacter as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureGoTo = BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
    { Bytecode::GoTo as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
    BytecodeWriterEmitClosure_2<{ Bytecode::GoTo as u8 }, *mut Label>,
>;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotCharacterAfterAnd =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::CheckNotCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::CheckNotCharacterAfterAnd as u8 }, u32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckCharacterInRange =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::CheckCharacterInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::CheckCharacterInRange as u8 }, u16>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotBackRefNoCase =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotBackRefNoCase as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotBackRefNoCase,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureLoad4CurrentCharsUnchecked =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::Load4CurrentCharsUnchecked as u8 },
        { BytecodeOperandType::Offset as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::Load4CurrentCharsUnchecked as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotCharacter =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotCharacter,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckFixedLengthLoop =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::CheckFixedLengthLoop as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::CheckFixedLengthLoop as u8 }, *mut Label>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureAndCheckNot4Chars =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::AndCheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::AndCheckNot4Chars as u8 }, u32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheck4Chars =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::Check4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheck4Chars,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureLoad2CurrentChars =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::Load2CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::Load2CurrentChars as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckCharacterAfterAnd =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::CheckCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::CheckCharacterAfterAnd as u8 }, u32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNot4Chars =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNot4Chars,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureLoad4CurrentChars =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::Load4CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::Load4CurrentChars as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosurePopRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::PopRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::PopRegister as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckAtStart =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckAtStart as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckAtStart,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckSpecialClassRanges =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckSpecialClassRanges as u8 },
        { BytecodeOperandType::StandardCharacterSet as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckSpecialClassRanges,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureLoad2CurrentCharsUnchecked =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::Load2CurrentCharsUnchecked as u8 },
        { BytecodeOperandType::Offset as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::Load2CurrentCharsUnchecked as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureWriteStackPointerToRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::WriteStackPointerToRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::WriteStackPointerToRegister as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotBackRefNoCaseBackward =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotBackRefNoCaseBackward,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosurePushRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::PushRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::StackCheckFlag as u8 },
        BytecodeWriterEmitClosurePushRegister,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureReadStackPointerFromRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::ReadStackPointerFromRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::ReadStackPointerFromRegister as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckPosition =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckPosition as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckPosition,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureSetCurrentPositionFromEnd =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::SetCurrentPositionFromEnd as u8 },
        { BytecodeOperandType::Offset as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::SetCurrentPositionFromEnd as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureIfRegisterEqPos =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::IfRegisterEqPos as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureIfRegisterEqPos,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckCharacterLT =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckCharacterLT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckCharacterLT,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureAdvanceCpAndGoto =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::AdvanceCpAndGoto as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureAdvanceCpAndGoto,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotBackRefNoCaseUnicode =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotBackRefNoCaseUnicode,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureAdvanceRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::AdvanceRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Offset as u8 },
        BytecodeWriterEmitClosureAdvanceRegister,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureAdvanceCurrentPosition =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::AdvanceCurrentPosition as u8 },
        { BytecodeOperandType::Offset as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::AdvanceCurrentPosition as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosurePushBacktrack =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::PushBacktrack as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::PushBacktrack as u8 }, *mut Label>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotAtStart =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotAtStart as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotAtStart,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckBitInTable =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckBitInTable as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        { BytecodeOperandType::BitTable as u8 },
        BytecodeWriterEmitClosureCheckBitInTable,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotBackRefBackward =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotBackRefBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotBackRefBackward,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureAndCheck4Chars =
    BytecodeOperandsBaseForEachOperandWithIndexClosureJumpTarget<
        { Bytecode::AndCheck4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        BytecodeWriterEmitClosureLabel<{ Bytecode::AndCheck4Chars as u8 }, u32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckCharacter =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckCharacter,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureLoadCurrentCharacterUnchecked =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::LoadCurrentCharacterUnchecked as u8 },
        { BytecodeOperandType::Offset as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureReadCurrentPositionFromRegister =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::ReadCurrentPositionFromRegister as u8 },
        { BytecodeOperandType::Register as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::ReadCurrentPositionFromRegister as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureBacktrack =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_2<
        { Bytecode::Backtrack as u8 },
        { BytecodeOperandType::Int16 as u8 },
        BytecodeWriterEmitClosure_2<{ Bytecode::Backtrack as u8 }, i32>,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckCharacterGT =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckCharacterGT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckCharacterGT,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureCheckNotBackRef =
    BytecodeOperandsBaseForEachOperandWithIndexClosure<
        { Bytecode::CheckNotBackRef as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        BytecodeWriterEmitClosureCheckNotBackRef,
    >;

pub type BytecodeOperandsBaseForEachOperandWithIndexClosureSkipUntilBitInTable =
    BytecodeOperandsBaseForEachOperandWithIndexClosure_3<
        { Bytecode::SkipUntilBitInTable as u8 },
        { BytecodeOperandType::BitTable as u8 },
        BytecodeWriterEmitClosureSkipUntilBitInTable,
    >;

pub trait ForEachOperandOfType<const BC: u8, Func, T, const N: i32, const M: i32, const K: i32, const L: i32>:
    Sized
{
    unsafe fn for_each_operand_of_type(f: Func);
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy, const N: i32, const M: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure<BC>, T, N, M, 0, 0>
    for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>) {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand_of_type::<T, N, M>(f)
    }
}

impl<const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, T: Copy, const N: i32, const M: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure<BC>, T, N, M, 0, 0>
    for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>) {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::for_each_operand_of_type::<T, N, M>(f)
    }
}

impl
    ForEachOperandOfType<
        { Bytecode::CheckFixedLengthLoop as u8 },
        *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::CheckFixedLengthLoop as u8 }>,
        (),
        0,
        0,
        0,
        0,
    > for BytecodeOperandsBase_2<{ Bytecode::CheckFixedLengthLoop as u8 }, { BytecodeOperandType::JumpTarget as u8 }>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::CheckFixedLengthLoop as u8 }>,
    ) {
        BytecodeOperandsBase_2::<{ Bytecode::CheckFixedLengthLoop as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::for_each_operand_of_type::<BytecodeOperandNamesOperandCheckFixedLengthLoop, { BytecodeOperandNamesOperandCheckFixedLengthLoop::on_tos_equals_current_position as i32 }>(f)
    }
}

impl
    ForEachOperandOfType<
        { Bytecode::GoTo as u8 },
        *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::GoTo as u8 }>,
        (),
        0,
        0,
        0,
        0,
    > for BytecodeOperandsBase_2<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::GoTo as u8 }>) {
        BytecodeOperandsBase_2::<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::for_each_operand_of_type::<BytecodeOperandNamesOperandGoTo, { BytecodeOperandNamesOperandGoTo::label as i32 }>(f)
    }
}

impl
    ForEachOperandOfType<
        { Bytecode::CheckNotCharacterAfterMinusAnd as u8 },
        *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
        (),
        0,
        0,
        0,
        0,
    > for BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }>,
    ) {
        BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::for_each_operand_of_type(f)
    }
}

impl
    ForEachOperandOfType<
        { Bytecode::PushBacktrack as u8 },
        *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::PushBacktrack as u8 }>,
        (),
        0,
        0,
        0,
        0,
    > for BytecodeOperandsBase_2<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::PushBacktrack as u8 }>,
    ) {
        BytecodeOperandsBase_2::<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::for_each_operand_of_type_push_backtrack(f)
    }
}

impl<const BC: u8, const OP_TYPES2: u8, T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure<BC>, T, N, M, K, L>
    for BytecodeOperandsBase_3<BC, OP_TYPES2>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>) {
        BytecodeOperandsBase_3::<BC, OP_TYPES2>::for_each_operand_of_type::<T, N, M, K, L>(f)
    }
}

impl<const BC: u8, const OP_TYPES3: u8, T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>
    ForEachOperandOfType<BC, *mut CodeGeneratorPreVisitBytecodesClosure<BC>, T, N, M, K, L>
    for BytecodeOperandsBaseChar<BC, OP_TYPES3>
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(f: *mut CodeGeneratorPreVisitBytecodesClosure<BC>) {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::for_each_operand_of_type::<T, N, M, K, L>(f)
    }
}

impl
    ForEachOperandOfType<
        { Bytecode::SkipUntilOneOfMasked as u8 },
        *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
        (),
        0,
        0,
        0,
        0,
    > for BytecodeOperandsBaseSkipUntilOneOfMasked
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }>,
    ) {
        BytecodeOperandsBaseSkipUntilOneOfMasked::for_each_operand_of_type(f)
    }
}

impl
    ForEachOperandOfType<
        { Bytecode::SkipUntilOneOfMasked3 as u8 },
        *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
        (),
        0,
        0,
        0,
        0,
    > for BytecodeOperandsBaseSkipUntilOneOfMasked3
{
    #[inline(always)]
    unsafe fn for_each_operand_of_type(
        f: *mut CodeGeneratorPreVisitBytecodesClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }>,
    ) {
        BytecodeOperandsBaseSkipUntilOneOfMasked3::for_each_operand_of_type(f)
    }
}

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNot4Chars =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureLoadCurrentCharacter =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::LoadCurrentCharacter as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckPosition = BytecodeOperandsBaseForEachOperandOfTypeClosure<
    { Bytecode::CheckPosition as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureAndCheckNot4Chars =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::AndCheckNot4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureIfRegisterGE =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::IfRegisterGE as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterInRange =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::CheckCharacterInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureAndCheck4Chars =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::AndCheck4Chars as u8 },
        { BytecodeOperandType::Uint32 as u8 },
        { BytecodeOperandType::Uint32 as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefBackward =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotBackRefBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureLoad2CurrentChars =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::Load2CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckSpecialClassRanges =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckSpecialClassRanges as u8 },
        { BytecodeOperandType::StandardCharacterSet as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCaseUnicode =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCaseUnicodeBackward =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterNotInRange =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::CheckCharacterNotInRange as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Char as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotAtStart =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotAtStart as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterLT =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckCharacterLT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheck4Chars = BytecodeOperandsBaseForEachOperandOfTypeClosure<
    { Bytecode::Check4Chars as u8 },
    { BytecodeOperandType::Uint32 as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacter =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureIfRegisterEqPos =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::IfRegisterEqPos as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCase =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotBackRefNoCase as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureLoad4CurrentChars =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::Load4CurrentChars as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::BoundsCheckOffset as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckAtStart = BytecodeOperandsBaseForEachOperandOfTypeClosure<
    { Bytecode::CheckAtStart as u8 },
    { BytecodeOperandType::Offset as u8 },
    { BytecodeOperandType::JumpTarget as u8 },
>;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterAfterAnd =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::CheckCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotCharacterAfterAnd =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::CheckNotCharacterAfterAnd as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::Uint32 as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacter =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckCharacter as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckCharacterGT =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckCharacterGT as u8 },
        { BytecodeOperandType::Char as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckBitInTable =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckBitInTable as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
        { BytecodeOperandType::BitTable as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRef =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotBackRef as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureAdvanceCpAndGoto =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::AdvanceCpAndGoto as u8 },
        { BytecodeOperandType::Offset as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureIfRegisterLT =
    BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget<
        { Bytecode::IfRegisterLT as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::Int32 as u8 },
    >;

pub type BytecodeOperandsBaseForEachOperandOfTypeClosureCheckNotBackRefNoCaseBackward =
    BytecodeOperandsBaseForEachOperandOfTypeClosure<
        { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
        { BytecodeOperandType::Register as u8 },
        { BytecodeOperandType::JumpTarget as u8 },
    >;

pub trait Call_4<const OPERAND: i32>: Sized {
    unsafe fn call(this: *const Self);
}

impl<const OPERAND: i32, const BC: u8> Call_4<OPERAND>
    for BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2<BC>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        BytecodeOperandsBaseForEachOperandOfTypeClosureJumpTarget_2::<BC>::call::<OPERAND>(this)
    }
}

pub trait Get_2<T, const OP: i32, const N: i32>: Sized {
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T;
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32> Get_2<T, N, N_2>
    for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const N_2: i32> Get_2<T, N, N_2>
    for BytecodeOperandsBase_2<BC, OP_TYPES0>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBase_2::<BC, OP_TYPES0>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32> Get_2<T, N, N_2>
    for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> Get_2<T, N, N_2> for BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd {
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES2: u8, const N_2: i32> Get_2<T, N, N_2>
    for BytecodeOperandsBase_3<BC, OP_TYPES2>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBase_3::<BC, OP_TYPES2>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES3: u8, const N_2: i32> Get_2<T, N, N_2>
    for BytecodeOperandsBaseChar<BC, OP_TYPES3>
{
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> Get_2<T, N, N_2> for BytecodeOperandsBaseSkipUntilOneOfMasked {
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBaseSkipUntilOneOfMasked::get::<T, N_2>(pc, no_gc)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> Get_2<T, N, N_2> for BytecodeOperandsBaseSkipUntilOneOfMasked3 {
    #[inline(always)]
    unsafe fn get(pc: *const u8, no_gc: PerThreadAssertScopeEmpty<false>) -> T {
        BytecodeOperandsBaseSkipUntilOneOfMasked3::get::<T, N_2>(pc, no_gc)
    }
}

pub trait Get<T, const OP: i32, const N: i32>: Sized {
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T;
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32> Get<T, N, N_2>
    for BytecodeOperandsBase<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBase::<BC, OP_TYPES0, OP_TYPES1>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const N_2: i32> Get<T, N, N_2>
    for BytecodeOperandsBase_2<BC, OP_TYPES0>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBase_2::<BC, OP_TYPES0>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES0: u8, const OP_TYPES1: u8, const N_2: i32> Get<T, N, N_2>
    for BytecodeOperandsBaseJumpTarget<BC, OP_TYPES0, OP_TYPES1>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseJumpTarget::<BC, OP_TYPES0, OP_TYPES1>::get_trusted_byte_array::<T, N_2>(
            bytecode, offset, zone,
        )
    }
}

impl<T: Copy, const N: i32, const N_2: i32> Get<T, N, N_2> for BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd {
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES2: u8, const N_2: i32> Get<T, N, N_2>
    for BytecodeOperandsBase_3<BC, OP_TYPES2>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBase_3::<BC, OP_TYPES2>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const BC: u8, const OP_TYPES3: u8, const N_2: i32> Get<T, N, N_2>
    for BytecodeOperandsBaseChar<BC, OP_TYPES3>
{
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseChar::<BC, OP_TYPES3>::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> Get<T, N, N_2> for BytecodeOperandsBaseSkipUntilOneOfMasked {
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseSkipUntilOneOfMasked::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

impl<T: Copy, const N: i32, const N_2: i32> Get<T, N, N_2> for BytecodeOperandsBaseSkipUntilOneOfMasked3 {
    #[inline(always)]
    unsafe fn get(bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) -> T {
        BytecodeOperandsBaseSkipUntilOneOfMasked3::get_trusted_byte_array::<T, N_2>(bytecode, offset, zone)
    }
}

pub trait Get_3<const OP: i32>: Sized {
    unsafe fn get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone);
}

impl Get_3<{ BytecodeOperandNamesOperandCheckBitInTable::table as i32 }> for BytecodeOperandsBaseCheckBitInTable {
    #[inline(always)]
    unsafe fn get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) {
        BytecodeOperandsBaseCheckBitInTable::get_trusted_byte_array_table(ret, bytecode, offset, zone)
    }
}

impl Get_3<{ BytecodeOperandNamesOperandSkipUntilBitInTable::table as i32 }>
    for BytecodeOperandsBase_3<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>
{
    #[inline(always)]
    unsafe fn get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) {
        BytecodeOperandsBase_3::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::get_trusted_byte_array_table(ret, bytecode, offset, zone)
    }
}

impl Get_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::table as i32 }>
    for BytecodeOperandsBaseChar<
        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
        { BytecodeOperandType::BitTable as u8 },
    >
{
    #[inline(always)]
    unsafe fn get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) {
        BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get_trusted_byte_array_table(ret, bytecode, offset, zone)
    }
}

impl Get_3<{ BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc0_table as i32 }>
    for BytecodeOperandsBaseSkipUntilOneOfMasked3
{
    #[inline(always)]
    unsafe fn get(ret: *mut ZoneVector<u8>, bytecode: DirectHandle<TrustedByteArray>, offset: i32, zone: *mut Zone) {
        BytecodeOperandsBaseSkipUntilOneOfMasked3::get_trusted_byte_array_bc0_table(ret, bytecode, offset, zone)
    }
}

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
    BytecodeOperandsBaseSetRegister::TOTAL_SIZE as u8,
    BytecodeOperandsBaseClearRegisters::TOTAL_SIZE as u8,
    TOTAL_SIZE_OFFSET_2 as u8,
    TOTAL_SIZE as u8,
    BytecodeOperandsBasePushRegister::TOTAL_SIZE as u8,
    TOTAL_SIZE_REGISTER as u8,
    TOTAL_SIZE as u8,
    TOTAL_SIZE as u8,
    TOTAL_SIZE_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET as u8,
    TOTAL_SIZE_BOUNDS_CHECK_OFFSET as u8,
    TOTAL_SIZE_JUMP_TARGET_OFFSET as u8,
    BytecodeOperandsBaseCheckSpecialClassRanges::TOTAL_SIZE as u8,
    TOTAL_SIZE_JUMP_TARGET_CHAR as u8,
    TOTAL_SIZE_JUMP_TARGET_CHAR as u8,
    TOTAL_SIZE_UINT32_CHAR as u8,
    TOTAL_SIZE_UINT32_CHAR as u8,
    BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::TOTAL_SIZE as u8,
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
    BytecodeOperandsBase_2::<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>::TOTAL_SIZE as u8,
    TOTAL_SIZE_OFFSET as u8,
    BytecodeOperandsBaseCheckBitInTable::TOTAL_SIZE as u8,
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
    BytecodeOperandsBase_3::<{ Bytecode::SkipUntilBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::TOTAL_SIZE as u8,
    BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::TOTAL_SIZE as u8,
    BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::TOTAL_SIZE as u8,
    BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::TOTAL_SIZE as u8,
    BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }, { BytecodeOperandType::BitTable as u8 }>::TOTAL_SIZE as u8,
    BytecodeOperandsBaseSkipUntilOneOfMasked::TOTAL_SIZE as u8,
    BytecodeOperandsBaseSkipUntilOneOfMasked3::TOTAL_SIZE as u8,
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
                    BytecodeOperandsBase_2<
                        { Bytecode::PushBacktrack as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::PushBacktrack as u8 },
                    BytecodeOperandNamesOperandPushBacktrack,
                    { BytecodeOperandNamesOperandPushBacktrack::label as i32 },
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
                    BytecodeOperandsBaseWriteCurrentPositionToRegister,
                    { Bytecode::WriteCurrentPositionToRegister as u8 },
                    BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
                    { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::register_index as i32 },
                    0,
                    { BytecodeOperandNamesOperandWriteCurrentPositionToRegister::cp_offset as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::ReadCurrentPositionFromRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_2<
                        { Bytecode::ReadCurrentPositionFromRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                    >,
                    { Bytecode::ReadCurrentPositionFromRegister as u8 },
                    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
                    { BytecodeOperandNamesOperandReadCurrentPositionFromRegister::register_index as i32 },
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
                    BytecodeOperandsBase_2<
                        { Bytecode::WriteStackPointerToRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                    >,
                    { Bytecode::WriteStackPointerToRegister as u8 },
                    BytecodeOperandNamesOperandWriteStackPointerToRegister,
                    { BytecodeOperandNamesOperandWriteStackPointerToRegister::register_index as i32 },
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
                    BytecodeOperandsBase_2<
                        { Bytecode::ReadStackPointerFromRegister as u8 },
                        { BytecodeOperandType::Register as u8 },
                    >,
                    { Bytecode::ReadStackPointerFromRegister as u8 },
                    BytecodeOperandNamesOperandReadStackPointerFromRegister,
                    { BytecodeOperandNamesOperandReadStackPointerFromRegister::register_index as i32 },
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
                    BytecodeOperandsBaseSetRegister,
                    { Bytecode::SetRegister as u8 },
                    BytecodeOperandNamesOperandSetRegister,
                    { BytecodeOperandNamesOperandSetRegister::register_index as i32 },
                    0,
                    { BytecodeOperandNamesOperandSetRegister::value as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::ClearRegisters => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseClearRegisters,
                    { Bytecode::ClearRegisters as u8 },
                    BytecodeOperandNamesOperandClearRegisters,
                    { BytecodeOperandNamesOperandClearRegisters::from_register as i32 },
                    2,
                    { BytecodeOperandNamesOperandClearRegisters::to_register as i32 },
                    4,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::AdvanceRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseAdvanceRegister,
                    { Bytecode::AdvanceRegister as u8 },
                    BytecodeOperandNamesOperandAdvanceRegister,
                    { BytecodeOperandNamesOperandAdvanceRegister::register_index as i32 },
                    0,
                    { BytecodeOperandNamesOperandAdvanceRegister::by as i32 },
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
                    BytecodeOperandsBasePushRegister,
                    { Bytecode::PushRegister as u8 },
                    BytecodeOperandNamesOperandPushRegister,
                    { BytecodeOperandNamesOperandPushRegister::register_index as i32 },
                    0,
                    { BytecodeOperandNamesOperandPushRegister::stack_check as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::PopRegister => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_2<{ Bytecode::PopRegister as u8 }, { BytecodeOperandType::Register as u8 }>,
                    { Bytecode::PopRegister as u8 },
                    BytecodeOperandNamesOperandPopRegister,
                    { BytecodeOperandNamesOperandPopRegister::register_index as i32 },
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
                    BytecodeOperandsBase_2<
                        { Bytecode::AdvanceCurrentPosition as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::AdvanceCurrentPosition as u8 },
                    BytecodeOperandNamesOperandAdvanceCurrentPosition,
                    { BytecodeOperandNamesOperandAdvanceCurrentPosition::by as i32 },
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
                    BytecodeOperandsBase_2<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>,
                    { Bytecode::GoTo as u8 },
                    BytecodeOperandNamesOperandGoTo,
                    { BytecodeOperandNamesOperandGoTo::label as i32 },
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
                    BytecodeOperandsBaseLoadCurrentCharacter,
                    { Bytecode::LoadCurrentCharacter as u8 },
                    BytecodeOperandNamesOperandLoadCurrentCharacter,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::cp_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::bounds_check_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::on_failure as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckPosition => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckPosition,
                    { Bytecode::CheckPosition as u8 },
                    BytecodeOperandNamesOperandCheckPosition,
                    { BytecodeOperandNamesOperandCheckPosition::cp_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckPosition::on_failure as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckSpecialClassRanges => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckSpecialClassRanges,
                    { Bytecode::CheckSpecialClassRanges as u8 },
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    { BytecodeOperandNamesOperandCheckSpecialClassRanges::character_set as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckSpecialClassRanges::on_no_match as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacter => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckCharacter,
                    { Bytecode::CheckCharacter as u8 },
                    BytecodeOperandNamesOperandCheckCharacter,
                    { BytecodeOperandNamesOperandCheckCharacter::character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacter::on_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacter => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotCharacter,
                    { Bytecode::CheckNotCharacter as u8 },
                    BytecodeOperandNamesOperandCheckNotCharacter,
                    { BytecodeOperandNamesOperandCheckNotCharacter::character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotCharacter::on_not_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckCharacterAfterAnd,
                    { Bytecode::CheckCharacterAfterAnd as u8 },
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::mask as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::on_equal as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotCharacterAfterAnd,
                    { Bytecode::CheckNotCharacterAfterAnd as u8 },
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::character as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::mask as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::on_not_equal as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterMinusAnd => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd,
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
                    BytecodeOperandsBaseCheckCharacterInRange,
                    { Bytecode::CheckCharacterInRange as u8 },
                    BytecodeOperandNamesOperandCheckCharacterInRange,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::from as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::to as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::on_in_range as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterNotInRange => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckCharacterNotInRange,
                    { Bytecode::CheckCharacterNotInRange as u8 },
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::from as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::to as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::on_not_in_range as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterLT => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckCharacterLT,
                    { Bytecode::CheckCharacterLT as u8 },
                    BytecodeOperandNamesOperandCheckCharacterLT,
                    { BytecodeOperandNamesOperandCheckCharacterLT::limit as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterLT::on_less as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterGT => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckCharacterGT,
                    { Bytecode::CheckCharacterGT as u8 },
                    BytecodeOperandNamesOperandCheckCharacterGT,
                    { BytecodeOperandNamesOperandCheckCharacterGT::limit as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckCharacterGT::on_greater as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterLT => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseIfRegisterLT,
                    { Bytecode::IfRegisterLT as u8 },
                    BytecodeOperandNamesOperandIfRegisterLT,
                    { BytecodeOperandNamesOperandIfRegisterLT::register_index as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterLT::comparand as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterLT::on_less_than as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterGE => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseIfRegisterGE,
                    { Bytecode::IfRegisterGE as u8 },
                    BytecodeOperandNamesOperandIfRegisterGE,
                    { BytecodeOperandNamesOperandIfRegisterGE::register_index as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterGE::comparand as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterGE::on_greater_or_equal as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterEqPos => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseIfRegisterEqPos,
                    { Bytecode::IfRegisterEqPos as u8 },
                    BytecodeOperandNamesOperandIfRegisterEqPos,
                    { BytecodeOperandNamesOperandIfRegisterEqPos::register_index as i32 },
                    0,
                    { BytecodeOperandNamesOperandIfRegisterEqPos::on_eq as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckAtStart => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckAtStart,
                    { Bytecode::CheckAtStart as u8 },
                    BytecodeOperandNamesOperandCheckAtStart,
                    { BytecodeOperandNamesOperandCheckAtStart::cp_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckAtStart::on_at_start as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotAtStart => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotAtStart,
                    { Bytecode::CheckNotAtStart as u8 },
                    BytecodeOperandNamesOperandCheckNotAtStart,
                    { BytecodeOperandNamesOperandCheckNotAtStart::cp_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotAtStart::on_not_at_start as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckFixedLengthLoop => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_2<
                        { Bytecode::CheckFixedLengthLoop as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
                    { Bytecode::CheckFixedLengthLoop as u8 },
                    BytecodeOperandNamesOperandCheckFixedLengthLoop,
                    { BytecodeOperandNamesOperandCheckFixedLengthLoop::on_tos_equals_current_position as i32 },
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
                    BytecodeOperandsBase_2<
                        { Bytecode::SetCurrentPositionFromEnd as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::SetCurrentPositionFromEnd as u8 },
                    BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
                    { BytecodeOperandNamesOperandSetCurrentPositionFromEnd::by as i32 },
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
                    BytecodeOperandsBase_2<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>,
                    { Bytecode::Backtrack as u8 },
                    BytecodeOperandNamesOperandBacktrack,
                    { BytecodeOperandNamesOperandBacktrack::return_code as i32 },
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
                    BytecodeOperandsBase_2<
                        { Bytecode::LoadCurrentCharacterUnchecked as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::LoadCurrentCharacterUnchecked as u8 },
                    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
                    { BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::cp_offset as i32 },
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
                    BytecodeOperandsBaseCheckBitInTable,
                    { Bytecode::CheckBitInTable as u8 },
                    BytecodeOperandNamesOperandCheckBitInTable,
                    { BytecodeOperandNamesOperandCheckBitInTable::on_bit_set as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckBitInTable::table as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentChars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseLoad2CurrentChars,
                    { Bytecode::Load2CurrentChars as u8 },
                    BytecodeOperandNamesOperandLoad2CurrentChars,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::cp_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::bounds_check_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::on_failure as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_2<
                        { Bytecode::Load2CurrentCharsUnchecked as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::Load2CurrentCharsUnchecked as u8 },
                    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
                    { BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::cp_offset as i32 },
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
                    BytecodeOperandsBaseLoad4CurrentChars,
                    { Bytecode::Load4CurrentChars as u8 },
                    BytecodeOperandNamesOperandLoad4CurrentChars,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::cp_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::bounds_check_offset as i32 },
                    0,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::on_failure as i32 },
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load4CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_2<
                        { Bytecode::Load4CurrentCharsUnchecked as u8 },
                        { BytecodeOperandType::Offset as u8 },
                    >,
                    { Bytecode::Load4CurrentCharsUnchecked as u8 },
                    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
                    { BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::cp_offset as i32 },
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
                    BytecodeOperandsBaseCheck4Chars,
                    { Bytecode::Check4Chars as u8 },
                    BytecodeOperandNamesOperandCheck4Chars,
                    { BytecodeOperandNamesOperandCheck4Chars::characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandCheck4Chars::on_equal as i32 },
                    8,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNot4Chars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNot4Chars,
                    { Bytecode::CheckNot4Chars as u8 },
                    BytecodeOperandNamesOperandCheckNot4Chars,
                    { BytecodeOperandNamesOperandCheckNot4Chars::characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandCheckNot4Chars::on_not_equal as i32 },
                    8,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheck4Chars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseAndCheck4Chars,
                    { Bytecode::AndCheck4Chars as u8 },
                    BytecodeOperandNamesOperandAndCheck4Chars,
                    { BytecodeOperandNamesOperandAndCheck4Chars::characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandAndCheck4Chars::mask as i32 },
                    8,
                    { BytecodeOperandNamesOperandAndCheck4Chars::on_equal as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheckNot4Chars => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseAndCheckNot4Chars,
                    { Bytecode::AndCheckNot4Chars as u8 },
                    BytecodeOperandNamesOperandAndCheckNot4Chars,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::characters as i32 },
                    4,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::mask as i32 },
                    8,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::on_not_equal as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AdvanceCpAndGoto => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseAdvanceCpAndGoto,
                    { Bytecode::AdvanceCpAndGoto as u8 },
                    BytecodeOperandNamesOperandAdvanceCpAndGoto,
                    { BytecodeOperandNamesOperandAdvanceCpAndGoto::by as i32 },
                    0,
                    { BytecodeOperandNamesOperandAdvanceCpAndGoto::on_goto as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRef => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotBackRef,
                    { Bytecode::CheckNotBackRef as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRef,
                    { BytecodeOperandNamesOperandCheckNotBackRef::start_reg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRef::on_not_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCase => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotBackRefNoCase,
                    { Bytecode::CheckNotBackRefNoCase as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCase::start_reg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCase::on_not_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicode => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotBackRefNoCaseUnicode,
                    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::start_reg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::on_not_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefBackward => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotBackRefBackward,
                    { Bytecode::CheckNotBackRefBackward as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefBackward::start_reg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefBackward::on_not_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseBackward => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotBackRefNoCaseBackward,
                    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::start_reg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::on_not_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicodeBackward => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseCheckNotBackRefNoCaseUnicodeBackward,
                    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::start_reg as i32 },
                    0,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::on_not_equal as i32 },
                    0,
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SkipUntilBitInTable => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_3<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    { Bytecode::SkipUntilBitInTable as u8 },
                    BytecodeOperandNamesOperandSkipUntilBitInTable,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::cp_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::advance_by as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::table as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::bounds_check_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::on_match as i32 },
                    28,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::on_no_match as i32 },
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
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::cp_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::advance_by as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::character as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::mask as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::bounds_check_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::on_match as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::on_no_match as i32 },
                    0,
                >(f);
            }
            Bytecode::SkipUntilChar => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                    { Bytecode::SkipUntilChar as u8 },
                    BytecodeOperandNamesOperandSkipUntilChar,
                    { BytecodeOperandNamesOperandSkipUntilChar::cp_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::advance_by as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::character as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::bounds_check_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilChar::on_match as i32 },
                    12,
                    { BytecodeOperandNamesOperandSkipUntilChar::on_no_match as i32 },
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
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::cp_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::advance_by as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::char1 as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::char2 as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::bounds_check_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_match as i32 },
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_no_match as i32 },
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
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::cp_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::advance_by as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::character as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::table as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::bounds_check_offset as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_match as i32 },
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_no_match as i32 },
                    0,
                >(f);
            }
            Bytecode::SkipUntilOneOfMasked => {
                RegExpBytecodeDisassembleSingleClosure_2::call::<
                    BytecodeOperandsBaseSkipUntilOneOfMasked,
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
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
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
        f: *mut CodeGeneratorPreVisitBytecodesClosure_2,
    ) {
        match bytecode {
            Bytecode::Break => {}
            Bytecode::PushCurrentPosition => {}
            Bytecode::PushBacktrack => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::PushBacktrack as u8 },
                    BytecodeOperandsBase_2<
                        { Bytecode::PushBacktrack as u8 },
                        { BytecodeOperandType::JumpTarget as u8 },
                    >,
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
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::GoTo as u8 },
                    BytecodeOperandsBase_2<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::LoadCurrentCharacter => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::LoadCurrentCharacter as u8 },
                    BytecodeOperandsBaseLoadCurrentCharacter,
                    BytecodeOperandNamesOperandLoadCurrentCharacter,
                    { BytecodeOperandNamesOperandLoadCurrentCharacter::on_failure as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckPosition => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckPosition as u8 },
                    BytecodeOperandsBaseCheckPosition,
                    BytecodeOperandNamesOperandCheckPosition,
                    { BytecodeOperandNamesOperandCheckPosition::on_failure as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckSpecialClassRanges => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckSpecialClassRanges as u8 },
                    BytecodeOperandsBaseCheckSpecialClassRanges,
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    { BytecodeOperandNamesOperandCheckSpecialClassRanges::on_no_match as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacter => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckCharacter as u8 },
                    BytecodeOperandsBaseCheckCharacter,
                    BytecodeOperandNamesOperandCheckCharacter,
                    { BytecodeOperandNamesOperandCheckCharacter::on_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacter => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotCharacter as u8 },
                    BytecodeOperandsBaseCheckNotCharacter,
                    BytecodeOperandNamesOperandCheckNotCharacter,
                    { BytecodeOperandNamesOperandCheckNotCharacter::on_not_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterAfterAnd => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckCharacterAfterAnd as u8 },
                    BytecodeOperandsBaseCheckCharacterAfterAnd,
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckCharacterAfterAnd::on_equal as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterAnd => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotCharacterAfterAnd as u8 },
                    BytecodeOperandsBaseCheckNotCharacterAfterAnd,
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::on_not_equal as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotCharacterAfterMinusAnd => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotCharacterAfterMinusAnd as u8 },
                    BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterInRange => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckCharacterInRange as u8 },
                    BytecodeOperandsBaseCheckCharacterInRange,
                    BytecodeOperandNamesOperandCheckCharacterInRange,
                    { BytecodeOperandNamesOperandCheckCharacterInRange::on_in_range as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterNotInRange => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckCharacterNotInRange as u8 },
                    BytecodeOperandsBaseCheckCharacterNotInRange,
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    { BytecodeOperandNamesOperandCheckCharacterNotInRange::on_not_in_range as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterLT => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckCharacterLT as u8 },
                    BytecodeOperandsBaseCheckCharacterLT,
                    BytecodeOperandNamesOperandCheckCharacterLT,
                    { BytecodeOperandNamesOperandCheckCharacterLT::on_less as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckCharacterGT => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckCharacterGT as u8 },
                    BytecodeOperandsBaseCheckCharacterGT,
                    BytecodeOperandNamesOperandCheckCharacterGT,
                    { BytecodeOperandNamesOperandCheckCharacterGT::on_greater as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterLT => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::IfRegisterLT as u8 },
                    BytecodeOperandsBaseIfRegisterLT,
                    BytecodeOperandNamesOperandIfRegisterLT,
                    { BytecodeOperandNamesOperandIfRegisterLT::on_less_than as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterGE => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::IfRegisterGE as u8 },
                    BytecodeOperandsBaseIfRegisterGE,
                    BytecodeOperandNamesOperandIfRegisterGE,
                    { BytecodeOperandNamesOperandIfRegisterGE::on_greater_or_equal as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::IfRegisterEqPos => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::IfRegisterEqPos as u8 },
                    BytecodeOperandsBaseIfRegisterEqPos,
                    BytecodeOperandNamesOperandIfRegisterEqPos,
                    { BytecodeOperandNamesOperandIfRegisterEqPos::on_eq as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckAtStart => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckAtStart as u8 },
                    BytecodeOperandsBaseCheckAtStart,
                    BytecodeOperandNamesOperandCheckAtStart,
                    { BytecodeOperandNamesOperandCheckAtStart::on_at_start as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotAtStart => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotAtStart as u8 },
                    BytecodeOperandsBaseCheckNotAtStart,
                    BytecodeOperandNamesOperandCheckNotAtStart,
                    { BytecodeOperandNamesOperandCheckNotAtStart::on_not_at_start as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckFixedLengthLoop => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckFixedLengthLoop as u8 },
                    BytecodeOperandsBase_2<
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
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckBitInTable as u8 },
                    BytecodeOperandsBaseCheckBitInTable,
                    BytecodeOperandNamesOperandCheckBitInTable,
                    { BytecodeOperandNamesOperandCheckBitInTable::on_bit_set as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentChars => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::Load2CurrentChars as u8 },
                    BytecodeOperandsBaseLoad2CurrentChars,
                    BytecodeOperandNamesOperandLoad2CurrentChars,
                    { BytecodeOperandNamesOperandLoad2CurrentChars::on_failure as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load2CurrentCharsUnchecked => {}
            Bytecode::Load4CurrentChars => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::Load4CurrentChars as u8 },
                    BytecodeOperandsBaseLoad4CurrentChars,
                    BytecodeOperandNamesOperandLoad4CurrentChars,
                    { BytecodeOperandNamesOperandLoad4CurrentChars::on_failure as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::Load4CurrentCharsUnchecked => {}
            Bytecode::Check4Chars => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::Check4Chars as u8 },
                    BytecodeOperandsBaseCheck4Chars,
                    BytecodeOperandNamesOperandCheck4Chars,
                    { BytecodeOperandNamesOperandCheck4Chars::on_equal as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNot4Chars => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNot4Chars as u8 },
                    BytecodeOperandsBaseCheckNot4Chars,
                    BytecodeOperandNamesOperandCheckNot4Chars,
                    { BytecodeOperandNamesOperandCheckNot4Chars::on_not_equal as i32 },
                    8,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheck4Chars => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::AndCheck4Chars as u8 },
                    BytecodeOperandsBaseAndCheck4Chars,
                    BytecodeOperandNamesOperandAndCheck4Chars,
                    { BytecodeOperandNamesOperandAndCheck4Chars::on_equal as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AndCheckNot4Chars => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::AndCheckNot4Chars as u8 },
                    BytecodeOperandsBaseAndCheckNot4Chars,
                    BytecodeOperandNamesOperandAndCheckNot4Chars,
                    { BytecodeOperandNamesOperandAndCheckNot4Chars::on_not_equal as i32 },
                    12,
                    0,
                    0,
                >(f);
            }
            Bytecode::AdvanceCpAndGoto => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::AdvanceCpAndGoto as u8 },
                    BytecodeOperandsBaseAdvanceCpAndGoto,
                    BytecodeOperandNamesOperandAdvanceCpAndGoto,
                    { BytecodeOperandNamesOperandAdvanceCpAndGoto::on_goto as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRef => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotBackRef as u8 },
                    BytecodeOperandsBaseCheckNotBackRef,
                    BytecodeOperandNamesOperandCheckNotBackRef,
                    { BytecodeOperandNamesOperandCheckNotBackRef::on_not_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCase => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotBackRefNoCase as u8 },
                    BytecodeOperandsBaseCheckNotBackRefNoCase,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCase::on_not_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicode => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotBackRefNoCaseUnicode as u8 },
                    BytecodeOperandsBaseCheckNotBackRefNoCaseUnicode,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::on_not_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefBackward => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotBackRefBackward as u8 },
                    BytecodeOperandsBaseCheckNotBackRefBackward,
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefBackward::on_not_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseBackward => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotBackRefNoCaseBackward as u8 },
                    BytecodeOperandsBaseCheckNotBackRefNoCaseBackward,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::on_not_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::CheckNotBackRefNoCaseUnicodeBackward => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 },
                    BytecodeOperandsBaseCheckNotBackRefNoCaseUnicodeBackward,
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    { BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::on_not_equal as i32 },
                    4,
                    0,
                    0,
                >(f);
            }
            Bytecode::SkipUntilBitInTable => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    BytecodeOperandsBase_3<
                        { Bytecode::SkipUntilBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilBitInTable,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::on_match as i32 },
                    28,
                    { BytecodeOperandNamesOperandSkipUntilBitInTable::on_no_match as i32 },
                    32,
                >(f);
            }
            Bytecode::SkipUntilCharAnd => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::SkipUntilCharAnd as u8 },
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilCharAnd as u8 },
                        { BytecodeOperandType::Uint32 as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilCharAnd,
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::on_match as i32 },
                    16,
                    { BytecodeOperandNamesOperandSkipUntilCharAnd::on_no_match as i32 },
                    20,
                >(f);
            }
            Bytecode::SkipUntilChar => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::SkipUntilChar as u8 },
                    BytecodeOperandsBase_3<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>,
                    BytecodeOperandNamesOperandSkipUntilChar,
                    { BytecodeOperandNamesOperandSkipUntilChar::on_match as i32 },
                    12,
                    { BytecodeOperandNamesOperandSkipUntilChar::on_no_match as i32 },
                    16,
                >(f);
            }
            Bytecode::SkipUntilCharOrChar => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::SkipUntilCharOrChar as u8 },
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilCharOrChar as u8 },
                        { BytecodeOperandType::Char as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilCharOrChar,
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_match as i32 },
                    16,
                    { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_no_match as i32 },
                    20,
                >(f);
            }
            Bytecode::SkipUntilGtOrNotBitInTable => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    BytecodeOperandsBaseChar<
                        { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                        { BytecodeOperandType::BitTable as u8 },
                    >,
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_match as i32 },
                    28,
                    { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_no_match as i32 },
                    32,
                >(f);
            }
            Bytecode::SkipUntilOneOfMasked => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::SkipUntilOneOfMasked as u8 },
                    BytecodeOperandsBaseSkipUntilOneOfMasked,
                    (),
                    0,
                    0,
                    0,
                    0,
                >(f);
            }
            Bytecode::SkipUntilOneOfMasked3 => {
                CodeGeneratorPreVisitBytecodesClosure_2::call::<
                    { Bytecode::SkipUntilOneOfMasked3 as u8 },
                    BytecodeOperandsBaseSkipUntilOneOfMasked3,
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

pub unsafe fn print_stack_check_flag(os: *mut basic_ostream, val: StackCheckFlag) -> *mut basic_ostream {
    match val {
        StackCheckFlag::NoStackLimitCheck => print_str(os, c"NoCheck".as_ptr()),
        StackCheckFlag::CheckStackLimit => print_str(os, c"Check".as_ptr()),
    }
}

pub unsafe fn print_standard_character_set(os: *mut basic_ostream, val: StandardCharacterSet) -> *mut basic_ostream {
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
    let mut no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let bytecode = Bytecodes::from_ptr(pc as *const rt::c_void);
    print_str(os as *mut basic_ostream, Bytecodes::name(bytecode));
    Bytecodes::dispatch_on_bytecode_regexp_bytecode_disassemble_single_closure(
        bytecode,
        &mut RegExpBytecodeDisassembleSingleClosure_2 { os, pc: &raw mut pc, no_gc: &raw mut no_gc },
    );
    print_str(os as *mut basic_ostream, c"\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingleClosure_2 {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut PerThreadAssertScopeEmpty<false>,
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
        T: ForEachOperand<RegExpBytecodeDisassembleSingleClosure<BC>, U, N, M, K, L, N2, N2_2, N2_3, N2_4>,
    {
        <T as ForEachOperand<RegExpBytecodeDisassembleSingleClosure<BC>, U, N, M, K, L, N2, N2_2, N2_3, N2_4>>::for_each_operand(&mut RegExpBytecodeDisassembleSingleClosure::<BC> { os: (*this).os, pc: (*this).pc, no_gc: (*this).no_gc });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingleClosure<const BC: u8> {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut PerThreadAssertScopeEmpty<false>,
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCpAndGoto as u8 }> {
    #[inline]
    pub unsafe fn call_advance_cp_and_goto_by(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseAdvanceCpAndGoto::name::<
                    BytecodeOperandNamesOperandAdvanceCpAndGoto,
                    BytecodeOperandNamesAdvanceCpAndGoto,
                >(BytecodeOperandNamesOperandAdvanceCpAndGoto::by),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseAdvanceCpAndGoto::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_advance_cp_and_goto_on_goto(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseAdvanceCpAndGoto::name::<
                    BytecodeOperandNamesOperandAdvanceCpAndGoto,
                    BytecodeOperandNamesAdvanceCpAndGoto,
                >(BytecodeOperandNamesOperandAdvanceCpAndGoto::on_goto),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseAdvanceCpAndGoto::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCurrentPosition as u8 }> {
    #[inline]
    pub unsafe fn call_advance_current_position(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::AdvanceCurrentPosition as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<BytecodeOperandNamesOperandAdvanceCurrentPosition, BytecodeOperandNamesAdvanceCurrentPosition>(
                    BytecodeOperandNamesOperandAdvanceCurrentPosition::by,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::AdvanceCurrentPosition as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceRegister as u8 }> {
    #[inline]
    pub unsafe fn call_advance_register_by(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseAdvanceRegister::name::<
                    BytecodeOperandNamesOperandAdvanceRegister,
                    BytecodeOperandNamesAdvanceRegister,
                >(BytecodeOperandNamesOperandAdvanceRegister::by),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseAdvanceRegister::get::<i16, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_advance_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseAdvanceRegister::name::<
                    BytecodeOperandNamesOperandAdvanceRegister,
                    BytecodeOperandNamesAdvanceRegister,
                >(BytecodeOperandNamesOperandAdvanceRegister::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseAdvanceRegister::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheck4Chars as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseAndCheck4Chars::name::<
                    BytecodeOperandNamesOperandAndCheck4Chars,
                    BytecodeOperandNamesAndCheck4Chars,
                >(BytecodeOperandNamesOperandAndCheck4Chars::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseAndCheck4Chars::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheckNot4Chars as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseAndCheckNot4Chars::name::<
                    BytecodeOperandNamesOperandAndCheckNot4Chars,
                    BytecodeOperandNamesAndCheckNot4Chars,
                >(BytecodeOperandNamesOperandAndCheckNot4Chars::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseAndCheckNot4Chars::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Backtrack as u8 }> {
    #[inline]
    pub unsafe fn call_backtrack(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>::name::<
                    BytecodeOperandNamesOperandBacktrack,
                    BytecodeOperandNamesBacktrack,
                >(BytecodeOperandNamesOperandBacktrack::return_code),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<{ Bytecode::Backtrack as u8 }, { BytecodeOperandType::Int16 as u8 }>::get::<
            i16,
            2,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Check4Chars as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheck4Chars::name::<
                    BytecodeOperandNamesOperandCheck4Chars,
                    BytecodeOperandNamesCheck4Chars,
                >(BytecodeOperandNamesOperandCheck4Chars::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheck4Chars::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckAtStart as u8 }> {
    #[inline]
    pub unsafe fn call_check_at_start_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckAtStart::name::<
                    BytecodeOperandNamesOperandCheckAtStart,
                    BytecodeOperandNamesCheckAtStart,
                >(BytecodeOperandNamesOperandCheckAtStart::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckAtStart::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_at_start_on_at_start(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckAtStart::name::<
                    BytecodeOperandNamesOperandCheckAtStart,
                    BytecodeOperandNamesCheckAtStart,
                >(BytecodeOperandNamesOperandCheckAtStart::on_at_start),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckAtStart::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckBitInTable as u8 }> {
    #[inline]
    pub unsafe fn call_check_bit_in_table_on_bit_set(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckBitInTable::name::<
                    BytecodeOperandNamesOperandCheckBitInTable,
                    BytecodeOperandNamesCheckBitInTable,
                >(BytecodeOperandNamesOperandCheckBitInTable::on_bit_set),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckBitInTable::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_bit_in_table_table(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckBitInTable::name::<
                    BytecodeOperandNamesOperandCheckBitInTable,
                    BytecodeOperandNamesCheckBitInTable,
                >(BytecodeOperandNamesOperandCheckBitInTable::table),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckBitInTable::get_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacter as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacter::name::<
                    BytecodeOperandNamesOperandCheckCharacter,
                    BytecodeOperandNamesCheckCharacter,
                >(BytecodeOperandNamesOperandCheckCharacter::character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacter::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_on_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacter::name::<
                    BytecodeOperandNamesOperandCheckCharacter,
                    BytecodeOperandNamesCheckCharacter,
                >(BytecodeOperandNamesOperandCheckCharacter::on_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacter::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_after_and(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterAfterAnd::name::<
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd,
                    BytecodeOperandNamesCheckCharacterAfterAnd,
                >(BytecodeOperandNamesOperandCheckCharacterAfterAnd::character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterAfterAnd::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterAfterAnd::name::<
                    BytecodeOperandNamesOperandCheckCharacterAfterAnd,
                    BytecodeOperandNamesCheckCharacterAfterAnd,
                >(BytecodeOperandNamesOperandCheckCharacterAfterAnd::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterAfterAnd::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterGT as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_gt_limit(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterGT::name::<
                    BytecodeOperandNamesOperandCheckCharacterGT,
                    BytecodeOperandNamesCheckCharacterGT,
                >(BytecodeOperandNamesOperandCheckCharacterGT::limit),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterGT::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_gt_on_greater(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterGT::name::<
                    BytecodeOperandNamesOperandCheckCharacterGT,
                    BytecodeOperandNamesCheckCharacterGT,
                >(BytecodeOperandNamesOperandCheckCharacterGT::on_greater),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterGT::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterInRange::name::<
                    BytecodeOperandNamesOperandCheckCharacterInRange,
                    BytecodeOperandNamesCheckCharacterInRange,
                >(BytecodeOperandNamesOperandCheckCharacterInRange::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterInRange::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_in_range(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterInRange::name::<
                    BytecodeOperandNamesOperandCheckCharacterInRange,
                    BytecodeOperandNamesCheckCharacterInRange,
                >(BytecodeOperandNamesOperandCheckCharacterInRange::on_in_range),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterInRange::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterLT as u8 }> {
    #[inline]
    pub unsafe fn call_check_character_lt_limit(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterLT::name::<
                    BytecodeOperandNamesOperandCheckCharacterLT,
                    BytecodeOperandNamesCheckCharacterLT,
                >(BytecodeOperandNamesOperandCheckCharacterLT::limit),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterLT::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_lt_on_less(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterLT::name::<
                    BytecodeOperandNamesOperandCheckCharacterLT,
                    BytecodeOperandNamesCheckCharacterLT,
                >(BytecodeOperandNamesOperandCheckCharacterLT::on_less),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterLT::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterNotInRange::name::<
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    BytecodeOperandNamesCheckCharacterNotInRange,
                >(BytecodeOperandNamesOperandCheckCharacterNotInRange::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterNotInRange::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_character_not_in_range(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckCharacterNotInRange::name::<
                    BytecodeOperandNamesOperandCheckCharacterNotInRange,
                    BytecodeOperandNamesCheckCharacterNotInRange,
                >(BytecodeOperandNamesOperandCheckCharacterNotInRange::on_not_in_range),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckCharacterNotInRange::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckFixedLengthLoop as u8 }> {
    #[inline]
    pub unsafe fn call_check_fixed_length_loop(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::CheckFixedLengthLoop as u8 },
                    { BytecodeOperandType::JumpTarget as u8 },
                >::name::<BytecodeOperandNamesOperandCheckFixedLengthLoop, BytecodeOperandNamesCheckFixedLengthLoop>(
                    BytecodeOperandNamesOperandCheckFixedLengthLoop::on_tos_equals_current_position,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::CheckFixedLengthLoop as u8 },
            { BytecodeOperandType::JumpTarget as u8 },
        >::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNot4Chars as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNot4Chars::name::<
                    BytecodeOperandNamesOperandCheckNot4Chars,
                    BytecodeOperandNamesCheckNot4Chars,
                >(BytecodeOperandNamesOperandCheckNot4Chars::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNot4Chars::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotAtStart as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_at_start_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotAtStart::name::<
                    BytecodeOperandNamesOperandCheckNotAtStart,
                    BytecodeOperandNamesCheckNotAtStart,
                >(BytecodeOperandNamesOperandCheckNotAtStart::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotAtStart::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_at_start_on_not_at_start(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotAtStart::name::<
                    BytecodeOperandNamesOperandCheckNotAtStart,
                    BytecodeOperandNamesCheckNotAtStart,
                >(BytecodeOperandNamesOperandCheckNotAtStart::on_not_at_start),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotAtStart::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRef as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRef::name::<
                    BytecodeOperandNamesOperandCheckNotBackRef,
                    BytecodeOperandNamesCheckNotBackRef,
                >(BytecodeOperandNamesOperandCheckNotBackRef::on_not_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRef::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRef::name::<
                    BytecodeOperandNamesOperandCheckNotBackRef,
                    BytecodeOperandNamesCheckNotBackRef,
                >(BytecodeOperandNamesOperandCheckNotBackRef::start_reg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRef::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefBackward as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_backward_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefBackward::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    BytecodeOperandNamesCheckNotBackRefBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefBackward::on_not_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefBackward::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_backward_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefBackward::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefBackward,
                    BytecodeOperandNamesCheckNotBackRefBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefBackward::start_reg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefBackward::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCase::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase,
                    BytecodeOperandNamesCheckNotBackRefNoCase,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCase::on_not_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCase::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCase::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCase,
                    BytecodeOperandNamesCheckNotBackRefNoCase,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCase::start_reg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCase::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_backward_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCaseBackward::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::on_not_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCaseBackward::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_backward_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCaseBackward::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::start_reg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCaseBackward::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCaseUnicode::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicode,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::on_not_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCaseUnicode::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCaseUnicode::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicode,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::start_reg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCaseUnicode::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_backward_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCaseUnicodeBackward::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::on_not_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCaseUnicodeBackward::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_not_back_ref_no_case_unicode_backward_start_reg(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotBackRefNoCaseUnicodeBackward::name::<
                    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward,
                    BytecodeOperandNamesCheckNotBackRefNoCaseUnicodeBackward,
                >(BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::start_reg),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotBackRefNoCaseUnicodeBackward::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacter as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_character_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotCharacter::name::<
                    BytecodeOperandNamesOperandCheckNotCharacter,
                    BytecodeOperandNamesCheckNotCharacter,
                >(BytecodeOperandNamesOperandCheckNotCharacter::character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotCharacter::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_not_character_on_not_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotCharacter::name::<
                    BytecodeOperandNamesOperandCheckNotCharacter,
                    BytecodeOperandNamesCheckNotCharacter,
                >(BytecodeOperandNamesOperandCheckNotCharacter::on_not_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotCharacter::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }> {
    #[inline]
    pub unsafe fn call_check_not_character_after_and(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotCharacterAfterAnd::name::<
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    BytecodeOperandNamesCheckNotCharacterAfterAnd,
                >(BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotCharacterAfterAnd::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotCharacterAfterAnd::name::<
                    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd,
                    BytecodeOperandNamesCheckNotCharacterAfterAnd,
                >(BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotCharacterAfterAnd::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterMinusAnd as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::name(
                    BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_check_not_character_after_minus_and(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::name(
                    BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd::on_not_equal,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckNotCharacterAfterMinusAnd::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckPosition as u8 }> {
    #[inline]
    pub unsafe fn call_check_position_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckPosition::name::<
                    BytecodeOperandNamesOperandCheckPosition,
                    BytecodeOperandNamesCheckPosition,
                >(BytecodeOperandNamesOperandCheckPosition::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckPosition::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_check_position_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckPosition::name::<
                    BytecodeOperandNamesOperandCheckPosition,
                    BytecodeOperandNamesCheckPosition,
                >(BytecodeOperandNamesOperandCheckPosition::on_failure),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckPosition::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckSpecialClassRanges as u8 }> {
    #[inline]
    pub unsafe fn call_check_special_class_ranges_character_set(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckSpecialClassRanges::name::<
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    BytecodeOperandNamesCheckSpecialClassRanges,
                >(BytecodeOperandNamesOperandCheckSpecialClassRanges::character_set),
            ),
            c": ".as_ptr(),
        );
        let val =
            BytecodeOperandsBaseCheckSpecialClassRanges::get::<StandardCharacterSet, 1>(*(*this).pc, *(*this).no_gc);
        print_standard_character_set((*this).os as *mut basic_ostream, val);
    }

    #[inline]
    pub unsafe fn call_check_special_class_ranges_on_no_match(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseCheckSpecialClassRanges::name::<
                    BytecodeOperandNamesOperandCheckSpecialClassRanges,
                    BytecodeOperandNamesCheckSpecialClassRanges,
                >(BytecodeOperandNamesOperandCheckSpecialClassRanges::on_no_match),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseCheckSpecialClassRanges::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ClearRegisters as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseClearRegisters::name::<
                    BytecodeOperandNamesOperandClearRegisters,
                    BytecodeOperandNamesClearRegisters,
                >(BytecodeOperandNamesOperandClearRegisters::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseClearRegisters::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::GoTo as u8 }> {
    #[inline]
    pub unsafe fn call_go_to(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::name::<
                    BytecodeOperandNamesOperandGoTo,
                    BytecodeOperandNamesGoTo,
                >(BytecodeOperandNamesOperandGoTo::label),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<{ Bytecode::GoTo as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::get::<
            u32,
            4,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterEqPos as u8 }> {
    #[inline]
    pub unsafe fn call_if_register_eq_pos_on_eq(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterEqPos::name::<
                    BytecodeOperandNamesOperandIfRegisterEqPos,
                    BytecodeOperandNamesIfRegisterEqPos,
                >(BytecodeOperandNamesOperandIfRegisterEqPos::on_eq),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterEqPos::get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_eq_pos_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterEqPos::name::<
                    BytecodeOperandNamesOperandIfRegisterEqPos,
                    BytecodeOperandNamesIfRegisterEqPos,
                >(BytecodeOperandNamesOperandIfRegisterEqPos::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterEqPos::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }> {
    #[inline]
    pub unsafe fn call_if_register_ge_comparand(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterGE::name::<
                    BytecodeOperandNamesOperandIfRegisterGE,
                    BytecodeOperandNamesIfRegisterGE,
                >(BytecodeOperandNamesOperandIfRegisterGE::comparand),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterGE::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_ge_on_greater_or_equal(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterGE::name::<
                    BytecodeOperandNamesOperandIfRegisterGE,
                    BytecodeOperandNamesIfRegisterGE,
                >(BytecodeOperandNamesOperandIfRegisterGE::on_greater_or_equal),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterGE::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_ge_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterGE::name::<
                    BytecodeOperandNamesOperandIfRegisterGE,
                    BytecodeOperandNamesIfRegisterGE,
                >(BytecodeOperandNamesOperandIfRegisterGE::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterGE::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }> {
    #[inline]
    pub unsafe fn call_if_register_lt_comparand(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterLT::name::<
                    BytecodeOperandNamesOperandIfRegisterLT,
                    BytecodeOperandNamesIfRegisterLT,
                >(BytecodeOperandNamesOperandIfRegisterLT::comparand),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterLT::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_lt_on_less_than(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterLT::name::<
                    BytecodeOperandNamesOperandIfRegisterLT,
                    BytecodeOperandNamesIfRegisterLT,
                >(BytecodeOperandNamesOperandIfRegisterLT::on_less_than),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterLT::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_if_register_lt_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseIfRegisterLT::name::<
                    BytecodeOperandNamesOperandIfRegisterLT,
                    BytecodeOperandNamesIfRegisterLT,
                >(BytecodeOperandNamesOperandIfRegisterLT::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseIfRegisterLT::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }> {
    #[inline]
    pub unsafe fn call_load2_current_chars_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoad2CurrentChars::name::<
                    BytecodeOperandNamesOperandLoad2CurrentChars,
                    BytecodeOperandNamesLoad2CurrentChars,
                >(BytecodeOperandNamesOperandLoad2CurrentChars::bounds_check_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoad2CurrentChars::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load2_current_chars_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoad2CurrentChars::name::<
                    BytecodeOperandNamesOperandLoad2CurrentChars,
                    BytecodeOperandNamesLoad2CurrentChars,
                >(BytecodeOperandNamesOperandLoad2CurrentChars::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoad2CurrentChars::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load2_current_chars_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoad2CurrentChars::name::<
                    BytecodeOperandNamesOperandLoad2CurrentChars,
                    BytecodeOperandNamesLoad2CurrentChars,
                >(BytecodeOperandNamesOperandLoad2CurrentChars::on_failure),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoad2CurrentChars::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentCharsUnchecked as u8 }> {
    #[inline]
    pub unsafe fn call_load2_current_chars_unchecked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::Load2CurrentCharsUnchecked as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked,
                    BytecodeOperandNamesLoad2CurrentCharsUnchecked,
                >(BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::Load2CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }> {
    #[inline]
    pub unsafe fn call_load4_current_chars_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoad4CurrentChars::name::<
                    BytecodeOperandNamesOperandLoad4CurrentChars,
                    BytecodeOperandNamesLoad4CurrentChars,
                >(BytecodeOperandNamesOperandLoad4CurrentChars::bounds_check_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoad4CurrentChars::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load4_current_chars_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoad4CurrentChars::name::<
                    BytecodeOperandNamesOperandLoad4CurrentChars,
                    BytecodeOperandNamesLoad4CurrentChars,
                >(BytecodeOperandNamesOperandLoad4CurrentChars::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoad4CurrentChars::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load4_current_chars_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoad4CurrentChars::name::<
                    BytecodeOperandNamesOperandLoad4CurrentChars,
                    BytecodeOperandNamesLoad4CurrentChars,
                >(BytecodeOperandNamesOperandLoad4CurrentChars::on_failure),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoad4CurrentChars::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentCharsUnchecked as u8 }> {
    #[inline]
    pub unsafe fn call_load4_current_chars_unchecked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::Load4CurrentCharsUnchecked as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked,
                    BytecodeOperandNamesLoad4CurrentCharsUnchecked,
                >(BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::Load4CurrentCharsUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }> {
    #[inline]
    pub unsafe fn call_load_current_character_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoadCurrentCharacter::name::<
                    BytecodeOperandNamesOperandLoadCurrentCharacter,
                    BytecodeOperandNamesLoadCurrentCharacter,
                >(BytecodeOperandNamesOperandLoadCurrentCharacter::bounds_check_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoadCurrentCharacter::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load_current_character_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoadCurrentCharacter::name::<
                    BytecodeOperandNamesOperandLoadCurrentCharacter,
                    BytecodeOperandNamesLoadCurrentCharacter,
                >(BytecodeOperandNamesOperandLoadCurrentCharacter::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoadCurrentCharacter::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_load_current_character_on_failure(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseLoadCurrentCharacter::name::<
                    BytecodeOperandNamesOperandLoadCurrentCharacter,
                    BytecodeOperandNamesLoadCurrentCharacter,
                >(BytecodeOperandNamesOperandLoadCurrentCharacter::on_failure),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseLoadCurrentCharacter::get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }> {
    #[inline]
    pub unsafe fn call_load_current_character_unchecked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::LoadCurrentCharacterUnchecked as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked,
                    BytecodeOperandNamesLoadCurrentCharacterUnchecked,
                >(BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::LoadCurrentCharacterUnchecked as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PopRegister as u8 }> {
    #[inline]
    pub unsafe fn call_pop_register(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBase_2::<{ Bytecode::PopRegister as u8 }, { BytecodeOperandType::Register as u8 }>::name::<BytecodeOperandNamesOperandPopRegister, BytecodeOperandNamesPopRegister>(BytecodeOperandNamesOperandPopRegister::register_index)), c": ".as_ptr());
        let val =
            BytecodeOperandsBase_2::<{ Bytecode::PopRegister as u8 }, { BytecodeOperandType::Register as u8 }>::get::<
                u16,
                2,
            >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushBacktrack as u8 }> {
    #[inline]
    pub unsafe fn call_push_backtrack(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBase_2::<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::name::<BytecodeOperandNamesOperandPushBacktrack, BytecodeOperandNamesPushBacktrack>(BytecodeOperandNamesOperandPushBacktrack::label)), c": ".as_ptr());
        let val =
            BytecodeOperandsBase_2::<{ Bytecode::PushBacktrack as u8 }, { BytecodeOperandType::JumpTarget as u8 }>::get::<
                u32,
                4,
            >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushRegister as u8 }> {
    #[inline]
    pub unsafe fn call_push_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBasePushRegister::name::<
                    BytecodeOperandNamesOperandPushRegister,
                    BytecodeOperandNamesPushRegister,
                >(BytecodeOperandNamesOperandPushRegister::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBasePushRegister::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_push_register_stack_check(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBasePushRegister::name::<
                    BytecodeOperandNamesOperandPushRegister,
                    BytecodeOperandNamesPushRegister,
                >(BytecodeOperandNamesOperandPushRegister::stack_check),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBasePushRegister::get::<StackCheckFlag, 4>(*(*this).pc, *(*this).no_gc);
        print_stack_check_flag((*this).os as *mut basic_ostream, val);
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadCurrentPositionFromRegister as u8 }> {
    #[inline]
    pub unsafe fn call_read_current_position_from_register(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::ReadCurrentPositionFromRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                >::name::<
                    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
                    BytecodeOperandNamesReadCurrentPositionFromRegister,
                >(BytecodeOperandNamesOperandReadCurrentPositionFromRegister::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::ReadCurrentPositionFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadStackPointerFromRegister as u8 }> {
    #[inline]
    pub unsafe fn call_read_stack_pointer_from_register(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::ReadStackPointerFromRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                >::name::<
                    BytecodeOperandNamesOperandReadStackPointerFromRegister,
                    BytecodeOperandNamesReadStackPointerFromRegister,
                >(BytecodeOperandNamesOperandReadStackPointerFromRegister::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::ReadStackPointerFromRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetCurrentPositionFromEnd as u8 }> {
    #[inline]
    pub unsafe fn call_set_current_position_from_end(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::SetCurrentPositionFromEnd as u8 },
                    { BytecodeOperandType::Offset as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
                    BytecodeOperandNamesSetCurrentPositionFromEnd,
                >(BytecodeOperandNamesOperandSetCurrentPositionFromEnd::by),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::SetCurrentPositionFromEnd as u8 },
            { BytecodeOperandType::Offset as u8 },
        >::get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetRegister as u8 }> {
    #[inline]
    pub unsafe fn call_set_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSetRegister::name::<
                    BytecodeOperandNamesOperandSetRegister,
                    BytecodeOperandNamesSetRegister,
                >(BytecodeOperandNamesOperandSetRegister::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSetRegister::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_set_register_value(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSetRegister::name::<
                    BytecodeOperandNamesOperandSetRegister,
                    BytecodeOperandNamesSetRegister,
                >(BytecodeOperandNamesOperandSetRegister::value),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSetRegister::get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_bit_in_table_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::bounds_check_offset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i32, 24>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_bit_in_table_table(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<
                    { Bytecode::SkipUntilBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesSkipUntilBitInTable>(
                    BytecodeOperandNamesOperandSkipUntilBitInTable::table,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<
            { Bytecode::SkipUntilBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            i16,
            N,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            u32,
            N,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::bounds_check_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            i32,
            8,
        >(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<
                    BytecodeOperandNamesOperandSkipUntilChar,
                    BytecodeOperandNamesSkipUntilChar,
                >(BytecodeOperandNamesOperandSkipUntilChar::character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3::<{ Bytecode::SkipUntilChar as u8 }, { BytecodeOperandType::Char as u8 }>::get::<
            u16,
            6,
        >(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::operand(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::operand(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_and_bounds_check_offset(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::bounds_check_offset)), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<i32, 12>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_and_character(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharAnd, BytecodeOperandNamesSkipUntilCharAnd>(BytecodeOperandNamesOperandSkipUntilCharAnd::character)), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharAnd as u8 }, { BytecodeOperandType::Uint32 as u8 }>::get::<u16, 6>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::operand(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::operand(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u16, N>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_3<const OP: i32, const N: i32>(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::operand(OP))), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_char_or_char(this: *const Self) {
        print_str(print_string_view(print_str((*this).os as *mut basic_ostream, c", ".as_ptr()), BytecodeOperandsBaseChar::<{ Bytecode::SkipUntilCharOrChar as u8 }, { BytecodeOperandType::Char as u8 }>::name::<BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesSkipUntilCharOrChar>(BytecodeOperandNamesOperandSkipUntilCharOrChar::bounds_check_offset)), c": ".as_ptr());
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilCharOrChar as u8 },
            { BytecodeOperandType::Char as u8 },
        >::get::<i32, 12>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::operand(OP)),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_gt_or_not_bit_in_table_bounds_check_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::bounds_check_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<i32, 24>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_gt_or_not_bit_in_table_character(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::character),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get::<u16, 6>(*(*this).pc, *(*this).no_gc);
        print_as_uc32((*this).os as *mut basic_ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn call_skip_until_gt_or_not_bit_in_table_table(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseChar::<
                    { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
                    { BytecodeOperandType::BitTable as u8 },
                >::name::<
                    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
                    BytecodeOperandNamesSkipUntilGtOrNotBitInTable,
                >(BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::table),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseChar::<
            { Bytecode::SkipUntilGtOrNotBitInTable as u8 },
            { BytecodeOperandType::BitTable as u8 },
        >::get_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked3 as u8 }> {
    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSkipUntilOneOfMasked3::name(
                    BytecodeOperandNamesOperandSkipUntilOneOfMasked3::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSkipUntilOneOfMasked3::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_3<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSkipUntilOneOfMasked3::name(
                    BytecodeOperandNamesOperandSkipUntilOneOfMasked3::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSkipUntilOneOfMasked3::get::<i32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSkipUntilOneOfMasked3::name(
                    BytecodeOperandNamesOperandSkipUntilOneOfMasked3::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSkipUntilOneOfMasked3::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_one_of_masked3(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSkipUntilOneOfMasked3::name(
                    BytecodeOperandNamesOperandSkipUntilOneOfMasked3::bc0_table,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSkipUntilOneOfMasked3::get_bc0_table(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(*val.offset(i as isize) as usize, 2, false));
            i += 1;
        }
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilOneOfMasked as u8 }> {
    #[inline]
    pub unsafe fn call<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSkipUntilOneOfMasked::name(
                    BytecodeOperandNamesOperandSkipUntilOneOfMasked::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSkipUntilOneOfMasked::get::<i16, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_2<const OP: i32, const N: i32>(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSkipUntilOneOfMasked::name(
                    BytecodeOperandNamesOperandSkipUntilOneOfMasked::operand(OP),
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSkipUntilOneOfMasked::get::<u32, N>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_skip_until_one_of_masked(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseSkipUntilOneOfMasked::name(
                    BytecodeOperandNamesOperandSkipUntilOneOfMasked::max_offset,
                ),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseSkipUntilOneOfMasked::get::<i32, 16>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }> {
    #[inline]
    pub unsafe fn call_write_current_position_to_register_cp_offset(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseWriteCurrentPositionToRegister::name::<
                    BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
                    BytecodeOperandNamesWriteCurrentPositionToRegister,
                >(BytecodeOperandNamesOperandWriteCurrentPositionToRegister::cp_offset),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseWriteCurrentPositionToRegister::get::<i16, 4>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn call_write_current_position_to_register_register_index(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBaseWriteCurrentPositionToRegister::name::<
                    BytecodeOperandNamesOperandWriteCurrentPositionToRegister,
                    BytecodeOperandNamesWriteCurrentPositionToRegister,
                >(BytecodeOperandNamesOperandWriteCurrentPositionToRegister::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBaseWriteCurrentPositionToRegister::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteStackPointerToRegister as u8 }> {
    #[inline]
    pub unsafe fn call_write_stack_pointer_to_register(this: *const Self) {
        print_str(
            print_string_view(
                print_str((*this).os as *mut basic_ostream, c", ".as_ptr()),
                BytecodeOperandsBase_2::<
                    { Bytecode::WriteStackPointerToRegister as u8 },
                    { BytecodeOperandType::Register as u8 },
                >::name::<
                    BytecodeOperandNamesOperandWriteStackPointerToRegister,
                    BytecodeOperandNamesWriteStackPointerToRegister,
                >(BytecodeOperandNamesOperandWriteStackPointerToRegister::register_index),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_2::<
            { Bytecode::WriteStackPointerToRegister as u8 },
            { BytecodeOperandType::Register as u8 },
        >::get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        print_as_hex((*this).os as *mut basic_ostream, &AsHex::new(val as usize, 2, false));
    }
}

pub trait Call<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_2<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_12<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_15<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_13<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_16<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_8<const OP: i32, const N: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_14<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

pub trait Call_3<const OP: i32>: Sized {
    unsafe fn call(this: *const Self);
}

impl Call<{ BytecodeOperandNamesOperandAdvanceCpAndGoto::by as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCpAndGoto as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceCpAndGoto as u8 }>::call_advance_cp_and_goto_by(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandAdvanceCpAndGoto::on_goto as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCpAndGoto as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceCpAndGoto as u8 }>::call_advance_cp_and_goto_on_goto(
            this,
        )
    }
}

impl Call_4<{ BytecodeOperandNamesOperandAdvanceCurrentPosition::by as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceCurrentPosition as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceCurrentPosition as u8 }>::call_advance_current_position(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandAdvanceRegister::by as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceRegister as u8 }>::call_advance_register_by(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandAdvanceRegister::register_index as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AdvanceRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AdvanceRegister as u8 }>::call_advance_register_register_index(this)
    }
}

impl<const OP: i32, const N: i32> Call_2<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheck4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AndCheck4Chars as u8 }>::call::<OP, N>(this)
    }
}

impl<const OP: i32, const N: i32> Call_2<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::AndCheckNot4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::AndCheckNot4Chars as u8 }>::call::<OP, N>(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandBacktrack::return_code as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Backtrack as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Backtrack as u8 }>::call_backtrack(this)
    }
}

impl<const OP: i32, const N: i32> Call<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Check4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Check4Chars as u8 }>::call::<OP, N>(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckAtStart::cp_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckAtStart as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckAtStart as u8 }>::call_check_at_start_cp_offset(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckAtStart::on_at_start as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckAtStart as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckAtStart as u8 }>::call_check_at_start_on_at_start(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckBitInTable::on_bit_set as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckBitInTable as u8 }>::call_check_bit_in_table_on_bit_set(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckBitInTable::table as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckBitInTable as u8 }>::call_check_bit_in_table_table(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckCharacter::character as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacter as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacter as u8 }>::call_check_character_character(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckCharacter::on_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacter as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacter as u8 }>::call_check_character_on_equal(
            this,
        )
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::character as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterAfterAnd as u8 }>::call_check_character_after_and(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::mask as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterAfterAnd as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::mask as i32 },
            4,
        >(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterAfterAnd::on_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterAfterAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterAfterAnd as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckCharacterAfterAnd::on_equal as i32 },
            8,
        >(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckCharacterGT::limit as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterGT as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterGT as u8 }>::call_check_character_gt_limit(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckCharacterGT::on_greater as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterGT as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterGT as u8 }>::call_check_character_gt_on_greater(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterInRange::from as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterInRange as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckCharacterInRange::from as i32 },
            2,
        >(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterInRange::to as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterInRange as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckCharacterInRange::to as i32 },
            4,
        >(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterInRange::on_in_range as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterInRange as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterInRange as u8 }>::call_check_character_in_range(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckCharacterLT::limit as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterLT as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterLT as u8 }>::call_check_character_lt_limit(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckCharacterLT::on_less as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterLT as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterLT as u8 }>::call_check_character_lt_on_less(
            this,
        )
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::from as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterNotInRange as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::from as i32 },
            2,
        >(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::to as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterNotInRange as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckCharacterNotInRange::to as i32 },
            4,
        >(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckCharacterNotInRange::on_not_in_range as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckCharacterNotInRange as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckCharacterNotInRange as u8 }>::call_check_character_not_in_range(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandCheckFixedLengthLoop::on_tos_equals_current_position as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckFixedLengthLoop as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckFixedLengthLoop as u8 }>::call_check_fixed_length_loop(
            this,
        )
    }
}

impl<const OP: i32, const N: i32> Call<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNot4Chars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNot4Chars as u8 }>::call::<OP, N>(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotAtStart::cp_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotAtStart as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotAtStart as u8 }>::call_check_not_at_start_cp_offset(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotAtStart::on_not_at_start as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotAtStart as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotAtStart as u8 }>::call_check_not_at_start_on_not_at_start(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRef::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRef as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRef as u8 }>::call_check_not_back_ref_on_not_equal(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRef::start_reg as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRef as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRef as u8 }>::call_check_not_back_ref_start_reg(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefBackward::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefBackward as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefBackward as u8 }>::call_check_not_back_ref_backward_on_not_equal(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefBackward::start_reg as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefBackward as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefBackward as u8 }>::call_check_not_back_ref_backward_start_reg(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCase::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCase as u8 }>::call_check_not_back_ref_no_case_on_not_equal(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCase::start_reg as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCase as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCase as u8 }>::call_check_not_back_ref_no_case_start_reg(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>::call_check_not_back_ref_no_case_backward_on_not_equal(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward::start_reg as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseBackward as u8 }>::call_check_not_back_ref_no_case_backward_start_reg(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>::call_check_not_back_ref_no_case_unicode_on_not_equal(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode::start_reg as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicode as u8 }>::call_check_not_back_ref_no_case_unicode_start_reg(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>::call_check_not_back_ref_no_case_unicode_backward_on_not_equal(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward::start_reg as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotBackRefNoCaseUnicodeBackward as u8 }>::call_check_not_back_ref_no_case_unicode_backward_start_reg(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotCharacter::character as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacter as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacter as u8 }>::call_check_not_character_character(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckNotCharacter::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacter as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacter as u8 }>::call_check_not_character_on_not_equal(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::character as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>::call_check_not_character_after_and(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::mask as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::mask as i32 },
            4,
        >(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::on_not_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckNotCharacterAfterAnd as u8 }>::call::<
            { BytecodeOperandNamesOperandCheckNotCharacterAfterAnd::on_not_equal as i32 },
            8,
        >(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckPosition::cp_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckPosition as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckPosition as u8 }>::call_check_position_cp_offset(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckPosition::on_failure as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckPosition as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckPosition as u8 }>::call_check_position_on_failure(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckSpecialClassRanges::character_set as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckSpecialClassRanges as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckSpecialClassRanges as u8 }>::call_check_special_class_ranges_character_set(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandCheckSpecialClassRanges::on_no_match as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::CheckSpecialClassRanges as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::CheckSpecialClassRanges as u8 }>::call_check_special_class_ranges_on_no_match(this)
    }
}

impl<const OP: i32, const N: i32> Call<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ClearRegisters as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::ClearRegisters as u8 }>::call::<OP, N>(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandGoTo::label as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::GoTo as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::GoTo as u8 }>::call_go_to(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandIfRegisterEqPos::on_eq as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterEqPos as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterEqPos as u8 }>::call_if_register_eq_pos_on_eq(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandIfRegisterEqPos::register_index as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterEqPos as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterEqPos as u8 }>::call_if_register_eq_pos_register_index(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandIfRegisterGE::comparand as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterGE as u8 }>::call_if_register_ge_comparand(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandIfRegisterGE::on_greater_or_equal as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterGE as u8 }>::call_if_register_ge_on_greater_or_equal(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandIfRegisterGE::register_index as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterGE as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterGE as u8 }>::call_if_register_ge_register_index(
            this,
        )
    }
}

impl Call_2<{ BytecodeOperandNamesOperandIfRegisterLT::comparand as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterLT as u8 }>::call_if_register_lt_comparand(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandIfRegisterLT::on_less_than as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterLT as u8 }>::call_if_register_lt_on_less_than(
            this,
        )
    }
}

impl Call_2<{ BytecodeOperandNamesOperandIfRegisterLT::register_index as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::IfRegisterLT as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::IfRegisterLT as u8 }>::call_if_register_lt_register_index(
            this,
        )
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoad2CurrentChars::bounds_check_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentChars as u8 }>::call_load2_current_chars_bounds_check_offset(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoad2CurrentChars::cp_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentChars as u8 }>::call_load2_current_chars_cp_offset(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoad2CurrentChars::on_failure as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentChars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentChars as u8 }>::call_load2_current_chars_on_failure(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked::cp_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load2CurrentCharsUnchecked as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load2CurrentCharsUnchecked as u8 }>::call_load2_current_chars_unchecked(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoad4CurrentChars::bounds_check_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentChars as u8 }>::call_load4_current_chars_bounds_check_offset(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoad4CurrentChars::cp_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentChars as u8 }>::call_load4_current_chars_cp_offset(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoad4CurrentChars::on_failure as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentChars as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentChars as u8 }>::call_load4_current_chars_on_failure(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked::cp_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::Load4CurrentCharsUnchecked as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::Load4CurrentCharsUnchecked as u8 }>::call_load4_current_chars_unchecked(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoadCurrentCharacter::bounds_check_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacter as u8 }>::call_load_current_character_bounds_check_offset(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoadCurrentCharacter::cp_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacter as u8 }>::call_load_current_character_cp_offset(this)
    }
}

impl Call_2<{ BytecodeOperandNamesOperandLoadCurrentCharacter::on_failure as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacter as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacter as u8 }>::call_load_current_character_on_failure(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked::cp_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::LoadCurrentCharacterUnchecked as u8 }>::call_load_current_character_unchecked(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandPopRegister::register_index as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PopRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PopRegister as u8 }>::call_pop_register(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandPushBacktrack::label as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushBacktrack as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PushBacktrack as u8 }>::call_push_backtrack(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandPushRegister::register_index as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PushRegister as u8 }>::call_push_register_register_index(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandPushRegister::stack_check as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::PushRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::PushRegister as u8 }>::call_push_register_stack_check(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandReadCurrentPositionFromRegister::register_index as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadCurrentPositionFromRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::ReadCurrentPositionFromRegister as u8 }>::call_read_current_position_from_register(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandReadStackPointerFromRegister::register_index as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::ReadStackPointerFromRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::ReadStackPointerFromRegister as u8 }>::call_read_stack_pointer_from_register(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandSetCurrentPositionFromEnd::by as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetCurrentPositionFromEnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SetCurrentPositionFromEnd as u8 }>::call_set_current_position_from_end(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandSetRegister::register_index as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SetRegister as u8 }>::call_set_register_register_index(
            this,
        )
    }
}

impl Call<{ BytecodeOperandNamesOperandSetRegister::value as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SetRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SetRegister as u8 }>::call_set_register_value(this)
    }
}

impl<const OP: i32, const N: i32> Call_12<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call::<OP, N>(this)
    }
}

impl Call_15<{ BytecodeOperandNamesOperandSkipUntilBitInTable::bounds_check_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call_skip_until_bit_in_table_bounds_check_offset(this)
    }
}

impl<const OP: i32, const N: i32> Call_13<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call_2::<OP, N>(this)
    }
}

impl Call_16<{ BytecodeOperandNamesOperandSkipUntilBitInTable::table as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilBitInTable as u8 }>::call_skip_until_bit_in_table_table(this)
    }
}

impl<const OP: i32, const N: i32> Call_12<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call::<OP, N>(this)
    }
}

impl Call_15<{ BytecodeOperandNamesOperandSkipUntilChar::bounds_check_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call_skip_until_char_bounds_check_offset(this)
    }
}

impl Call_16<{ BytecodeOperandNamesOperandSkipUntilChar::character as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call_skip_until_char_character(
            this,
        )
    }
}

impl<const OP: i32, const N: i32> Call_13<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilChar as u8 }>::call_2::<OP, N>(this)
    }
}

impl<const OP: i32, const N: i32> Call_8<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call::<OP, N>(this)
    }
}

impl Call_14<{ BytecodeOperandNamesOperandSkipUntilCharAnd::bounds_check_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_skip_until_char_and_bounds_check_offset(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::character as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_skip_until_char_and_character(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::mask as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilCharAnd::mask as i32 },
            8,
        >(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::on_match as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilCharAnd::on_match as i32 },
            16,
        >(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharAnd::on_no_match as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharAnd as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharAnd as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilCharAnd::on_no_match as i32 },
            20,
        >(this)
    }
}

impl<const OP: i32, const N: i32> Call_8<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call::<OP, N>(this)
    }
}

impl Call_14<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::bounds_check_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call_skip_until_char_or_char(
            this,
        )
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::char1 as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::char1 as i32 },
            6,
        >(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::char2 as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::char2 as i32 },
            8,
        >(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::on_match as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_match as i32 },
            16,
        >(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilCharOrChar::on_no_match as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilCharOrChar as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilCharOrChar as u8 }>::call_3::<
            { BytecodeOperandNamesOperandSkipUntilCharOrChar::on_no_match as i32 },
            20,
        >(this)
    }
}

impl<const OP: i32, const N: i32> Call_8<OP, N>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call::<OP, N>(this)
    }
}

impl Call_14<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::bounds_check_offset as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_skip_until_gt_or_not_bit_in_table_bounds_check_offset(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::character as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_skip_until_gt_or_not_bit_in_table_character(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_match as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_match as i32 },
            28,
        >(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_no_match as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_2::<
            { BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::on_no_match as i32 },
            32,
        >(this)
    }
}

impl Call_3<{ BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable::table as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::SkipUntilGtOrNotBitInTable as u8 }>::call_skip_until_gt_or_not_bit_in_table_table(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandWriteCurrentPositionToRegister::cp_offset as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::WriteCurrentPositionToRegister as u8 }>::call_write_current_position_to_register_cp_offset(this)
    }
}

impl Call<{ BytecodeOperandNamesOperandWriteCurrentPositionToRegister::register_index as i32 }, 0>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteCurrentPositionToRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::WriteCurrentPositionToRegister as u8 }>::call_write_current_position_to_register_register_index(this)
    }
}

impl Call_4<{ BytecodeOperandNamesOperandWriteStackPointerToRegister::register_index as i32 }>
    for RegExpBytecodeDisassembleSingleClosure<{ Bytecode::WriteStackPointerToRegister as u8 }>
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        RegExpBytecodeDisassembleSingleClosure::<{ Bytecode::WriteStackPointerToRegister as u8 }>::call_write_stack_pointer_to_register(this)
    }
}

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
