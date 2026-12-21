// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/frame-translation-builder.cc, src/deoptimizer/frame-translation-builder.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::optional::optional_2;
use crate::src::base::vector::{Vector, vector_of};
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
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::deoptimization_data::{DeoptTranslationIterator, DeoptimizationFrameTranslation};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::ValueKind;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{New, NewWith2Operands, NewWith3Operands, NewWithOperands, ZoneVector};
use rt::{Place as _, Ptr, Text as _};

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
                operands.value(),
                operands_2.value(),
                operands_3.value(),
                operands_4.value(),
                operands_5.value(),
                operands_6.value(),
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
        Self { opcode, operands: [operands.value(), operands_2.value(), operands_3.value(), operands_4.value(), 0, 0] }
    }

    #[inline]
    pub unsafe fn new_unsigned_operand_signed_operand_signed_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: UnsignedOperand,
        operands_4: SignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.value(), operands_2.value(), operands_3.value(), operands_4.value(), 0, 0] }
    }

    #[inline]
    pub unsafe fn new_unsigned_operand_signed_operand_translation_opcode(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.value(), operands_2.value(), operands_3.value(), 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_translation_opcode_signed_operand_signed_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.value(), operands_2.value(), 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_unsigned_operand_unsigned_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: UnsignedOperand,
        operands_3: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.value(), operands_2.value(), operands_3.value(), 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_translation_opcode_signed_operand_unsigned_operand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.value(), operands_2.value(), 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_signed_operand(opcode: TranslationOpcode, operands: SignedOperand) -> Self {
        Self { opcode, operands: [operands.value(), 0, 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_translation_opcode_small_unsigned_operand(
        opcode: TranslationOpcode,
        operands: SmallUnsignedOperand,
        operands_2: SignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.value(), operands_2.value(), 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_small_unsigned_operand(opcode: TranslationOpcode, operands: SmallUnsignedOperand) -> Self {
        Self { opcode, operands: [operands.value(), 0, 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_translation_opcode_unsigned_operand(
        opcode: TranslationOpcode,
        operands: UnsignedOperand,
        operands_2: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.value(), operands_2.value(), 0, 0, 0, 0] }
    }
}

impl FrameTranslationBuilder {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self {
            contents: ZoneVector::new(zone),
            basis_instructions: ZoneVector::new(zone),
            matching_instructions_count: 0,
            total_matching_instructions_in_current_translation: 0,
            instruction_index_within_translation: 0,
            index_of_basis_translation_start: 0,
            match_previous_allowed: true,
        }
    }

    #[inline]
    pub unsafe fn size(&self) -> u32 { self.contents.size() as u32 }

    #[inline]
    pub unsafe fn size_in_bytes(&self) -> u32 { self.size() }
}

rt::forward!(FrameTranslationBuilderInstruction as NewWithZone<TranslationOpcode, false, (), (), (), false>: new(opcode: TranslationOpcode) -> Self = Self::new);
rt::forward!(FrameTranslationBuilderInstruction as NewWith3Operands<SignedOperand, UnsignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: SignedOperand, operands_4: UnsignedOperand) -> Self = Self::new_signed_operand_translation_opcode);
rt::forward!(FrameTranslationBuilderInstruction as NewWith3Operands<UnsignedOperand, SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand, operands_4: SignedOperand) -> Self = Self::new_unsigned_operand_signed_operand_signed_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWith2Operands<SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand) -> Self = Self::new_unsigned_operand_signed_operand_translation_opcode);
rt::forward!(FrameTranslationBuilderInstruction as NewWithOperands<SignedOperand, SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand) -> Self = Self::new_translation_opcode_signed_operand_signed_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWith2Operands<UnsignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: UnsignedOperand, operands_3: UnsignedOperand) -> Self = Self::new_unsigned_operand_unsigned_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWithOperands<SignedOperand, UnsignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand, operands_2: UnsignedOperand) -> Self = Self::new_translation_opcode_signed_operand_unsigned_operand);
rt::forward!(FrameTranslationBuilderInstruction as New<SignedOperand>: new(opcode: TranslationOpcode, operands: SignedOperand) -> Self = Self::new_signed_operand);
rt::forward!(FrameTranslationBuilderInstruction as NewWithOperands<SmallUnsignedOperand, SignedOperand>: new(opcode: TranslationOpcode, operands: SmallUnsignedOperand, operands_2: SignedOperand) -> Self = Self::new_translation_opcode_small_unsigned_operand);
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

rt::derives!(SmallUnsignedOperand, base: OperandBase);

impl SmallUnsignedOperand {
    #[inline]
    // DCHECK_LE(value, base::DATA_MASK);
    pub unsafe fn new(value: u32) -> Self { Self { base: OperandBase::new(value) } }

    #[inline]
    pub unsafe fn write_vlq(&self, buffer: Ptr<ZoneVector<u8>>) {
        buffer.push_back(Ptr::to(&mut (self.value() as u8)));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperand {
    pub base: OperandBase,
}

rt::derives!(UnsignedOperand, base: OperandBase);

impl UnsignedOperand {
    #[inline]
    // DCHECK_GE(value, 0);
    pub unsafe fn new(value: i32) -> Self { Self::from_u32(value as u32) }

    #[inline]
    pub unsafe fn from_u32(value: u32) -> Self { Self { base: OperandBase::new(value) } }

    #[inline]
    pub unsafe fn write_vlq(&self, buffer: Ptr<ZoneVector<u8>>) {
        vlq_encode_unsigned(
            move |value: u8| {
                buffer.push_back_copy(value.p());
            },
            self.value(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignedOperand {
    pub base: OperandBase,
}

rt::derives!(SignedOperand, base: OperandBase);

impl SignedOperand {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { base: OperandBase::new(value as u32) } }

    #[inline]
    pub unsafe fn write_vlq(&self, buffer: Ptr<ZoneVector<u8>>) {
        vlq_encode(
            move |value: u8| -> Ptr<u8> {
                buffer.push_back_copy(value.p());
                buffer.back_mut()
            },
            self.value() as i32,
        );
    }
}

#[inline]
pub unsafe fn operands_equal(expected_operands: Ptr<u32>) -> bool { true }

#[inline]
pub unsafe fn operands_equal_signed_operand_signed_operand(
    mut expected_operands: Ptr<u32>,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: SignedOperand,
    operands_4: UnsignedOperand,
    operands_5: SignedOperand,
    operands_6: SignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_4.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_5.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_6.value()
}

#[inline]
pub unsafe fn operands_equal_signed_operand_u32(
    mut expected_operands: Ptr<u32>,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: SignedOperand,
    operands_4: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_4.value()
}

#[inline]
pub unsafe fn operands_equal_unsigned_operand_signed_operand_signed_operand(
    mut expected_operands: Ptr<u32>,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: UnsignedOperand,
    operands_4: SignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_4.value()
}

#[inline]
pub unsafe fn operands_equal_unsigned_operand_signed_operand_u32(
    mut expected_operands: Ptr<u32>,
    operands: SignedOperand,
    operands_2: SignedOperand,
    operands_3: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.value()
}

#[inline]
pub unsafe fn operands_equal_u32_signed_operand_signed_operand(
    mut expected_operands: Ptr<u32>,
    operands: SignedOperand,
    operands_2: SignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
}

#[inline]
pub unsafe fn operands_equal_unsigned_operand_unsigned_operand(
    mut expected_operands: Ptr<u32>,
    operands: SignedOperand,
    operands_2: UnsignedOperand,
    operands_3: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.value()
}

#[inline]
pub unsafe fn operands_equal_u32_signed_operand_unsigned_operand(
    mut expected_operands: Ptr<u32>,
    operands: SignedOperand,
    operands_2: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
}

#[inline]
pub unsafe fn operands_equal_signed_operand(expected_operands: Ptr<u32>, operands: SignedOperand) -> bool {
    *expected_operands == operands.value()
}

#[inline]
pub unsafe fn operands_equal_u32_small_unsigned_operand(
    mut expected_operands: Ptr<u32>,
    operands: SmallUnsignedOperand,
    operands_2: SignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
}

#[inline]
pub unsafe fn operands_equal_small_unsigned_operand(
    expected_operands: Ptr<u32>,
    operands: SmallUnsignedOperand,
) -> bool {
    *expected_operands == operands.value()
}

#[inline]
pub unsafe fn operands_equal_u32_unsigned_operand(
    mut expected_operands: Ptr<u32>,
    operands: UnsignedOperand,
    operands_2: UnsignedOperand,
) -> bool {
    let v = expected_operands;
    expected_operands = v.add(1);
    *v == operands.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_2.value()
}

rt::forward!(Ptr<u32> as OperandsEqualWith3Operands<SignedOperand, UnsignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand, operands_3: SignedOperand, operands_4: UnsignedOperand) -> bool = operands_equal_signed_operand_u32);
rt::forward!(Ptr<u32> as OperandsEqualWith3Operands<UnsignedOperand, SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand, operands_4: SignedOperand) -> bool = operands_equal_unsigned_operand_signed_operand_signed_operand);
rt::forward!(Ptr<u32> as OperandsEqualWith2Operands<SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand) -> bool = operands_equal_unsigned_operand_signed_operand_u32);
rt::forward!(Ptr<u32> as OperandsEqualWithOperands<SignedOperand, SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: SignedOperand) -> bool = operands_equal_u32_signed_operand_signed_operand);
rt::forward!(Ptr<u32> as OperandsEqualWith2Operands<UnsignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: UnsignedOperand, operands_3: UnsignedOperand) -> bool = operands_equal_unsigned_operand_unsigned_operand);
rt::forward!(Ptr<u32> as OperandsEqualWithOperands<SignedOperand, UnsignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand, operands_2: UnsignedOperand) -> bool = operands_equal_u32_signed_operand_unsigned_operand);
rt::forward!(Ptr<u32> as OperandsEqual<SignedOperand>: operands_equal(expected_operands: Self, operands: SignedOperand) -> bool = operands_equal_signed_operand);
rt::forward!(Ptr<u32> as OperandsEqualWithOperands<SmallUnsignedOperand, SignedOperand>: operands_equal(expected_operands: Self, operands: SmallUnsignedOperand, operands_2: SignedOperand) -> bool = operands_equal_u32_small_unsigned_operand);
rt::forward!(Ptr<u32> as OperandsEqual<SmallUnsignedOperand>: operands_equal(expected_operands: Self, operands: SmallUnsignedOperand) -> bool = operands_equal_small_unsigned_operand);
rt::forward!(Ptr<u32> as OperandsEqualWithOperands<UnsignedOperand, UnsignedOperand>: operands_equal(expected_operands: Self, operands: UnsignedOperand, operands_2: UnsignedOperand) -> bool = operands_equal_u32_unsigned_operand);

impl FrameTranslationBuilder {
    /// Adds the instruction to contents, without performing the other steps of
    /// Add().
    pub unsafe fn add_raw_to_contents(&self, opcode: TranslationOpcode) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
    }

    pub unsafe fn add_raw_to_contents_signed_operand_signed_operand(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: SignedOperand,
        operands_4: UnsignedOperand,
        operands_5: SignedOperand,
        operands_6: SignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
        operands_3.write_vlq(self.contents.p());
        operands_4.write_vlq(self.contents.p());
        operands_5.write_vlq(self.contents.p());
        operands_6.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_signed_operand_translation_opcode(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: SignedOperand,
        operands_4: UnsignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
        operands_3.write_vlq(self.contents.p());
        operands_4.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_unsigned_operand_signed_operand_signed_operand(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: UnsignedOperand,
        operands_4: SignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
        operands_3.write_vlq(self.contents.p());
        operands_4.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_unsigned_operand_signed_operand_translation_opcode(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: UnsignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
        operands_3.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_translation_opcode_signed_operand_signed_operand(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_unsigned_operand_unsigned_operand(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: UnsignedOperand,
        operands_3: UnsignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
        operands_3.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_translation_opcode_signed_operand_unsigned_operand(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: UnsignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_signed_operand(&self, opcode: TranslationOpcode, operands: SignedOperand) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_translation_opcode_small_unsigned_operand(
        &self,
        opcode: TranslationOpcode,
        operands: SmallUnsignedOperand,
        operands_2: SignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_small_unsigned_operand(
        &self,
        opcode: TranslationOpcode,
        operands: SmallUnsignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_signed_operand_unsigned_operand(
        &self,
        opcode: TranslationOpcode,
        operands: UnsignedOperand,
        operands_2: SignedOperand,
        operands_3: SignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
        operands_3.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_translation_opcode_unsigned_operand(
        &self,
        opcode: TranslationOpcode,
        operands: UnsignedOperand,
        operands_2: UnsignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
        operands_2.write_vlq(self.contents.p());
    }

    pub unsafe fn add_raw_to_contents_unsigned_operand_translation_opcode(
        &self,
        opcode: TranslationOpcode,
        operands: UnsignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        self.contents.push_back(Ptr::to(&mut (opcode as u8)));
        operands.write_vlq(self.contents.p());
    }
}

rt::forward!(FrameTranslationBuilder as AddRawToContentsWith3Operands<SignedOperand, UnsignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: SignedOperand, operands_4: UnsignedOperand) = Self::add_raw_to_contents_signed_operand_translation_opcode);
rt::forward!(FrameTranslationBuilder as AddRawToContentsWith3Operands<UnsignedOperand, SignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand, operands_4: SignedOperand) = Self::add_raw_to_contents_unsigned_operand_signed_operand_signed_operand);
rt::forward!(FrameTranslationBuilder as AddRawToContentsWith2Operands<SignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand, operands_3: UnsignedOperand) = Self::add_raw_to_contents_unsigned_operand_signed_operand_translation_opcode);
rt::forward!(FrameTranslationBuilder as AddRawToContentsWithOperands<SignedOperand, SignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SignedOperand, operands_2: SignedOperand) = Self::add_raw_to_contents_translation_opcode_signed_operand_signed_operand);
rt::forward!(FrameTranslationBuilder as AddRawToContentsWith2Operands<UnsignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SignedOperand, operands_2: UnsignedOperand, operands_3: UnsignedOperand) = Self::add_raw_to_contents_unsigned_operand_unsigned_operand);
rt::forward!(FrameTranslationBuilder as AddRawToContentsWithOperands<SignedOperand, UnsignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SignedOperand, operands_2: UnsignedOperand) = Self::add_raw_to_contents_translation_opcode_signed_operand_unsigned_operand);
rt::forward!(FrameTranslationBuilder as AddRawToContents<SignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SignedOperand) = Self::add_raw_to_contents_signed_operand);
rt::forward!(FrameTranslationBuilder as AddRawToContentsWithOperands<SmallUnsignedOperand, SignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SmallUnsignedOperand, operands_2: SignedOperand) = Self::add_raw_to_contents_translation_opcode_small_unsigned_operand);
rt::forward!(FrameTranslationBuilder as AddRawToContents<SmallUnsignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: SmallUnsignedOperand) = Self::add_raw_to_contents_small_unsigned_operand);
rt::forward!(FrameTranslationBuilder as AddRawToContentsWithOperands<UnsignedOperand, UnsignedOperand>: add_raw_to_contents(&self, opcode: TranslationOpcode, operands: UnsignedOperand, operands_2: UnsignedOperand) = Self::add_raw_to_contents_translation_opcode_unsigned_operand);

impl FrameTranslationBuilder {
    /// Adds a BEGIN instruction to contents, but does not update other state.
    /// Used by begin_translation.
    pub unsafe fn add_raw_begin(
        &self,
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
        self.add_raw_to_contents_signed_operand_unsigned_operand(opcode, operands, operands_2, operands_3);
    }

    pub unsafe fn begin_translation(&self, frame_count: i32, jsframe_count: i32, update_feedback: bool) -> i32 {
        self.finish_pending_instruction_if_needed();
        // TODO(375937549): Convert to uint32_t.
        let start_index = self.size() as i32;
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
        if !self.match_previous_allowed
            || self.total_matching_instructions_in_current_translation
                > self.instruction_index_within_translation / 4 * 3
        {
            // Use the existing basis translation.
            distance_from_last_start = start_index.wrapping_sub(self.index_of_basis_translation_start);
            self.m().match_previous_allowed = true;
        } else {
            // Abandon the existing basis translation and write a new one.
            self.basis_instructions.clear();
            self.m().index_of_basis_translation_start = start_index;
            self.m().match_previous_allowed = false;
        }
        self.m().total_matching_instructions_in_current_translation = 0;
        self.m().instruction_index_within_translation = 0;
        // BEGIN instructions can't be replaced by MATCH_PREVIOUS_TRANSLATION, so
        // use a special helper function rather than calling Add().
        self.add_raw_begin(
            update_feedback,
            UnsignedOperand::new(distance_from_last_start),
            SignedOperand::new(frame_count),
            SignedOperand::new(jsframe_count),
        );
        start_index
    }

    pub unsafe fn finish_pending_instruction_if_needed(&self) {
        if self.matching_instructions_count != 0 {
            self.m().total_matching_instructions_in_current_translation =
                self.total_matching_instructions_in_current_translation.wrapping_add(self.matching_instructions_count);
            // There is a short form for the MATCH_PREVIOUS_TRANSLATION instruction
            // because it's the most common opcode: rather than spending a byte on the
            // opcode and a second byte on the operand, we can use only a single byte
            // which doesn't match any valid opcode.
            let max_shortenable_operand = u8::MAX as i32 - NUM_TRANSLATION_OPCODES;
            if self.matching_instructions_count <= max_shortenable_operand as usize {
                self.contents.push_back(Ptr::to(
                    &mut ((NUM_TRANSLATION_OPCODES as usize).wrapping_add(self.matching_instructions_count) as u8),
                ));
            } else {
                // The operand didn't fit in the opcode byte, so encode it normally.
                self.add_raw_to_contents_unsigned_operand_translation_opcode(
                    TranslationOpcode::MATCH_PREVIOUS_TRANSLATION,
                    UnsignedOperand::from_u32(self.matching_instructions_count as u32),
                );
            }
            self.m().matching_instructions_count = 0;
        }
    }
}

pub trait OperandsEqualWith3Operands<T2, T3>: Sized {
    unsafe fn operands_equal(
        expected_operands: Ptr<u32>,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: T2,
        operands_4: T3,
    ) -> bool;
}

pub trait OperandsEqualWith2Operands<T1>: Sized {
    unsafe fn operands_equal(
        expected_operands: Ptr<u32>,
        operands: SignedOperand,
        operands_2: T1,
        operands_3: UnsignedOperand,
    ) -> bool;
}

pub trait OperandsEqualWithOperands<T0, T1>: Sized {
    unsafe fn operands_equal(expected_operands: Ptr<u32>, operands: T0, operands_2: T1) -> bool;
}

pub trait OperandsEqual<T0>: Sized {
    unsafe fn operands_equal(expected_operands: Ptr<u32>, operands: T0) -> bool;
}

pub trait AddRawToContentsWith3Operands<T2, T3>: Sized {
    unsafe fn add_raw_to_contents(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: SignedOperand,
        operands_3: T2,
        operands_4: T3,
    );
}

pub trait AddRawToContentsWith2Operands<T1>: Sized {
    unsafe fn add_raw_to_contents(
        &self,
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_2: T1,
        operands_3: UnsignedOperand,
    );
}

pub trait AddRawToContentsWithOperands<T0, T1>: Sized {
    unsafe fn add_raw_to_contents(&self, opcode: TranslationOpcode, operands: T0, operands_2: T1);
}

pub trait AddRawToContents<T0>: Sized {
    unsafe fn add_raw_to_contents(&self, opcode: TranslationOpcode, operands: T0);
}

impl FrameTranslationBuilder {
    /// Either adds the instruction or increments matching_instructions_count,
    /// depending on whether the instruction matches the corresponding instruction
    /// from the previous translation.
    pub unsafe fn add_2(&self, mut opcode: TranslationOpcode) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        if self.match_previous_allowed
            && self.instruction_index_within_translation < self.basis_instructions.size()
            && opcode == self.basis_instructions.index_mut(self.instruction_index_within_translation).opcode
            && operands_equal(
                self.basis_instructions.index_mut(self.instruction_index_within_translation).operands.p().cast(),
            )
        {
            self.m().matching_instructions_count = self.matching_instructions_count.wrapping_add(1);
        } else {
            self.finish_pending_instruction_if_needed();
            self.add_raw_to_contents(opcode);
            if !self.match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                // DCHECK_EQ(basis_instructions.size(), instruction_index_within_translation);
                self.basis_instructions.emplace_back_ref(opcode.p());
            }
        }
        self.m().instruction_index_within_translation = self.instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add_signed_operand(
        &self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: UnsignedOperand,
        mut operands_5: SignedOperand,
        mut operands_6: SignedOperand,
    ) {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        if self.match_previous_allowed
            && self.instruction_index_within_translation < self.basis_instructions.size()
            && opcode == self.basis_instructions.index_mut(self.instruction_index_within_translation).opcode
            && operands_equal_signed_operand_signed_operand(
                self.basis_instructions.index_mut(self.instruction_index_within_translation).operands.p().cast(),
                operands,
                operands_2,
                operands_3,
                operands_4,
                operands_5,
                operands_6,
            )
        {
            self.m().matching_instructions_count = self.matching_instructions_count.wrapping_add(1);
        } else {
            self.finish_pending_instruction_if_needed();
            self.add_raw_to_contents_signed_operand_signed_operand(
                opcode, operands, operands_2, operands_3, operands_4, operands_5, operands_6,
            );
            if !self.match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                // DCHECK_EQ(basis_instructions.size(), instruction_index_within_translation);
                self.basis_instructions.emplace_back_signed_operand_signed_operand(
                    opcode.p(),
                    operands.p(),
                    operands_2.p(),
                    operands_3.p(),
                    operands_4.p(),
                    operands_5.p(),
                    operands_6.p(),
                );
            }
        }
        self.m().instruction_index_within_translation = self.instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add_3<T2: Copy, T3: Copy>(
        &self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: SignedOperand,
        mut operands_3: T2,
        mut operands_4: T3,
    ) where
        Ptr<u32>: OperandsEqualWith3Operands<T2, T3>,
        Self: AddRawToContentsWith3Operands<T2, T3>,
        FrameTranslationBuilderInstruction: NewWith3Operands<T2, T3>,
    {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        if self.match_previous_allowed
            && self.instruction_index_within_translation < self.basis_instructions.size()
            && opcode == self.basis_instructions.index_mut(self.instruction_index_within_translation).opcode
            && <Ptr<u32> as OperandsEqualWith3Operands<T2, T3>>::operands_equal(
                self.basis_instructions.index_mut(self.instruction_index_within_translation).operands.p().cast(),
                operands,
                operands_2,
                operands_3,
                operands_4,
            )
        {
            self.m().matching_instructions_count = self.matching_instructions_count.wrapping_add(1);
        } else {
            self.finish_pending_instruction_if_needed();
            <Self as AddRawToContentsWith3Operands<T2, T3>>::add_raw_to_contents(
                self, opcode, operands, operands_2, operands_3, operands_4,
            );
            if !self.match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                // DCHECK_EQ(basis_instructions.size(), instruction_index_within_translation);
                self.basis_instructions.emplace_back_signed_operand_ref(
                    opcode.p(),
                    operands.p(),
                    operands_2.p(),
                    operands_3.p(),
                    operands_4.p(),
                );
            }
        }
        self.m().instruction_index_within_translation = self.instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add_unsigned_operand<T1: Copy>(
        &self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_2: T1,
        mut operands_3: UnsignedOperand,
    ) where
        Ptr<u32>: OperandsEqualWith2Operands<T1>,
        Self: AddRawToContentsWith2Operands<T1>,
        FrameTranslationBuilderInstruction: NewWith2Operands<T1>,
    {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        if self.match_previous_allowed
            && self.instruction_index_within_translation < self.basis_instructions.size()
            && opcode == self.basis_instructions.index_mut(self.instruction_index_within_translation).opcode
            && <Ptr<u32> as OperandsEqualWith2Operands<T1>>::operands_equal(
                self.basis_instructions.index_mut(self.instruction_index_within_translation).operands.p().cast(),
                operands,
                operands_2,
                operands_3,
            )
        {
            self.m().matching_instructions_count = self.matching_instructions_count.wrapping_add(1);
        } else {
            self.finish_pending_instruction_if_needed();
            <Self as AddRawToContentsWith2Operands<T1>>::add_raw_to_contents(
                self, opcode, operands, operands_2, operands_3,
            );
            if !self.match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                // DCHECK_EQ(basis_instructions.size(), instruction_index_within_translation);
                self.basis_instructions.emplace_back_ref_signed_operand(
                    opcode.p(),
                    operands.p(),
                    operands_2.p(),
                    operands_3.p(),
                );
            }
        }
        self.m().instruction_index_within_translation = self.instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add_translation_opcode<T0: Copy, T1: Copy>(
        &self,
        mut opcode: TranslationOpcode,
        mut operands: T0,
        mut operands_2: T1,
    ) where
        Ptr<u32>: OperandsEqualWithOperands<T0, T1>,
        Self: AddRawToContentsWithOperands<T0, T1>,
        FrameTranslationBuilderInstruction: NewWithOperands<T0, T1>,
    {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        if self.match_previous_allowed
            && self.instruction_index_within_translation < self.basis_instructions.size()
            && opcode == self.basis_instructions.index_mut(self.instruction_index_within_translation).opcode
            && <Ptr<u32> as OperandsEqualWithOperands<T0, T1>>::operands_equal(
                self.basis_instructions.index_mut(self.instruction_index_within_translation).operands.p().cast(),
                operands,
                operands_2,
            )
        {
            self.m().matching_instructions_count = self.matching_instructions_count.wrapping_add(1);
        } else {
            self.finish_pending_instruction_if_needed();
            <Self as AddRawToContentsWithOperands<T0, T1>>::add_raw_to_contents(self, opcode, operands, operands_2);
            if !self.match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                // DCHECK_EQ(basis_instructions.size(), instruction_index_within_translation);
                self.basis_instructions.emplace_back_ref_ref(opcode.p(), operands.p(), operands_2.p());
            }
        }
        self.m().instruction_index_within_translation = self.instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn add<T0: Copy>(&self, mut opcode: TranslationOpcode, mut operands: T0)
    where
        Ptr<u32>: OperandsEqual<T0>,
        Self: AddRawToContents<T0>,
        FrameTranslationBuilderInstruction: New<T0>,
    {
        // DCHECK_EQ(sizeof...(T), translation_opcode_operand_count(opcode));
        if self.match_previous_allowed
            && self.instruction_index_within_translation < self.basis_instructions.size()
            && opcode == self.basis_instructions.index_mut(self.instruction_index_within_translation).opcode
            && <Ptr<u32> as OperandsEqual<T0>>::operands_equal(
                self.basis_instructions.index_mut(self.instruction_index_within_translation).operands.p().cast(),
                operands,
            )
        {
            self.m().matching_instructions_count = self.matching_instructions_count.wrapping_add(1);
        } else {
            self.finish_pending_instruction_if_needed();
            <Self as AddRawToContents<T0>>::add_raw_to_contents(self, opcode, operands);
            if !self.match_previous_allowed {
                // Include this instruction in basis_instructions so that future
                // translations can check whether they match with it.
                // DCHECK_EQ(basis_instructions.size(), instruction_index_within_translation);
                self.basis_instructions.emplace_back_translation_opcode(opcode.p(), operands.p());
            }
        }
        self.m().instruction_index_within_translation = self.instruction_index_within_translation.wrapping_add(1);
    }

    pub unsafe fn to_frame_translation(
        &self,
        factory: Ptr<LocalFactory>,
    ) -> DirectHandle<DeoptimizationFrameTranslation> {
        self.finish_pending_instruction_if_needed();
        let input_size = self.size_in_bytes();
        let result = factory.new_deoptimization_frame_translation(input_size);
        if input_size == 0 {
            return result;
        }
        rt::memcpy(
            result.begin().cast::<rt::c_void>(),
            self.contents.data_mut().cast::<rt::c_void>(),
            self.contents.size() * size_of::<u8>(),
        );
        result
    }

    pub unsafe fn to_frame_translation_wasm(&self) -> Vector<u8> {
        self.finish_pending_instruction_if_needed();
        let result = vector_of(self.contents.p()).to_vector();
        result
    }

    pub unsafe fn validate_bytes(&self, iter: Ptr<DeoptTranslationIterator>) {}

    pub unsafe fn begin_builtin_continuation_frame(
        &self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = TranslationOpcode::BUILTIN_CONTINUATION_FRAME;
        self.add_unsigned_operand(
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_js_to_wasm_builtin_continuation_frame(
        &self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
        return_kind: optional_2<ValueKind>,
    ) {
        let opcode = TranslationOpcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME;
        self.add_3(
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
            SignedOperand::new(if return_kind.to_bool() {
                *return_kind.value_mut() as i32
            } else {
                NO_WASM_RETURN_KIND
            }),
        );
    }

    pub unsafe fn begin_wasm_inlined_into_js_frame(&self, bailout_id: BytecodeOffset, literal_id: i32, height: u32) {
        let opcode = TranslationOpcode::WASM_INLINED_INTO_JS_FRAME;
        self.add_unsigned_operand(
            opcode,
            SignedOperand::new(bailout_id.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_liftoff_frame(&self, bailout_id: BytecodeOffset, height: u32, wasm_function_index: u32) {
        let opcode = TranslationOpcode::LIFTOFF_FRAME;
        self.add_unsigned_operand(
            opcode,
            SignedOperand::new(bailout_id.to_int()),
            UnsignedOperand::from_u32(height),
            UnsignedOperand::from_u32(wasm_function_index),
        );
    }

    pub unsafe fn begin_java_script_builtin_continuation_frame(
        &self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME;
        self.add_unsigned_operand(
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_java_script_builtin_continuation_with_catch_frame(
        &self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = TranslationOpcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME;
        self.add_unsigned_operand(
            opcode,
            SignedOperand::new(bytecode_offset.to_int()),
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
        );
    }

    pub unsafe fn begin_construct_create_stub_frame(&self, literal_id: i32, height: u32) {
        let opcode = TranslationOpcode::CONSTRUCT_CREATE_STUB_FRAME;
        self.add_translation_opcode(opcode, SignedOperand::new(literal_id), UnsignedOperand::from_u32(height));
    }

    pub unsafe fn begin_construct_invoke_stub_frame(&self, literal_id: i32) {
        let opcode = TranslationOpcode::CONSTRUCT_INVOKE_STUB_FRAME;
        self.add(opcode, SignedOperand::new(literal_id));
    }

    pub unsafe fn begin_inlined_extra_arguments(&self, literal_id: i32, height: u32, parameter_count: u32) {
        let opcode = TranslationOpcode::INLINED_EXTRA_ARGUMENTS;
        self.add_unsigned_operand(
            opcode,
            SignedOperand::new(literal_id),
            UnsignedOperand::from_u32(height),
            UnsignedOperand::from_u32(parameter_count),
        );
    }

    pub unsafe fn begin_interpreted_frame(
        &self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        bytecode_array_id: i32,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        if return_value_count == 0 {
            let opcode = TranslationOpcode::INTERPRETED_FRAME_WITHOUT_RETURN;
            self.add_3(
                opcode,
                SignedOperand::new(bytecode_offset.to_int()),
                SignedOperand::new(literal_id),
                SignedOperand::new(bytecode_array_id),
                UnsignedOperand::from_u32(height),
            );
        } else {
            let opcode = TranslationOpcode::INTERPRETED_FRAME_WITH_RETURN;
            self.add_signed_operand(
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

    pub unsafe fn arguments_elements(&self, type_: CreateArgumentsType) {
        let opcode = TranslationOpcode::ARGUMENTS_ELEMENTS;
        self.add(opcode, SignedOperand::new(type_ as i32));
    }

    pub unsafe fn arguments_length(&self) {
        let opcode = TranslationOpcode::ARGUMENTS_LENGTH;
        self.add_2(opcode);
    }

    pub unsafe fn rest_length(&self) {
        let opcode = TranslationOpcode::REST_LENGTH;
        self.add_2(opcode);
    }

    pub unsafe fn begin_captured_object(&self, length: i32) {
        let opcode = TranslationOpcode::CAPTURED_OBJECT;
        self.add(opcode, SignedOperand::new(length));
    }

    pub unsafe fn duplicate_object(&self, object_index: i32) {
        let opcode = TranslationOpcode::DUPLICATED_OBJECT;
        self.add(opcode, SignedOperand::new(object_index));
    }

    pub unsafe fn string_concat(&self) {
        let opcode = TranslationOpcode::STRING_CONCAT;
        self.add_2(opcode);
    }

    pub unsafe fn store_register_translation_opcode(&self, opcode: TranslationOpcode, reg: Register) {
        const { assert!((NUM_REGISTERS as u32).wrapping_sub(1) <= DATA_MASK) };
        self.add(opcode, SmallUnsignedOperand::new(reg.code() as u8 as u32));
    }

    pub unsafe fn store_register(&self, reg: Register) {
        let opcode = TranslationOpcode::REGISTER;
        self.store_register_translation_opcode(opcode, reg);
    }

    pub unsafe fn store_int32_register(&self, reg: Register) {
        let opcode = TranslationOpcode::INT32_REGISTER;
        self.store_register_translation_opcode(opcode, reg);
    }

    /// The value is that of the register plus {offset}, modulo 2^32.
    pub unsafe fn store_int32_register_with_offset(&self, reg: Register, offset: i32) {
        const { assert!((NUM_REGISTERS as u32).wrapping_sub(1) <= DATA_MASK) };
        self.add_translation_opcode(
            TranslationOpcode::INT32_REGISTER_WITH_OFFSET,
            SmallUnsignedOperand::new(reg.code() as u8 as u32),
            SignedOperand::new(offset),
        );
    }

    pub unsafe fn store_int_ptr_register(&self, reg: Register) {
        let opcode: TranslationOpcode = if SYSTEM_POINTER_SIZE == 4 {
            TranslationOpcode::INT32_REGISTER
        } else {
            TranslationOpcode::INT64_REGISTER
        };
        self.store_register_translation_opcode(opcode, reg);
    }

    pub unsafe fn store_int64_register(&self, reg: Register) {
        let opcode = TranslationOpcode::INT64_REGISTER;
        self.store_register_translation_opcode(opcode, reg);
    }

    pub unsafe fn store_signed_bigint64_register(&self, reg: Register) {
        let opcode = TranslationOpcode::SIGNED_BIGINT64_REGISTER;
        self.store_register_translation_opcode(opcode, reg);
    }

    pub unsafe fn store_unsigned_bigint64_register(&self, reg: Register) {
        let opcode = TranslationOpcode::UNSIGNED_BIGINT64_REGISTER;
        self.store_register_translation_opcode(opcode, reg);
    }

    pub unsafe fn store_uint32_register(&self, reg: Register) {
        let opcode = TranslationOpcode::UINT32_REGISTER;
        self.store_register_translation_opcode(opcode, reg);
    }

    pub unsafe fn store_bool_register(&self, reg: Register) {
        let opcode = TranslationOpcode::BOOL_REGISTER;
        self.store_register_translation_opcode(opcode, reg);
    }

    pub unsafe fn store_float_register(&self, reg: XMMRegister) {
        const { assert!((NUM_REGISTERS as u32).wrapping_sub(1) <= DATA_MASK) };
        let opcode = TranslationOpcode::FLOAT_REGISTER;
        self.add(opcode, SmallUnsignedOperand::new(reg.code() as u8 as u32));
    }

    pub unsafe fn store_double_register(&self, reg: XMMRegister) {
        const { assert!((NUM_REGISTERS as u32).wrapping_sub(1) <= DATA_MASK) };
        let opcode = TranslationOpcode::DOUBLE_REGISTER;
        self.add(opcode, SmallUnsignedOperand::new(reg.code() as u8 as u32));
    }

    pub unsafe fn store_holey_double_register(&self, reg: XMMRegister) {
        const { assert!((NUM_REGISTERS as u32).wrapping_sub(1) <= DATA_MASK) };
        let opcode = TranslationOpcode::HOLEY_DOUBLE_REGISTER;
        self.add(opcode, SmallUnsignedOperand::new(reg.code() as u8 as u32));
    }

    pub unsafe fn store_simd128_register(&self, reg: XMMRegister) {
        const { assert!((NUM_REGISTERS as u32).wrapping_sub(1) <= DATA_MASK) };
        let opcode = TranslationOpcode::SIMD128_REGISTER;
        self.add(opcode, SmallUnsignedOperand::new(reg.code() as u8 as u32));
    }

    pub unsafe fn store_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::TAGGED_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_int32_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::INT32_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_int32_stack_slot_with_offset(&self, index: i32, offset: i32) {
        self.add_translation_opcode(
            TranslationOpcode::INT32_STACK_SLOT_WITH_OFFSET,
            SignedOperand::new(index),
            SignedOperand::new(offset),
        );
    }

    pub unsafe fn store_int_ptr_stack_slot(&self, index: i32) {
        let opcode: TranslationOpcode = if SYSTEM_POINTER_SIZE == 4 {
            TranslationOpcode::INT32_STACK_SLOT
        } else {
            TranslationOpcode::INT64_STACK_SLOT
        };
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_int64_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::INT64_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_signed_bigint64_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::SIGNED_BIGINT64_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_unsigned_bigint64_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::UNSIGNED_BIGINT64_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_uint32_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::UINT32_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_bool_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::BOOL_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_float_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::FLOAT_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_double_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::DOUBLE_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_simd128_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::SIMD128_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_holey_double_stack_slot(&self, index: i32) {
        let opcode = TranslationOpcode::HOLEY_DOUBLE_STACK_SLOT;
        self.add(opcode, SignedOperand::new(index));
    }

    pub unsafe fn store_literal(&self, literal_id: i32) {
        let opcode = TranslationOpcode::LITERAL;
        rt::dcheck!(literal_id >= 0);
        self.add(opcode, SignedOperand::new(literal_id));
    }

    pub unsafe fn store_double_literal(&self, value: Float64) {
        let opcode = TranslationOpcode::DOUBLE_LITERAL;
        let bits = value.get_bits();
        self.add_translation_opcode(
            opcode,
            UnsignedOperand::from_u32(bits as u32),
            UnsignedOperand::from_u32((bits >> 32) as u32),
        );
    }

    pub unsafe fn store_holey_double_literal(&self, value: Float64) {
        let opcode = TranslationOpcode::HOLEY_DOUBLE_LITERAL;
        let bits = value.get_bits();
        self.add_translation_opcode(
            opcode,
            UnsignedOperand::from_u32(bits as u32),
            UnsignedOperand::from_u32((bits >> 32) as u32),
        );
    }

    pub unsafe fn store_optimized_out(&self) {
        let opcode = TranslationOpcode::OPTIMIZED_OUT;
        self.add_2(opcode);
    }

    pub unsafe fn add_update_feedback(&self, vector_literal: i32, slot: i32) {
        let opcode = TranslationOpcode::UPDATE_FEEDBACK;
        self.add_translation_opcode(opcode, SignedOperand::new(vector_literal), SignedOperand::new(slot));
    }

    pub unsafe fn store_js_frame_function(&self) {
        self.store_stack_slot(
            (CommonFrameConstants::CALLER_PC_OFFSET - StandardFrameConstants::FUNCTION_OFFSET) / SYSTEM_POINTER_SIZE,
        );
    }
}
