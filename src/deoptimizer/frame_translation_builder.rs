// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/frame-translation-builder.cc, src/deoptimizer/frame-translation-builder.h

use crate::lib::optional::optional;
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::base::vlq::{DATA_MASK, vlq_encode, vlq_encode_unsigned};
use crate::src::codegen::register_base::NUM_REGISTERS;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{CreateArgumentsType, SYSTEM_POINTER_SIZE};
use crate::src::deoptimizer::translated_state::NO_WASM_RETURN_KIND;
use crate::src::deoptimizer::translation_opcode::{
    MAX_TRANSLATION_OPERAND_COUNT, NUM_TRANSLATION_OPCODES, TranslationOpcode,
};
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::deoptimization_data::{DeoptTranslationIterator, DeoptimizationFrameTranslation};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase, TrustedByteArray};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::ValueKind;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{New, NewWith2Operands, NewWith3Operands, NewWithOperands, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTranslationBuilder {
    pub contents: ZoneVector<u8>,
    /// If match_previous_allowed is false, then this vector contains the
    /// instructions written so far in the current translation (since the last
    /// BEGIN). If match_previous_allowed is true, then this vector contains the
    /// instructions from the basis translation (the one written with
    /// !match_previous_allowed). This allows Add() to easily check whether a
    /// newly added instruction matches the corresponding one from the basis
    /// translation.
    pub basis_instructions: ZoneVector<FrameTranslationBuilderInstruction>,
    /// How many consecutive instructions we've skipped writing because they match
    /// the basis translation.
    pub matching_instructions_count: usize,
    pub total_matching_instructions_in_current_translation: usize,
    /// The current index within basis_instructions.
    pub instruction_index_within_translation: usize,
    /// The byte index within the contents array of the BEGIN instruction for the
    /// basis translation (the most recent translation which was fully written out,
    /// not using MATCH_PREVIOUS_TRANSLATION instructions).
    pub index_of_basis_translation_start: i32,
    /// Whether the builder can use MATCH_PREVIOUS_TRANSLATION in the current
    /// translation.
    pub match_previous_allowed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTranslationBuilderInstruction {
    pub opcode: TranslationOpcode,
    /// The operands for the instruction. Signed values were static_casted to
    /// unsigned.
    pub operands: [u32; MAX_TRANSLATION_OPERAND_COUNT as usize],
}

impl FrameTranslationBuilderInstruction {
    #[inline]
    pub unsafe fn new(opcode: TranslationOpcode) -> Self {
        Self { opcode, operands: [0; MAX_TRANSLATION_OPERAND_COUNT as usize] }
    }

    #[inline]
    pub unsafe fn new_signed_operand_signed_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: SignedOperand,
        operands_4: UnsignedOperand,
        operands_5: SignedOperand,
        operands_6: SignedOperand,
    ) -> Self {
        Self {
            opcode,
            operands: [
                operands.base.value(),
                operands_2.base.value(),
                operands_3.base.value(),
                operands_4.base.value(),
                operands_5.base.value(),
                operands_6.base.value(),
            ],
        }
    }

    #[inline]
    pub unsafe fn new_signed_operand_translation_opcode(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: SignedOperand,
        operands_4: UnsignedOperand,
    ) -> Self {
        Self {
            opcode,
            operands: [
                operands.base.value(),
                operands_2.base.value(),
                operands_3.base.value(),
                operands_4.base.value(),
                0,
                0,
            ],
        }
    }

    #[inline]
    pub unsafe fn new_unsigned_operand_signed_operand_signed_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: UnsignedOperand,
        operands_4: SignedOperand,
    ) -> Self {
        Self {
            opcode,
            operands: [
                operands.base.value(),
                operands_2.base.value(),
                operands_3.base.value(),
                operands_4.base.value(),
                0,
                0,
            ],
        }
    }

    #[inline]
    pub unsafe fn new_unsigned_operand_signed_operand_translation_opcode(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_2.base.value(), operands_3.base.value(), 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_translation_opcode_signed_operand_signed_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_2.base.value(), 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_unsigned_operand_unsigned_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: UnsignedOperand,
        operands_3: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_2.base.value(), operands_3.base.value(), 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_translation_opcode_signed_operand_unsigned_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_2.base.value(), 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_signed_operand(opcode: TranslationOpcode, operands: SignedOperand) -> Self {
        Self { opcode, operands: [operands.base.value(), 0, 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_small_unsigned_operand(opcode: TranslationOpcode, operands: SmallUnsignedOperand) -> Self {
        Self { opcode, operands: [operands.base.value(), 0, 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_translation_opcode_unsigned_operand(
        opcode: TranslationOpcode,
        operands: UnsignedOperand,
        operands_2: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_2.base.value(), 0, 0, 0, 0] }
    }
}

impl FrameTranslationBuilder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            contents: ZoneVector::<u8>::new(zone),
            basis_instructions: ZoneVector::<FrameTranslationBuilderInstruction>::new(zone),
            matching_instructions_count: 0,
            total_matching_instructions_in_current_translation: 0,
            instruction_index_within_translation: 0,
            index_of_basis_translation_start: 0,
            match_previous_allowed: true,
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> u32 { ZoneVector::<u8>::size(&raw const (*this).contents) as u32 }

    #[inline]
    pub unsafe fn size_in_bytes(this: *const Self) -> u32 { Self::size(this) }
}

rt::forward!(FrameTranslationBuilderInstruction as NewWith3Operands<SignedOperand, UnsignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: SignedOperand, operands_4: UnsignedOperand) -> Self = Self::new_signed_operand_translation_opcode);
rt::forward!(FrameTranslationBuilderInstruction as NewWith3Operands<UnsignedOperand, SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand, operands_4: SignedOperand) -> Self = Self::new_unsigned_operand_signed_operand_signed_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWith2Operands<SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand) -> Self = Self::new_unsigned_operand_signed_operand_translation_opcode);
rt::forward!(FrameTranslationBuilderInstruction as NewWithOperands<SignedOperand, SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand) -> Self = Self::new_translation_opcode_signed_operand_signed_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWith2Operands<UnsignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: UnsignedOperand, operands_3: UnsignedOperand) -> Self = Self::new_unsigned_operand_unsigned_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWithOperands<SignedOperand, UnsignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: UnsignedOperand) -> Self = Self::new_translation_opcode_signed_operand_unsigned_operand);
rt::forward!(FrameTranslationBuilderInstruction as New<SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand) -> Self = Self::new_signed_operand);
rt::forward!(FrameTranslationBuilderInstruction as New<SmallUnsignedOperand>: new(opcode: TranslationOpcode, operands: SmallUnsignedOperand) -> Self = Self::new_small_unsigned_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWithOperands<UnsignedOperand, UnsignedOperand>: new(opcode: TranslationOpcode, operands: UnsignedOperand, operands_2: UnsignedOperand) -> Self = Self::new_translation_opcode_unsigned_operand);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandBase {
    pub value: u32,
}

impl OperandBase {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value } }

    #[inline]
    pub unsafe fn value(self) -> u32 { self.value }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallUnsignedOperand {
    pub base: OperandBase,
}

impl SmallUnsignedOperand {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { base: OperandBase::new(value) } }

    #[inline]
    pub unsafe fn write_vlq(this: *mut Self, buffer: *mut ZoneVector<u8>) {
        ZoneVector::<u8>::push_back_3(buffer, &mut ((*this).base.value() as u8));
    }
}

rt::forward!(SmallUnsignedOperand as WriteVlq: write_vlq(this: *mut Self, buffer: *mut ZoneVector<u8>) = Self::write_vlq);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperand {
    pub base: OperandBase,
}

impl UnsignedOperand {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self::from_u32(value as u32) }

    #[inline]
    pub unsafe fn from_u32(value: u32) -> Self { Self { base: OperandBase::new(value) } }

    #[inline]
    pub unsafe fn write_vlq(this: *mut Self, buffer: *mut ZoneVector<u8>) {
        vlq_encode_unsigned(
            move |value: u8| {
                ZoneVector::<u8>::push_back_copy_3(buffer, &raw const value);
            },
            (*this).base.value(),
        );
    }
}

rt::forward!(UnsignedOperand as WriteVlq: write_vlq(this: *mut Self, buffer: *mut ZoneVector<u8>) = Self::write_vlq);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignedOperand {
    pub base: OperandBase,
}

impl SignedOperand {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { base: OperandBase::new(value as u32) } }

    #[inline]
    pub unsafe fn write_vlq(this: *mut Self, buffer: *mut ZoneVector<u8>) {
        vlq_encode(
            move |value: u8| -> *mut u8 {
                ZoneVector::<u8>::push_back_copy_3(buffer, &raw const value);
                ZoneVector::<u8>::back_mut(buffer)
            },
            (*this).base.value() as i32,
        );
    }
}

rt::forward!(SignedOperand as WriteVlq: write_vlq(this: *mut Self, buffer: *mut ZoneVector<u8>) = Self::write_vlq);

#[inline]
pub unsafe fn operands_equal(expected_operands: *mut u32) -> bool { true }

#[inline]
pub unsafe fn operands_equal_signed_operand_signed_operand(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: SignedOperand,
    operands_4: UnsignedOperand,
    operands_5: SignedOperand,
    operands_6: SignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_4.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_5.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_6.base.value()
}

#[inline]
pub unsafe fn operands_equal_signed_operand_u32(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: SignedOperand,
    operands_4: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_4.base.value()
}

#[inline]
pub unsafe fn operands_equal_unsigned_operand_signed_operand_signed_operand(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: UnsignedOperand,
    operands_4: SignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_4.base.value()
}

#[inline]
pub unsafe fn operands_equal_unsigned_operand_signed_operand_u32(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
}

#[inline]
pub unsafe fn operands_equal_u32_signed_operand_signed_operand(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_2: SignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
}

#[inline]
pub unsafe fn operands_equal_unsigned_operand_unsigned_operand(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_2: UnsignedOperand,
    operands_3: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
}

#[inline]
pub unsafe fn operands_equal_u32_signed_operand_unsigned_operand(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_2: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
}

#[inline]
pub unsafe fn operands_equal_signed_operand(expected_operands: *mut u32, operands: SignedOperand) -> bool {
    *expected_operands == operands.base.value()
}

#[inline]
pub unsafe fn operands_equal_small_unsigned_operand(
    expected_operands: *mut u32,
    operands: SmallUnsignedOperand,
) -> bool {
    *expected_operands == operands.base.value()
}

#[inline]
pub unsafe fn operands_equal_u32_unsigned_operand(
    mut expected_operands: *mut u32,
    operands: UnsignedOperand,
    operands_2: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.base.value()
}

rt::forward!(*mut u32 as OperandsEqualWith3Operands<SignedOperand, UnsignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand, operands_3: SignedOperand, operands_4: UnsignedOperand) -> bool = operands_equal_signed_operand_u32);
rt::forward!(*mut u32 as OperandsEqualWith3Operands<UnsignedOperand, SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand, operands_4: SignedOperand) -> bool = operands_equal_unsigned_operand_signed_operand_signed_operand);
rt::forward!(*mut u32 as OperandsEqualWith2Operands<SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand) -> bool = operands_equal_unsigned_operand_signed_operand_u32);
rt::forward!(*mut u32 as OperandsEqualWithOperands<SignedOperand, SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand) -> bool = operands_equal_u32_signed_operand_signed_operand);
rt::forward!(*mut u32 as OperandsEqualWith2Operands<UnsignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: UnsignedOperand, operands_3: UnsignedOperand) -> bool = operands_equal_unsigned_operand_unsigned_operand);
rt::forward!(*mut u32 as OperandsEqualWithOperands<SignedOperand, UnsignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: UnsignedOperand) -> bool = operands_equal_u32_signed_operand_unsigned_operand);
rt::forward!(*mut u32 as OperandsEqual<SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand) -> bool = operands_equal_signed_operand);
rt::forward!(*mut u32 as OperandsEqual<SmallUnsignedOperand>: operands_equal(expected_operands: Self, operands: SmallUnsignedOperand) -> bool = operands_equal_small_unsigned_operand);
rt::forward!(*mut u32 as OperandsEqualWithOperands<UnsignedOperand, UnsignedOperand>: operands_equal(expected_operands: Self, operands: UnsignedOperand, operands_2: UnsignedOperand) -> bool = operands_equal_u32_unsigned_operand);

pub trait WriteVlq: Sized {
    unsafe fn write_vlq(this: *mut Self, buffer: *mut ZoneVector<u8>);
}

impl FrameTranslationBuilder {
    /// Adds the instruction to contents, without performing the other steps of
    /// Add().
    pub unsafe fn add_raw_to_contents_2(this: *mut Self, opcode: TranslationOpcode) {
        ZoneVector::<u8>::push_back_3(&raw mut (*this).contents, &mut (opcode as u8));
    }

    pub unsafe fn add_raw_to_contents_signed_operand_2(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: UnsignedOperand,
        mut operands_5: SignedOperand,
        mut operands_6: SignedOperand,
    ) {
        ZoneVector::<u8>::push_back_3(&raw mut (*this).contents, &mut (opcode as u8));
        SignedOperand::write_vlq(&raw mut operands, &raw mut (*this).contents);
        SignedOperand::write_vlq(&raw mut operands_2, &raw mut (*this).contents);
        SignedOperand::write_vlq(&raw mut operands_3, &raw mut (*this).contents);
        UnsignedOperand::write_vlq(&raw mut operands_4, &raw mut (*this).contents);
        SignedOperand::write_vlq(&raw mut operands_5, &raw mut (*this).contents);
        SignedOperand::write_vlq(&raw mut operands_6, &raw mut (*this).contents);
    }

    pub unsafe fn add_raw_to_contents_signed_operand<T2: Copy, T3: Copy>(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: SignedOperand,
        mut operands_3: T2,
        mut operands_4: T3,
    ) where
        T2: WriteVlq,
        T3: WriteVlq,
    {
        ZoneVector::<u8>::push_back_3(&raw mut (*this).contents, &mut (opcode as u8));
        SignedOperand::write_vlq(&raw mut operands, &raw mut (*this).contents);
        SignedOperand::write_vlq(&raw mut operands_2, &raw mut (*this).contents);
        <T2 as WriteVlq>::write_vlq(&raw mut operands_3, &raw mut (*this).contents);
        <T3 as WriteVlq>::write_vlq(&raw mut operands_4, &raw mut (*this).contents);
    }

    pub unsafe fn add_raw_to_contents<T0: Copy, T1: Copy, T2: Copy>(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: T0,
        mut operands_2: T1,
        mut operands_3: T2,
    ) where
        T0: WriteVlq,
        T1: WriteVlq,
        T2: WriteVlq,
    {
        ZoneVector::<u8>::push_back_3(&raw mut (*this).contents, &mut (opcode as u8));
        <T0 as WriteVlq>::write_vlq(&raw mut operands, &raw mut (*this).contents);
        <T1 as WriteVlq>::write_vlq(&raw mut operands_2, &raw mut (*this).contents);
        <T2 as WriteVlq>::write_vlq(&raw mut operands_3, &raw mut (*this).contents);
    }

    pub unsafe fn add_raw_to_contents_translation_opcode<T0: Copy, T1: Copy>(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: T0,
        mut operands_2: T1,
    ) where
        T0: WriteVlq,
        T1: WriteVlq,
    {
        ZoneVector::<u8>::push_back_3(&raw mut (*this).contents, &mut (opcode as u8));
        <T0 as WriteVlq>::write_vlq(&raw mut operands, &raw mut (*this).contents);
        <T1 as WriteVlq>::write_vlq(&raw mut operands_2, &raw mut (*this).contents);
    }

    pub unsafe fn add_raw_to_contents_3<T0: Copy>(this: *mut Self, opcode: TranslationOpcode, mut operands: T0)
    where
        T0: WriteVlq,
    {
        ZoneVector::<u8>::push_back_3(&raw mut (*this).contents, &mut (opcode as u8));
        <T0 as WriteVlq>::write_vlq(&raw mut operands, &raw mut (*this).contents);
    }

    /// Either adds the instruction or increments matching_instructions_count,
    /// depending on whether the instruction matches the corresponding instruction
    /// from the previous translation.
    pub unsafe fn add_3<T2: Copy, T3: Copy>(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: SignedOperand,
        mut operands_3: T2,
        mut operands_4: T3,
    ) where
        *mut u32: OperandsEqualWith3Operands<T2, T3>,
        T2: WriteVlq,
        T3: WriteVlq,
        FrameTranslationBuilderInstruction: NewWith3Operands<T2, T3>,
    {
        if (*this).match_previous_allowed
            && (*this).instruction_index_within_translation
                < ZoneVector::<FrameTranslationBuilderInstruction>::size(&raw const (*this).basis_instructions)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .opcode
            && <*mut u32 as OperandsEqualWith3Operands<T2, T3>>::operands_equal(
                &raw mut (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .operands as *mut u32,
                operands,
                operands_2,
                operands_3,
                operands_4,
            )
        {
            (*this).matching_instructions_count = (*this).matching_instructions_count.wrapping_add(1);
        } else {
            Self::finish_pending_instruction_if_needed(this);
            Self::add_raw_to_contents_signed_operand::<T2, T3>(
                this, opcode, operands, operands_2, operands_3, operands_4,
            );
            if !(*this).match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilderInstruction>::emplace_back_ref_signed_operand::<T2, T3>(
                    &raw mut (*this).basis_instructions,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_2,
                    &raw mut operands_3,
                    &raw mut operands_4,
                );
            }
        }
        (*this).instruction_index_within_translation = (*this).instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add_unsigned_operand<T1: Copy>(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: T1,
        mut operands_3: UnsignedOperand,
    ) where
        *mut u32: OperandsEqualWith2Operands<T1>,
        T1: WriteVlq,
        FrameTranslationBuilderInstruction: NewWith2Operands<T1>,
    {
        if (*this).match_previous_allowed
            && (*this).instruction_index_within_translation
                < ZoneVector::<FrameTranslationBuilderInstruction>::size(&raw const (*this).basis_instructions)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .opcode
            && <*mut u32 as OperandsEqualWith2Operands<T1>>::operands_equal(
                &raw mut (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .operands as *mut u32,
                operands,
                operands_2,
                operands_3,
            )
        {
            (*this).matching_instructions_count = (*this).matching_instructions_count.wrapping_add(1);
        } else {
            Self::finish_pending_instruction_if_needed(this);
            Self::add_raw_to_contents::<SignedOperand, T1, UnsignedOperand>(
                this, opcode, operands, operands_2, operands_3,
            );
            if !(*this).match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilderInstruction>::emplace_back_unsigned_operand::<T1>(
                    &raw mut (*this).basis_instructions,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_2,
                    &raw mut operands_3,
                );
            }
        }
        (*this).instruction_index_within_translation = (*this).instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add_translation_opcode<T0: Copy, T1: Copy>(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: T0,
        mut operands_2: T1,
    ) where
        *mut u32: OperandsEqualWithOperands<T0, T1>,
        T0: WriteVlq,
        T1: WriteVlq,
        FrameTranslationBuilderInstruction: NewWithOperands<T0, T1>,
    {
        if (*this).match_previous_allowed
            && (*this).instruction_index_within_translation
                < ZoneVector::<FrameTranslationBuilderInstruction>::size(&raw const (*this).basis_instructions)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .opcode
            && <*mut u32 as OperandsEqualWithOperands<T0, T1>>::operands_equal(
                &raw mut (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .operands as *mut u32,
                operands,
                operands_2,
            )
        {
            (*this).matching_instructions_count = (*this).matching_instructions_count.wrapping_add(1);
        } else {
            Self::finish_pending_instruction_if_needed(this);
            Self::add_raw_to_contents_translation_opcode::<T0, T1>(this, opcode, operands, operands_2);
            if !(*this).match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilderInstruction>::emplace_back_translation_opcode::<T0, T1>(
                    &raw mut (*this).basis_instructions,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_2,
                );
            }
        }
        (*this).instruction_index_within_translation = (*this).instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add<T0: Copy>(this: *mut Self, mut opcode: TranslationOpcode, mut operands: T0)
    where
        *mut u32: OperandsEqual<T0>,
        T0: WriteVlq,
        FrameTranslationBuilderInstruction: New<T0>,
    {
        if (*this).match_previous_allowed
            && (*this).instruction_index_within_translation
                < ZoneVector::<FrameTranslationBuilderInstruction>::size(&raw const (*this).basis_instructions)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .opcode
            && <*mut u32 as OperandsEqual<T0>>::operands_equal(
                &raw mut (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .operands as *mut u32,
                operands,
            )
        {
            (*this).matching_instructions_count = (*this).matching_instructions_count.wrapping_add(1);
        } else {
            Self::finish_pending_instruction_if_needed(this);
            Self::add_raw_to_contents_3::<T0>(this, opcode, operands);
            if !(*this).match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilderInstruction>::emplace_back_ref_ref::<T0>(
                    &raw mut (*this).basis_instructions,
                    &raw mut opcode,
                    &raw mut operands,
                );
            }
        }
        (*this).instruction_index_within_translation = (*this).instruction_index_within_translation.wrapping_add(1);
    }

    /// Adds a BEGIN instruction to contents, but does not update other state.
    /// Used by begin_translation.
    pub unsafe fn add_raw_begin(
        this: *mut Self,
        update_feedback: bool,
        operands: UnsignedOperand,
        operands_2: SignedOperand,
        operands_3: SignedOperand,
    ) {
        let opcode: TranslationOpcode = if update_feedback {
            TranslationOpcode::BEGIN_WITH_FEEDBACK
        } else {
            TranslationOpcode::BEGIN_WITHOUT_FEEDBACK
        };
        Self::add_raw_to_contents::<UnsignedOperand, SignedOperand, SignedOperand>(
            this, opcode, operands, operands_2, operands_3,
        );
    }

    pub unsafe fn begin_translation(
        this: *mut Self,
        frame_count: i32,
        jsframe_count: i32,
        update_feedback: bool,
    ) -> i32 {
        Self::finish_pending_instruction_if_needed(this);
        // TODO(375937549): Convert to uint32_t.
        let start_index = Self::size(this) as i32;
        let mut distance_from_last_start: i32 = 0;
        // We should reuse an existing basis translation if:
        // - we just finished writing the basis translation
        //   (match_previous_allowed is false), or
        // - the translation we just finished was moderately successful at reusing
        //   instructions from the basis translation. We'll define "moderately
        //   successful" as reusing more than 3/4 of the basis instructions.
        // Otherwise we should reset and write a new basis translation. At the
        // beginning, match_previous_allowed is initialized to true so that this
        // logic decides to start a new basis translation.
        if !(*this).match_previous_allowed
            || (*this).total_matching_instructions_in_current_translation
                > (*this).instruction_index_within_translation / 4 * 3
        {
            // Use the existing basis translation.
            distance_from_last_start = start_index.wrapping_sub((*this).index_of_basis_translation_start);
            (*this).match_previous_allowed = true;
        } else {
            // Abandon the existing basis translation and write a new one.
            ZoneVector::<FrameTranslationBuilderInstruction>::clear(&raw mut (*this).basis_instructions);
            (*this).index_of_basis_translation_start = start_index;
            (*this).match_previous_allowed = false;
        }
        (*this).total_matching_instructions_in_current_translation = 0;
        (*this).instruction_index_within_translation = 0;
        // BEGIN instructions can't be replaced by MATCH_PREVIOUS_TRANSLATION, so
        // use a special helper function rather than calling Add().
        Self::add_raw_begin(
            this,
            update_feedback,
            UnsignedOperand::new(distance_from_last_start),
            SignedOperand::new(frame_count),
            SignedOperand::new(jsframe_count),
        );
        start_index
    }

    pub unsafe fn finish_pending_instruction_if_needed(this: *mut Self) {
        if (*this).matching_instructions_count != 0 {
            (*this).total_matching_instructions_in_current_translation = (*this)
                .total_matching_instructions_in_current_translation
                .wrapping_add((*this).matching_instructions_count);
            // There is a short form for the MATCH_PREVIOUS_TRANSLATION instruction
            // because it's the most common opcode: rather than spending a byte on the
            // opcode and a second byte on the operand, we can use only a single byte
            // which doesn't match any valid opcode.
            let max_shortenable_operand = u8::MAX as i32 - NUM_TRANSLATION_OPCODES;
            if (*this).matching_instructions_count <= max_shortenable_operand as usize {
                ZoneVector::<u8>::push_back_3(
                    &raw mut (*this).contents,
                    &mut ((NUM_TRANSLATION_OPCODES as usize).wrapping_add((*this).matching_instructions_count) as u8),
                );
            } else {
                // The operand didn't fit in the opcode byte, so encode it normally.
                Self::add_raw_to_contents_3::<UnsignedOperand>(
                    this,
                    TranslationOpcode::MATCH_PREVIOUS_TRANSLATION,
                    UnsignedOperand::from_u32((*this).matching_instructions_count as u32),
                );
            }
            (*this).matching_instructions_count = 0;
        }
    }
}

pub trait OperandsEqualWith3Operands<T2, T3>: Sized {
    unsafe fn operands_equal(
        expected_operands: *mut u32,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: T2,
        operands_4: T3,
    ) -> bool;
}

pub trait OperandsEqualWith2Operands<T1>: Sized {
    unsafe fn operands_equal(
        expected_operands: *mut u32,
        operands: SignedOperand,
        operands_2: T1,
        operands_3: UnsignedOperand,
    ) -> bool;
}

pub trait OperandsEqualWithOperands<T0, T1>: Sized {
    unsafe fn operands_equal(expected_operands: *mut u32, operands: T0, operands_2: T1) -> bool;
}

pub trait OperandsEqual<T0>: Sized {
    unsafe fn operands_equal(expected_operands: *mut u32, operands: T0) -> bool;
}

impl FrameTranslationBuilder {
    pub unsafe fn add_2(this: *mut Self, mut opcode: TranslationOpcode) {
        if (*this).match_previous_allowed
            && (*this).instruction_index_within_translation
                < ZoneVector::<FrameTranslationBuilderInstruction>::size(&raw const (*this).basis_instructions)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .opcode
            && operands_equal(
                &raw mut (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .operands as *mut u32,
            )
        {
            (*this).matching_instructions_count = (*this).matching_instructions_count.wrapping_add(1);
        } else {
            Self::finish_pending_instruction_if_needed(this);
            Self::add_raw_to_contents_2(this, opcode);
            if !(*this).match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilderInstruction>::emplace_back_frame_translation_builder_instruction(
                    &raw mut (*this).basis_instructions,
                    &raw mut opcode,
                );
            }
        }
        (*this).instruction_index_within_translation = (*this).instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add_signed_operand(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: UnsignedOperand,
        mut operands_5: SignedOperand,
        mut operands_6: SignedOperand,
    ) {
        if (*this).match_previous_allowed
            && (*this).instruction_index_within_translation
                < ZoneVector::<FrameTranslationBuilderInstruction>::size(&raw const (*this).basis_instructions)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .opcode
            && operands_equal_signed_operand_signed_operand(
                &raw mut (*ZoneVector::<FrameTranslationBuilderInstruction>::index_mut(
                    &raw mut (*this).basis_instructions,
                    (*this).instruction_index_within_translation,
                ))
                .operands as *mut u32,
                operands,
                operands_2,
                operands_3,
                operands_4,
                operands_5,
                operands_6,
            )
        {
            (*this).matching_instructions_count = (*this).matching_instructions_count.wrapping_add(1);
        } else {
            Self::finish_pending_instruction_if_needed(this);
            Self::add_raw_to_contents_signed_operand_2(
                this, opcode, operands, operands_2, operands_3, operands_4, operands_5, operands_6,
            );
            if !(*this).match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilderInstruction>::emplace_back_signed_operand(
                    &raw mut (*this).basis_instructions,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_2,
                    &raw mut operands_3,
                    &raw mut operands_4,
                    &raw mut operands_5,
                    &raw mut operands_6,
                );
            }
        }
        (*this).instruction_index_within_translation = (*this).instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn to_frame_translation(
        this: *mut Self,
        factory: *mut LocalFactory,
    ) -> DirectHandle<DeoptimizationFrameTranslation> {
        Self::finish_pending_instruction_if_needed(this);
        let input_size = Self::size_in_bytes(this);
        let result = FactoryBase::<LocalFactory>::new_deoptimization_frame_translation(
            factory as *mut FactoryBase<LocalFactory>,
            input_size,
        );
        if input_size == 0 {
            return result;
        }
        rt::memcpy(
            PrimitiveArrayBase::<TrustedByteArray, u8, TrustedFixedArrayBase>::begin(
                result.arrow().arrow().arrow() as *mut PrimitiveArrayBase<TrustedByteArray, u8, TrustedFixedArrayBase>
            ) as *mut rt::c_void,
            ZoneVector::<u8>::data_mut(&raw mut (*this).contents) as *const rt::c_void,
            ZoneVector::<u8>::size(&raw const (*this).contents) * size_of::<u8>(),
        );
        result
    }

    pub unsafe fn to_frame_translation_wasm(this: *mut Self) -> ConstVector<u8> {
        Self::finish_pending_instruction_if_needed(this);
        let result = vector_of::<ZoneVector<u8>, u8>(&raw mut (*this).contents).to_u8_vector();
        result
    }

    pub unsafe fn validate_bytes(this: *const Self, iter: *mut DeoptTranslationIterator) {}

    pub unsafe fn begin_builtin_continuation_frame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = TranslationOpcode::BUILTIN_CONTINUATION_FRAME;
        Self::add_unsigned_operand::<SignedOperand>(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_js_to_wasm_builtin_continuation_frame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
        mut return_kind: optional<ValueKind>,
    ) {
        let opcode = TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME;
        Self::add_3::<UnsignedOperand, SignedOperand>(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
            SignedOperand::new(if return_kind.to_bool() {
                *optional::<ValueKind>::value_mut(&raw mut return_kind) as i32
            } else {
                NO_WASM_RETURN_KIND
            }),
        );
    }

    pub unsafe fn begin_wasm_inlined_into_js_frame(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = TranslationOpcode::WASM_INLINED_INTO_JS_FRAME;
        Self::add_unsigned_operand::<SignedOperand>(
            this,
            opcode,
            SignedOperand::new(bailout_id.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_liftoff_frame(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        height: u32,
        wasm_function_index: u32,
    ) {
        let opcode = TranslationOpcode::LIFTOFF_FRAME;
        Self::add_unsigned_operand::<UnsignedOperand>(
            this,
            opcode,
            SignedOperand::new(bailout_id.to_int()),
            UnsignedOperand::from_u32(height),
            UnsignedOperand::from_u32(wasm_function_index),
        );
    }

    pub unsafe fn begin_java_script_builtin_continuation_frame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME;
        Self::add_unsigned_operand::<SignedOperand>(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_java_script_builtin_continuation_with_catch_frame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME;
        Self::add_unsigned_operand::<SignedOperand>(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_construct_create_stub_frame(this: *mut Self, literal_id: i32, height: u32) {
        let opcode = TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME;
        Self::add_translation_opcode::<SignedOperand, UnsignedOperand>(
            this,
            opcode,
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_construct_invoke_stub_frame(this: *mut Self, literal_id: i32) {
        let opcode = TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(literal_id));
    }

    pub unsafe fn begin_inlined_extra_arguments(this: *mut Self, literal_id: i32, height: u32, parameter_count: u32) {
        let opcode = TranslationOpcode::INLINED_EXTRA_ARGUMENTS;
        Self::add_unsigned_operand::<UnsignedOperand>(
            this,
            opcode,
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
            UnsignedOperand::from_u32(parameter_count),
        );
    }

    pub unsafe fn begin_interpreted_frame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        bytecode_array_id: i32,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        if return_value_count == 0 {
            let opcode = TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN;
            Self::add_3::<SignedOperand, UnsignedOperand>(
                this,
                opcode,
                SignedOperand::new(bytecode_offset.to_int()),
                SignedOperand::new(literal_id),
                SignedOperand::new(bytecode_array_id),
                UnsignedOperand::from_u32(height),
            );
        } else {
            let opcode = TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN;
            Self::add_signed_operand(
                this,
                opcode,
                SignedOperand::new(bytecode_offset.to_int()),
                SignedOperand::new(literal_id),
                SignedOperand::new(bytecode_array_id),
                UnsignedOperand::from_u32(height),
                SignedOperand::new(return_value_offset),
                SignedOperand::new(return_value_count),
            );
        }
    }

    pub unsafe fn arguments_elements(this: *mut Self, type_: CreateArgumentsType) {
        let opcode = TranslationOpcode::ARGUMENTS_ELEMENTS;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(type_ as i32));
    }

    pub unsafe fn arguments_length(this: *mut Self) {
        let opcode = TranslationOpcode::ARGUMENTS_LENGTH;
        Self::add_2(this, opcode);
    }

    pub unsafe fn rest_length(this: *mut Self) {
        let opcode = TranslationOpcode::REST_LENGTH;
        Self::add_2(this, opcode);
    }

    pub unsafe fn begin_captured_object(this: *mut Self, length: i32) {
        let opcode = TranslationOpcode::CAPTURED_OBJECT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(length));
    }

    pub unsafe fn duplicate_object(this: *mut Self, object_index: i32) {
        let opcode = TranslationOpcode::DUPLICATED_OBJECT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(object_index));
    }

    pub unsafe fn string_concat(this: *mut Self) {
        let opcode = TranslationOpcode::STRING_CONCAT;
        Self::add_2(this, opcode);
    }

    pub unsafe fn store_register_translation_opcode(this: *mut Self, opcode: TranslationOpcode, reg: Register) {
        const { assert!((NUM_REGISTERS as u32).wrapping_sub(1) <= DATA_MASK) };
        Self::add::<SmallUnsignedOperand>(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn store_register(this: *mut Self, reg: Register) {
        let opcode = TranslationOpcode::REGISTER;
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_int32_register(this: *mut Self, reg: Register) {
        let opcode = TranslationOpcode::INT32_REGISTER;
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_int_ptr_register(this: *mut Self, reg: Register) {
        let opcode: TranslationOpcode = if SYSTEM_POINTER_SIZE == 4 {
            TranslationOpcode::INT32_REGISTER
        } else {
            TranslationOpcode::INT64_REGISTER
        };
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_int64_register(this: *mut Self, reg: Register) {
        let opcode = TranslationOpcode::INT64_REGISTER;
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_signed_bigint64_register(this: *mut Self, reg: Register) {
        let opcode = TranslationOpcode::SIGNED_BIGINT64_REGISTER;
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_unsigned_bigint64_register(this: *mut Self, reg: Register) {
        let opcode = TranslationOpcode::UNSIGNED_BIGINT64_REGISTER;
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_uint32_register(this: *mut Self, reg: Register) {
        let opcode = TranslationOpcode::UINT32_REGISTER;
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_bool_register(this: *mut Self, reg: Register) {
        let opcode = TranslationOpcode::BOOL_REGISTER;
        Self::store_register_translation_opcode(this, opcode, reg);
    }

    pub unsafe fn store_float_register(this: *mut Self, reg: XMMRegister) {
        let opcode = TranslationOpcode::FLOAT_REGISTER;
        Self::add::<SmallUnsignedOperand>(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn store_double_register(this: *mut Self, reg: XMMRegister) {
        let opcode = TranslationOpcode::DOUBLE_REGISTER;
        Self::add::<SmallUnsignedOperand>(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn store_holey_double_register(this: *mut Self, reg: XMMRegister) {
        let opcode = TranslationOpcode::HOLEY_DOUBLE_REGISTER;
        Self::add::<SmallUnsignedOperand>(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn store_simd128_register(this: *mut Self, reg: XMMRegister) {
        let opcode = TranslationOpcode::SIMD128_REGISTER;
        Self::add::<SmallUnsignedOperand>(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn store_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::TAGGED_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_int32_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::INT32_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_int_ptr_stack_slot(this: *mut Self, index: i32) {
        let opcode: TranslationOpcode = if SYSTEM_POINTER_SIZE == 4 {
            TranslationOpcode::INT32_STACK_SLOT
        } else {
            TranslationOpcode::INT64_STACK_SLOT
        };
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_int64_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::INT64_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_signed_bigint64_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_unsigned_bigint64_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_uint32_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::UINT32_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_bool_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::BOOL_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_float_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::FLOAT_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_double_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::DOUBLE_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_simd128_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::SIMD128_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_holey_double_stack_slot(this: *mut Self, index: i32) {
        let opcode = TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_literal(this: *mut Self, literal_id: i32) {
        let opcode = TranslationOpcode::LITERAL;
        Self::add::<SignedOperand>(this, opcode, SignedOperand::new(literal_id));
    }

    pub unsafe fn store_double_literal(this: *mut Self, value: Float64) {
        let opcode = TranslationOpcode::DOUBLE_LITERAL;
        let bits = value.get_bits();
        Self::add_translation_opcode::<UnsignedOperand, UnsignedOperand>(
            this,
            opcode,
            UnsignedOperand::from_u32(bits as u32),
            UnsignedOperand::from_u32((bits >> 32) as u32),
        );
    }

    pub unsafe fn store_holey_double_literal(this: *mut Self, value: Float64) {
        let opcode = TranslationOpcode::HOLEY_DOUBLE_LITERAL;
        let bits = value.get_bits();
        Self::add_translation_opcode::<UnsignedOperand, UnsignedOperand>(
            this,
            opcode,
            UnsignedOperand::from_u32(bits as u32),
            UnsignedOperand::from_u32((bits >> 32) as u32),
        );
    }

    pub unsafe fn store_optimized_out(this: *mut Self) {
        let opcode = TranslationOpcode::OPTIMIZED_OUT;
        Self::add_2(this, opcode);
    }

    pub unsafe fn add_update_feedback(this: *mut Self, vector_literal: i32, slot: i32) {
        let opcode = TranslationOpcode::UPDATE_FEEDBACK;
        Self::add_translation_opcode::<SignedOperand, SignedOperand>(
            this,
            opcode,
            SignedOperand::new(vector_literal),
            SignedOperand::new(slot),
        );
    }

    pub unsafe fn store_js_frame_function(this: *mut Self) {
        Self::store_stack_slot(
            this,
            (CommonFrameConstants::CALLER_PC_OFFSET - StandardFrameConstants::FUNCTION_OFFSET) / SYSTEM_POINTER_SIZE,
        );
    }
}
