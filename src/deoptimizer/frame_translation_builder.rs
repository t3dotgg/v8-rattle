// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/deoptimizer/frame-translation-builder.cc, src/deoptimizer/frame-translation-builder.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::vector::{base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::base::vlq::{VLQEncode_Lambda, base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_22ef4, kDataMask};
use crate::src::codegen::register_base::kNumRegisters;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{CreateArgumentsType, kSystemPointerSize};
use crate::src::deoptimizer::translated_state::kNoWasmReturnKind;
use crate::src::deoptimizer::translation_opcode::{
    TranslationOpcode, kMaxTranslationOperandCount, kNumTranslationOpcodes, translation_opcode,
};
use crate::src::execution::frame_constants::{CommonFrameConstants, StandardFrameConstants};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::deoptimization_data::{DeoptTranslationIterator, DeoptimizationFrameTranslation};
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandBase {
    pub value_: u32,
}

impl OperandBase {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value_: value } }

    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }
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
    pub unsafe fn WriteVLQ(this: *mut Self, buffer: *mut ZoneVector<u8>) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(buffer, &mut ((*this).base.value() as u8));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperand {
    pub base: OperandBase,
}

impl UnsignedOperand {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self::new_u32(value as u32) }

    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self { Self { base: OperandBase::new(value) } }

    #[inline]
    pub unsafe fn WriteVLQ(this: *mut Self, buffer: *mut ZoneVector<u8>) {
        base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_22ef4(
            &mut UnsignedOperand_WriteVLQ_Lambda { buffer },
            (*this).base.value(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedOperand_WriteVLQ_Lambda {
    pub buffer: *mut ZoneVector<u8>,
}

impl UnsignedOperand_WriteVLQ_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u8) {
        ZoneVector::<u8>::internal_push_back_T_8c5cf((*this).buffer, &raw const value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignedOperand {
    pub base: OperandBase,
}

impl SignedOperand {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { base: OperandBase::new(value as u32) } }

    #[inline]
    pub unsafe fn WriteVLQ(this: *mut Self, buffer: *mut ZoneVector<u8>) {
        VLQEncode_Lambda(&mut SignedOperand_WriteVLQ_Lambda { buffer }, (*this).base.value() as i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignedOperand_WriteVLQ_Lambda {
    pub buffer: *mut ZoneVector<u8>,
}

impl SignedOperand_WriteVLQ_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: u8) -> *mut u8 {
        ZoneVector::<u8>::internal_push_back_T_8c5cf((*this).buffer, &raw const value);
        ZoneVector::<u8>::back((*this).buffer)
    }
}

#[inline]
pub unsafe fn OperandsEqual(expected_operands: *mut u32) -> bool { true }

#[inline]
pub unsafe fn OperandsEqual_SignedOperand_241a(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_3: SignedOperand,
    operands_4: SignedOperand,
    operands_5: UnsignedOperand,
    operands_6: SignedOperand,
    operands_7: SignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_3 = expected_operands;
            expected_operands = v_3.add(1);
            v_3
        } == operands_4.base.value()
        && *{
            let v_4 = expected_operands;
            expected_operands = v_4.add(1);
            v_4
        } == operands_5.base.value()
        && *{
            let v_5 = expected_operands;
            expected_operands = v_5.add(1);
            v_5
        } == operands_6.base.value()
        && *{
            let v_6 = expected_operands;
            expected_operands = v_6.add(1);
            v_6
        } == operands_7.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SignedOperand_cb9e(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_3: SignedOperand,
    operands_4: SignedOperand,
    operands_5: UnsignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_3 = expected_operands;
            expected_operands = v_3.add(1);
            v_3
        } == operands_4.base.value()
        && *{
            let v_4 = expected_operands;
            expected_operands = v_4.add(1);
            v_4
        } == operands_5.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SignedOperand_fac1(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_3: SignedOperand,
    operands_4: UnsignedOperand,
    operands_5: SignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_3 = expected_operands;
            expected_operands = v_3.add(1);
            v_3
        } == operands_4.base.value()
        && *{
            let v_4 = expected_operands;
            expected_operands = v_4.add(1);
            v_4
        } == operands_5.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SignedOperand_b436(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_3: SignedOperand,
    operands_4: UnsignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_3 = expected_operands;
            expected_operands = v_3.add(1);
            v_3
        } == operands_4.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SignedOperand_SignedOperand(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_3: SignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SignedOperand_ffb6(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_3: UnsignedOperand,
    operands_4: UnsignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
        && *{
            let v_3 = expected_operands;
            expected_operands = v_3.add(1);
            v_3
        } == operands_4.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SignedOperand_UnsignedOperand(
    mut expected_operands: *mut u32,
    operands: SignedOperand,
    operands_3: UnsignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SignedOperand(expected_operands: *mut u32, operands: SignedOperand) -> bool {
    *expected_operands == operands.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_SmallUnsignedOperand(expected_operands: *mut u32, operands: SmallUnsignedOperand) -> bool {
    *expected_operands == operands.base.value()
}

#[inline]
pub unsafe fn OperandsEqual_UnsignedOperand_UnsignedOperand(
    mut expected_operands: *mut u32,
    operands: UnsignedOperand,
    operands_3: UnsignedOperand,
) -> bool {
    let v_1 = expected_operands;
    expected_operands = v_1.add(1);
    *v_1 == operands.base.value()
        && *{
            let v_2 = expected_operands;
            expected_operands = v_2.add(1);
            v_2
        } == operands_3.base.value()
}

impl FrameTranslationBuilder {
    /// Adds the instruction to contents_, without performing the other steps of
    /// Add().
    pub unsafe fn AddRawToContents(this: *mut Self, opcode: TranslationOpcode) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
    }

    pub unsafe fn AddRawToContents_SignedOperand_55c3(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: SignedOperand,
        mut operands_5: UnsignedOperand,
        mut operands_6: SignedOperand,
        mut operands_7: SignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_4, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_5, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_6, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_7, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SignedOperand_9ce7(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: SignedOperand,
        mut operands_5: UnsignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_4, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_5, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SignedOperand_ba6d(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: UnsignedOperand,
        mut operands_5: SignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_4, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_5, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SignedOperand_4b0c(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: UnsignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_4, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SignedOperand_SignedOperand(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SignedOperand_3330(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: UnsignedOperand,
        mut operands_4: UnsignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_4, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SignedOperand_UnsignedOperand(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: UnsignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SignedOperand(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_SmallUnsignedOperand(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: SmallUnsignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        SmallUnsignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_UnsignedOperand_1392(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: UnsignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: SignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        UnsignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
        SignedOperand::WriteVLQ(&raw mut operands_4, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_UnsignedOperand_UnsignedOperand(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: UnsignedOperand,
        mut operands_3: UnsignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        UnsignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
        UnsignedOperand::WriteVLQ(&raw mut operands_3, &raw mut (*this).contents_);
    }

    pub unsafe fn AddRawToContents_UnsignedOperand(
        this: *mut Self,
        opcode: TranslationOpcode,
        mut operands: UnsignedOperand,
    ) {
        ZoneVector::<u8>::internal_push_back_T_ed28d(&raw mut (*this).contents_, &mut (opcode as u8));
        UnsignedOperand::WriteVLQ(&raw mut operands, &raw mut (*this).contents_);
    }

    /// Adds a BEGIN instruction to contents_, but does not update other state.
    /// Used by BeginTranslation.
    pub unsafe fn AddRawBegin_UnsignedOperand_fd93(
        this: *mut Self,
        update_feedback: bool,
        operands: UnsignedOperand,
        operands_3: SignedOperand,
        operands_4: SignedOperand,
    ) {
        let opcode: TranslationOpcode = if update_feedback {
            translation_opcode::BEGIN_WITH_FEEDBACK
        } else {
            translation_opcode::BEGIN_WITHOUT_FEEDBACK
        };
        Self::AddRawToContents_UnsignedOperand_1392(this, opcode, operands, operands_3, operands_4);
    }

    pub unsafe fn BeginTranslation(
        this: *mut Self,
        frame_count: i32,
        jsframe_count: i32,
        update_feedback: bool,
    ) -> i32 {
        Self::FinishPendingInstructionIfNeeded(this);
        // TODO(375937549): Convert to uint32_t.
        let start_index = Self::Size(this) as i32;
        let mut distance_from_last_start: i32 = 0;
        // We should reuse an existing basis translation if:
        // - we just finished writing the basis translation
        //   (match_previous_allowed_ is false), or
        // - the translation we just finished was moderately successful at reusing
        //   instructions from the basis translation. We'll define "moderately
        //   successful" as reusing more than 3/4 of the basis instructions.
        // Otherwise we should reset and write a new basis translation. At the
        // beginning, match_previous_allowed_ is initialized to true so that this
        // logic decides to start a new basis translation.
        if !(*this).match_previous_allowed_
            || (*this).total_matching_instructions_in_current_translation_
                > ((*this).instruction_index_within_translation_ / 4).wrapping_mul(3)
        {
            // Use the existing basis translation.
            distance_from_last_start = start_index.wrapping_sub((*this).index_of_basis_translation_start_);
            (*this).match_previous_allowed_ = true;
        } else {
            // Abandon the existing basis translation and write a new one.
            ZoneVector::<FrameTranslationBuilder_Instruction>::internal_clear_b4641(
                &raw mut (*this).basis_instructions_,
            );
            (*this).index_of_basis_translation_start_ = start_index;
            (*this).match_previous_allowed_ = false;
        }
        (*this).total_matching_instructions_in_current_translation_ = 0;
        (*this).instruction_index_within_translation_ = 0;
        // BEGIN instructions can't be replaced by MATCH_PREVIOUS_TRANSLATION, so
        // use a special helper function rather than calling Add().
        Self::AddRawBegin_UnsignedOperand_fd93(
            this,
            update_feedback,
            UnsignedOperand::new(distance_from_last_start),
            SignedOperand::new(frame_count),
            SignedOperand::new(jsframe_count),
        );
        start_index
    }

    pub unsafe fn FinishPendingInstructionIfNeeded(this: *mut Self) {
        if (*this).matching_instructions_count_ != 0 {
            (*this).total_matching_instructions_in_current_translation_ = (*this)
                .total_matching_instructions_in_current_translation_
                .wrapping_add((*this).matching_instructions_count_);
            // There is a short form for the MATCH_PREVIOUS_TRANSLATION instruction
            // because it's the most common opcode: rather than spending a byte on the
            // opcode and a second byte on the operand, we can use only a single byte
            // which doesn't match any valid opcode.
            let kMaxShortenableOperand = u8::MAX as i32 - kNumTranslationOpcodes;
            if (*this).matching_instructions_count_ <= kMaxShortenableOperand as usize {
                ZoneVector::<u8>::internal_push_back_T_ed28d(
                    &raw mut (*this).contents_,
                    &mut ((kNumTranslationOpcodes as usize).wrapping_add((*this).matching_instructions_count_) as u8),
                );
            } else {
                // The operand didn't fit in the opcode byte, so encode it normally.
                Self::AddRawToContents_UnsignedOperand(
                    this,
                    translation_opcode::MATCH_PREVIOUS_TRANSLATION,
                    UnsignedOperand::new_u32((*this).matching_instructions_count_ as u32),
                );
            }
            (*this).matching_instructions_count_ = 0;
        }
    }

    /// Either adds the instruction or increments matching_instructions_count_,
    /// depending on whether the instruction matches the corresponding instruction
    /// from the previous translation.
    pub unsafe fn Add(this: *mut Self, mut opcode: TranslationOpcode) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents(this, opcode);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_TranslationOpcode_ref(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand_7f99(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: SignedOperand,
        mut operands_5: UnsignedOperand,
        mut operands_6: SignedOperand,
        mut operands_7: SignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand_241a(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
                operands_4,
                operands_5,
                operands_6,
                operands_7,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand_55c3(
                this, opcode, operands, operands_3, operands_4, operands_5, operands_6, operands_7,
            );
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_ba55(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                    &raw mut operands_4,
                    &raw mut operands_5,
                    &raw mut operands_6,
                    &raw mut operands_7,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand_33f9(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: SignedOperand,
        mut operands_5: UnsignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand_cb9e(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
                operands_4,
                operands_5,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand_9ce7(this, opcode, operands, operands_3, operands_4, operands_5);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_ebfc(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                    &raw mut operands_4,
                    &raw mut operands_5,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand_1f7a(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: UnsignedOperand,
        mut operands_5: SignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand_fac1(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
                operands_4,
                operands_5,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand_ba6d(this, opcode, operands, operands_3, operands_4, operands_5);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_0e3a(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                    &raw mut operands_4,
                    &raw mut operands_5,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand_09ad(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
        mut operands_4: UnsignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand_b436(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
                operands_4,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand_4b0c(this, opcode, operands, operands_3, operands_4);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_6203(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                    &raw mut operands_4,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand_SignedOperand(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: SignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand_SignedOperand(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand_SignedOperand(this, opcode, operands, operands_3);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_c0ba(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand_139e(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: UnsignedOperand,
        mut operands_4: UnsignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand_ffb6(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
                operands_4,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand_3330(this, opcode, operands, operands_3, operands_4);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_0169(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                    &raw mut operands_4,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand_UnsignedOperand(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SignedOperand,
        mut operands_3: UnsignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand_UnsignedOperand(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand_UnsignedOperand(this, opcode, operands, operands_3);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_eb21(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SignedOperand(this: *mut Self, mut opcode: TranslationOpcode, mut operands: SignedOperand) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SignedOperand(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SignedOperand(this, opcode, operands);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_5370(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_SmallUnsignedOperand(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: SmallUnsignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_SmallUnsignedOperand(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_SmallUnsignedOperand(this, opcode, operands);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_5da9(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn Add_UnsignedOperand_UnsignedOperand(
        this: *mut Self,
        mut opcode: TranslationOpcode,
        mut operands: UnsignedOperand,
        mut operands_3: UnsignedOperand,
    ) {
        if (*this).match_previous_allowed_
            && (*this).instruction_index_within_translation_
                < ZoneVector::<FrameTranslationBuilder_Instruction>::size(&raw const (*this).basis_instructions_)
            && opcode
                == (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .opcode
            && OperandsEqual_UnsignedOperand_UnsignedOperand(
                &raw mut (*ZoneVector::<FrameTranslationBuilder_Instruction>::op_index(
                    &raw mut (*this).basis_instructions_,
                    (*this).instruction_index_within_translation_,
                ))
                .operands as *mut u32,
                operands,
                operands_3,
            )
        {
            (*this).matching_instructions_count_ = (*this).matching_instructions_count_.wrapping_add(1);
        } else {
            Self::FinishPendingInstructionIfNeeded(this);
            Self::AddRawToContents_UnsignedOperand_UnsignedOperand(this, opcode, operands, operands_3);
            if !(*this).match_previous_allowed_ {
                // Include this instruction in basis_instructions_ so that future
                // translations can check whether they match with it.
                ZoneVector::<FrameTranslationBuilder_Instruction>::emplace_back_941b(
                    &raw mut (*this).basis_instructions_,
                    &raw mut opcode,
                    &raw mut operands,
                    &raw mut operands_3,
                );
            }
        }
        (*this).instruction_index_within_translation_ = (*this).instruction_index_within_translation_.wrapping_add(1);
    }

    pub unsafe fn ToFrameTranslation(
        this: *mut Self,
        factory: *mut LocalFactory,
    ) -> DirectHandle<DeoptimizationFrameTranslation> {
        Self::FinishPendingInstructionIfNeeded(this);
        let input_size = Self::SizeInBytes(this);
        let result = FactoryBase::<LocalFactory>::internal_NewDeoptimizationFrameTranslation_u32_7c19f(
            factory as *mut FactoryBase<LocalFactory>,
            input_size,
        );
        if input_size == 0 {
            return result;
        }
        rt::memcpy(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ) as *mut rt::c_void,
            ZoneVector::<u8>::data(&raw mut (*this).contents_) as *const rt::c_void,
            ZoneVector::<u8>::size(&raw const (*this).contents_).wrapping_mul(size_of::<u8>()),
        );
        result
    }

    pub unsafe fn ToFrameTranslationWasm(this: *mut Self) -> base_Vector_d161b<u8> {
        Self::FinishPendingInstructionIfNeeded(this);
        let result = base_VectorOf_T_256_de741::<u8>(&raw mut (*this).contents_).to_Vector_const_u8_u8();
        result
    }

    pub unsafe fn ValidateBytes(this: *const Self, iter: *mut DeoptTranslationIterator) {}

    pub unsafe fn BeginBuiltinContinuationFrame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = translation_opcode::BUILTIN_CONTINUATION_FRAME;
        Self::Add_SignedOperand_09ad(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.ToInt()),
            SignedOperand::new(literal_id),
            UnsignedOperand::new_u32(height),
        );
    }

    pub unsafe fn BeginJSToWasmBuiltinContinuationFrame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
        mut return_kind: __Cr_optional_15d95<u8>,
    ) {
        let opcode = translation_opcode::JS_TO_WASM_BUILTIN_CONTINUATION_FRAME;
        Self::Add_SignedOperand_1f7a(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.ToInt()),
            SignedOperand::new(literal_id),
            UnsignedOperand::new_u32(height),
            SignedOperand::new(if return_kind.__Cr_to_bool_const_b2e93() {
                *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut return_kind) as i32
            } else {
                kNoWasmReturnKind
            }),
        );
    }

    pub unsafe fn BeginWasmInlinedIntoJSFrame(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = translation_opcode::WASM_INLINED_INTO_JS_FRAME;
        Self::Add_SignedOperand_09ad(
            this,
            opcode,
            SignedOperand::new(bailout_id.ToInt()),
            SignedOperand::new(literal_id),
            UnsignedOperand::new_u32(height),
        );
    }

    pub unsafe fn BeginLiftoffFrame(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        height: u32,
        wasm_function_index: u32,
    ) {
        let opcode = translation_opcode::LIFTOFF_FRAME;
        Self::Add_SignedOperand_139e(
            this,
            opcode,
            SignedOperand::new(bailout_id.ToInt()),
            UnsignedOperand::new_u32(height),
            UnsignedOperand::new_u32(wasm_function_index),
        );
    }

    pub unsafe fn BeginJavaScriptBuiltinContinuationFrame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_FRAME;
        Self::Add_SignedOperand_09ad(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.ToInt()),
            SignedOperand::new(literal_id),
            UnsignedOperand::new_u32(height),
        );
    }

    pub unsafe fn BeginJavaScriptBuiltinContinuationWithCatchFrame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        height: u32,
    ) {
        let opcode = translation_opcode::JAVASCRIPT_BUILTIN_CONTINUATION_WITH_CATCH_FRAME;
        Self::Add_SignedOperand_09ad(
            this,
            opcode,
            SignedOperand::new(bytecode_offset.ToInt()),
            SignedOperand::new(literal_id),
            UnsignedOperand::new_u32(height),
        );
    }

    pub unsafe fn BeginConstructCreateStubFrame(this: *mut Self, literal_id: i32, height: u32) {
        let opcode = translation_opcode::CONSTRUCT_CREATE_STUB_FRAME;
        Self::Add_SignedOperand_UnsignedOperand(
            this,
            opcode,
            SignedOperand::new(literal_id),
            UnsignedOperand::new_u32(height),
        );
    }

    pub unsafe fn BeginConstructInvokeStubFrame(this: *mut Self, literal_id: i32) {
        let opcode = translation_opcode::CONSTRUCT_INVOKE_STUB_FRAME;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(literal_id));
    }

    pub unsafe fn BeginInlinedExtraArguments(this: *mut Self, literal_id: i32, height: u32, parameter_count: u32) {
        let opcode = translation_opcode::INLINED_EXTRA_ARGUMENTS;
        Self::Add_SignedOperand_139e(
            this,
            opcode,
            SignedOperand::new(literal_id),
            UnsignedOperand::new_u32(height),
            UnsignedOperand::new_u32(parameter_count),
        );
    }

    pub unsafe fn BeginInterpretedFrame(
        this: *mut Self,
        bytecode_offset: BytecodeOffset,
        literal_id: i32,
        bytecode_array_id: i32,
        height: u32,
        return_value_offset: i32,
        return_value_count: i32,
    ) {
        if return_value_count == 0 {
            let opcode = translation_opcode::INTERPRETED_FRAME_WITHOUT_RETURN;
            Self::Add_SignedOperand_33f9(
                this,
                opcode,
                SignedOperand::new(bytecode_offset.ToInt()),
                SignedOperand::new(literal_id),
                SignedOperand::new(bytecode_array_id),
                UnsignedOperand::new_u32(height),
            );
        } else {
            let opcode = translation_opcode::INTERPRETED_FRAME_WITH_RETURN;
            Self::Add_SignedOperand_7f99(
                this,
                opcode,
                SignedOperand::new(bytecode_offset.ToInt()),
                SignedOperand::new(literal_id),
                SignedOperand::new(bytecode_array_id),
                UnsignedOperand::new_u32(height),
                SignedOperand::new(return_value_offset),
                SignedOperand::new(return_value_count),
            );
        }
    }

    pub unsafe fn ArgumentsElements(this: *mut Self, type_: CreateArgumentsType) {
        let opcode = translation_opcode::ARGUMENTS_ELEMENTS;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(type_ as i32));
    }

    pub unsafe fn ArgumentsLength(this: *mut Self) {
        let opcode = translation_opcode::ARGUMENTS_LENGTH;
        Self::Add(this, opcode);
    }

    pub unsafe fn RestLength(this: *mut Self) {
        let opcode = translation_opcode::REST_LENGTH;
        Self::Add(this, opcode);
    }

    pub unsafe fn BeginCapturedObject(this: *mut Self, length: i32) {
        let opcode = translation_opcode::CAPTURED_OBJECT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(length));
    }

    pub unsafe fn DuplicateObject(this: *mut Self, object_index: i32) {
        let opcode = translation_opcode::DUPLICATED_OBJECT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(object_index));
    }

    pub unsafe fn StringConcat(this: *mut Self) {
        let opcode = translation_opcode::STRING_CONCAT;
        Self::Add(this, opcode);
    }

    pub unsafe fn StoreRegister_TranslationOpcode(this: *mut Self, opcode: TranslationOpcode, reg: Register) {
        const { assert!((kNumRegisters as i32 - 1) as u32 <= kDataMask) };
        Self::Add_SmallUnsignedOperand(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn StoreRegister(this: *mut Self, reg: Register) {
        let opcode = translation_opcode::REGISTER;
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreInt32Register(this: *mut Self, reg: Register) {
        let opcode = translation_opcode::INT32_REGISTER;
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreIntPtrRegister(this: *mut Self, reg: Register) {
        let opcode: TranslationOpcode = if kSystemPointerSize == 4 {
            translation_opcode::INT32_REGISTER
        } else {
            translation_opcode::INT64_REGISTER
        };
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreInt64Register(this: *mut Self, reg: Register) {
        let opcode = translation_opcode::INT64_REGISTER;
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreSignedBigInt64Register(this: *mut Self, reg: Register) {
        let opcode = translation_opcode::SIGNED_BIGINT64_REGISTER;
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreUnsignedBigInt64Register(this: *mut Self, reg: Register) {
        let opcode = translation_opcode::UNSIGNED_BIGINT64_REGISTER;
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreUint32Register(this: *mut Self, reg: Register) {
        let opcode = translation_opcode::UINT32_REGISTER;
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreBoolRegister(this: *mut Self, reg: Register) {
        let opcode = translation_opcode::BOOL_REGISTER;
        Self::StoreRegister_TranslationOpcode(this, opcode, reg);
    }

    pub unsafe fn StoreFloatRegister(this: *mut Self, reg: XMMRegister) {
        let opcode = translation_opcode::FLOAT_REGISTER;
        Self::Add_SmallUnsignedOperand(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn StoreDoubleRegister(this: *mut Self, reg: XMMRegister) {
        let opcode = translation_opcode::DOUBLE_REGISTER;
        Self::Add_SmallUnsignedOperand(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn StoreHoleyDoubleRegister(this: *mut Self, reg: XMMRegister) {
        let opcode = translation_opcode::HOLEY_DOUBLE_REGISTER;
        Self::Add_SmallUnsignedOperand(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn StoreSimd128Register(this: *mut Self, reg: XMMRegister) {
        let opcode = translation_opcode::SIMD128_REGISTER;
        Self::Add_SmallUnsignedOperand(this, opcode, SmallUnsignedOperand::new(reg.base.code() as u8 as u32));
    }

    pub unsafe fn StoreStackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::TAGGED_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreInt32StackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::INT32_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreIntPtrStackSlot(this: *mut Self, index: i32) {
        let opcode: TranslationOpcode = if kSystemPointerSize == 4 {
            translation_opcode::INT32_STACK_SLOT
        } else {
            translation_opcode::INT64_STACK_SLOT
        };
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreInt64StackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::INT64_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreSignedBigInt64StackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::SIGNED_BIGINT64_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreUnsignedBigInt64StackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::UNSIGNED_BIGINT64_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreUint32StackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::UINT32_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreBoolStackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::BOOL_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreFloatStackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::FLOAT_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreDoubleStackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::DOUBLE_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreSimd128StackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::SIMD128_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreHoleyDoubleStackSlot(this: *mut Self, index: i32) {
        let opcode = translation_opcode::HOLEY_DOUBLE_STACK_SLOT;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(index));
    }

    pub unsafe fn StoreLiteral(this: *mut Self, literal_id: i32) {
        let opcode = translation_opcode::LITERAL;
        Self::Add_SignedOperand(this, opcode, SignedOperand::new(literal_id));
    }

    pub unsafe fn StoreDoubleLiteral(this: *mut Self, value: Float64) {
        let opcode = translation_opcode::DOUBLE_LITERAL;
        let bits = value.get_bits();
        Self::Add_UnsignedOperand_UnsignedOperand(
            this,
            opcode,
            UnsignedOperand::new_u32(bits as u32),
            UnsignedOperand::new_u32((bits >> 32) as u32),
        );
    }

    pub unsafe fn StoreHoleyDoubleLiteral(this: *mut Self, value: Float64) {
        let opcode = translation_opcode::HOLEY_DOUBLE_LITERAL;
        let bits = value.get_bits();
        Self::Add_UnsignedOperand_UnsignedOperand(
            this,
            opcode,
            UnsignedOperand::new_u32(bits as u32),
            UnsignedOperand::new_u32((bits >> 32) as u32),
        );
    }

    pub unsafe fn StoreOptimizedOut(this: *mut Self) {
        let opcode = translation_opcode::OPTIMIZED_OUT;
        Self::Add(this, opcode);
    }

    pub unsafe fn AddUpdateFeedback(this: *mut Self, vector_literal: i32, slot: i32) {
        let opcode = translation_opcode::UPDATE_FEEDBACK;
        Self::Add_SignedOperand_SignedOperand(
            this,
            opcode,
            SignedOperand::new(vector_literal),
            SignedOperand::new(slot),
        );
    }

    pub unsafe fn StoreJSFrameFunction(this: *mut Self) {
        Self::StoreStackSlot(
            this,
            (CommonFrameConstants::kCallerPCOffset - StandardFrameConstants::kFunctionOffset) / kSystemPointerSize,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTranslationBuilder {
    pub contents_: ZoneVector<u8>,
    /// If match_previous_allowed_ is false, then this vector contains the
    /// instructions written so far in the current translation (since the last
    /// BEGIN). If match_previous_allowed_ is true, then this vector contains the
    /// instructions from the basis translation (the one written with
    /// !match_previous_allowed_). This allows Add() to easily check whether a
    /// newly added instruction matches the corresponding one from the basis
    /// translation.
    pub basis_instructions_: ZoneVector<FrameTranslationBuilder_Instruction>,
    /// How many consecutive instructions we've skipped writing because they match
    /// the basis translation.
    pub matching_instructions_count_: usize,
    pub total_matching_instructions_in_current_translation_: usize,
    /// The current index within basis_instructions_.
    pub instruction_index_within_translation_: usize,
    /// The byte index within the contents_ array of the BEGIN instruction for the
    /// basis translation (the most recent translation which was fully written out,
    /// not using MATCH_PREVIOUS_TRANSLATION instructions).
    pub index_of_basis_translation_start_: i32,
    /// Whether the builder can use MATCH_PREVIOUS_TRANSLATION in the current
    /// translation.
    pub match_previous_allowed_: bool,
}

impl FrameTranslationBuilder {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            contents_: ZoneVector::<u8>::new(zone),
            basis_instructions_: ZoneVector::<FrameTranslationBuilder_Instruction>::new(zone),
            matching_instructions_count_: 0,
            total_matching_instructions_in_current_translation_: 0,
            instruction_index_within_translation_: 0,
            index_of_basis_translation_start_: 0,
            match_previous_allowed_: true,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameTranslationBuilder_Instruction {
    pub opcode: TranslationOpcode,
    /// The operands for the instruction. Signed values were static_casted to
    /// unsigned.
    pub operands: [u32; kMaxTranslationOperandCount as usize],
}

impl FrameTranslationBuilder_Instruction {
    #[inline]
    pub unsafe fn new(opcode: TranslationOpcode) -> Self {
        Self { opcode, operands: [0; kMaxTranslationOperandCount as usize] }
    }

    #[inline]
    pub unsafe fn new_SignedOperand_38cc(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_3: SignedOperand,
        operands_4: SignedOperand,
        operands_5: UnsignedOperand,
        operands_6: SignedOperand,
        operands_7: SignedOperand,
    ) -> Self {
        Self {
            opcode,
            operands: [
                operands.base.value(),
                operands_3.base.value(),
                operands_4.base.value(),
                operands_5.base.value(),
                operands_6.base.value(),
                operands_7.base.value(),
            ],
        }
    }

    #[inline]
    pub unsafe fn new_SignedOperand_0a4f(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_3: SignedOperand,
        operands_4: SignedOperand,
        operands_5: UnsignedOperand,
    ) -> Self {
        Self {
            opcode,
            operands: [
                operands.base.value(),
                operands_3.base.value(),
                operands_4.base.value(),
                operands_5.base.value(),
                0,
                0,
            ],
        }
    }

    #[inline]
    pub unsafe fn new_SignedOperand_cfbd(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_3: SignedOperand,
        operands_4: UnsignedOperand,
        operands_5: SignedOperand,
    ) -> Self {
        Self {
            opcode,
            operands: [
                operands.base.value(),
                operands_3.base.value(),
                operands_4.base.value(),
                operands_5.base.value(),
                0,
                0,
            ],
        }
    }

    #[inline]
    pub unsafe fn new_SignedOperand_72f5(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_3: SignedOperand,
        operands_4: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_3.base.value(), operands_4.base.value(), 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_SignedOperand_SignedOperand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_3: SignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_3.base.value(), 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_SignedOperand_caf6(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_3: UnsignedOperand,
        operands_4: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_3.base.value(), operands_4.base.value(), 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_SignedOperand_UnsignedOperand(
        opcode: TranslationOpcode,
        operands: SignedOperand,
        operands_3: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_3.base.value(), 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_SignedOperand(opcode: TranslationOpcode, operands: SignedOperand) -> Self {
        Self { opcode, operands: [operands.base.value(), 0, 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_SmallUnsignedOperand(opcode: TranslationOpcode, operands: SmallUnsignedOperand) -> Self {
        Self { opcode, operands: [operands.base.value(), 0, 0, 0, 0, 0] }
    }

    #[inline]
    pub unsafe fn new_UnsignedOperand_UnsignedOperand(
        opcode: TranslationOpcode,
        operands: UnsignedOperand,
        operands_3: UnsignedOperand,
    ) -> Self {
        Self { opcode, operands: [operands.base.value(), operands_3.base.value(), 0, 0, 0, 0] }
    }
}

impl FrameTranslationBuilder {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> u32 { ZoneVector::<u8>::size(&raw const (*this).contents_) as u32 }

    #[inline]
    pub unsafe fn SizeInBytes(this: *const Self) -> u32 { Self::Size(this) }
}
