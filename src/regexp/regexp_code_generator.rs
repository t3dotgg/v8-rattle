// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-code-generator.cc, src/regexp/regexp-code-generator.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::tuple::{
    __Cr___tuple_impl_44bd7, __Cr___tuple_impl_4d5b3, __Cr___tuple_impl_5f673, __Cr___tuple_impl_880d1,
    __Cr___tuple_impl_a259d, __Cr_apply_Lambda_ref_T_1370_0da95, __Cr_apply_Lambda_ref_T_1370_2e3f7,
    __Cr_apply_Lambda_ref_T_1370_2ffa5, __Cr_apply_Lambda_ref_T_1370_4ae3b, __Cr_apply_Lambda_ref_T_1370_7b3f5,
    __Cr_apply_Lambda_ref_T_1370_e5c7b, __Cr_apply_Lambda_ref_T_1370_ea369, __Cr_apply_Lambda_ref_T_1370_ec407,
    __Cr_apply_Lambda_ref_T_1370_f3d21, __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_4f8f5,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_e201b, __Cr_get_T_1102_891b9,
    __Cr_make_tuple_T_1148_7d1d1, __Cr_tuple_39ed7, __Cr_tuple_3e009, make_tuple_StandardCharacterSet_ref,
    make_tuple_u16_ref_Label_ptr_ref_1148, make_tuple_u16_ref_u16_ref_Label_ptr_ref_1148,
    make_tuple_u16_ref_u16_ref_u16_ref_Label_ptr_ref_1148, make_tuple_u32_ref_Label_ptr_ref_1148,
    make_tuple_u32_ref_u32_ref_Label_ptr_ref_1148, tuple_1b0e, tuple_8601, tuple_Label_ptr_ZoneVector_u8,
    tuple_StandardCharacterSet_Label_ptr, tuple_a53f, tuple_ab11, tuple_b53e, tuple_c3a7, tuple_e09b,
    tuple_i16_Label_ptr, tuple_i16_i16_586d, tuple_i16_i16_8909, tuple_i16_i16_u16_50c0, tuple_i16_i16_u16_i32_318b,
    tuple_i16_i16_u16_u16_381b, tuple_i16_i16_u16_u32_186c, tuple_i16_i16_u32_u32_35e8, tuple_i16_i32_Label_ptr,
    tuple_u16_Label_ptr, tuple_u16_StackCheckFlag, tuple_u16_i16, tuple_u16_i32, tuple_u16_i32_Label_ptr,
    tuple_u16_u16, tuple_u16_u16_Label_ptr, tuple_u16_u16_u16_Label_ptr, tuple_u16_u32_Label_ptr, tuple_u32_Label_ptr,
    tuple_u32_u32_Label_ptr,
};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{allocation_type, kBitsPerByte, kTaggedAligned};
use crate::src::copies::base::logging::CmpLTImpl_u32_u32;
use crate::src::copies::lib::tuple::{
    __tuple_impl_1cb3, __tuple_impl_2e8e, __tuple_impl_7230, apply_Lambda_147a, apply_Lambda_1a89, apply_Lambda_2ed1,
    apply_Lambda_4480, apply_Lambda_5f0b, apply_Lambda_8d2d, apply_Lambda_96ae, apply_Lambda_97f6, apply_Lambda_a192,
    apply_Lambda_cb08, apply_Lambda_db59, apply_Lambda_ee45, apply_Lambda_eedd, get_0_Label_ptr_ZoneVector_u8,
    get_0_StandardCharacterSet_Label_ptr_1102, get_0_i16_Label_ptr, get_0_i16_i16_7c71, get_0_i16_i16_a5ec,
    get_0_i16_i16_u16_a6ca, get_0_i16_i16_u16_bf72, get_0_i16_i16_u16_cff4, get_0_i16_i16_u16_e362,
    get_0_i16_i16_u32_702e, get_0_i16_i32_Label_ptr, get_0_u16_Label_ptr_1102, get_0_u16_StackCheckFlag, get_0_u16_i16,
    get_0_u16_i32, get_0_u16_i32_Label_ptr, get_0_u16_u16, get_0_u16_u16_Label_ptr_1102,
    get_0_u16_u16_u16_Label_ptr_1102, get_0_u16_u32_Label_ptr, get_0_u32_Label_ptr_1102, get_0_u32_u32_Label_ptr_1102,
    get_10_i16_i16_f3b9, get_10_i16_i16_u32_9c63, get_11_i16_i16_206a, get_11_i16_i16_u32_0eb7, get_12_i16_i16_389b,
    get_13_i16_i16_0607, get_14_i16_i16_6e59, get_15_i16_i16_a68e, get_16_i16_i16_e0ac, get_17_i16_i16_91a0,
    get_18_i16_i16_f000, get_19_i16_i16_80a8, get_1_Label_ptr_ZoneVector_u8, get_1_StandardCharacterSet_Label_ptr_1102,
    get_1_i16_Label_ptr, get_1_i16_i16_1c3a, get_1_i16_i16_98f9, get_1_i16_i16_u16_0af3, get_1_i16_i16_u16_57bb,
    get_1_i16_i16_u16_6c9d, get_1_i16_i16_u16_b3b5, get_1_i16_i16_u32_ca62, get_1_i16_i32_Label_ptr,
    get_1_u16_Label_ptr_1102, get_1_u16_StackCheckFlag, get_1_u16_i16, get_1_u16_i32, get_1_u16_i32_Label_ptr,
    get_1_u16_u16, get_1_u16_u16_Label_ptr_1102, get_1_u16_u16_u16_Label_ptr_1102, get_1_u16_u32_Label_ptr,
    get_1_u32_Label_ptr_1102, get_1_u32_u32_Label_ptr_1102, get_2_i16_i16_48d0, get_2_i16_i16_ec1d,
    get_2_i16_i16_u16_4749, get_2_i16_i16_u16_9e47, get_2_i16_i16_u16_a290, get_2_i16_i16_u16_ca12,
    get_2_i16_i16_u32_ef3e, get_2_i16_i32_Label_ptr, get_2_u16_i32_Label_ptr, get_2_u16_u16_Label_ptr_1102,
    get_2_u16_u16_u16_Label_ptr_1102, get_2_u16_u32_Label_ptr, get_2_u32_u32_Label_ptr_1102, get_3_i16_i16_45fa,
    get_3_i16_i16_b5e3, get_3_i16_i16_u16_1d16, get_3_i16_i16_u16_67e5, get_3_i16_i16_u16_84a6, get_3_i16_i16_u16_e052,
    get_3_i16_i16_u32_52f1, get_3_u16_u16_u16_Label_ptr_1102, get_4_i16_i16_881a, get_4_i16_i16_be3e,
    get_4_i16_i16_u16_22cd, get_4_i16_i16_u16_4d12, get_4_i16_i16_u16_870f, get_4_i16_i16_u16_eaf0,
    get_4_i16_i16_u32_5825, get_5_i16_i16_3abe, get_5_i16_i16_72ff, get_5_i16_i16_u16_0698, get_5_i16_i16_u16_0d5a,
    get_5_i16_i16_u16_1758, get_5_i16_i16_u16_1a21, get_5_i16_i16_u32_5c00, get_6_i16_i16_a1f6, get_6_i16_i16_u16_3944,
    get_6_i16_i16_u16_49bf, get_6_i16_i16_u16_c32c, get_6_i16_i16_u32_b3b3, get_7_i16_i16_f3d6, get_7_i16_i16_u32_1532,
    get_8_i16_i16_f666, get_8_i16_i16_u32_8239, get_9_i16_i16_0b49, get_9_i16_i16_u32_03a0,
    make_tuple_Label_ptr_ZoneVector_u8, make_tuple_i16_Label_ptr, make_tuple_i16_i16_37ed, make_tuple_i16_i16_658a,
    make_tuple_i16_i16_u16_09b7, make_tuple_i16_i16_u16_i32_669a, make_tuple_i16_i16_u16_u16_6534,
    make_tuple_i16_i16_u16_u32_98b8, make_tuple_i16_i16_u32_u32_a5a6, make_tuple_i16_i32_Label_ptr,
    make_tuple_u16_StackCheckFlag, make_tuple_u16_i16, make_tuple_u16_i32, make_tuple_u16_i32_Label_ptr,
    make_tuple_u16_u16, make_tuple_u16_u32_Label_ptr,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::CheckedCast_Code_HeapObject_DirectHandle;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase, TrustedByteArray};
use crate::src::objects::js_regexp::RegExpData;
use crate::src::regexp::regexp_ast::StandardCharacterSet;
use crate::src::regexp::regexp_bytecode_iterator::BytecodeIterator;
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandsBase_24_3_3_3_4, BytecodeOperandsBase_38_4_10, BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4,
    BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1, BytecodeOperands_11, BytecodeOperands_12, BytecodeOperands_15,
    BytecodeOperands_16, BytecodeOperands_17, BytecodeOperands_18, BytecodeOperands_19, BytecodeOperands_2,
    BytecodeOperands_20, BytecodeOperands_21, BytecodeOperands_22, BytecodeOperands_23, BytecodeOperands_24,
    BytecodeOperands_25, BytecodeOperands_26, BytecodeOperands_27, BytecodeOperands_28, BytecodeOperands_29,
    BytecodeOperands_3, BytecodeOperands_30, BytecodeOperands_31, BytecodeOperands_32, BytecodeOperands_33,
    BytecodeOperands_34, BytecodeOperands_35, BytecodeOperands_36, BytecodeOperands_37, BytecodeOperands_38,
    BytecodeOperands_39, BytecodeOperands_4, BytecodeOperands_40, BytecodeOperands_41, BytecodeOperands_42,
    BytecodeOperands_43, BytecodeOperands_44, BytecodeOperands_45, BytecodeOperands_46, BytecodeOperands_47,
    BytecodeOperands_48, BytecodeOperands_49, BytecodeOperands_5, BytecodeOperands_50, BytecodeOperands_51,
    BytecodeOperands_52, BytecodeOperands_53, BytecodeOperands_54, BytecodeOperands_55, BytecodeOperands_56,
    BytecodeOperands_57, BytecodeOperands_58, BytecodeOperands_59, BytecodeOperands_6, BytecodeOperands_60,
    BytecodeOperands_7, BytecodeOperands_8, BytecodeOperands_9, Bytecodes, detail_BytecodeOperandsBase_03665,
    detail_BytecodeOperandsBase_05177, detail_BytecodeOperandsBase_076af, detail_BytecodeOperandsBase_6a15d,
    detail_BytecodeOperandsBase_d20ab,
};
use crate::src::regexp::regexp_error::{Error, error};
use crate::src::regexp::regexp_macro_assembler::{
    RegExpMacroAssembler, RegExpMacroAssembler_SkipUntilOneOfMasked3Args, RegExpMacroAssembler_StackCheckFlag,
    RegExpMacroAssembler_vtable,
};
use crate::src::utils::bit_vector::BitVector;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl CodeGenerator {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        masm: *mut RegExpMacroAssembler,
        bytecode: DirectHandle<TrustedByteArray>,
    ) {
        (*this).isolate_ = isolate;
        Zone::ctor(&raw mut (*this).zone_, Isolate::allocator((*this).isolate_), c"CodeGenerator".as_ptr());
        (*this).masm_ = masm;
        (*this).bytecode_ = bytecode;
        BytecodeIterator::ctor(&raw mut (*this).iter_, (*this).bytecode_);
        (*this).labels_ = Zone::AllocateArray::<Label>(
            &raw mut (*this).zone_,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            )) as usize,
        );
        BitVector::ctor_i32(
            &raw mut (*this).jump_targets_,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            )) as i32,
            &raw mut (*this).zone_,
        );
        BitVector::ctor_i32(
            &raw mut (*this).indirect_jump_targets_,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*this).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            )) as i32,
            &raw mut (*this).zone_,
        );
        (*this).has_unsupported_bytecode_ = false;
    }

    pub unsafe fn Assemble(
        this: *mut Self,
        re_data: DirectHandle<RegExpData>,
        flags: Flags<i32>,
    ) -> CodeGenerator_Result_ {
        Self::PreVisitBytecodes(this);
        BytecodeIterator::reset(&raw mut (*this).iter_);
        Self::VisitBytecodes(this);
        if (*this).has_unsupported_bytecode_ {
            return CodeGenerator_Result_::UnsupportedBytecode();
        }
        let code = CheckedCast_Code_HeapObject_DirectHandle(
            ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).GetCode)(
                (*this).masm_,
                rt::same_bytes(re_data),
                rt::same_bytes(flags),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        CodeGenerator_Result_::new_DirectHandle_Code(code)
    }

    /// Returns the value for |operand_id| of the current bytecode in the format
    /// expected by the macro assembler.
    /// E.g. converts an uint32_t bytecode offset to a Label*.
    pub unsafe fn regexp_GetArgumentValue_54_768c5<T: Copy, const N: u8, const M: u8, const K: u8, const L: i32>(
        this: *mut Self,
    ) -> T {
        let value = detail_BytecodeOperandsBase_6a15d::<N, M, K>::Get_DirectHandle_TrustedByteArray::<T, L>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_15bc3<const N: u8, const M: u8, const K: u8, const L: i32>(
        this: *mut Self,
    ) -> *mut Label {
        let value = detail_BytecodeOperandsBase_6a15d::<N, M, K>::Get_DirectHandle_TrustedByteArray::<u32, L>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn regexp_GetArgumentValue_54_ff099<T: Copy, const N: u8, const M: u8>(this: *mut Self) -> T {
        let value = detail_BytecodeOperandsBase_076af::<N, M>::Get_DirectHandle_TrustedByteArray::<T, 2>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_e03ad<T: Copy, const N: u8, const M: u8, const K: u8, const L: i32>(
        this: *mut Self,
    ) -> T {
        let value = detail_BytecodeOperandsBase_05177::<N, M, K>::Get_DirectHandle_TrustedByteArray::<T, L>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_60d13<const N: u8, const M: u8, const K: u8, const L: i32>(
        this: *mut Self,
    ) -> *mut Label {
        let value = detail_BytecodeOperandsBase_05177::<N, M, K>::Get_DirectHandle_TrustedByteArray::<u32, L>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn regexp_GetArgumentValue_54_a347f<const N: u8>(this: *mut Self) -> *mut Label {
        let value = detail_BytecodeOperandsBase_076af::<N, 4>::Get_DirectHandle_TrustedByteArray::<u32, 4>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn regexp_GetArgumentValue_54_d6321<const N: i32>(this: *mut Self) -> u16 {
        let value = BytecodeOperandsBase_24_3_3_3_4::Get_DirectHandle_TrustedByteArray::<u16, N>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_533e1<T: Copy, const N: u8, const M: u8, const K: i32>(
        this: *mut Self,
    ) -> T {
        let value = detail_BytecodeOperandsBase_03665::<N, M>::Get_DirectHandle_TrustedByteArray::<T, K>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_c9839<const N: u8, const M: u8, const K: i32>(
        this: *mut Self,
    ) -> *mut Label {
        let value = detail_BytecodeOperandsBase_03665::<N, M>::Get_DirectHandle_TrustedByteArray::<u32, K>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn regexp_GetArgumentValue_54_e808f<T: Copy, const N: u8, const M: u8, const K: i32>(
        this: *mut Self,
    ) -> T {
        let value = detail_BytecodeOperandsBase_d20ab::<N, M>::Get_DirectHandle_TrustedByteArray::<T, K>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_75b17<const N: u8, const M: u8, const K: i32>(
        this: *mut Self,
    ) -> *mut Label {
        let value = detail_BytecodeOperandsBase_d20ab::<N, M>::Get_DirectHandle_TrustedByteArray::<u32, K>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn regexp_GetArgumentValue_54_14791<T: Copy, const N: i32>(this: *mut Self) -> T {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_DirectHandle_TrustedByteArray::<T, N>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_ca9c1<const N: i32>(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_DirectHandle_TrustedByteArray::<u32, N>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn regexp_GetArgumentValue_54_54fdd<T: Copy, const N: i32>(this: *mut Self) -> T {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_DirectHandle_TrustedByteArray::<T, N>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        value
    }

    pub unsafe fn regexp_GetArgumentValue_54_ae0c1<const N: i32>(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get_DirectHandle_TrustedByteArray::<u32, N>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    /// Returns all the argument values of the current bytecode as a tuple.
    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_ea751<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_i16_Label_ptr {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_e5c7b::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_75a73<T: Copy, Operands: Copy, const N: u8, const M: u8>(
        this: *mut Self,
    ) -> __Cr_tuple_39ed7<T> {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_4f8f5::<Operands, T, N, M>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_03449<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_u16_i16 {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_4ae3b::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_43c05<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_u32_u32_Label_ptr {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_7b3f5::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_592cb<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_u32_Label_ptr {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_2e3f7::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_7419f<Operands: Copy, const N: u8, const M: u8>(
        this: *mut Self,
    ) -> tuple_u16_Label_ptr {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_ea369::<Operands, N, M>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_26c33<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_u16_u32_Label_ptr {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_f3d21::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_98583<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_u16_u16_Label_ptr {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_ec407::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_ed5cf<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> __Cr_tuple_39ed7<*mut Label> {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_e201b::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_ead91<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_u16_i32_Label_ptr {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_0da95::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn regexp_GetArgumentValuesAsTuple_69_a497b<Operands: Copy, const N: u8>(
        this: *mut Self,
    ) -> tuple_i16_i32_Label_ptr {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_2ffa5::<Operands, N>(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<Operands> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_38_1(ret: *mut ZoneVector<u8>, this: *mut Self) {
        let mut value = rt::room!(ZoneVector<u8>);
        BytecodeOperandsBase_38_4_10::Get_1_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector::<u8>::internal_ctor_T_526a1(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_24_3(this: *mut Self) -> *mut Label {
        let value = BytecodeOperandsBase_24_3_3_3_4::Get_DirectHandle_TrustedByteArray::<u32, 8>(
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        Self::GetLabel(this, value)
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_54_2(ret: *mut ZoneVector<u8>, this: *mut Self) {
        let mut value = rt::room!(ZoneVector<u8>);
        detail_BytecodeOperandsBase_03665::<54, 10>::Get_2_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector::<u8>::internal_ctor_T_526a1(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_58_3(ret: *mut ZoneVector<u8>, this: *mut Self) {
        let mut value = rt::room!(ZoneVector<u8>);
        detail_BytecodeOperandsBase_d20ab::<58, 10>::Get_3_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector::<u8>::internal_ctor_T_526a1(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValue_BytecodeOperands_60_2(ret: *mut ZoneVector<u8>, this: *mut Self) {
        let mut value = rt::room!(ZoneVector<u8>);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_2_DirectHandle_TrustedByteArray(
            &raw mut value,
            (*this).bytecode_,
            BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            &raw mut (*this).zone_,
        );
        // If the operand is a JumpTarget, we return the Label created during the
        // first pass instead of an offset to the bytecode.
        ZoneVector::<u8>::internal_ctor_T_526a1(ret, &raw mut value);
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_38(
        ret: *mut tuple_Label_ptr_ZoneVector_u8,
        this: *mut Self,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_cb08(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_38> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_24(this: *mut Self) -> tuple_u16_u16_u16_Label_ptr {
        let filtered_ops = tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_2ed1(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_24> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_19(
        this: *mut Self,
    ) -> tuple_StandardCharacterSet_Label_ptr {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_a192(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_19> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_8(this: *mut Self) -> tuple_u16_u16 {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_97f6(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_11(this: *mut Self) -> tuple_u16_StackCheckFlag {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_eedd(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_11> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_7(this: *mut Self) -> tuple_u16_i32 {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_1a89(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_7> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_54(ret: *mut tuple_i16_i16_586d, this: *mut Self) {
        let filtered_ops = tuple_c3a7 { __base_: __Cr___tuple_impl_5f673 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_5f0b(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_54> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_56(this: *mut Self) -> tuple_i16_i16_u16_i32_318b {
        let filtered_ops = tuple_c3a7 { __base_: __Cr___tuple_impl_5f673 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_147a(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_56> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_55(this: *mut Self) -> tuple_i16_i16_u16_u32_186c {
        let filtered_ops = tuple_1b0e { __base_: __Cr___tuple_impl_880d1 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_4480(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_55> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_57(this: *mut Self) -> tuple_i16_i16_u16_u16_381b {
        let filtered_ops = tuple_1b0e { __base_: __Cr___tuple_impl_880d1 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_8d2d(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_57> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_58(ret: *mut tuple_i16_i16_u16_50c0, this: *mut Self) {
        let filtered_ops = tuple_1b0e { __base_: __Cr___tuple_impl_880d1 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_96ae(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_58> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_60(ret: *mut tuple_i16_i16_8909, this: *mut Self) {
        let filtered_ops = tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_ee45(
            ret,
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_60> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        );
    }

    pub unsafe fn GetArgumentValuesAsTuple_BytecodeOperands_59(this: *mut Self) -> tuple_i16_i16_u32_u32_35e8 {
        let filtered_ops = tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_db59(
            &mut CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_59> {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw const filtered_ops,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_GetArgumentValuesAsTuple_Lambda<Operands> {
    pub this_: *mut CodeGenerator,
    pub _of: std::marker::PhantomData<Operands>,
}

impl<Operands: Copy> CodeGenerator_GetArgumentValuesAsTuple_Lambda<Operands> {
    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_d32f1<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_i16_Label_ptr {
        make_tuple_i16_Label_ptr(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<i16, N, 5, 4, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_15bc3::<N, 5, 4, 4>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_const_72_e411b<T: Copy, const N: u8, const M: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
    ) -> __Cr_tuple_39ed7<T> {
        __Cr_make_tuple_T_1148_7d1d1::<T>(CodeGenerator::regexp_GetArgumentValue_54_ff099::<T, N, M>((*this).this_))
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_3662d<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<u16, N, 7, 5, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<i16, N, 7, 5, 4>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_06e29<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u32_u32_Label_ptr {
        make_tuple_u32_ref_u32_ref_Label_ptr_ref_1148(
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<u32, N, 2, 2, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<u32, N, 2, 2, 8>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_60d13::<N, 2, 2, 12>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_5d7c7<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u32_Label_ptr {
        make_tuple_u32_ref_Label_ptr_ref_1148(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<u32, N, 2, 4, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_15bc3::<N, 2, 4, 8>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_911af<const N: u8, const M: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u16_Label_ptr {
        make_tuple_u16_ref_Label_ptr_ref_1148(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<u16, N, M, 4, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_15bc3::<N, M, 4, 4>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_11ae5<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_u32_Label_ptr {
        make_tuple_u16_u32_Label_ptr(
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<u16, N, 3, 2, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<u32, N, 3, 2, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_60d13::<N, 3, 2, 8>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_b62bb<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_u16_Label_ptr {
        make_tuple_u16_ref_u16_ref_Label_ptr_ref_1148(
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<u16, N, 3, 3, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<u16, N, 3, 3, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_60d13::<N, 3, 3, 8>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_const_72_264d7<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
    ) -> __Cr_tuple_39ed7<*mut Label> {
        __Cr_make_tuple_T_1148_7d1d1::<*mut Label>(CodeGenerator::regexp_GetArgumentValue_54_a347f::<N>((*this).this_))
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_c838d<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_i32_Label_ptr {
        make_tuple_u16_i32_Label_ptr(
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<u16, N, 7, 1, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<i32, N, 7, 1, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_60d13::<N, 7, 1, 8>((*this).this_),
        )
    }

    #[inline]
    pub unsafe fn regexp_call_integral_constant_Operand_0_integral_constant_O_04ed9<const N: u8>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_i16_i32_Label_ptr {
        make_tuple_i16_i32_Label_ptr(
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<i16, N, 5, 6, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e03ad::<i32, N, 5, 6, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_60d13::<N, 5, 6, 8>((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_38> {
    #[inline]
    pub unsafe fn call_e84b(
        ret: *mut tuple_Label_ptr_ZoneVector_u8,
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) {
        {
            let mut t_1 = rt::room!(ZoneVector<u8>);
            make_tuple_Label_ptr_ZoneVector_u8(
                ret,
                CodeGenerator::regexp_GetArgumentValue_54_15bc3::<38, 4, 10, 4>((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_38_1(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_24> {
    #[inline]
    pub unsafe fn call_cf3c(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
    ) -> tuple_u16_u16_u16_Label_ptr {
        make_tuple_u16_ref_u16_ref_u16_ref_Label_ptr_ref_1148(
            CodeGenerator::regexp_GetArgumentValue_54_d6321::<2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_d6321::<4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_d6321::<6>((*this).this_),
            CodeGenerator::GetArgumentValue_BytecodeOperands_24_3((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_19> {
    #[inline]
    pub unsafe fn call_b8cc(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_StandardCharacterSet_Label_ptr {
        make_tuple_StandardCharacterSet_ref(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<StandardCharacterSet, 19, 9, 4, 1>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_15bc3::<19, 9, 4, 4>((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_8> {
    #[inline]
    pub unsafe fn call_d551(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u16_u16 {
        make_tuple_u16_u16(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<u16, 8, 7, 7, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<u16, 8, 7, 7, 4>((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_11> {
    #[inline]
    pub unsafe fn call_a490(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u16_StackCheckFlag {
        make_tuple_u16_StackCheckFlag(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<u16, 11, 7, 8, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<RegExpMacroAssembler_StackCheckFlag, 11, 7, 8, 4>(
                (*this).this_,
            ),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_7> {
    #[inline]
    pub unsafe fn call_a4c4(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u16_i32 {
        make_tuple_u16_i32(
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<u16, 7, 7, 1, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_768c5::<i32, 7, 7, 1, 4>((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_54> {
    #[inline]
    pub unsafe fn call_cb6d(
        ret: *mut tuple_i16_i16_586d,
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
    ) {
        {
            let mut t_1 = rt::room!(ZoneVector<u8>);
            make_tuple_i16_i16_658a(
                ret,
                CodeGenerator::regexp_GetArgumentValue_54_533e1::<i16, 54, 10, 2>((*this).this_),
                CodeGenerator::regexp_GetArgumentValue_54_533e1::<i16, 54, 10, 4>((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_54_2(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
                &mut CodeGenerator::regexp_GetArgumentValue_54_533e1::<i32, 54, 10, 24>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_c9839::<54, 10, 28>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_c9839::<54, 10, 32>((*this).this_),
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_56> {
    #[inline]
    pub unsafe fn call_108b(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
    ) -> tuple_i16_i16_u16_i32_318b {
        make_tuple_i16_i16_u16_i32_669a(
            CodeGenerator::regexp_GetArgumentValue_54_533e1::<i16, 56, 3, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_533e1::<i16, 56, 3, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_533e1::<u16, 56, 3, 6>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_533e1::<i32, 56, 3, 8>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_c9839::<56, 3, 12>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_c9839::<56, 3, 16>((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_55> {
    #[inline]
    pub unsafe fn call_2772(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) -> tuple_i16_i16_u16_u32_186c {
        make_tuple_i16_i16_u16_u32_98b8(
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<i16, 55, 2, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<i16, 55, 2, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<u16, 55, 2, 6>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<u32, 55, 2, 8>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<i32, 55, 2, 12>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_75b17::<55, 2, 16>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_75b17::<55, 2, 20>((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_57> {
    #[inline]
    pub unsafe fn call_43fd(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) -> tuple_i16_i16_u16_u16_381b {
        make_tuple_i16_i16_u16_u16_6534(
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<i16, 57, 3, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<i16, 57, 3, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<u16, 57, 3, 6>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<u16, 57, 3, 8>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_e808f::<i32, 57, 3, 12>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_75b17::<57, 3, 16>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_75b17::<57, 3, 20>((*this).this_),
        )
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_58> {
    #[inline]
    pub unsafe fn call_f830(
        ret: *mut tuple_i16_i16_u16_50c0,
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) {
        {
            let mut t_1 = rt::room!(ZoneVector<u8>);
            make_tuple_i16_i16_u16_09b7(
                ret,
                CodeGenerator::regexp_GetArgumentValue_54_e808f::<i16, 58, 10, 2>((*this).this_),
                CodeGenerator::regexp_GetArgumentValue_54_e808f::<i16, 58, 10, 4>((*this).this_),
                CodeGenerator::regexp_GetArgumentValue_54_e808f::<u16, 58, 10, 6>((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_58_3(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
                &mut CodeGenerator::regexp_GetArgumentValue_54_e808f::<i32, 58, 10, 24>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_75b17::<58, 10, 28>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_75b17::<58, 10, 32>((*this).this_),
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_60> {
    #[inline]
    pub unsafe fn call_311d(
        ret: *mut tuple_i16_i16_8909,
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
        ops_8: integral_constant<i32>,
        ops_9: integral_constant<i32>,
        ops_10: integral_constant<i32>,
        ops_11: integral_constant<i32>,
        ops_12: integral_constant<i32>,
        ops_13: integral_constant<i32>,
        ops_14: integral_constant<i32>,
        ops_15: integral_constant<i32>,
        ops_16: integral_constant<i32>,
        ops_17: integral_constant<i32>,
        ops_18: integral_constant<i32>,
        ops_19: integral_constant<i32>,
        ops_20: integral_constant<i32>,
    ) {
        {
            let mut t_1 = rt::room!(ZoneVector<u8>);
            make_tuple_i16_i16_37ed(
                ret,
                CodeGenerator::regexp_GetArgumentValue_54_14791::<i16, 2>((*this).this_),
                CodeGenerator::regexp_GetArgumentValue_54_14791::<i16, 4>((*this).this_),
                {
                    CodeGenerator::GetArgumentValue_BytecodeOperands_60_2(&raw mut t_1, (*this).this_);
                    &raw mut t_1
                },
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<i32, 24>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_ca9c1::<28>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<i16, 32>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 36>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 40>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<i16, 44>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<i32, 48>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<i16, 52>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 56>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 60>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_ca9c1::<64>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 68>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 72>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_ca9c1::<76>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 80>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_14791::<u32, 84>((*this).this_),
                &mut CodeGenerator::regexp_GetArgumentValue_54_ca9c1::<88>((*this).this_),
            );
        }
    }
}

impl CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_59> {
    #[inline]
    pub unsafe fn call_1721(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
        ops_8: integral_constant<i32>,
        ops_9: integral_constant<i32>,
        ops_10: integral_constant<i32>,
        ops_11: integral_constant<i32>,
        ops_12: integral_constant<i32>,
    ) -> tuple_i16_i16_u32_u32_35e8 {
        make_tuple_i16_i16_u32_u32_a5a6(
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<i16, 2>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<i16, 4>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<u32, 8>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<u32, 12>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<i32, 16>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<u32, 20>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<u32, 24>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<u32, 28>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_54fdd::<u32, 32>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_ae0c1::<36>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_ae0c1::<40>((*this).this_),
            CodeGenerator::regexp_GetArgumentValue_54_ae0c1::<44>((*this).this_),
        )
    }
}

impl CodeGenerator {
    pub unsafe fn Visit_1(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PushCurrentPosition)((*this).masm_);
    }

    pub unsafe fn Visit_2(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ed5cf::<BytecodeOperands_2, 2>(this);
        let mut parts = argument_tuple;
        let label = __Cr_get_T_1102_891b9::<*mut Label>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PushBacktrack)((*this).masm_, *label);
    }

    pub unsafe fn Visit_3(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_03449::<BytecodeOperands_3, 3>(this);
        let mut parts = argument_tuple;
        let register_index = get_0_u16_i16(&raw mut parts);
        let cp_offset = get_1_u16_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).WriteCurrentPositionToRegister)(
            (*this).masm_,
            *register_index as i32,
            *cp_offset as i32,
        );
    }

    pub unsafe fn Visit_4(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<u16, BytecodeOperands_4, 4, 7>(this);
        let mut parts = argument_tuple;
        let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).ReadCurrentPositionFromRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_5(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<u16, BytecodeOperands_5, 5, 7>(this);
        let mut parts = argument_tuple;
        let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).WriteStackPointerToRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_6(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<u16, BytecodeOperands_6, 6, 7>(this);
        let mut parts = argument_tuple;
        let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).ReadStackPointerFromRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_7(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_7(this);
        let mut parts = argument_tuple;
        let register_index = get_0_u16_i32(&raw mut parts);
        let value = get_1_u16_i32(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SetRegister)(
            (*this).masm_,
            *register_index as i32,
            *value,
        );
    }

    pub unsafe fn Visit_8(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_8(this);
        let mut parts = argument_tuple;
        let from_register = get_0_u16_u16(&raw mut parts);
        let to_register = get_1_u16_u16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).ClearRegisters)(
            (*this).masm_,
            *from_register as i32,
            *to_register as i32,
        );
    }

    pub unsafe fn Visit_9(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_03449::<BytecodeOperands_9, 9>(this);
        let mut parts = argument_tuple;
        let register_index = get_0_u16_i16(&raw mut parts);
        let by = get_1_u16_i16(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).AdvanceRegister)(
            (*this).masm_,
            *register_index as i32,
            *by as i32,
        );
    }

    pub unsafe fn Visit_10(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PopCurrentPosition)((*this).masm_);
    }

    pub unsafe fn Visit_11(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_11(this);
        let mut parts = argument_tuple;
        let register_index = get_0_u16_StackCheckFlag(&raw mut parts);
        let stack_check = get_1_u16_StackCheckFlag(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PushRegister)(
            (*this).masm_,
            *register_index as i32,
            *stack_check,
        );
    }

    pub unsafe fn Visit_12(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<u16, BytecodeOperands_12, 12, 7>(this);
        let mut parts = argument_tuple;
        let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).PopRegister)(
            (*this).masm_,
            *register_index as i32,
        );
    }

    pub unsafe fn Visit_13(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Fail)((*this).masm_);
    }

    pub unsafe fn Visit_14(this: *mut Self) {
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Succeed)((*this).masm_);
    }

    pub unsafe fn Visit_15(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<i16, BytecodeOperands_15, 15, 5>(this);
        let mut parts = argument_tuple;
        let by = __Cr_get_T_1102_891b9::<i16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(
            (*this).masm_,
            *by as i32,
        );
    }

    pub unsafe fn Visit_16(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ed5cf::<BytecodeOperands_16, 16>(this);
        let mut parts = argument_tuple;
        let label = __Cr_get_T_1102_891b9::<*mut Label>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).GoTo)((*this).masm_, *label);
    }

    pub unsafe fn Visit_17(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_a497b::<BytecodeOperands_17, 17>(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_i32_Label_ptr(&raw mut parts);
        let bounds_check_offset = get_1_i16_i32_Label_ptr(&raw mut parts);
        let on_failure = get_2_i16_i32_Label_ptr(&raw mut parts);
        RegExpMacroAssembler::LoadCurrentCharacter(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
            true,
            1,
            *bounds_check_offset,
        );
    }

    pub unsafe fn Visit_18(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ea751::<BytecodeOperands_18, 18>(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_Label_ptr(&raw mut parts);
        let on_failure = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckPosition)(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
        );
    }

    pub unsafe fn Visit_19(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_19(this);
        let mut parts = argument_tuple;
        let character_set = get_0_StandardCharacterSet_Label_ptr_1102(&raw mut parts);
        let on_no_match = get_1_StandardCharacterSet_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckSpecialClassRanges)(
            (*this).masm_,
            *character_set,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_20(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_20, 20, 3>(this);
        let mut parts = argument_tuple;
        let character = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
            (*this).masm_,
            *character as u32,
            *on_equal,
        );
    }

    pub unsafe fn Visit_21(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_21, 21, 3>(this);
        let mut parts = argument_tuple;
        let character = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacter)(
            (*this).masm_,
            *character as u32,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_22(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_26c33::<BytecodeOperands_22, 22>(this);
        let mut parts = argument_tuple;
        let character = get_0_u16_u32_Label_ptr(&raw mut parts);
        let mask = get_1_u16_u32_Label_ptr(&raw mut parts);
        let on_equal = get_2_u16_u32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            (*this).masm_,
            *character as u32,
            *mask,
            *on_equal,
        );
    }

    pub unsafe fn Visit_23(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_26c33::<BytecodeOperands_23, 23>(this);
        let mut parts = argument_tuple;
        let character = get_0_u16_u32_Label_ptr(&raw mut parts);
        let mask = get_1_u16_u32_Label_ptr(&raw mut parts);
        let on_not_equal = get_2_u16_u32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterAnd)(
            (*this).masm_,
            *character as u32,
            *mask,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_24(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_24(this);
        let mut parts = argument_tuple;
        let character = get_0_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        let minus = get_1_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        let mask = get_2_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_3_u16_u16_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterMinusAnd)(
            (*this).masm_,
            *character,
            *minus,
            *mask,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_25(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_98583::<BytecodeOperands_25, 25>(this);
        let mut parts = argument_tuple;
        let from = get_0_u16_u16_Label_ptr_1102(&raw mut parts);
        let to = get_1_u16_u16_Label_ptr_1102(&raw mut parts);
        let on_in_range = get_2_u16_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterInRange)(
            (*this).masm_,
            *from,
            *to,
            *on_in_range,
        );
    }

    pub unsafe fn Visit_26(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_98583::<BytecodeOperands_26, 26>(this);
        let mut parts = argument_tuple;
        let from = get_0_u16_u16_Label_ptr_1102(&raw mut parts);
        let to = get_1_u16_u16_Label_ptr_1102(&raw mut parts);
        let on_not_in_range = get_2_u16_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterNotInRange)(
            (*this).masm_,
            *from,
            *to,
            *on_not_in_range,
        );
    }

    pub unsafe fn Visit_27(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_27, 27, 3>(this);
        let mut parts = argument_tuple;
        let limit = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_less = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterLT)(
            (*this).masm_,
            *limit,
            *on_less,
        );
    }

    pub unsafe fn Visit_28(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_28, 28, 3>(this);
        let mut parts = argument_tuple;
        let limit = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_greater = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterGT)(
            (*this).masm_,
            *limit,
            *on_greater,
        );
    }

    pub unsafe fn Visit_29(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ead91::<BytecodeOperands_29, 29>(this);
        let mut parts = argument_tuple;
        let register_index = get_0_u16_i32_Label_ptr(&raw mut parts);
        let comparand = get_1_u16_i32_Label_ptr(&raw mut parts);
        let on_less_than = get_2_u16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).IfRegisterLT)(
            (*this).masm_,
            *register_index as i32,
            *comparand,
            *on_less_than,
        );
    }

    pub unsafe fn Visit_30(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ead91::<BytecodeOperands_30, 30>(this);
        let mut parts = argument_tuple;
        let register_index = get_0_u16_i32_Label_ptr(&raw mut parts);
        let comparand = get_1_u16_i32_Label_ptr(&raw mut parts);
        let on_greater_or_equal = get_2_u16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).IfRegisterGE)(
            (*this).masm_,
            *register_index as i32,
            *comparand,
            *on_greater_or_equal,
        );
    }

    pub unsafe fn Visit_31(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_31, 31, 7>(this);
        let mut parts = argument_tuple;
        let register_index = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_eq = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).IfRegisterEqPos)(
            (*this).masm_,
            *register_index as i32,
            *on_eq,
        );
    }

    pub unsafe fn Visit_32(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ea751::<BytecodeOperands_32, 32>(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_Label_ptr(&raw mut parts);
        let on_at_start = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckAtStart)(
            (*this).masm_,
            *cp_offset as i32,
            *on_at_start,
        );
    }

    pub unsafe fn Visit_33(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ea751::<BytecodeOperands_33, 33>(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_Label_ptr(&raw mut parts);
        let on_not_at_start = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotAtStart)(
            (*this).masm_,
            *cp_offset as i32,
            *on_not_at_start,
        );
    }

    pub unsafe fn Visit_34(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ed5cf::<BytecodeOperands_34, 34>(this);
        let mut parts = argument_tuple;
        let on_tos_equals_current_position = __Cr_get_T_1102_891b9::<*mut Label>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckFixedLengthLoop)(
            (*this).masm_,
            *on_tos_equals_current_position,
        );
    }

    pub unsafe fn Visit_35(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<i16, BytecodeOperands_35, 35, 5>(this);
        let mut parts = argument_tuple;
        let by = __Cr_get_T_1102_891b9::<i16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SetCurrentPositionFromEnd)(
            (*this).masm_,
            *by as i32,
        );
    }

    pub unsafe fn Visit_36(this: *mut Self) {
        Self::regexp_GetArgumentValuesAsTuple_69_75a73::<i16, BytecodeOperands_36, 36, 0>(this);
        // Intentionally ignored. Only used in the interpreter.
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Backtrack)((*this).masm_);
    }
}

/// Convert the 16-byte (128 bit) |table_data| to a 128-byte ByteArray. Every bit
/// in |table_data| is translated to its own byte (set to 0 or 1) in the
/// ByteArray. Optionally also populates a nibble_table used for SIMD variants
/// (see BoyerMooreLookahead::GetSkipTable).
pub unsafe fn CreateBitTableByteArray(
    isolate: *mut Isolate,
    table_data: *mut ZoneVector<u8>,
    nibble_table: Handle<ByteArray>,
) -> Handle<ByteArray> {
    let table = FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        RegExpMacroAssembler::kTableSize as u32,
        allocation_type::kYoung,
        kTaggedAligned,
    );
    let fill_nibble_table = !nibble_table.base.is_null();
    if fill_nibble_table {
        let nibble_table_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
            nibble_table.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        rt::memset(
            <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
                nibble_table.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
            ) as *mut rt::c_void,
            0i32,
            nibble_table_len as usize,
        );
    }
    for i in 0..RegExpMacroAssembler::kTableSize / kBitsPerByte {
        let byte = *ZoneVector::<u8>::op_index_const(table_data, i as usize);
        for j in 0..kBitsPerByte {
            let bit_set = (byte as i32 & 1i32.wrapping_shl(j as u32)) != 0;
            // bit_index is the ASCII char code that we want to check against.
            let bit_index = i.wrapping_mul(kBitsPerByte).wrapping_add(j);
            <PrimitiveArrayBase<ByteArray, u8>>::set(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                bit_index,
                bit_set as u8,
            );
            if fill_nibble_table && bit_set {
                let lo_nibble = bit_index & 0x0f;
                let hi_nibble = (bit_index >> 4) & 7;
                let mut row = <PrimitiveArrayBase<ByteArray, u8>>::internal_get_i32_const_ed5bf(
                    nibble_table.internal_op_arrow_const_e867b().op_arrow() as *const PrimitiveArrayBase<ByteArray, u8>,
                    lo_nibble,
                ) as i32;
                row |= 1i32.wrapping_shl(hi_nibble as u32);
                <PrimitiveArrayBase<ByteArray, u8>>::set(
                    nibble_table.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
                    lo_nibble,
                    row as u8,
                );
            }
        }
    }
    table
}

impl CodeGenerator {
    pub unsafe fn Visit_38(this: *mut Self) {
        let mut argument_tuple = rt::room!(tuple_Label_ptr_ZoneVector_u8);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_38(&raw mut argument_tuple, this);
        rt::local!(parts, tuple_Label_ptr_ZoneVector_u8);
        tuple_Label_ptr_ZoneVector_u8::ctor_tuple_Label_ptr_ZoneVector_u8_ref(parts, &raw const argument_tuple);
        let on_bit_set = get_0_Label_ptr_ZoneVector_u8(parts);
        let table_data = get_1_Label_ptr_ZoneVector_u8(parts);
        let table: Handle<ByteArray> = {
            rt::local!(t_1, ZoneVector<u8>);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector::<u8>::internal_ctor_T_c54d3(t_1, table_data);
                    t_1
                },
                Handle::<ByteArray>::null(),
            )
        };
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckBitInTable)(
            (*this).masm_,
            rt::same_bytes(table),
            *on_bit_set,
        );
    }

    pub unsafe fn Visit_37(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<i16, BytecodeOperands_37, 37, 5>(this);
        let mut parts = argument_tuple;
        let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CodeGenerator_Visit_37_kChars,
            CodeGenerator_Visit_37_kChars,
        );
    }
}

pub const CodeGenerator_Visit_37_kChars: i32 = 1;

impl CodeGenerator {
    pub unsafe fn Visit_39(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_a497b::<BytecodeOperands_39, 39>(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_i32_Label_ptr(&raw mut parts);
        let bounds_check_offset = get_1_i16_i32_Label_ptr(&raw mut parts);
        let on_failure = get_2_i16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
            true,
            CodeGenerator_Visit_39_kChars,
            *bounds_check_offset,
        );
    }
}

pub const CodeGenerator_Visit_39_kChars: i32 = 2;

impl CodeGenerator {
    pub unsafe fn Visit_40(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<i16, BytecodeOperands_40, 40, 5>(this);
        let mut parts = argument_tuple;
        let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CodeGenerator_Visit_40_kChars,
            CodeGenerator_Visit_40_kChars,
        );
    }
}

pub const CodeGenerator_Visit_40_kChars: i32 = 2;

impl CodeGenerator {
    pub unsafe fn Visit_41(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_a497b::<BytecodeOperands_41, 41>(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_i32_Label_ptr(&raw mut parts);
        let bounds_check_offset = get_1_i16_i32_Label_ptr(&raw mut parts);
        let on_failure = get_2_i16_i32_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            *on_failure,
            true,
            CodeGenerator_Visit_41_kChars,
            *bounds_check_offset,
        );
    }
}

pub const CodeGenerator_Visit_41_kChars: i32 = 4;

impl CodeGenerator {
    pub unsafe fn Visit_42(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_75a73::<i16, BytecodeOperands_42, 42, 5>(this);
        let mut parts = argument_tuple;
        let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).LoadCurrentCharacterImpl)(
            (*this).masm_,
            *cp_offset as i32,
            std::ptr::null_mut::<Label>(),
            false,
            CodeGenerator_Visit_42_kChars,
            CodeGenerator_Visit_42_kChars,
        );
    }
}

pub const CodeGenerator_Visit_42_kChars: i32 = 4;

impl CodeGenerator {
    pub unsafe fn Visit_43(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_592cb::<BytecodeOperands_43, 43>(this);
        let mut parts = argument_tuple;
        let characters = get_0_u32_Label_ptr_1102(&raw mut parts);
        let on_equal = get_1_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacter)(
            (*this).masm_,
            *characters,
            *on_equal,
        );
    }

    pub unsafe fn Visit_44(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_592cb::<BytecodeOperands_44, 44>(this);
        let mut parts = argument_tuple;
        let characters = get_0_u32_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacter)(
            (*this).masm_,
            *characters,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_45(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_43c05::<BytecodeOperands_45, 45>(this);
        let mut parts = argument_tuple;
        let characters = get_0_u32_u32_Label_ptr_1102(&raw mut parts);
        let mask = get_1_u32_u32_Label_ptr_1102(&raw mut parts);
        let on_equal = get_2_u32_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckCharacterAfterAnd)(
            (*this).masm_,
            *characters,
            *mask,
            *on_equal,
        );
    }

    pub unsafe fn Visit_46(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_43c05::<BytecodeOperands_46, 46>(this);
        let mut parts = argument_tuple;
        let characters = get_0_u32_u32_Label_ptr_1102(&raw mut parts);
        let mask = get_1_u32_u32_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_2_u32_u32_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotCharacterAfterAnd)(
            (*this).masm_,
            *characters,
            *mask,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_47(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_ea751::<BytecodeOperands_47, 47>(this);
        let mut parts = argument_tuple;
        let by = get_0_i16_Label_ptr(&raw mut parts);
        let on_goto = get_1_i16_Label_ptr(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).AdvanceCurrentPosition)(
            (*this).masm_,
            *by as i32,
        );
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).GoTo)((*this).masm_, *on_goto);
    }

    pub unsafe fn Visit_48(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_48, 48, 7>(this);
        let mut parts = argument_tuple;
        let start_reg = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReference)(
            (*this).masm_,
            *start_reg as i32,
            false,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_49(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_49, 49, 7>(this);
        let mut parts = argument_tuple;
        let start_reg = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            false,
            false,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_50(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_50, 50, 7>(this);
        let mut parts = argument_tuple;
        let start_reg = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            false,
            true,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_51(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_51, 51, 7>(this);
        let mut parts = argument_tuple;
        let start_reg = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReference)(
            (*this).masm_,
            *start_reg as i32,
            true,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_52(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_52, 52, 7>(this);
        let mut parts = argument_tuple;
        let start_reg = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            true,
            false,
            *on_not_equal,
        );
    }

    pub unsafe fn Visit_53(this: *mut Self) {
        let argument_tuple = Self::regexp_GetArgumentValuesAsTuple_69_7419f::<BytecodeOperands_53, 53, 7>(this);
        let mut parts = argument_tuple;
        let start_reg = get_0_u16_Label_ptr_1102(&raw mut parts);
        let on_not_equal = get_1_u16_Label_ptr_1102(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).CheckNotBackReferenceIgnoreCase)(
            (*this).masm_,
            *start_reg as i32,
            true,
            true,
            *on_not_equal,
        );
        // Bytecodes generated by peephole optimization.
    }

    // Bytecodes generated by peephole optimization.

    pub unsafe fn Visit_54(this: *mut Self) {
        // Bytecodes generated by peephole optimization.

        let mut argument_tuple = rt::room!(tuple_i16_i16_586d);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_54(&raw mut argument_tuple, this);
        rt::local!(parts, tuple_i16_i16_586d);
        tuple_i16_i16_586d::ctor(parts, &raw const argument_tuple);
        let cp_offset = get_0_i16_i16_7c71(parts);
        let advance_by = get_1_i16_i16_1c3a(parts);
        let table_data = get_2_i16_i16_48d0(parts);
        let bounds_check_offset = get_3_i16_i16_b5e3(parts);
        let on_match = get_4_i16_i16_be3e(parts);
        let on_no_match = get_5_i16_i16_3abe(parts);
        // Nibble table is optionally constructed if we use SIMD.
        let mut nibble_table = Handle::<ByteArray>::new();
        if ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilBitInTableUseSimd)(
            (*this).masm_,
            *advance_by as i32,
        ) {
            const { assert!(RegExpMacroAssembler::kTableSize == 128) };
            nibble_table = FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                (RegExpMacroAssembler::kTableSize / kBitsPerByte) as u32,
                allocation_type::kOld,
                kTaggedAligned,
            );
        }
        let table: Handle<ByteArray> = {
            rt::local!(t_1, ZoneVector<u8>);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector::<u8>::internal_ctor_T_c54d3(t_1, table_data);
                    t_1
                },
                nibble_table,
            )
        };
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilBitInTable)(
            (*this).masm_,
            *cp_offset as i32,
            rt::same_bytes(table),
            rt::same_bytes(nibble_table),
            *advance_by as i32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_55(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_55(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_i16_u16_a6ca(&raw mut parts);
        let advance_by = get_1_i16_i16_u16_0af3(&raw mut parts);
        let character = get_2_i16_i16_u16_9e47(&raw mut parts);
        let mask = get_3_i16_i16_u16_1d16(&raw mut parts);
        let bounds_check_offset = get_4_i16_i16_u16_22cd(&raw mut parts);
        let on_match = get_5_i16_i16_u16_0d5a(&raw mut parts);
        let on_no_match = get_6_i16_i16_u16_c32c(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharAnd)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            *mask,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_56(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_56(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_i16_u16_cff4(&raw mut parts);
        let advance_by = get_1_i16_i16_u16_b3b5(&raw mut parts);
        let character = get_2_i16_i16_u16_a290(&raw mut parts);
        let bounds_check_offset = get_3_i16_i16_u16_e052(&raw mut parts);
        let on_match = get_4_i16_i16_u16_4d12(&raw mut parts);
        let on_no_match = get_5_i16_i16_u16_1758(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilChar)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_57(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_57(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_i16_u16_bf72(&raw mut parts);
        let advance_by = get_1_i16_i16_u16_57bb(&raw mut parts);
        let char1 = get_2_i16_i16_u16_ca12(&raw mut parts);
        let char2 = get_3_i16_i16_u16_84a6(&raw mut parts);
        let bounds_check_offset = get_4_i16_i16_u16_870f(&raw mut parts);
        let on_match = get_5_i16_i16_u16_1a21(&raw mut parts);
        let on_no_match = get_6_i16_i16_u16_49bf(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilCharOrChar)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *char1 as u32,
            *char2 as u32,
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_58(this: *mut Self) {
        let mut argument_tuple = rt::room!(tuple_i16_i16_u16_50c0);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_58(&raw mut argument_tuple, this);
        rt::local!(parts, tuple_i16_i16_u16_50c0);
        tuple_i16_i16_u16_50c0::ctor(parts, &raw const argument_tuple);
        let cp_offset = get_0_i16_i16_u16_e362(parts);
        let advance_by = get_1_i16_i16_u16_6c9d(parts);
        let character = get_2_i16_i16_u16_4749(parts);
        let table_data = get_3_i16_i16_u16_67e5(parts);
        let bounds_check_offset = get_4_i16_i16_u16_eaf0(parts);
        let on_match = get_5_i16_i16_u16_0698(parts);
        let on_no_match = get_6_i16_i16_u16_3944(parts);
        let table: Handle<ByteArray> = {
            rt::local!(t_1, ZoneVector<u8>);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector::<u8>::internal_ctor_T_c54d3(t_1, table_data);
                    t_1
                },
                Handle::<ByteArray>::null(),
            )
        };
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilGtOrNotBitInTable)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *character as u32,
            rt::same_bytes(table),
            *bounds_check_offset,
            *on_match,
            *on_no_match,
        );
    }

    pub unsafe fn Visit_59(this: *mut Self) {
        let argument_tuple = Self::GetArgumentValuesAsTuple_BytecodeOperands_59(this);
        let mut parts = argument_tuple;
        let cp_offset = get_0_i16_i16_u32_702e(&raw mut parts);
        let advance_by = get_1_i16_i16_u32_ca62(&raw mut parts);
        let both_chars = get_2_i16_i16_u32_ef3e(&raw mut parts);
        let both_mask = get_3_i16_i16_u32_52f1(&raw mut parts);
        let max_offset = get_4_i16_i16_u32_5825(&raw mut parts);
        let chars1 = get_5_i16_i16_u32_5c00(&raw mut parts);
        let mask1 = get_6_i16_i16_u32_b3b3(&raw mut parts);
        let chars2 = get_7_i16_i16_u32_1532(&raw mut parts);
        let mask2 = get_8_i16_i16_u32_8239(&raw mut parts);
        let on_match1 = get_9_i16_i16_u32_03a0(&raw mut parts);
        let on_match2 = get_10_i16_i16_u32_9c63(&raw mut parts);
        let on_failure = get_11_i16_i16_u32_0eb7(&raw mut parts);
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilOneOfMasked)(
            (*this).masm_,
            *cp_offset as i32,
            *advance_by as i32,
            *both_chars,
            *both_mask,
            *max_offset,
            *chars1,
            *mask1,
            *chars2,
            *mask2,
            *on_match1,
            *on_match2,
            *on_failure,
        );
    }

    pub unsafe fn Visit_60(this: *mut Self) {
        let mut argument_tuple = rt::room!(tuple_i16_i16_8909);
        Self::GetArgumentValuesAsTuple_BytecodeOperands_60(&raw mut argument_tuple, this);
        rt::local!(parts, tuple_i16_i16_8909);
        tuple_i16_i16_8909::ctor(parts, &raw const argument_tuple);
        let bc0_cp_offset = get_0_i16_i16_a5ec(parts);
        let bc0_advance_by = get_1_i16_i16_98f9(parts);
        let bc0_table = get_2_i16_i16_ec1d(parts);
        let bc1_bounds_check_offset = get_3_i16_i16_45fa(parts);
        let bc1_on_failure = get_4_i16_i16_881a(parts);
        let bc1_cp_offset = get_5_i16_i16_72ff(parts);
        let bc2_characters = get_6_i16_i16_a1f6(parts);
        let bc2_mask = get_7_i16_i16_f3d6(parts);
        let bc3_by = get_8_i16_i16_f666(parts);
        let bc4_bounds_check_offset = get_9_i16_i16_0b49(parts);
        let bc4_cp_offset = get_10_i16_i16_f3b9(parts);
        let bc5_characters = get_11_i16_i16_206a(parts);
        let bc5_mask = get_12_i16_i16_389b(parts);
        let bc5_on_equal = get_13_i16_i16_0607(parts);
        let bc6_characters = get_14_i16_i16_6e59(parts);
        let bc6_mask = get_15_i16_i16_a68e(parts);
        let bc6_on_equal = get_16_i16_i16_e0ac(parts);
        let bc7_characters = get_17_i16_i16_91a0(parts);
        let bc7_mask = get_18_i16_i16_f000(parts);
        let fallthrough_jump_target = get_19_i16_i16_80a8(parts);
        let mut args = RegExpMacroAssembler_SkipUntilOneOfMasked3Args {
            bc0_cp_offset: *bc0_cp_offset as i32,
            bc0_advance_by: *bc0_advance_by as i32,
            bc0_table: Handle::<ByteArray>::new(),
            bc0_nibble_table: Handle::<ByteArray>::new(),
            bc1_bounds_check_offset: *bc1_bounds_check_offset,
            bc1_on_failure: *bc1_on_failure,
            bc1_cp_offset: *bc1_cp_offset as i32,
            bc2_characters: *bc2_characters,
            bc2_mask: *bc2_mask,
            bc3_by: *bc3_by as i32,
            bc4_bounds_check_offset: *bc4_bounds_check_offset,
            bc4_cp_offset: *bc4_cp_offset as i32,
            bc5_characters: *bc5_characters,
            bc5_mask: *bc5_mask,
            bc5_on_equal: *bc5_on_equal,
            bc6_characters: *bc6_characters,
            bc6_mask: *bc6_mask,
            bc6_on_equal: *bc6_on_equal,
            bc7_characters: *bc7_characters,
            bc7_mask: *bc7_mask,
            fallthrough_jump_target: *fallthrough_jump_target,
        };
        // The nibble table is optionally constructed if we use SIMD.
        // The fallback version without SIMD for this bytecode emits
        // SkipUntilBitInTable, which might need the nibble table as well.
        let mut nibble_table = Handle::<ByteArray>::new();
        if ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilOneOfMasked3UseSimd)(
            (*this).masm_,
            &raw const args,
        ) || ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilBitInTableUseSimd)(
            (*this).masm_,
            *bc0_advance_by as i32,
        ) {
            const { assert!(RegExpMacroAssembler::kTableSize == 128) };
            nibble_table = FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                (RegExpMacroAssembler::kTableSize / kBitsPerByte) as u32,
                allocation_type::kOld,
                kTaggedAligned,
            );
        }
        let table: Handle<ByteArray> = {
            rt::local!(t_1, ZoneVector<u8>);
            CreateBitTableByteArray(
                (*this).isolate_,
                {
                    ZoneVector::<u8>::internal_ctor_T_c54d3(t_1, bc0_table);
                    t_1
                },
                nibble_table,
            )
        };
        args.bc0_table = table;
        args.bc0_nibble_table = nibble_table;
        ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).SkipUntilOneOfMasked3)(
            (*this).masm_,
            &raw const args,
        );
    }

    pub unsafe fn Visit_0(this: *mut Self) {
        // TODO(437003349): Remove fallback. All bytecodes need to be implemented
        // from now on.
        if FlagValues::trace_regexp_assembler.to_bool() {
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(cout.p(), c"RegExp Code Generator: Unsupported Bytecode ".as_ptr()),
                    Bytecodes::Name_Bytecode(0),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        (*this).has_unsupported_bytecode_ = true;
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Visit all bytecodes before any code is emmited.
    /// Allocates labels for all jump targets to support forward jumps.
    pub unsafe fn PreVisitBytecodes(this: *mut Self) {
        let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        BytecodeIterator::ForEachBytecode_Lambda(
            &raw mut (*this).iter_,
            &mut CodeGenerator_PreVisitBytecodes_Lambda { this_: this, no_gc: &raw mut no_gc },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl CodeGenerator_PreVisitBytecodes_Lambda {
    #[inline]
    pub unsafe fn regexp_call_const_504_95fc5<const BC: u8, const N: u8, const M: u8, const K: i32>(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC> { this_: (*this).this_, no_gc: (*this).no_gc };
        detail_BytecodeOperandsBase_6a15d::<BC, N, M>::ForEachOperandOfType::<K>(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn regexp_call_const_504_fa909<const BC: u8, const N: u8, const M: u8, const K: i32>(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC> { this_: (*this).this_, no_gc: (*this).no_gc };
        detail_BytecodeOperandsBase_05177::<BC, N, M>::ForEachOperandOfType::<K>(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn regexp_call_const_504_7bbfb<const BC: u8>(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC> { this_: (*this).this_, no_gc: (*this).no_gc };
        detail_BytecodeOperandsBase_076af::<BC, 4>::ForEachOperandOfType(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn regexp_call_const_504_8c79d<const BC: u8, const N: u8, const M: i32, const K: i32>(
        this: *const Self,
    ) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC> { this_: (*this).this_, no_gc: (*this).no_gc };
        detail_BytecodeOperandsBase_03665::<BC, N>::ForEachOperandOfType::<M, K>(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn regexp_call_const_504_302b7<const BC: u8, const N: u8, const M: i32, const K: i32>(
        this: *const Self,
    ) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC> { this_: (*this).this_, no_gc: (*this).no_gc };
        detail_BytecodeOperandsBase_d20ab::<BC, N>::ForEachOperandOfType::<M, K>(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_24(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<24> { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_24_3_3_3_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<2> { this_: (*this).this_, no_gc: (*this).no_gc };
        detail_BytecodeOperandsBase_076af::<2, 4>::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_60(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<60> { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }

    #[inline]
    pub unsafe fn call_59(this: *const Self) {
        let mut ensure_label =
            CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<59> { this_: (*this).this_, no_gc: (*this).no_gc };
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::ForEachOperandOfType_4_Lambda_ref(&raw mut ensure_label);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<const BC: u8> {
    pub this_: *mut CodeGenerator,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl<const BC: u8> CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC> {
    #[inline]
    pub unsafe fn regexp_call_const_506_f5375<const N: u8, const M: u8, const K: i32>(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = detail_BytecodeOperandsBase_6a15d::<BC, N, M>::Get::<u32, K>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn regexp_call_const_506_cd8ab<const N: u8, const M: u8, const K: i32>(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = detail_BytecodeOperandsBase_05177::<BC, N, M>::Get::<u32, K>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn regexp_call_const_506_ccb8f(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = detail_BytecodeOperandsBase_076af::<BC, 4>::Get::<u32, 4>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn regexp_call_const_506_c6b5d<const N: u8, const M: i32>(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = detail_BytecodeOperandsBase_03665::<BC, N>::Get::<u32, M>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }

    #[inline]
    pub unsafe fn regexp_call_const_506_0c3ab<const N: u8, const M: i32>(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = detail_BytecodeOperandsBase_d20ab::<BC, N>::Get::<u32, M>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<24> {
    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_24_3_3_3_4::Get::<u32, 8>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<2> {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = detail_BytecodeOperandsBase_076af::<2, 4>::Get::<u32, 4>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            BitVector::Add(&raw mut (*(*this).this_).indirect_jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<60> {
    #[inline]
    pub unsafe fn regexp_call_const_506_f7021<const N: i32>(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, N>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<59> {
    #[inline]
    pub unsafe fn regexp_call_const_506_e64fb<const N: i32>(this: *const Self) {
        let pc = BytecodeIterator::current_address(&raw const (*(*this).this_).iter_) as *const u8;
        let offset = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, N>(pc, *(*this).no_gc);
        let _cmp = CmpLTImpl_u32_u32(
            offset,
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                (*(*this).this_).bytecode_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TrustedFixedArrayBase,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"offset < bytecode_->ulength().value()");
        if !BitVector::Contains(&raw const (*(*this).this_).jump_targets_, offset as i32) {
            BitVector::Add(&raw mut (*(*this).this_).jump_targets_, offset as i32);
            let label = (*(*this).this_).labels_.offset(offset as isize);
            rt::new_at(label, Label::new());
        }
    }
}

impl CodeGenerator {
    pub unsafe fn VisitBytecodes(this: *mut Self) {
        while !BytecodeIterator::done(&raw const (*this).iter_) && !(*this).has_unsupported_bytecode_ {
            if BitVector::Contains(
                &raw const (*this).jump_targets_,
                BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
            ) {
                if BitVector::Contains(
                    &raw const (*this).indirect_jump_targets_,
                    BytecodeIterator::current_offset(&raw const (*this).iter_) as i32,
                ) {
                    ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).BindJumpTarget)(
                        (*this).masm_,
                        (*this).labels_.offset(BytecodeIterator::current_offset(&raw const (*this).iter_) as isize),
                    );
                } else {
                    ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).Bind)(
                        (*this).masm_,
                        (*this).labels_.offset(BytecodeIterator::current_offset(&raw const (*this).iter_) as isize),
                    );
                }
            }
            Bytecodes::regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_91527(
                BytecodeIterator::current_bytecode(&raw const (*this).iter_),
                &mut CodeGenerator_VisitBytecodes_Lambda { this_: this },
            );
            BytecodeIterator::advance(&raw mut (*this).iter_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_VisitBytecodes_Lambda {
    pub this_: *mut CodeGenerator,
}

impl CodeGenerator_VisitBytecodes_Lambda {
    #[inline]
    pub unsafe fn call_47(this: *const Self) { CodeGenerator::Visit_47((*this).this_); }

    #[inline]
    pub unsafe fn call_15(this: *const Self) { CodeGenerator::Visit_15((*this).this_); }

    #[inline]
    pub unsafe fn call_9(this: *const Self) { CodeGenerator::Visit_9((*this).this_); }

    #[inline]
    pub unsafe fn call_45(this: *const Self) { CodeGenerator::Visit_45((*this).this_); }

    #[inline]
    pub unsafe fn call_46(this: *const Self) { CodeGenerator::Visit_46((*this).this_); }

    #[inline]
    pub unsafe fn call_36(this: *const Self) { CodeGenerator::Visit_36((*this).this_); }

    #[inline]
    pub unsafe fn call_0(this: *const Self) { CodeGenerator::Visit_0((*this).this_); }

    #[inline]
    pub unsafe fn call_43(this: *const Self) { CodeGenerator::Visit_43((*this).this_); }

    #[inline]
    pub unsafe fn call_32(this: *const Self) { CodeGenerator::Visit_32((*this).this_); }

    #[inline]
    pub unsafe fn call_38(this: *const Self) { CodeGenerator::Visit_38((*this).this_); }

    #[inline]
    pub unsafe fn call_20(this: *const Self) { CodeGenerator::Visit_20((*this).this_); }

    #[inline]
    pub unsafe fn call_22(this: *const Self) { CodeGenerator::Visit_22((*this).this_); }

    #[inline]
    pub unsafe fn call_28(this: *const Self) { CodeGenerator::Visit_28((*this).this_); }

    #[inline]
    pub unsafe fn call_25(this: *const Self) { CodeGenerator::Visit_25((*this).this_); }

    #[inline]
    pub unsafe fn call_27(this: *const Self) { CodeGenerator::Visit_27((*this).this_); }

    #[inline]
    pub unsafe fn call_26(this: *const Self) { CodeGenerator::Visit_26((*this).this_); }

    #[inline]
    pub unsafe fn call_34(this: *const Self) { CodeGenerator::Visit_34((*this).this_); }

    #[inline]
    pub unsafe fn call_44(this: *const Self) { CodeGenerator::Visit_44((*this).this_); }

    #[inline]
    pub unsafe fn call_33(this: *const Self) { CodeGenerator::Visit_33((*this).this_); }

    #[inline]
    pub unsafe fn call_48(this: *const Self) { CodeGenerator::Visit_48((*this).this_); }

    #[inline]
    pub unsafe fn call_51(this: *const Self) { CodeGenerator::Visit_51((*this).this_); }

    #[inline]
    pub unsafe fn call_49(this: *const Self) { CodeGenerator::Visit_49((*this).this_); }

    #[inline]
    pub unsafe fn call_52(this: *const Self) { CodeGenerator::Visit_52((*this).this_); }

    #[inline]
    pub unsafe fn call_50(this: *const Self) { CodeGenerator::Visit_50((*this).this_); }

    #[inline]
    pub unsafe fn call_53(this: *const Self) { CodeGenerator::Visit_53((*this).this_); }

    #[inline]
    pub unsafe fn call_21(this: *const Self) { CodeGenerator::Visit_21((*this).this_); }

    #[inline]
    pub unsafe fn call_23(this: *const Self) { CodeGenerator::Visit_23((*this).this_); }

    #[inline]
    pub unsafe fn call_24(this: *const Self) { CodeGenerator::Visit_24((*this).this_); }

    #[inline]
    pub unsafe fn call_18(this: *const Self) { CodeGenerator::Visit_18((*this).this_); }

    #[inline]
    pub unsafe fn call_19(this: *const Self) { CodeGenerator::Visit_19((*this).this_); }

    #[inline]
    pub unsafe fn call_8(this: *const Self) { CodeGenerator::Visit_8((*this).this_); }

    #[inline]
    pub unsafe fn call_13(this: *const Self) { CodeGenerator::Visit_13((*this).this_); }

    #[inline]
    pub unsafe fn call_16(this: *const Self) { CodeGenerator::Visit_16((*this).this_); }

    #[inline]
    pub unsafe fn call_31(this: *const Self) { CodeGenerator::Visit_31((*this).this_); }

    #[inline]
    pub unsafe fn call_30(this: *const Self) { CodeGenerator::Visit_30((*this).this_); }

    #[inline]
    pub unsafe fn call_29(this: *const Self) { CodeGenerator::Visit_29((*this).this_); }

    #[inline]
    pub unsafe fn call_39(this: *const Self) { CodeGenerator::Visit_39((*this).this_); }

    #[inline]
    pub unsafe fn call_40(this: *const Self) { CodeGenerator::Visit_40((*this).this_); }

    #[inline]
    pub unsafe fn call_41(this: *const Self) { CodeGenerator::Visit_41((*this).this_); }

    #[inline]
    pub unsafe fn call_42(this: *const Self) { CodeGenerator::Visit_42((*this).this_); }

    #[inline]
    pub unsafe fn call_17(this: *const Self) { CodeGenerator::Visit_17((*this).this_); }

    #[inline]
    pub unsafe fn call_37(this: *const Self) { CodeGenerator::Visit_37((*this).this_); }

    #[inline]
    pub unsafe fn call_10(this: *const Self) { CodeGenerator::Visit_10((*this).this_); }

    #[inline]
    pub unsafe fn call_12(this: *const Self) { CodeGenerator::Visit_12((*this).this_); }

    #[inline]
    pub unsafe fn call_2(this: *const Self) { CodeGenerator::Visit_2((*this).this_); }

    #[inline]
    pub unsafe fn call_1(this: *const Self) { CodeGenerator::Visit_1((*this).this_); }

    #[inline]
    pub unsafe fn call_11(this: *const Self) { CodeGenerator::Visit_11((*this).this_); }

    #[inline]
    pub unsafe fn call_4(this: *const Self) { CodeGenerator::Visit_4((*this).this_); }

    #[inline]
    pub unsafe fn call_6(this: *const Self) { CodeGenerator::Visit_6((*this).this_); }

    #[inline]
    pub unsafe fn call_35(this: *const Self) { CodeGenerator::Visit_35((*this).this_); }

    #[inline]
    pub unsafe fn call_7(this: *const Self) { CodeGenerator::Visit_7((*this).this_); }

    #[inline]
    pub unsafe fn call_54(this: *const Self) { CodeGenerator::Visit_54((*this).this_); }

    #[inline]
    pub unsafe fn call_56(this: *const Self) { CodeGenerator::Visit_56((*this).this_); }

    #[inline]
    pub unsafe fn call_55(this: *const Self) { CodeGenerator::Visit_55((*this).this_); }

    #[inline]
    pub unsafe fn call_57(this: *const Self) { CodeGenerator::Visit_57((*this).this_); }

    #[inline]
    pub unsafe fn call_58(this: *const Self) { CodeGenerator::Visit_58((*this).this_); }

    #[inline]
    pub unsafe fn call_60(this: *const Self) { CodeGenerator::Visit_60((*this).this_); }

    #[inline]
    pub unsafe fn call_59(this: *const Self) { CodeGenerator::Visit_59((*this).this_); }

    #[inline]
    pub unsafe fn call_14(this: *const Self) { CodeGenerator::Visit_14((*this).this_); }

    #[inline]
    pub unsafe fn call_3(this: *const Self) { CodeGenerator::Visit_3((*this).this_); }

    #[inline]
    pub unsafe fn call_5(this: *const Self) { CodeGenerator::Visit_5((*this).this_); }
}

impl CodeGenerator {
    pub unsafe fn GetLabel(this: *const Self, offset: u32) -> *mut Label { (*this).labels_.offset(offset as isize) }

    pub unsafe fn NativeMasm(this: *mut Self) -> *mut MacroAssembler {
        let masm: *mut MacroAssembler =
            ((**((*this).masm_ as *const *const RegExpMacroAssembler_vtable)).masm)((*this).masm_);
        masm
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator {
    pub isolate_: *mut Isolate,
    pub zone_: Zone,
    pub masm_: *mut RegExpMacroAssembler,
    pub bytecode_: DirectHandle<TrustedByteArray>,
    pub iter_: BytecodeIterator,
    /// Zone allocated Array of Labels for each offset. Access is only valid for
    /// offsets that are jump targets (indicated by jump_targets_).
    pub labels_: *mut Label,
    /// BitVector indicating if a specific offset is a valid jump target.
    /// Labels are allocated for all offsets that are jump targets.
    pub jump_targets_: BitVector,
    /// BitVector indicating if a specific offset is an indirect jump target.
    /// Indirect Jump Targets are all targets of `PushBacktrack`.
    /// This is required for CFI.
    pub indirect_jump_targets_: BitVector,
    pub has_unsupported_bytecode_: bool,
}

impl rt::Destroy for CodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeGenerator) { CodeGenerator::dtor(this) }
}

impl CodeGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeIterator::dtor(&raw mut (*this).iter_);
        Zone::dtor(&raw mut (*this).zone_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeGenerator_Result_ {
    pub error_: Error,
    pub code_: DirectHandle<Code>,
}

impl CodeGenerator_Result_ {
    #[inline]
    pub unsafe fn new_DirectHandle_Code(code: DirectHandle<Code>) -> Self { Self { error_: error::kNone, code_: code } }

    #[inline]
    pub unsafe fn UnsupportedBytecode() -> Self { Self::new(error::kUnsupportedBytecode) }

    #[inline]
    pub unsafe fn Succeeded(self) -> bool { self.error_ == error::kNone }

    #[inline]
    pub unsafe fn code(self) -> DirectHandle<Code> { self.code_ }

    #[inline]
    pub unsafe fn new(err: Error) -> Self { Self { error_: err, code_: DirectHandle::<Code>::new() } }
}
