// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-interpreter.cc, src/regexp/regexp-interpreter.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::tuple::{
    __Cr___tuple_impl_44bd7, __Cr___tuple_impl_4d5b3, __Cr___tuple_impl_5f673, __Cr___tuple_impl_880d1,
    __Cr___tuple_impl_a259d, __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_08943,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_1cd0b,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_2a895,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_395eb,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_44a49,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_6ee99,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_71a39,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_7cc2f,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_80a29,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_9cea5,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_a9ffb,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_ae8bb,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_dd351, __Cr_get_T_1102_891b9,
    __Cr_make_tuple_T_1148_7d1d1, __Cr_tuple_39ed7, __Cr_tuple_3e009, apply_Lambda_ref_tuple_06aa_ref_1370,
    apply_Lambda_ref_tuple_0b2f_ref_1370, apply_Lambda_ref_tuple_1b0e_ref_1370, apply_Lambda_ref_tuple_1cf7_ref_1370,
    apply_Lambda_ref_tuple_24c6_ref_1370, apply_Lambda_ref_tuple_27af_ref_1370, apply_Lambda_ref_tuple_30e5_ref_1370,
    apply_Lambda_ref_tuple_396f_ref_1370, apply_Lambda_ref_tuple_49dd_ref_1370, apply_Lambda_ref_tuple_5491_ref_1370,
    apply_Lambda_ref_tuple_63be_ref_1370, apply_Lambda_ref_tuple_65e8_ref_1370, apply_Lambda_ref_tuple_6df8_ref_1370,
    apply_Lambda_ref_tuple_6eba_ref_1370, apply_Lambda_ref_tuple_8173_ref_1370, apply_Lambda_ref_tuple_8474_ref_1370,
    apply_Lambda_ref_tuple_8562_ref_1370, apply_Lambda_ref_tuple_8601_ref_1370, apply_Lambda_ref_tuple_a53f_ref_1370,
    apply_Lambda_ref_tuple_a6ac_ref_1370, apply_Lambda_ref_tuple_a801_ref_1370, apply_Lambda_ref_tuple_ab11_ref_1370,
    apply_Lambda_ref_tuple_ad12_ref_1370, apply_Lambda_ref_tuple_b53e_ref_1370, apply_Lambda_ref_tuple_be60_ref_1370,
    apply_Lambda_ref_tuple_bf85_ref_1370, apply_Lambda_ref_tuple_c3a7_ref_1370, apply_Lambda_ref_tuple_d13f_ref_1370,
    apply_Lambda_ref_tuple_d4ed_ref_1370, apply_Lambda_ref_tuple_d7c3_ref_1370, apply_Lambda_ref_tuple_dcce_ref_1370,
    apply_Lambda_ref_tuple_def0_ref_1370, apply_Lambda_ref_tuple_df3f_ref_1370, apply_Lambda_ref_tuple_e09b_ref_1370,
    apply_Lambda_ref_tuple_eb78_ref_1370, apply_Lambda_ref_tuple_ee69_ref_1370, apply_Lambda_ref_tuple_ee9b_ref_1370,
    apply_Lambda_ref_tuple_eecd_ref_1370, apply_Lambda_ref_tuple_efd7_ref_1370, apply_Lambda_ref_tuple_f16a_ref_1370,
    apply_Lambda_ref_tuple_f406_ref_1370, apply_Lambda_ref_tuple_fb5d_ref_1370, apply_Lambda_ref_tuple_fdaf_ref_1370,
    tuple_1b0e, tuple_8601, tuple_StandardCharacterSet_u32, tuple_a53f, tuple_ab11, tuple_b53e, tuple_c3a7, tuple_e09b,
    tuple_i16_i16_3642, tuple_i16_i16_const_u8_ptr_i32_u32_u32, tuple_i16_i16_u16_3bcd, tuple_i16_i16_u16_i32_u32_u32,
    tuple_i16_i16_u16_u16_i32_u32_u32, tuple_i16_i16_u16_u32_i32_u32_u32, tuple_i16_i16_u32_u32_5949,
    tuple_i16_i32_u32, tuple_i16_u32, tuple_u16_StackCheckFlag, tuple_u16_i16, tuple_u16_i32, tuple_u16_i32_u32,
    tuple_u16_u16, tuple_u16_u16_u16_u32, tuple_u16_u16_u32, tuple_u16_u32, tuple_u16_u32_u32, tuple_u32_const_u8_ptr,
    tuple_u32_u32, tuple_u32_u32_u32,
};
use crate::src::base::bounds::IsInRange_u32_i8;
use crate::src::base::logging::{CmpLEImpl, CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::small_vector::{SmallVector_i32_64, base_kInlineSize_092cb};
use crate::src::base::strings::kUC16Size;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::{DisallowJavascriptExecution, internal_PerThreadAssertScopeEmpty_a2f5d};
use crate::src::common::globals::{kBitsPerByte, kBitsPerByteLog2};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_usize_i32};
use crate::src::copies::lib::tuple::{
    __tuple_impl_1cb3, __tuple_impl_2e8e, __tuple_impl_7230, get_0_StandardCharacterSet_u32, get_0_i16_i16_8377,
    get_0_i16_i16_f40b, get_0_i16_i16_u16_73f0, get_0_i16_i16_u16_i32_u32_u32, get_0_i16_i16_u16_u16_i32_u32_u32,
    get_0_i16_i16_u16_u32_i32_u32_u32, get_0_i16_i16_u32_ecb3, get_0_i16_i32_u32, get_0_i16_u32,
    get_0_u16_StackCheckFlag, get_0_u16_i16, get_0_u16_i32, get_0_u16_i32_u32, get_0_u16_u16, get_0_u16_u16_u16_u32,
    get_0_u16_u16_u32, get_0_u16_u32, get_0_u16_u32_u32, get_0_u32_const_u8_ptr, get_0_u32_u32, get_0_u32_u32_u32_1102,
    get_10_i16_i16_f85f, get_10_i16_i16_u32_f83d, get_11_i16_i16_7ab4, get_11_i16_i16_u32_444b, get_12_i16_i16_2ddb,
    get_13_i16_i16_d389, get_14_i16_i16_4040, get_15_i16_i16_0c57, get_16_i16_i16_ae8f, get_17_i16_i16_476f,
    get_18_i16_i16_df20, get_19_i16_i16_a535, get_1_StandardCharacterSet_u32, get_1_i16_i16_9658, get_1_i16_i16_b1a5,
    get_1_i16_i16_u16_3fea, get_1_i16_i16_u16_i32_u32_u32, get_1_i16_i16_u16_u16_i32_u32_u32,
    get_1_i16_i16_u16_u32_i32_u32_u32, get_1_i16_i16_u32_cefa, get_1_i16_i32_u32, get_1_i16_u32, get_1_u16_i16,
    get_1_u16_i32, get_1_u16_i32_u32, get_1_u16_u16, get_1_u16_u16_u16_u32, get_1_u16_u16_u32, get_1_u16_u32,
    get_1_u16_u32_u32, get_1_u32_const_u8_ptr, get_1_u32_u32, get_1_u32_u32_u32_1102, get_2_i16_i16_69b3,
    get_2_i16_i16_95d0, get_2_i16_i16_u16_044b, get_2_i16_i16_u16_i32_u32_u32, get_2_i16_i16_u16_u16_i32_u32_u32,
    get_2_i16_i16_u16_u32_i32_u32_u32, get_2_i16_i16_u32_24ae, get_2_i16_i32_u32, get_2_u16_i32_u32,
    get_2_u16_u16_u16_u32, get_2_u16_u16_u32, get_2_u16_u32_u32, get_2_u32_u32_u32_1102, get_3_i16_i16_8b36,
    get_3_i16_i16_ee6d, get_3_i16_i16_u16_0370, get_3_i16_i16_u16_i32_u32_u32, get_3_i16_i16_u16_u16_i32_u32_u32,
    get_3_i16_i16_u16_u32_i32_u32_u32, get_3_i16_i16_u32_0fcb, get_3_u16_u16_u16_u32, get_4_i16_i16_27e0,
    get_4_i16_i16_48e5, get_4_i16_i16_u16_a47b, get_4_i16_i16_u16_i32_u32_u32, get_4_i16_i16_u16_u16_i32_u32_u32,
    get_4_i16_i16_u16_u32_i32_u32_u32, get_4_i16_i16_u32_90e8, get_5_i16_i16_1dc3, get_5_i16_i16_bbf2,
    get_5_i16_i16_u16_55e0, get_5_i16_i16_u16_i32_u32_u32, get_5_i16_i16_u16_u16_i32_u32_u32,
    get_5_i16_i16_u16_u32_i32_u32_u32, get_5_i16_i16_u32_4b70, get_6_i16_i16_657a, get_6_i16_i16_u16_e447,
    get_6_i16_i16_u16_u16_i32_u32_u32, get_6_i16_i16_u16_u32_i32_u32_u32, get_6_i16_i16_u32_f77b, get_7_i16_i16_0e5b,
    get_7_i16_i16_u32_c52c, get_8_i16_i16_fc34, get_8_i16_i16_u32_c161, get_9_i16_i16_3479, get_9_i16_i16_u32_96a6,
    make_tuple_StandardCharacterSet_u32, make_tuple_i16_i16_const_u8_ptr_i32_u32_u32, make_tuple_i16_i16_d476,
    make_tuple_i16_i16_u16_378e, make_tuple_i16_i16_u16_i32_u32_u32, make_tuple_i16_i16_u16_u16_i32_u32_u32,
    make_tuple_i16_i16_u16_u32_i32_u32_u32, make_tuple_i16_i16_u32_u32_000e, make_tuple_i16_i32_u32,
    make_tuple_i16_u32, make_tuple_u16_StackCheckFlag, make_tuple_u16_i16, make_tuple_u16_i32, make_tuple_u16_i32_u32,
    make_tuple_u16_u16, make_tuple_u16_u16_u16_u32, make_tuple_u16_u16_u32, make_tuple_u16_u32, make_tuple_u16_u32_u32,
    make_tuple_u32_const_u8_ptr, make_tuple_u32_u32, make_tuple_u32_u32_u32,
};
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{
    SbxCast, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::oddball_predicates::IsExceptionHole;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::regexp::regexp::{RegExp, RegExp_CallOrigin};
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandsBase_11_7_8, BytecodeOperandsBase_17_5_6_4, BytecodeOperandsBase_18_5_4,
    BytecodeOperandsBase_19_9_4, BytecodeOperandsBase_20_3_4, BytecodeOperandsBase_21_3_4,
    BytecodeOperandsBase_22_3_2_4, BytecodeOperandsBase_23_3_2_4, BytecodeOperandsBase_24_3_3_3_4,
    BytecodeOperandsBase_25_3_3_4, BytecodeOperandsBase_26_3_3_4, BytecodeOperandsBase_27_3_4,
    BytecodeOperandsBase_28_3_4, BytecodeOperandsBase_29_7_1_4, BytecodeOperandsBase_30_7_1_4,
    BytecodeOperandsBase_31_7_4, BytecodeOperandsBase_32_5_4, BytecodeOperandsBase_33_5_4,
    BytecodeOperandsBase_38_4_10, BytecodeOperandsBase_39_5_6_4, BytecodeOperandsBase_3_7_5,
    BytecodeOperandsBase_41_5_6_4, BytecodeOperandsBase_43_2_4, BytecodeOperandsBase_44_2_4,
    BytecodeOperandsBase_45_2_2_4, BytecodeOperandsBase_46_2_2_4, BytecodeOperandsBase_47_5_4,
    BytecodeOperandsBase_48_7_4, BytecodeOperandsBase_49_7_4, BytecodeOperandsBase_50_7_4, BytecodeOperandsBase_51_7_4,
    BytecodeOperandsBase_52_7_4, BytecodeOperandsBase_53_7_4, BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4,
    BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1, BytecodeOperandsBase_7_7_1, BytecodeOperandsBase_8_7_7,
    BytecodeOperandsBase_9_7_5, Bytecodes, bytecode, detail_BytecodeOperandsBase_03665,
    detail_BytecodeOperandsBase_076af, detail_BytecodeOperandsBase_d20ab,
};
use crate::src::regexp::regexp_flags::IsEitherUnicode;
use crate::src::regexp::regexp_macro_assembler::{RegExpMacroAssembler, RegExpMacroAssembler_StackCheckFlag};
use crate::src::regexp::regexp_stack::Stack;
use crate::src::regexp::regexp_utils::Utils;
use crate::src::utils::memcopy::MemCopy;
use crate::src::utils::utils::{CompareCharsEqual_u16_u16, CompareCharsEqual_u8_u8};

pub unsafe fn BackRefMatchesNoCase_Vector_const_u16(
    isolate: *mut Isolate,
    from: i32,
    current: i32,
    len: i32,
    subject: base_Vector_d161b<u16>,
    unicode: bool,
) -> bool {
    let offset_a = subject.at(from as usize) as *mut u16 as usize;
    let offset_b = subject.at(current as usize) as *mut u16 as usize;
    let length = len.wrapping_mul(kUC16Size) as usize;
    let result = if unicode {
        RegExpMacroAssembler::CaseInsensitiveCompareUnicode(offset_a, offset_b, length, isolate)
    } else {
        RegExpMacroAssembler::CaseInsensitiveCompareNonUnicode(offset_a, offset_b, length, isolate)
    } != 0;
    result as i32 == 1
}

pub unsafe fn BackRefMatchesNoCase(
    isolate: *mut Isolate,
    mut from: i32,
    mut current: i32,
    len: i32,
    subject: base_Vector_d161b<u8>,
    unicode: bool,
) -> bool {
    // For Latin1 characters the unicode flag makes no difference.
    for _ in 0..len {
        let mut old_char = *subject.op_index(from as usize) as u32;
        from = from.wrapping_add(1);
        let mut new_char = *subject.op_index(current as usize) as u32;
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
        if old_char.wrapping_sub(b'a' as u32) > (b'z' as i32 - b'a' as i32) as u32
            && !(old_char.wrapping_sub(224) <= (254i32 - 224) as u32 && old_char != 247)
        {
            return false;
        }
    }
    true
}

#[inline]
pub unsafe fn BitsPerChar<Char: Copy>() -> i32 { (kBitsPerByte as usize * size_of::<Char>()) as i32 }

pub unsafe fn Load2Characters_u8(string: base_Vector_d161b<u8>, index: i32) -> u32 {
    (*string.op_index(index as usize) as i32
        | (*string.op_index(index.wrapping_add(1) as usize) as i32).wrapping_shl(BitsPerChar::<u8>() as u32)) as u32
}

pub unsafe fn Load2Characters_u16(string: base_Vector_d161b<u16>, index: i32) -> u32 {
    (*string.op_index(index as usize) as i32
        | (*string.op_index(index.wrapping_add(1) as usize) as i32).wrapping_shl(BitsPerChar::<u16>() as u32))
        as u32
}

pub unsafe fn Load4Characters(string: base_Vector_d161b<u8>, index: i32) -> u32 {
    *string.op_index(index as usize) as u32
        | ((*string.op_index(index.wrapping_add(1) as usize) as u32) << 8)
        | ((*string.op_index(index.wrapping_add(2) as usize) as u32) << 16)
        | ((*string.op_index(index.wrapping_add(3) as usize) as u32) << 24)
}

pub unsafe fn Load4Characters_Vector_const_u16_ref(p1: *const base_Vector_d161b<u16>, p2: i32) -> u32 {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// A simple abstraction over the backtracking stack used by the interpreter.
///
/// Despite the name 'backtracking' stack, it's actually used as a generic stack
/// that stores both program counters (= offsets into the bytecode) and generic
/// integer values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BacktrackStack {
    pub data_: SmallVector_i32_64,
}

impl rt::Destroy for BacktrackStack {
    #[inline(always)]
    unsafe fn destroy(this: *mut BacktrackStack) { BacktrackStack::dtor(this) }
}

impl BacktrackStack {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_i32_64::base_dtor_3888b(&raw mut (*this).data_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SmallVector_i32_64::ctor::<{ base_kInlineSize_092cb }>(&raw mut (*this).data_);
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, mut v: i32) -> bool {
        SmallVector_i32_64::base_emplace_back_T_219_b70d1(&raw mut (*this).data_, &raw mut v);
        SmallVector_i32_64::size(&raw const (*this).data_) as i32 <= Self::kMaxSize
    }

    #[inline]
    pub unsafe fn peek(this: *const Self) -> i32 {
        rt::check!(!SmallVector_i32_64::empty(&raw const (*this).data_), V8_Fatal, c"!data_.empty()");
        *SmallVector_i32_64::back_const(&raw const (*this).data_)
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) -> i32 {
        let v = Self::peek(this);
        SmallVector_i32_64::base_pop_back_usize_7af63(&raw mut (*this).data_, 1);
        v
    }

    /// The 'sp' is the index of the first empty element in the stack.
    #[inline]
    pub unsafe fn sp(this: *const Self) -> i32 { SmallVector_i32_64::size(&raw const (*this).data_) as i32 }

    #[inline]
    pub unsafe fn set_sp(this: *mut Self, new_sp: u32) {
        SmallVector_i32_64::base_resize_usize_0a733(&raw mut (*this).data_, new_sp as usize);
    }

    pub const kMaxSize: i32 = (Stack::kMaximumStackSize / size_of::<i32>()) as i32;
}

/// Registers used during interpreter execution. These consist of output
/// registers in indices [0, output_register_count[ which will contain matcher
/// results as a {start,end} index tuple for each capture (where the whole match
/// counts as implicit capture 0); and internal registers in indices
/// [output_register_count, total_register_count[.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterRegisters {
    pub registers_: SmallVector_i32_64,
    pub output_registers_: *mut i32,
    pub total_register_count_: i32,
    pub output_register_count_: i32,
}

impl rt::Destroy for InterpreterRegisters {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterRegisters) { InterpreterRegisters::dtor(this) }
}

impl InterpreterRegisters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SmallVector_i32_64::base_dtor_3888b(&raw mut (*this).registers_); }

    pub const kNoMatchValue: i32 = -1;
}

pub static InterpreterRegisters_kNoMatchValue_: rt::Const<i32> = rt::Const::new(InterpreterRegisters::kNoMatchValue);

impl InterpreterRegisters {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        total_register_count: i32,
        output_registers: *mut i32,
        output_register_count: i32,
    ) {
        SmallVector_i32_64::ctor_usize_T_T::<{ base_kInlineSize_092cb }>(
            &raw mut (*this).registers_,
            total_register_count as usize,
            InterpreterRegisters_kNoMatchValue_.p(),
            rt::zeroed!(allocator<i32>),
        );
        (*this).output_registers_ = output_registers;
        (*this).total_register_count_ = total_register_count;
        (*this).output_register_count_ = output_register_count;
        // TODO(jgruber): Use int32_t consistently for registers. Currently, CSA
        // uses int32_t while runtime uses int.
        // At least 2 for the match itself.
        let _cmp = CmpGEImpl_i32_i32(output_register_count, 2);
        rt::check!(_cmp, V8_Fatal, c"output_register_count >= 2");
        let _cmp = CmpGEImpl_i32_i32(total_register_count, output_register_count);
        rt::check!(_cmp, V8_Fatal, c"total_register_count >= output_register_count");
        let _cmp = CmpLEImpl_i32_i32(total_register_count, RegExpMacroAssembler::kMaxRegisterCount);
        rt::check!(_cmp, V8_Fatal, c"total_register_count <= RegExpMacroAssembler::kMaxRegisterCount");
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 {
        let _cmp = CmpLTImpl_usize_i32(index, (*this).total_register_count_);
        rt::check!(_cmp, V8_Fatal, c"index < total_register_count_");
        SmallVector_i32_64::op_index(&raw mut (*this).registers_, index)
    }

    #[inline]
    pub unsafe fn CopyToOutputRegisters(this: *mut Self) {
        MemCopy(
            (*this).output_registers_ as *mut rt::c_void,
            SmallVector_i32_64::data(&raw mut (*this).registers_) as *const rt::c_void,
            ((*this).output_register_count_ as usize).wrapping_mul(size_of::<i32>()),
        );
    }
}

pub unsafe fn ThrowStackOverflow(isolate: *mut Isolate, call_origin: RegExp_CallOrigin) -> IrregexpInterpreter_Result_ {
    rt::check!(call_origin == RegExp::kFromRuntime, V8_Fatal, c"call_origin == RegExp::CallOrigin::kFromRuntime");
    // We abort interpreter execution after the stack overflow is thrown, and thus
    // allow allocation here despite the outer DisallowGarbageCollectionScope.
    Isolate::StackOverflow(isolate);
    IrregexpInterpreter::EXCEPTION
}

/// Only throws if called from the runtime, otherwise just returns the EXCEPTION
/// status code.
pub unsafe fn MaybeThrowStackOverflow(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
) -> IrregexpInterpreter_Result_ {
    if call_origin == RegExp::kFromRuntime {
        ThrowStackOverflow(isolate, call_origin)
    } else {
        IrregexpInterpreter::EXCEPTION
    }
}

pub unsafe fn UpdateCodeAndSubjectReferences_u8(
    isolate: *mut Isolate,
    code_array: DirectHandle<TrustedByteArray>,
    subject_string: DirectHandle<String_>,
    code_array_out: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    code_base_out: *mut *const u8,
    pc_out: *mut *const u8,
    subject_string_out: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    subject_string_vector_out: *mut base_Vector_d161b<u8>,
) {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    if *code_base_out
        != PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            code_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        ) as *const u8
    {
        *code_array_out = code_array.internal_op_deref_const_6bcd5();
        let pc_offset: isize = rt::ptr_diff(*pc_out, *code_base_out);
        *code_base_out = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            code_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        *pc_out = (*code_base_out).offset(pc_offset);
    }
    *subject_string_out = subject_string.internal_op_deref_const_6bcd5();
    *subject_string_vector_out = String_::GetCharVector_u8(
        subject_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
}

pub unsafe fn UpdateCodeAndSubjectReferences_u16(
    isolate: *mut Isolate,
    code_array: DirectHandle<TrustedByteArray>,
    subject_string: DirectHandle<String_>,
    code_array_out: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    code_base_out: *mut *const u8,
    pc_out: *mut *const u8,
    subject_string_out: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    subject_string_vector_out: *mut base_Vector_d161b<u16>,
) {
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    if *code_base_out
        != PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            code_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        ) as *const u8
    {
        *code_array_out = code_array.internal_op_deref_const_6bcd5();
        let pc_offset: isize = rt::ptr_diff(*pc_out, *code_base_out);
        *code_base_out = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            code_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        );
        *pc_out = (*code_base_out).offset(pc_offset);
    }
    *subject_string_out = subject_string.internal_op_deref_const_6bcd5();
    *subject_string_vector_out = String_::GetCharVector_u16(
        subject_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
    );
}

/// Runs all pending interrupts and updates unhandlified object references if
/// necessary.
pub unsafe fn HandleInterrupts_u8(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
    code_array_out: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    subject_string_out: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    code_base_out: *mut *const u8,
    subject_string_vector_out: *mut base_Vector_d161b<u8>,
    pc_out: *mut *const u8,
) -> IrregexpInterpreter_Result_ {
    let mut check = StackLimitCheck::new(isolate);
    let js_has_overflowed = StackLimitCheck::JsHasOverflowed(&raw const check, 0);
    if call_origin == RegExp::kFromJs {
        // Direct calls from JavaScript can be interrupted in two ways:
        // 1. A real stack overflow, in which case we let the caller throw the
        //    exception.
        // 2. The stack guard was used to interrupt execution for another purpose,
        //    forcing the call through the runtime system.
        if js_has_overflowed {
            return IrregexpInterpreter::EXCEPTION;
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            return IrregexpInterpreter::RETRY;
        }
    } else {
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = DirectHandle::<TrustedByteArray>::internal_new_T_Isolate_ptr_439a9(*code_array_out, isolate);
        let subject_handle = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(*subject_string_out, isolate);
        if js_has_overflowed {
            return ThrowStackOverflow(isolate, call_origin);
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            let was_one_byte = String_::IsOneByteRepresentationUnderneath(*subject_string_out);
            let result =
                StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
            if IsExceptionHole(result) {
                return IrregexpInterpreter::EXCEPTION;
            }
            // If we changed between a LATIN1 and a UC16 string, we need to
            // restart regexp matching with the appropriate template instantiation of
            // RawMatch.
            if String_::IsOneByteRepresentationUnderneath(subject_handle.internal_op_deref_const_6bcd5())
                != was_one_byte
            {
                return IrregexpInterpreter::RETRY;
            }
            UpdateCodeAndSubjectReferences_u8(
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
    IrregexpInterpreter::SUCCESS
}

pub unsafe fn HandleInterrupts_u16(
    isolate: *mut Isolate,
    call_origin: RegExp_CallOrigin,
    code_array_out: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    subject_string_out: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    code_base_out: *mut *const u8,
    subject_string_vector_out: *mut base_Vector_d161b<u16>,
    pc_out: *mut *const u8,
) -> IrregexpInterpreter_Result_ {
    let mut check = StackLimitCheck::new(isolate);
    let js_has_overflowed = StackLimitCheck::JsHasOverflowed(&raw const check, 0);
    if call_origin == RegExp::kFromJs {
        // Direct calls from JavaScript can be interrupted in two ways:
        // 1. A real stack overflow, in which case we let the caller throw the
        //    exception.
        // 2. The stack guard was used to interrupt execution for another purpose,
        //    forcing the call through the runtime system.
        if js_has_overflowed {
            return IrregexpInterpreter::EXCEPTION;
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            return IrregexpInterpreter::RETRY;
        }
    } else {
        // Prepare for possible GC.
        let _handles = rt::scoped(HandleScope::new(isolate));
        let code_handle = DirectHandle::<TrustedByteArray>::internal_new_T_Isolate_ptr_439a9(*code_array_out, isolate);
        let subject_handle = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(*subject_string_out, isolate);
        if js_has_overflowed {
            return ThrowStackOverflow(isolate, call_origin);
        } else if StackLimitCheck::InterruptRequested(&raw mut check, stack_guard_interrupt_level::kAnyEffect) {
            let was_one_byte = String_::IsOneByteRepresentationUnderneath(*subject_string_out);
            let result =
                StackGuard::HandleInterrupts(Isolate::stack_guard(isolate), stack_guard_interrupt_level::kAnyEffect);
            if IsExceptionHole(result) {
                return IrregexpInterpreter::EXCEPTION;
            }
            // If we changed between a LATIN1 and a UC16 string, we need to
            // restart regexp matching with the appropriate template instantiation of
            // RawMatch.
            if String_::IsOneByteRepresentationUnderneath(subject_handle.internal_op_deref_const_6bcd5())
                != was_one_byte
            {
                return IrregexpInterpreter::RETRY;
            }
            UpdateCodeAndSubjectReferences_u16(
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
    IrregexpInterpreter::SUCCESS
}

pub unsafe fn CheckBitInTable(current_char: u32, table: *const u8) -> bool {
    let mask = RegExpMacroAssembler::kTableMask;
    let b = *table.offset((current_char & mask as u32).wrapping_shr(kBitsPerByteLog2 as u32) as isize) as i32;
    let bit = current_char as i32 & (kBitsPerByte - 1);
    (b & 1i32.wrapping_shl(bit as u32)) != 0
}

/// Returns true iff 0 <= index < length.
pub unsafe fn IndexIsInBounds(index: i32, length: i32) -> bool { (index as usize) < length as usize }

pub unsafe fn CheckSpecialClassRanges_u8(current_char: u32, character_set: StandardCharacterSet) -> bool {
    match character_set {
        standard_character_set::kWhitespace => {
            if current_char == b' ' as u32 || IsInRange_u32_i8(current_char, 9, 13) || current_char == 0xA0 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotWhitespace => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        standard_character_set::kWord => {
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) != 0;
        }
        standard_character_set::kNotWord => {
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) == 0;
        }
        standard_character_set::kDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return true;
            }
            return false;
        }
        standard_character_set::kNotDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return false;
            }
            return true;
        }
        standard_character_set::kLineTerminator => {
            if current_char == b'\n' as u32 || current_char == 13 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotLineTerminator => {
            let is_one_byte_match = current_char != b'\n' as u32 && current_char != 13;
            if is_one_byte_match {
                return true;
            }
            return false;
        }
        standard_character_set::kEverything => return true,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CheckSpecialClassRanges_u16(current_char: u32, character_set: StandardCharacterSet) -> bool {
    match character_set {
        standard_character_set::kWhitespace => {
            if current_char == b' ' as u32 || IsInRange_u32_i8(current_char, 9, 13) || current_char == 0xA0 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotWhitespace => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        standard_character_set::kWord => {
            if current_char > b'z' as u32 {
                return false;
            }
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) != 0;
        }
        standard_character_set::kNotWord => {
            if current_char > b'z' as u32 {
                return true;
            }
            let word_character_map = RegExpMacroAssembler::word_character_map();
            return *word_character_map.op_index(current_char as usize) == 0;
        }
        standard_character_set::kDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return true;
            }
            return false;
        }
        standard_character_set::kNotDigit => {
            if IsInRange_u32_i8(current_char, b'0' as i8, b'9' as i8) {
                return false;
            }
            return true;
        }
        standard_character_set::kLineTerminator => {
            if current_char == b'\n' as u32 || current_char == 13 {
                return true;
            }
            if current_char == 0x2028 || current_char == 0x2029 {
                return true;
            }
            return false;
        }
        standard_character_set::kNotLineTerminator => {
            let is_one_byte_match = current_char != b'\n' as u32 && current_char != 13;
            if is_one_byte_match && current_char != 0x2028 && current_char != 0x2029 {
                return true;
            }
            return false;
        }
        standard_character_set::kEverything => return true,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn RawMatch_u8(
    isolate: *mut Isolate,
    code_array: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    subject_string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    mut subject: base_Vector_d161b<u8>,
    output_registers: *mut i32,
    output_register_count: i32,
    total_register_count: i32,
    mut current: i32,
    mut current_char: u32,
    call_origin: RegExp_CallOrigin,
    backtrack_limit: u32,
) -> IrregexpInterpreter_Result_ {
    let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut pc = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
        (*code_array).op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *const u8;
    let mut code_base = pc;
    rt::local!(registers, InterpreterRegisters);
    InterpreterRegisters::ctor(registers, total_register_count, output_registers, output_register_count);
    let _registers = rt::guard(registers);
    rt::local!(backtrack_stack, BacktrackStack);
    BacktrackStack::ctor(backtrack_stack);
    let _backtrack_stack = rt::guard(backtrack_stack);
    let mut backtrack_count: u32 = 0;
    loop {
        let mut next_pc = pc;
        'switch_dispatch_continuation: {
            match Bytecodes::FromPtr(pc as *const rt::c_void) {
                bytecode::kBreak => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                bytecode::kPushCurrentPosition => {
                    let current_bc = bytecode::kPushCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, current) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushBacktrack => {
                    let current_bc = bytecode::kPushBacktrack;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_7cc2f::<u8>(
                        &mut RawMatch_Lambda_585::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts = argument_tuple;
                    let label = __Cr_get_T_1102_891b9::<u32>(&raw mut parts);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, *label as i32) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushRegister => {
                    let current_bc = bytecode::kPushRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_fdaf_ref_1370::<u8>(
                        &mut RawMatch_Lambda_592::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_2 = argument_tuple;
                    let register_index = get_0_u16_StackCheckFlag(&raw mut parts_2);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    // Unused in interpreter.
                    if !BacktrackStack::push(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize),
                    ) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kSetRegister => {
                    let current_bc = bytecode::kSetRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_49dd_ref_1370::<u8>(
                        &mut RawMatch_Lambda_600::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_3 = argument_tuple;
                    let register_index = get_0_u16_i32(&raw mut parts_3);
                    let value = get_1_u16_i32(&raw mut parts_3);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) = *value;
                    pc = next_pc;
                }
                bytecode::kClearRegisters => {
                    let current_bc = bytecode::kClearRegisters;
                    let argument_tuple = apply_Lambda_ref_tuple_fb5d_ref_1370::<u8>(
                        &mut RawMatch_Lambda_605::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_4 = argument_tuple;
                    let from_register = get_0_u16_u16(&raw mut parts_4);
                    let to_register = get_1_u16_u16(&raw mut parts_4);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let _cmp = CmpLEImpl(*from_register, *to_register);
                    rt::check!(_cmp, V8_Fatal, c"from_register <= to_register");
                    let mut i = *from_register;
                    while i <= *to_register {
                        *InterpreterRegisters::op_index(registers, i as usize) = InterpreterRegisters::kNoMatchValue;
                        i = i.wrapping_add(1);
                    }
                    pc = next_pc;
                }
                bytecode::kAdvanceRegister => {
                    let current_bc = bytecode::kAdvanceRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_8562_ref_1370::<u8>(
                        &mut RawMatch_Lambda_613::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_5 = argument_tuple;
                    let register_index = get_0_u16_i16(&raw mut parts_5);
                    let by = get_1_u16_i16(&raw mut parts_5);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let p_1 = InterpreterRegisters::op_index(registers, *register_index as usize);
                    *p_1 = (*p_1).wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kWriteCurrentPositionToRegister => {
                    let current_bc = bytecode::kWriteCurrentPositionToRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_ee9b_ref_1370::<u8>(
                        &mut RawMatch_Lambda_618::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_6 = argument_tuple;
                    let register_index = get_0_u16_i16(&raw mut parts_6);
                    let cp_offset = get_1_u16_i16(&raw mut parts_6);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        current.wrapping_add(*cp_offset as i32);
                    pc = next_pc;
                }
                bytecode::kReadCurrentPositionFromRegister => {
                    let current_bc = bytecode::kReadCurrentPositionFromRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_ae8bb::<u8>(
                        &mut RawMatch_Lambda_623::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_7 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_7);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = *InterpreterRegisters::op_index(registers, *register_index as usize);
                    pc = next_pc;
                }
                bytecode::kWriteStackPointerToRegister => {
                    let current_bc = bytecode::kWriteStackPointerToRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_44a49::<u8>(
                        &mut RawMatch_Lambda_628::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_8 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_8);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::sp(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kReadStackPointerFromRegister => {
                    let current_bc = bytecode::kReadStackPointerFromRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_71a39::<u8>(
                        &mut RawMatch_Lambda_633::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_9 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_9);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    BacktrackStack::set_sp(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize) as u32,
                    );
                    pc = next_pc;
                }
                bytecode::kPopCurrentPosition => {
                    let current_bc = bytecode::kPopCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kBacktrack => {
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_08943::<u8>(
                        &mut RawMatch_Lambda_643::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_10 = argument_tuple;
                    let return_code = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_10);
                    backtrack_count = backtrack_count.wrapping_add(1);
                    if backtrack_count == backtrack_limit {
                        return *return_code as IrregexpInterpreter_Result_;
                    }
                    let result = HandleInterrupts_u8(
                        isolate,
                        call_origin,
                        code_array,
                        subject_string,
                        &raw mut code_base,
                        &raw mut subject,
                        &raw mut pc,
                    );
                    if result != IrregexpInterpreter::SUCCESS {
                        return result;
                    }
                    next_pc = code_base.offset(BacktrackStack::pop(backtrack_stack) as isize);
                    pc = next_pc;
                }
                bytecode::kPopRegister => {
                    let current_bc = bytecode::kPopRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_80a29::<u8>(
                        &mut RawMatch_Lambda_657::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_11 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_11);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kFail => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    return IrregexpInterpreter::FAILURE;
                }
                bytecode::kSucceed => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    InterpreterRegisters::CopyToOutputRegisters(registers);
                    return IrregexpInterpreter::SUCCESS;
                }
                bytecode::kAdvanceCurrentPosition => {
                    let current_bc = bytecode::kAdvanceCurrentPosition;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_395eb::<u8>(
                        &mut RawMatch_Lambda_673::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_12 = argument_tuple;
                    let by = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_12);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kGoTo => {
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_2a895::<u8>(
                        &mut RawMatch_Lambda_678::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_13 = argument_tuple;
                    let label = __Cr_get_T_1102_891b9::<u32>(&raw mut parts_13);
                    next_pc = code_base.offset(*label as isize);
                    pc = next_pc;
                }
                bytecode::kAdvanceCpAndGoto => {
                    let argument_tuple = apply_Lambda_ref_tuple_e09b_ref_1370::<u8>(
                        &mut RawMatch_Lambda_682::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_14 = argument_tuple;
                    let by = get_0_i16_u32(&raw mut parts_14);
                    let on_goto = get_1_i16_u32(&raw mut parts_14);
                    next_pc = code_base.offset(*on_goto as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kCheckFixedLengthLoop => {
                    let current_bc = bytecode::kCheckFixedLengthLoop;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_a9ffb::<u8>(
                        &mut RawMatch_Lambda_687::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_15 = argument_tuple;
                    let on_tos_equals_current_position = __Cr_get_T_1102_891b9::<u32>(&raw mut parts_15);
                    if current == BacktrackStack::peek(backtrack_stack) {
                        next_pc = code_base.offset(*on_tos_equals_current_position as isize);
                        BacktrackStack::pop(backtrack_stack);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacter => {
                    let current_bc = bytecode::kLoadCurrentCharacter;
                    let argument_tuple = apply_Lambda_ref_tuple_efd7_ref_1370::<u8>(
                        &mut RawMatch_Lambda_696::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_16 = argument_tuple;
                    let cp_offset = get_0_i16_i32_u32(&raw mut parts_16);
                    let bounds_check_offset = get_1_i16_i32_u32(&raw mut parts_16);
                    let on_failure = get_2_i16_i32_u32(&raw mut parts_16);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacterUnchecked => {
                    let current_bc = bytecode::kLoadCurrentCharacterUnchecked;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_dd351::<u8>(
                        &mut RawMatch_Lambda_705::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_17 = argument_tuple;
                    let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_17);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    current_char = *subject.op_index(pos as usize) as u32;
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentChars => {
                    let current_bc = bytecode::kLoad2CurrentChars;
                    let argument_tuple = apply_Lambda_ref_tuple_d4ed_ref_1370::<u8>(
                        &mut RawMatch_Lambda_711::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_18 = argument_tuple;
                    let cp_offset = get_0_i16_i32_u32(&raw mut parts_18);
                    let bounds_check_offset = get_1_i16_i32_u32(&raw mut parts_18);
                    let on_failure = get_2_i16_i32_u32(&raw mut parts_18);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load2Characters_u8(subject, current.wrapping_add(*cp_offset as i32));
                    }
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentCharsUnchecked => {
                    let current_bc = bytecode::kLoad2CurrentCharsUnchecked;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_9cea5::<u8>(
                        &mut RawMatch_Lambda_720::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_19 = argument_tuple;
                    let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_19);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    current_char = Load2Characters_u8(subject, pos);
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentChars => {
                    let current_bc = bytecode::kLoad4CurrentChars;
                    let argument_tuple = apply_Lambda_ref_tuple_ee69_ref_1370::<u8>(
                        &mut RawMatch_Lambda_726::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_20 = argument_tuple;
                    let cp_offset = get_0_i16_i32_u32(&raw mut parts_20);
                    let bounds_check_offset = get_1_i16_i32_u32(&raw mut parts_20);
                    let on_failure = get_2_i16_i32_u32(&raw mut parts_20);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load4Characters(subject, current.wrapping_add(*cp_offset as i32));
                    }
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentCharsUnchecked => {
                    let current_bc = bytecode::kLoad4CurrentCharsUnchecked;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_1cd0b::<u8>(
                        &mut RawMatch_Lambda_736::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_21 = argument_tuple;
                    let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_21);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    current_char = Load4Characters(subject, pos);
                    pc = next_pc;
                }
                bytecode::kCheck4Chars => {
                    let current_bc = bytecode::kCheck4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_eb78_ref_1370::<u8>(
                        &mut RawMatch_Lambda_743::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_22 = argument_tuple;
                    let characters = get_0_u32_u32(&raw mut parts_22);
                    let on_equal = get_1_u32_u32(&raw mut parts_22);
                    if *characters == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacter => {
                    let current_bc = bytecode::kCheckCharacter;
                    let argument_tuple = apply_Lambda_ref_tuple_27af_ref_1370::<u8>(
                        &mut RawMatch_Lambda_751::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_23 = argument_tuple;
                    let character = get_0_u16_u32(&raw mut parts_23);
                    let on_equal = get_1_u16_u32(&raw mut parts_23);
                    if *character as u32 == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNot4Chars => {
                    let current_bc = bytecode::kCheckNot4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_06aa_ref_1370::<u8>(
                        &mut RawMatch_Lambda_759::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_24 = argument_tuple;
                    let characters = get_0_u32_u32(&raw mut parts_24);
                    let on_not_equal = get_1_u32_u32(&raw mut parts_24);
                    if *characters != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacter => {
                    let current_bc = bytecode::kCheckNotCharacter;
                    let argument_tuple = apply_Lambda_ref_tuple_d7c3_ref_1370::<u8>(
                        &mut RawMatch_Lambda_767::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_25 = argument_tuple;
                    let character = get_0_u16_u32(&raw mut parts_25);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_25);
                    if *character as u32 != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheck4Chars => {
                    let current_bc = bytecode::kAndCheck4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_ab11_ref_1370::<u8>(
                        &mut RawMatch_Lambda_775::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_26 = argument_tuple;
                    let characters = get_0_u32_u32_u32_1102(&raw mut parts_26);
                    let mask = get_1_u32_u32_u32_1102(&raw mut parts_26);
                    let on_equal = get_2_u32_u32_u32_1102(&raw mut parts_26);
                    if *characters == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterAfterAnd => {
                    let current_bc = bytecode::kCheckCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_ref_tuple_65e8_ref_1370::<u8>(
                        &mut RawMatch_Lambda_783::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_27 = argument_tuple;
                    let character = get_0_u16_u32_u32(&raw mut parts_27);
                    let mask = get_1_u16_u32_u32(&raw mut parts_27);
                    let on_equal = get_2_u16_u32_u32(&raw mut parts_27);
                    if *character as u32 == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheckNot4Chars => {
                    let current_bc = bytecode::kAndCheckNot4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_30e5_ref_1370::<u8>(
                        &mut RawMatch_Lambda_791::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_28 = argument_tuple;
                    let characters = get_0_u32_u32_u32_1102(&raw mut parts_28);
                    let mask = get_1_u32_u32_u32_1102(&raw mut parts_28);
                    let on_not_equal = get_2_u32_u32_u32_1102(&raw mut parts_28);
                    if *characters != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterAnd => {
                    let current_bc = bytecode::kCheckNotCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_ref_tuple_f16a_ref_1370::<u8>(
                        &mut RawMatch_Lambda_799::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_29 = argument_tuple;
                    let character = get_0_u16_u32_u32(&raw mut parts_29);
                    let mask = get_1_u16_u32_u32(&raw mut parts_29);
                    let on_not_equal = get_2_u16_u32_u32(&raw mut parts_29);
                    if *character as u32 != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterMinusAnd => {
                    let current_bc = bytecode::kCheckNotCharacterAfterMinusAnd;
                    let argument_tuple = apply_Lambda_ref_tuple_b53e_ref_1370::<u8>(
                        &mut RawMatch_Lambda_807::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 }, _of: std::marker::PhantomData },
                    );
                    let mut parts_30 = argument_tuple;
                    let character = get_0_u16_u16_u16_u32(&raw mut parts_30);
                    let minus = get_1_u16_u16_u16_u32(&raw mut parts_30);
                    let mask = get_2_u16_u16_u16_u32(&raw mut parts_30);
                    let on_not_equal = get_3_u16_u16_u16_u32(&raw mut parts_30);
                    if *character as u32 != (current_char.wrapping_sub(*minus as u32) & *mask as u32) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterInRange => {
                    let current_bc = bytecode::kCheckCharacterInRange;
                    let argument_tuple = apply_Lambda_ref_tuple_8474_ref_1370::<u8>(
                        &mut RawMatch_Lambda_816::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_31 = argument_tuple;
                    let from = get_0_u16_u16_u32(&raw mut parts_31);
                    let to = get_1_u16_u16_u32(&raw mut parts_31);
                    let on_in_range = get_2_u16_u16_u32(&raw mut parts_31);
                    if *from as u32 <= current_char && current_char <= *to as u32 {
                        next_pc = code_base.offset(*on_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterNotInRange => {
                    let current_bc = bytecode::kCheckCharacterNotInRange;
                    let argument_tuple = apply_Lambda_ref_tuple_dcce_ref_1370::<u8>(
                        &mut RawMatch_Lambda_824::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_32 = argument_tuple;
                    let from = get_0_u16_u16_u32(&raw mut parts_32);
                    let to = get_1_u16_u16_u32(&raw mut parts_32);
                    let on_not_in_range = get_2_u16_u16_u32(&raw mut parts_32);
                    if *from as u32 > current_char || current_char > *to as u32 {
                        next_pc = code_base.offset(*on_not_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckBitInTable => {
                    let current_bc = bytecode::kCheckBitInTable;
                    let argument_tuple = apply_Lambda_ref_tuple_be60_ref_1370::<u8>(
                        &mut RawMatch_Lambda_832::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_33 = argument_tuple;
                    let on_bit_set = get_0_u32_const_u8_ptr(&raw mut parts_33);
                    let table = get_1_u32_const_u8_ptr(&raw mut parts_33);
                    if CheckBitInTable(current_char, *table) {
                        next_pc = code_base.offset(*on_bit_set as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterLT => {
                    let current_bc = bytecode::kCheckCharacterLT;
                    let argument_tuple = apply_Lambda_ref_tuple_6eba_ref_1370::<u8>(
                        &mut RawMatch_Lambda_840::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_34 = argument_tuple;
                    let limit = get_0_u16_u32(&raw mut parts_34);
                    let on_less = get_1_u16_u32(&raw mut parts_34);
                    if current_char < *limit as u32 {
                        next_pc = code_base.offset(*on_less as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterGT => {
                    let current_bc = bytecode::kCheckCharacterGT;
                    let argument_tuple = apply_Lambda_ref_tuple_a801_ref_1370::<u8>(
                        &mut RawMatch_Lambda_848::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_35 = argument_tuple;
                    let limit = get_0_u16_u32(&raw mut parts_35);
                    let on_greater = get_1_u16_u32(&raw mut parts_35);
                    if current_char > *limit as u32 {
                        next_pc = code_base.offset(*on_greater as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterLT => {
                    let current_bc = bytecode::kIfRegisterLT;
                    let argument_tuple = apply_Lambda_ref_tuple_a6ac_ref_1370::<u8>(
                        &mut RawMatch_Lambda_856::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_36 = argument_tuple;
                    let register_index = get_0_u16_i32_u32(&raw mut parts_36);
                    let comparand = get_1_u16_i32_u32(&raw mut parts_36);
                    let on_less_than = get_2_u16_i32_u32(&raw mut parts_36);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) < *comparand {
                        next_pc = code_base.offset(*on_less_than as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterGE => {
                    let current_bc = bytecode::kIfRegisterGE;
                    let argument_tuple = apply_Lambda_ref_tuple_0b2f_ref_1370::<u8>(
                        &mut RawMatch_Lambda_864::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_37 = argument_tuple;
                    let register_index = get_0_u16_i32_u32(&raw mut parts_37);
                    let comparand = get_1_u16_i32_u32(&raw mut parts_37);
                    let on_greater_or_equal = get_2_u16_i32_u32(&raw mut parts_37);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) >= *comparand {
                        next_pc = code_base.offset(*on_greater_or_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterEqPos => {
                    let current_bc = bytecode::kIfRegisterEqPos;
                    let argument_tuple = apply_Lambda_ref_tuple_f406_ref_1370::<u8>(
                        &mut RawMatch_Lambda_872::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_38 = argument_tuple;
                    let register_index = get_0_u16_u32(&raw mut parts_38);
                    let on_eq = get_1_u16_u32(&raw mut parts_38);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) == current {
                        next_pc = code_base.offset(*on_eq as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRef => {
                    let current_bc = bytecode::kCheckNotBackRef;
                    let argument_tuple = apply_Lambda_ref_tuple_d13f_ref_1370::<u8>(
                        &mut RawMatch_Lambda_880::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_39 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_39);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_39);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !CompareCharsEqual_u8_u8(
                                subject.op_index(from as usize),
                                subject.op_index(current as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefBackward => {
                    let current_bc = bytecode::kCheckNotBackRefBackward;
                    let argument_tuple = apply_Lambda_ref_tuple_24c6_ref_1370::<u8>(
                        &mut RawMatch_Lambda_894::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_40 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_40);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_40);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !CompareCharsEqual_u8_u8(
                                subject.op_index(from as usize),
                                subject.op_index(current.wrapping_sub(len) as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicode => {
                    let current_bc = bytecode::kCheckNotBackRefNoCaseUnicode;
                    let argument_tuple = apply_Lambda_ref_tuple_1cf7_ref_1370::<u8>(
                        &mut RawMatch_Lambda_908::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_41 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_41);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_41);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase(isolate, from, current, len, subject, true)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCase => {
                    let current_bc = bytecode::kCheckNotBackRefNoCase;
                    let argument_tuple = apply_Lambda_ref_tuple_63be_ref_1370::<u8>(
                        &mut RawMatch_Lambda_922::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_42 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_42);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_42);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase(isolate, from, current, len, subject, false)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                    let current_bc = bytecode::kCheckNotBackRefNoCaseUnicodeBackward;
                    let argument_tuple = apply_Lambda_ref_tuple_396f_ref_1370::<u8>(
                        &mut RawMatch_Lambda_937::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_43 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_43);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_43);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase(isolate, from, current.wrapping_sub(len), len, subject, true)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseBackward => {
                    let current_bc = bytecode::kCheckNotBackRefNoCaseBackward;
                    let argument_tuple = apply_Lambda_ref_tuple_5491_ref_1370::<u8>(
                        &mut RawMatch_Lambda_952::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_44 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_44);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_44);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase(isolate, from, current.wrapping_sub(len), len, subject, false)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckAtStart => {
                    let current_bc = bytecode::kCheckAtStart;
                    let argument_tuple = apply_Lambda_ref_tuple_df3f_ref_1370::<u8>(
                        &mut RawMatch_Lambda_967::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_45 = argument_tuple;
                    let cp_offset = get_0_i16_u32(&raw mut parts_45);
                    let on_at_start = get_1_i16_u32(&raw mut parts_45);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = code_base.offset(*on_at_start as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotAtStart => {
                    let current_bc = bytecode::kCheckNotAtStart;
                    let argument_tuple = apply_Lambda_ref_tuple_def0_ref_1370::<u8>(
                        &mut RawMatch_Lambda_975::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_46 = argument_tuple;
                    let cp_offset = get_0_i16_u32(&raw mut parts_46);
                    let on_not_at_start = get_1_i16_u32(&raw mut parts_46);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_not_at_start as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSetCurrentPositionFromEnd => {
                    let current_bc = bytecode::kSetCurrentPositionFromEnd;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_6ee99::<u8>(
                        &mut RawMatch_Lambda_983::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_47 = argument_tuple;
                    let by = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_47);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if subject.length().wrapping_sub(current) > *by as i32 {
                        current = subject.length().wrapping_sub(*by as i32);
                        current_char = *subject.op_index(current.wrapping_sub(1) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kCheckPosition => {
                    let current_bc = bytecode::kCheckPosition;
                    let argument_tuple = apply_Lambda_ref_tuple_ad12_ref_1370::<u8>(
                        &mut RawMatch_Lambda_991::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_48 = argument_tuple;
                    let cp_offset = get_0_i16_u32(&raw mut parts_48);
                    let on_failure = get_1_i16_u32(&raw mut parts_48);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    if pos >= subject.length() || pos < 0 {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckSpecialClassRanges => {
                    let current_bc = bytecode::kCheckSpecialClassRanges;
                    let argument_tuple = apply_Lambda_ref_tuple_bf85_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1000::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_49 = argument_tuple;
                    let character_set = get_0_StandardCharacterSet_u32(&raw mut parts_49);
                    let on_no_match = get_1_StandardCharacterSet_u32(&raw mut parts_49);
                    let match_ = CheckSpecialClassRanges_u8(current_char, *character_set);
                    if match_ {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_no_match as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSkipUntilChar => {
                    let argument_tuple = apply_Lambda_ref_tuple_6df8_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1010::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_c3a7 {
                            __base_: __Cr___tuple_impl_5f673 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_50 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let advance_by = get_1_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let character = get_2_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let bounds_check_offset = get_3_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_match = get_4_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_no_match = get_5_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharAnd => {
                    let argument_tuple = apply_Lambda_ref_tuple_1b0e_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1023::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_1b0e {
                            __base_: __Cr___tuple_impl_880d1 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_51 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let advance_by = get_1_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let character = get_2_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let mask = get_3_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let bounds_check_offset = get_4_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_match = get_5_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_no_match = get_6_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == (current_char & *mask) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilBitInTable => {
                    let argument_tuple = apply_Lambda_ref_tuple_c3a7_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1036::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_c3a7 {
                            __base_: __Cr___tuple_impl_5f673 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_52 = argument_tuple;
                    let cp_offset = get_0_i16_i16_f40b(&raw mut parts_52);
                    let advance_by = get_1_i16_i16_b1a5(&raw mut parts_52);
                    let table = get_2_i16_i16_95d0(&raw mut parts_52);
                    let bounds_check_offset = get_3_i16_i16_8b36(&raw mut parts_52);
                    let on_match = get_4_i16_i16_27e0(&raw mut parts_52);
                    let on_no_match = get_5_i16_i16_bbf2(&raw mut parts_52);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilGtOrNotBitInTable => {
                    let argument_tuple = apply_Lambda_ref_tuple_8173_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1049::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_1b0e {
                            __base_: __Cr___tuple_impl_880d1 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_53 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_73f0(&raw mut parts_53);
                    let advance_by = get_1_i16_i16_u16_3fea(&raw mut parts_53);
                    let character = get_2_i16_i16_u16_044b(&raw mut parts_53);
                    let table = get_3_i16_i16_u16_0370(&raw mut parts_53);
                    let bounds_check_offset = get_4_i16_i16_u16_a47b(&raw mut parts_53);
                    let on_match = get_5_i16_i16_u16_55e0(&raw mut parts_53);
                    let on_no_match = get_6_i16_i16_u16_e447(&raw mut parts_53);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if current_char > *character as u32 {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if !CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharOrChar => {
                    let argument_tuple = apply_Lambda_ref_tuple_eecd_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1066::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_1b0e {
                            __base_: __Cr___tuple_impl_880d1 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_54 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let advance_by = get_1_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char1 = get_2_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char2 = get_3_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let bounds_check_offset = get_4_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_match = get_5_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_no_match = get_6_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        // The two if-statements below are split up intentionally, as combining
                        // them seems to result in register allocation behaving quite
                        // differently and slowing down the resulting code.
                        if *char1 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if *char2 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked => {
                    let argument_tuple = apply_Lambda_ref_tuple_a53f_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1086::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 }, _of: std::marker::PhantomData },
                    );
                    let mut parts_55 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u32_ecb3(&raw mut parts_55);
                    let advance_by = get_1_i16_i16_u32_cefa(&raw mut parts_55);
                    let both_chars = get_2_i16_i16_u32_24ae(&raw mut parts_55);
                    let both_mask = get_3_i16_i16_u32_0fcb(&raw mut parts_55);
                    let max_offset = get_4_i16_i16_u32_90e8(&raw mut parts_55);
                    let chars1 = get_5_i16_i16_u32_4b70(&raw mut parts_55);
                    let mask1 = get_6_i16_i16_u32_f77b(&raw mut parts_55);
                    let chars2 = get_7_i16_i16_u32_c52c(&raw mut parts_55);
                    let mask2 = get_8_i16_i16_u32_c161(&raw mut parts_55);
                    let on_match1 = get_9_i16_i16_u32_96a6(&raw mut parts_55);
                    let on_match2 = get_10_i16_i16_u32_f83d(&raw mut parts_55);
                    let on_failure = get_11_i16_i16_u32_444b(&raw mut parts_55);
                    // We should only get here in 1-byte mode.
                    while IndexIsInBounds(current.wrapping_add(*max_offset), subject.length()) {
                        let mut pos = current.wrapping_add(*cp_offset as i32);
                        current_char = Load4Characters(subject, pos);
                        if *both_chars == (current_char & *both_mask) {
                            if *chars1 == (current_char & *mask1) {
                                next_pc = code_base.offset(*on_match1 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            if *chars2 == (current_char & *mask2) {
                                next_pc = code_base.offset(*on_match2 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_failure as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked3 => {
                    let argument_tuple = apply_Lambda_ref_tuple_8601_ref_1370::<u8>(
                        &mut RawMatch_Lambda_1111::<u8> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 }, _of: std::marker::PhantomData },
                    );
                    let mut parts_56 = argument_tuple;
                    let bc0_cp_offset = get_0_i16_i16_8377(&raw mut parts_56);
                    let bc0_advance_by = get_1_i16_i16_9658(&raw mut parts_56);
                    let bc0_table = get_2_i16_i16_69b3(&raw mut parts_56);
                    let bc1_bounds_check_offset = get_3_i16_i16_ee6d(&raw mut parts_56);
                    let bc1_on_failure = get_4_i16_i16_48e5(&raw mut parts_56);
                    let bc1_cp_offset = get_5_i16_i16_1dc3(&raw mut parts_56);
                    let bc2_characters = get_6_i16_i16_657a(&raw mut parts_56);
                    let bc2_mask = get_7_i16_i16_0e5b(&raw mut parts_56);
                    let bc3_by = get_8_i16_i16_fc34(&raw mut parts_56);
                    let bc4_bounds_check_offset = get_9_i16_i16_3479(&raw mut parts_56);
                    let bc4_cp_offset = get_10_i16_i16_f85f(&raw mut parts_56);
                    let bc5_characters = get_11_i16_i16_7ab4(&raw mut parts_56);
                    let bc5_mask = get_12_i16_i16_2ddb(&raw mut parts_56);
                    let bc5_on_equal = get_13_i16_i16_d389(&raw mut parts_56);
                    let bc6_characters = get_14_i16_i16_4040(&raw mut parts_56);
                    let bc6_mask = get_15_i16_i16_0c57(&raw mut parts_56);
                    let bc6_on_equal = get_16_i16_i16_ae8f(&raw mut parts_56);
                    let bc7_characters = get_17_i16_i16_476f(&raw mut parts_56);
                    let bc7_mask = get_18_i16_i16_df20(&raw mut parts_56);
                    let fallthrough_jump_target = get_19_i16_i16_a535(&raw mut parts_56);
                    // We should only get here in 1-byte mode.
                    loop {
                        // bc0: kSkipUntilBitInTable
                        // on_match and on_no_match are constrained to jump to bc1.
                        while IndexIsInBounds(current.wrapping_add(*bc0_cp_offset as i32), subject.length()) {
                            current_char =
                                *subject.op_index(current.wrapping_add(*bc0_cp_offset as i32) as usize) as u32;
                            if CheckBitInTable(current_char, *bc0_table) {
                                break;
                            }
                            current = current.wrapping_add(*bc0_advance_by as i32);
                        }
                        // bc1: kLoad4CurrentChars
                        if !IndexIsInBounds(current.wrapping_add(*bc1_bounds_check_offset), subject.length()) {
                            next_pc = code_base.offset(*bc1_on_failure as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        // Load 4 characters
                        let mut pos = current.wrapping_add(*bc1_cp_offset as i32);
                        current_char = Load4Characters(subject, pos);
                        // bc2: AndCheck4Chars
                        // on_equal is constrained to jump to bc4.
                        if *bc2_characters == (current_char & *bc2_mask) {
                            // bc4: Load4CurrentChars
                            // on_failure is constrained to jump to bc3 (AdvanceCpAndGoto).
                            if !IndexIsInBounds(current.wrapping_add(*bc4_bounds_check_offset), subject.length()) {
                                // bc3: AdvanceCpAndGoto
                                // on_goto is constrained to jump back to bc0.
                                current = current.wrapping_add(*bc3_by as i32);
                                continue;
                            }
                            // TODO(jgruber): Usually we can reuse some of the bytes loaded above.
                            pos = current.wrapping_add(*bc4_cp_offset as i32);
                            current_char = Load4Characters(subject, pos);
                            // bc5: AndCheck4Chars
                            if *bc5_characters == (current_char & *bc5_mask) {
                                next_pc = code_base.offset(*bc5_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc6: AndCheck4Chars
                            if *bc6_characters == (current_char & *bc6_mask) {
                                next_pc = code_base.offset(*bc6_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc7: AndCheckNot4Chars
                            // on_not_equal is constrained to jump to bc3.
                            if *bc7_characters == (current_char & *bc7_mask) {
                                next_pc = code_base.offset(*fallthrough_jump_target as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        // bc3: AdvanceCpAndGoto
                        // on_goto is constrained to jump back to bc0.
                        current = current.wrapping_add(*bc3_by as i32);
                    }
                }
                // Lint gets confused a lot if we just use !V8_USE_COMPUTED_GOTO or ifndef
                // V8_USE_COMPUTED_GOTO here.
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        // Label we jump to in DISPATCH(). There must be no instructions between the
        // end of the switch, this label and the end of the loop.
    }
}

pub unsafe fn RawMatch_u16(
    isolate: *mut Isolate,
    code_array: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
    subject_string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    mut subject: base_Vector_d161b<u16>,
    output_registers: *mut i32,
    output_register_count: i32,
    total_register_count: i32,
    mut current: i32,
    mut current_char: u32,
    call_origin: RegExp_CallOrigin,
    backtrack_limit: u32,
) -> IrregexpInterpreter_Result_ {
    let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut pc = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
        (*code_array).op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
    ) as *const u8;
    let mut code_base = pc;
    rt::local!(registers, InterpreterRegisters);
    InterpreterRegisters::ctor(registers, total_register_count, output_registers, output_register_count);
    let _registers = rt::guard(registers);
    rt::local!(backtrack_stack, BacktrackStack);
    BacktrackStack::ctor(backtrack_stack);
    let _backtrack_stack = rt::guard(backtrack_stack);
    let mut backtrack_count: u32 = 0;
    loop {
        let mut next_pc = pc;
        'switch_dispatch_continuation: {
            match Bytecodes::FromPtr(pc as *const rt::c_void) {
                bytecode::kBreak => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                bytecode::kPushCurrentPosition => {
                    let current_bc = bytecode::kPushCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, current) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushBacktrack => {
                    let current_bc = bytecode::kPushBacktrack;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_7cc2f::<u16>(
                        &mut RawMatch_Lambda_585::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts = argument_tuple;
                    let label = __Cr_get_T_1102_891b9::<u32>(&raw mut parts);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if !BacktrackStack::push(backtrack_stack, *label as i32) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kPushRegister => {
                    let current_bc = bytecode::kPushRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_fdaf_ref_1370::<u16>(
                        &mut RawMatch_Lambda_592::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_2 = argument_tuple;
                    let register_index = get_0_u16_StackCheckFlag(&raw mut parts_2);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    // Unused in interpreter.
                    if !BacktrackStack::push(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize),
                    ) {
                        return MaybeThrowStackOverflow(isolate, call_origin);
                    }
                    pc = next_pc;
                }
                bytecode::kSetRegister => {
                    let current_bc = bytecode::kSetRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_49dd_ref_1370::<u16>(
                        &mut RawMatch_Lambda_600::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_3 = argument_tuple;
                    let register_index = get_0_u16_i32(&raw mut parts_3);
                    let value = get_1_u16_i32(&raw mut parts_3);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) = *value;
                    pc = next_pc;
                }
                bytecode::kClearRegisters => {
                    let current_bc = bytecode::kClearRegisters;
                    let argument_tuple = apply_Lambda_ref_tuple_fb5d_ref_1370::<u16>(
                        &mut RawMatch_Lambda_605::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_4 = argument_tuple;
                    let from_register = get_0_u16_u16(&raw mut parts_4);
                    let to_register = get_1_u16_u16(&raw mut parts_4);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let _cmp = CmpLEImpl(*from_register, *to_register);
                    rt::check!(_cmp, V8_Fatal, c"from_register <= to_register");
                    let mut i = *from_register;
                    while i <= *to_register {
                        *InterpreterRegisters::op_index(registers, i as usize) = InterpreterRegisters::kNoMatchValue;
                        i = i.wrapping_add(1);
                    }
                    pc = next_pc;
                }
                bytecode::kAdvanceRegister => {
                    let current_bc = bytecode::kAdvanceRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_8562_ref_1370::<u16>(
                        &mut RawMatch_Lambda_613::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_5 = argument_tuple;
                    let register_index = get_0_u16_i16(&raw mut parts_5);
                    let by = get_1_u16_i16(&raw mut parts_5);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let p_1 = InterpreterRegisters::op_index(registers, *register_index as usize);
                    *p_1 = (*p_1).wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kWriteCurrentPositionToRegister => {
                    let current_bc = bytecode::kWriteCurrentPositionToRegister;
                    let argument_tuple = apply_Lambda_ref_tuple_ee9b_ref_1370::<u16>(
                        &mut RawMatch_Lambda_618::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_6 = argument_tuple;
                    let register_index = get_0_u16_i16(&raw mut parts_6);
                    let cp_offset = get_1_u16_i16(&raw mut parts_6);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        current.wrapping_add(*cp_offset as i32);
                    pc = next_pc;
                }
                bytecode::kReadCurrentPositionFromRegister => {
                    let current_bc = bytecode::kReadCurrentPositionFromRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_ae8bb::<u16>(
                        &mut RawMatch_Lambda_623::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_7 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_7);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = *InterpreterRegisters::op_index(registers, *register_index as usize);
                    pc = next_pc;
                }
                bytecode::kWriteStackPointerToRegister => {
                    let current_bc = bytecode::kWriteStackPointerToRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_44a49::<u16>(
                        &mut RawMatch_Lambda_628::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_8 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_8);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::sp(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kReadStackPointerFromRegister => {
                    let current_bc = bytecode::kReadStackPointerFromRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_71a39::<u16>(
                        &mut RawMatch_Lambda_633::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_9 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_9);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    BacktrackStack::set_sp(
                        backtrack_stack,
                        *InterpreterRegisters::op_index(registers, *register_index as usize) as u32,
                    );
                    pc = next_pc;
                }
                bytecode::kPopCurrentPosition => {
                    let current_bc = bytecode::kPopCurrentPosition;
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kBacktrack => {
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_08943::<u16>(
                        &mut RawMatch_Lambda_643::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_10 = argument_tuple;
                    let return_code = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_10);
                    backtrack_count = backtrack_count.wrapping_add(1);
                    if backtrack_count == backtrack_limit {
                        return *return_code as IrregexpInterpreter_Result_;
                    }
                    let result = HandleInterrupts_u16(
                        isolate,
                        call_origin,
                        code_array,
                        subject_string,
                        &raw mut code_base,
                        &raw mut subject,
                        &raw mut pc,
                    );
                    if result != IrregexpInterpreter::SUCCESS {
                        return result;
                    }
                    next_pc = code_base.offset(BacktrackStack::pop(backtrack_stack) as isize);
                    pc = next_pc;
                }
                bytecode::kPopRegister => {
                    let current_bc = bytecode::kPopRegister;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_80a29::<u16>(
                        &mut RawMatch_Lambda_657::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_11 = argument_tuple;
                    let register_index = __Cr_get_T_1102_891b9::<u16>(&raw mut parts_11);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    *InterpreterRegisters::op_index(registers, *register_index as usize) =
                        BacktrackStack::pop(backtrack_stack);
                    pc = next_pc;
                }
                bytecode::kFail => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    return IrregexpInterpreter::FAILURE;
                }
                bytecode::kSucceed => {
                    Histogram::AddSample(
                        Counters::regexp_backtracks(Isolate::counters(isolate)),
                        backtrack_count as i32,
                    );
                    InterpreterRegisters::CopyToOutputRegisters(registers);
                    return IrregexpInterpreter::SUCCESS;
                }
                bytecode::kAdvanceCurrentPosition => {
                    let current_bc = bytecode::kAdvanceCurrentPosition;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_395eb::<u16>(
                        &mut RawMatch_Lambda_673::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_12 = argument_tuple;
                    let by = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_12);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kGoTo => {
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_2a895::<u16>(
                        &mut RawMatch_Lambda_678::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_13 = argument_tuple;
                    let label = __Cr_get_T_1102_891b9::<u32>(&raw mut parts_13);
                    next_pc = code_base.offset(*label as isize);
                    pc = next_pc;
                }
                bytecode::kAdvanceCpAndGoto => {
                    let argument_tuple = apply_Lambda_ref_tuple_e09b_ref_1370::<u16>(
                        &mut RawMatch_Lambda_682::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_14 = argument_tuple;
                    let by = get_0_i16_u32(&raw mut parts_14);
                    let on_goto = get_1_i16_u32(&raw mut parts_14);
                    next_pc = code_base.offset(*on_goto as isize);
                    current = current.wrapping_add(*by as i32);
                    pc = next_pc;
                }
                bytecode::kCheckFixedLengthLoop => {
                    let current_bc = bytecode::kCheckFixedLengthLoop;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_a9ffb::<u16>(
                        &mut RawMatch_Lambda_687::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_15 = argument_tuple;
                    let on_tos_equals_current_position = __Cr_get_T_1102_891b9::<u32>(&raw mut parts_15);
                    if current == BacktrackStack::peek(backtrack_stack) {
                        next_pc = code_base.offset(*on_tos_equals_current_position as isize);
                        BacktrackStack::pop(backtrack_stack);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacter => {
                    let current_bc = bytecode::kLoadCurrentCharacter;
                    let argument_tuple = apply_Lambda_ref_tuple_efd7_ref_1370::<u16>(
                        &mut RawMatch_Lambda_696::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_16 = argument_tuple;
                    let cp_offset = get_0_i16_i32_u32(&raw mut parts_16);
                    let bounds_check_offset = get_1_i16_i32_u32(&raw mut parts_16);
                    let on_failure = get_2_i16_i32_u32(&raw mut parts_16);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kLoadCurrentCharacterUnchecked => {
                    let current_bc = bytecode::kLoadCurrentCharacterUnchecked;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_dd351::<u16>(
                        &mut RawMatch_Lambda_705::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_17 = argument_tuple;
                    let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_17);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    current_char = *subject.op_index(pos as usize) as u32;
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentChars => {
                    let current_bc = bytecode::kLoad2CurrentChars;
                    let argument_tuple = apply_Lambda_ref_tuple_d4ed_ref_1370::<u16>(
                        &mut RawMatch_Lambda_711::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_18 = argument_tuple;
                    let cp_offset = get_0_i16_i32_u32(&raw mut parts_18);
                    let bounds_check_offset = get_1_i16_i32_u32(&raw mut parts_18);
                    let on_failure = get_2_i16_i32_u32(&raw mut parts_18);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load2Characters_u16(subject, current.wrapping_add(*cp_offset as i32));
                    }
                    pc = next_pc;
                }
                bytecode::kLoad2CurrentCharsUnchecked => {
                    let current_bc = bytecode::kLoad2CurrentCharsUnchecked;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_9cea5::<u16>(
                        &mut RawMatch_Lambda_720::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_19 = argument_tuple;
                    let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_19);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    current_char = Load2Characters_u16(subject, pos);
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentChars => {
                    let current_bc = bytecode::kLoad4CurrentChars;
                    let argument_tuple = apply_Lambda_ref_tuple_ee69_ref_1370::<u16>(
                        &mut RawMatch_Lambda_726::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_20 = argument_tuple;
                    let cp_offset = get_0_i16_i32_u32(&raw mut parts_20);
                    let bounds_check_offset = get_1_i16_i32_u32(&raw mut parts_20);
                    let on_failure = get_2_i16_i32_u32(&raw mut parts_20);
                    if !IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                        current_char = Load4Characters_Vector_const_u16_ref(
                            &raw const subject,
                            current.wrapping_add(*cp_offset as i32),
                        );
                    }
                    pc = next_pc;
                }
                bytecode::kLoad4CurrentCharsUnchecked => {
                    let current_bc = bytecode::kLoad4CurrentCharsUnchecked;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_1cd0b::<u16>(
                        &mut RawMatch_Lambda_736::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_21 = argument_tuple;
                    let cp_offset = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_21);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                    pc = next_pc;
                }
                bytecode::kCheck4Chars => {
                    let current_bc = bytecode::kCheck4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_eb78_ref_1370::<u16>(
                        &mut RawMatch_Lambda_743::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_22 = argument_tuple;
                    let characters = get_0_u32_u32(&raw mut parts_22);
                    let on_equal = get_1_u32_u32(&raw mut parts_22);
                    if *characters == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacter => {
                    let current_bc = bytecode::kCheckCharacter;
                    let argument_tuple = apply_Lambda_ref_tuple_27af_ref_1370::<u16>(
                        &mut RawMatch_Lambda_751::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_23 = argument_tuple;
                    let character = get_0_u16_u32(&raw mut parts_23);
                    let on_equal = get_1_u16_u32(&raw mut parts_23);
                    if *character as u32 == current_char {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNot4Chars => {
                    let current_bc = bytecode::kCheckNot4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_06aa_ref_1370::<u16>(
                        &mut RawMatch_Lambda_759::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_24 = argument_tuple;
                    let characters = get_0_u32_u32(&raw mut parts_24);
                    let on_not_equal = get_1_u32_u32(&raw mut parts_24);
                    if *characters != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacter => {
                    let current_bc = bytecode::kCheckNotCharacter;
                    let argument_tuple = apply_Lambda_ref_tuple_d7c3_ref_1370::<u16>(
                        &mut RawMatch_Lambda_767::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_25 = argument_tuple;
                    let character = get_0_u16_u32(&raw mut parts_25);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_25);
                    if *character as u32 != current_char {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheck4Chars => {
                    let current_bc = bytecode::kAndCheck4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_ab11_ref_1370::<u16>(
                        &mut RawMatch_Lambda_775::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_26 = argument_tuple;
                    let characters = get_0_u32_u32_u32_1102(&raw mut parts_26);
                    let mask = get_1_u32_u32_u32_1102(&raw mut parts_26);
                    let on_equal = get_2_u32_u32_u32_1102(&raw mut parts_26);
                    if *characters == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterAfterAnd => {
                    let current_bc = bytecode::kCheckCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_ref_tuple_65e8_ref_1370::<u16>(
                        &mut RawMatch_Lambda_783::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_27 = argument_tuple;
                    let character = get_0_u16_u32_u32(&raw mut parts_27);
                    let mask = get_1_u16_u32_u32(&raw mut parts_27);
                    let on_equal = get_2_u16_u32_u32(&raw mut parts_27);
                    if *character as u32 == (current_char & *mask) {
                        next_pc = code_base.offset(*on_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kAndCheckNot4Chars => {
                    let current_bc = bytecode::kAndCheckNot4Chars;
                    let argument_tuple = apply_Lambda_ref_tuple_30e5_ref_1370::<u16>(
                        &mut RawMatch_Lambda_791::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_28 = argument_tuple;
                    let characters = get_0_u32_u32_u32_1102(&raw mut parts_28);
                    let mask = get_1_u32_u32_u32_1102(&raw mut parts_28);
                    let on_not_equal = get_2_u32_u32_u32_1102(&raw mut parts_28);
                    if *characters != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterAnd => {
                    let current_bc = bytecode::kCheckNotCharacterAfterAnd;
                    let argument_tuple = apply_Lambda_ref_tuple_f16a_ref_1370::<u16>(
                        &mut RawMatch_Lambda_799::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_29 = argument_tuple;
                    let character = get_0_u16_u32_u32(&raw mut parts_29);
                    let mask = get_1_u16_u32_u32(&raw mut parts_29);
                    let on_not_equal = get_2_u16_u32_u32(&raw mut parts_29);
                    if *character as u32 != (current_char & *mask) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotCharacterAfterMinusAnd => {
                    let current_bc = bytecode::kCheckNotCharacterAfterMinusAnd;
                    let argument_tuple = apply_Lambda_ref_tuple_b53e_ref_1370::<u16>(
                        &mut RawMatch_Lambda_807::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 }, _of: std::marker::PhantomData },
                    );
                    let mut parts_30 = argument_tuple;
                    let character = get_0_u16_u16_u16_u32(&raw mut parts_30);
                    let minus = get_1_u16_u16_u16_u32(&raw mut parts_30);
                    let mask = get_2_u16_u16_u16_u32(&raw mut parts_30);
                    let on_not_equal = get_3_u16_u16_u16_u32(&raw mut parts_30);
                    if *character as u32 != (current_char.wrapping_sub(*minus as u32) & *mask as u32) {
                        next_pc = code_base.offset(*on_not_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterInRange => {
                    let current_bc = bytecode::kCheckCharacterInRange;
                    let argument_tuple = apply_Lambda_ref_tuple_8474_ref_1370::<u16>(
                        &mut RawMatch_Lambda_816::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_31 = argument_tuple;
                    let from = get_0_u16_u16_u32(&raw mut parts_31);
                    let to = get_1_u16_u16_u32(&raw mut parts_31);
                    let on_in_range = get_2_u16_u16_u32(&raw mut parts_31);
                    if *from as u32 <= current_char && current_char <= *to as u32 {
                        next_pc = code_base.offset(*on_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterNotInRange => {
                    let current_bc = bytecode::kCheckCharacterNotInRange;
                    let argument_tuple = apply_Lambda_ref_tuple_dcce_ref_1370::<u16>(
                        &mut RawMatch_Lambda_824::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_32 = argument_tuple;
                    let from = get_0_u16_u16_u32(&raw mut parts_32);
                    let to = get_1_u16_u16_u32(&raw mut parts_32);
                    let on_not_in_range = get_2_u16_u16_u32(&raw mut parts_32);
                    if *from as u32 > current_char || current_char > *to as u32 {
                        next_pc = code_base.offset(*on_not_in_range as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckBitInTable => {
                    let current_bc = bytecode::kCheckBitInTable;
                    let argument_tuple = apply_Lambda_ref_tuple_be60_ref_1370::<u16>(
                        &mut RawMatch_Lambda_832::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_33 = argument_tuple;
                    let on_bit_set = get_0_u32_const_u8_ptr(&raw mut parts_33);
                    let table = get_1_u32_const_u8_ptr(&raw mut parts_33);
                    if CheckBitInTable(current_char, *table) {
                        next_pc = code_base.offset(*on_bit_set as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterLT => {
                    let current_bc = bytecode::kCheckCharacterLT;
                    let argument_tuple = apply_Lambda_ref_tuple_6eba_ref_1370::<u16>(
                        &mut RawMatch_Lambda_840::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_34 = argument_tuple;
                    let limit = get_0_u16_u32(&raw mut parts_34);
                    let on_less = get_1_u16_u32(&raw mut parts_34);
                    if current_char < *limit as u32 {
                        next_pc = code_base.offset(*on_less as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckCharacterGT => {
                    let current_bc = bytecode::kCheckCharacterGT;
                    let argument_tuple = apply_Lambda_ref_tuple_a801_ref_1370::<u16>(
                        &mut RawMatch_Lambda_848::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_35 = argument_tuple;
                    let limit = get_0_u16_u32(&raw mut parts_35);
                    let on_greater = get_1_u16_u32(&raw mut parts_35);
                    if current_char > *limit as u32 {
                        next_pc = code_base.offset(*on_greater as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterLT => {
                    let current_bc = bytecode::kIfRegisterLT;
                    let argument_tuple = apply_Lambda_ref_tuple_a6ac_ref_1370::<u16>(
                        &mut RawMatch_Lambda_856::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_36 = argument_tuple;
                    let register_index = get_0_u16_i32_u32(&raw mut parts_36);
                    let comparand = get_1_u16_i32_u32(&raw mut parts_36);
                    let on_less_than = get_2_u16_i32_u32(&raw mut parts_36);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) < *comparand {
                        next_pc = code_base.offset(*on_less_than as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterGE => {
                    let current_bc = bytecode::kIfRegisterGE;
                    let argument_tuple = apply_Lambda_ref_tuple_0b2f_ref_1370::<u16>(
                        &mut RawMatch_Lambda_864::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_ab11 {
                            __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_37 = argument_tuple;
                    let register_index = get_0_u16_i32_u32(&raw mut parts_37);
                    let comparand = get_1_u16_i32_u32(&raw mut parts_37);
                    let on_greater_or_equal = get_2_u16_i32_u32(&raw mut parts_37);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) >= *comparand {
                        next_pc = code_base.offset(*on_greater_or_equal as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kIfRegisterEqPos => {
                    let current_bc = bytecode::kIfRegisterEqPos;
                    let argument_tuple = apply_Lambda_ref_tuple_f406_ref_1370::<u16>(
                        &mut RawMatch_Lambda_872::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_38 = argument_tuple;
                    let register_index = get_0_u16_u32(&raw mut parts_38);
                    let on_eq = get_1_u16_u32(&raw mut parts_38);
                    if *InterpreterRegisters::op_index(registers, *register_index as usize) == current {
                        next_pc = code_base.offset(*on_eq as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRef => {
                    let current_bc = bytecode::kCheckNotBackRef;
                    let argument_tuple = apply_Lambda_ref_tuple_d13f_ref_1370::<u16>(
                        &mut RawMatch_Lambda_880::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_39 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_39);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_39);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !CompareCharsEqual_u16_u16(
                                subject.op_index(from as usize),
                                subject.op_index(current as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefBackward => {
                    let current_bc = bytecode::kCheckNotBackRefBackward;
                    let argument_tuple = apply_Lambda_ref_tuple_24c6_ref_1370::<u16>(
                        &mut RawMatch_Lambda_894::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_40 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_40);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_40);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !CompareCharsEqual_u16_u16(
                                subject.op_index(from as usize),
                                subject.op_index(current.wrapping_sub(len) as usize),
                                len as usize,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicode => {
                    let current_bc = bytecode::kCheckNotBackRefNoCaseUnicode;
                    let argument_tuple = apply_Lambda_ref_tuple_1cf7_ref_1370::<u16>(
                        &mut RawMatch_Lambda_908::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_41 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_41);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_41);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase_Vector_const_u16(isolate, from, current, len, subject, true)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCase => {
                    let current_bc = bytecode::kCheckNotBackRefNoCase;
                    let argument_tuple = apply_Lambda_ref_tuple_63be_ref_1370::<u16>(
                        &mut RawMatch_Lambda_922::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_42 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_42);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_42);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_add(len) > subject.length()
                            || !BackRefMatchesNoCase_Vector_const_u16(isolate, from, current, len, subject, false)
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                    let current_bc = bytecode::kCheckNotBackRefNoCaseUnicodeBackward;
                    let argument_tuple = apply_Lambda_ref_tuple_396f_ref_1370::<u16>(
                        &mut RawMatch_Lambda_937::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_43 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_43);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_43);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase_Vector_const_u16(
                                isolate,
                                from,
                                current.wrapping_sub(len),
                                len,
                                subject,
                                true,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckNotBackRefNoCaseBackward => {
                    let current_bc = bytecode::kCheckNotBackRefNoCaseBackward;
                    let argument_tuple = apply_Lambda_ref_tuple_5491_ref_1370::<u16>(
                        &mut RawMatch_Lambda_952::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_44 = argument_tuple;
                    let start_reg = get_0_u16_u32(&raw mut parts_44);
                    let on_not_equal = get_1_u16_u32(&raw mut parts_44);
                    let from = *InterpreterRegisters::op_index(registers, *start_reg as usize);
                    let len =
                        (*InterpreterRegisters::op_index(registers, (*start_reg as i32).wrapping_add(1) as usize))
                            .wrapping_sub(from);
                    if from >= 0 && len > 0 {
                        if current.wrapping_sub(len) < 0
                            || !BackRefMatchesNoCase_Vector_const_u16(
                                isolate,
                                from,
                                current.wrapping_sub(len),
                                len,
                                subject,
                                false,
                            )
                        {
                            next_pc = code_base.offset(*on_not_equal as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_sub(len);
                    }
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    pc = next_pc;
                }
                bytecode::kCheckAtStart => {
                    let current_bc = bytecode::kCheckAtStart;
                    let argument_tuple = apply_Lambda_ref_tuple_df3f_ref_1370::<u16>(
                        &mut RawMatch_Lambda_967::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_45 = argument_tuple;
                    let cp_offset = get_0_i16_u32(&raw mut parts_45);
                    let on_at_start = get_1_i16_u32(&raw mut parts_45);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = code_base.offset(*on_at_start as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckNotAtStart => {
                    let current_bc = bytecode::kCheckNotAtStart;
                    let argument_tuple = apply_Lambda_ref_tuple_def0_ref_1370::<u16>(
                        &mut RawMatch_Lambda_975::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_46 = argument_tuple;
                    let cp_offset = get_0_i16_u32(&raw mut parts_46);
                    let on_not_at_start = get_1_i16_u32(&raw mut parts_46);
                    if current.wrapping_add(*cp_offset as i32) == 0 {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_not_at_start as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSetCurrentPositionFromEnd => {
                    let current_bc = bytecode::kSetCurrentPositionFromEnd;
                    let argument_tuple = __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_6ee99::<u16>(
                        &mut RawMatch_Lambda_983::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } },
                    );
                    let mut parts_47 = argument_tuple;
                    let by = __Cr_get_T_1102_891b9::<i16>(&raw mut parts_47);
                    next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    if subject.length().wrapping_sub(current) > *by as i32 {
                        current = subject.length().wrapping_sub(*by as i32);
                        current_char = *subject.op_index(current.wrapping_sub(1) as usize) as u32;
                    }
                    pc = next_pc;
                }
                bytecode::kCheckPosition => {
                    let current_bc = bytecode::kCheckPosition;
                    let argument_tuple = apply_Lambda_ref_tuple_ad12_ref_1370::<u16>(
                        &mut RawMatch_Lambda_991::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_48 = argument_tuple;
                    let cp_offset = get_0_i16_u32(&raw mut parts_48);
                    let on_failure = get_1_i16_u32(&raw mut parts_48);
                    let mut pos = current.wrapping_add(*cp_offset as i32);
                    if pos >= subject.length() || pos < 0 {
                        next_pc = code_base.offset(*on_failure as isize);
                    } else {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kCheckSpecialClassRanges => {
                    let current_bc = bytecode::kCheckSpecialClassRanges;
                    let argument_tuple = apply_Lambda_ref_tuple_bf85_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1000::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_e09b {
                            __base_: __Cr___tuple_impl_a259d { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_49 = argument_tuple;
                    let character_set = get_0_StandardCharacterSet_u32(&raw mut parts_49);
                    let on_no_match = get_1_StandardCharacterSet_u32(&raw mut parts_49);
                    let match_ = CheckSpecialClassRanges_u16(current_char, *character_set);
                    if match_ {
                        next_pc = pc.offset(Bytecodes::Size_Bytecode(current_bc) as isize);
                    } else {
                        next_pc = code_base.offset(*on_no_match as isize);
                    }
                    pc = next_pc;
                }
                bytecode::kSkipUntilChar => {
                    let argument_tuple = apply_Lambda_ref_tuple_6df8_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1010::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_c3a7 {
                            __base_: __Cr___tuple_impl_5f673 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_50 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let advance_by = get_1_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let character = get_2_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let bounds_check_offset = get_3_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_match = get_4_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    let on_no_match = get_5_i16_i16_u16_i32_u32_u32(&raw mut parts_50);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharAnd => {
                    let argument_tuple = apply_Lambda_ref_tuple_1b0e_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1023::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_1b0e {
                            __base_: __Cr___tuple_impl_880d1 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_51 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let advance_by = get_1_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let character = get_2_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let mask = get_3_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let bounds_check_offset = get_4_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_match = get_5_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    let on_no_match = get_6_i16_i16_u16_u32_i32_u32_u32(&raw mut parts_51);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if *character as u32 == (current_char & *mask) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilBitInTable => {
                    let argument_tuple = apply_Lambda_ref_tuple_c3a7_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1036::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_c3a7 {
                            __base_: __Cr___tuple_impl_5f673 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_52 = argument_tuple;
                    let cp_offset = get_0_i16_i16_f40b(&raw mut parts_52);
                    let advance_by = get_1_i16_i16_b1a5(&raw mut parts_52);
                    let table = get_2_i16_i16_95d0(&raw mut parts_52);
                    let bounds_check_offset = get_3_i16_i16_8b36(&raw mut parts_52);
                    let on_match = get_4_i16_i16_27e0(&raw mut parts_52);
                    let on_no_match = get_5_i16_i16_bbf2(&raw mut parts_52);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilGtOrNotBitInTable => {
                    let argument_tuple = apply_Lambda_ref_tuple_8173_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1049::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_1b0e {
                            __base_: __Cr___tuple_impl_880d1 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_53 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_73f0(&raw mut parts_53);
                    let advance_by = get_1_i16_i16_u16_3fea(&raw mut parts_53);
                    let character = get_2_i16_i16_u16_044b(&raw mut parts_53);
                    let table = get_3_i16_i16_u16_0370(&raw mut parts_53);
                    let bounds_check_offset = get_4_i16_i16_u16_a47b(&raw mut parts_53);
                    let on_match = get_5_i16_i16_u16_55e0(&raw mut parts_53);
                    let on_no_match = get_6_i16_i16_u16_e447(&raw mut parts_53);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        if current_char > *character as u32 {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if !CheckBitInTable(current_char, *table) {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilCharOrChar => {
                    let argument_tuple = apply_Lambda_ref_tuple_eecd_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1066::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_1b0e {
                            __base_: __Cr___tuple_impl_880d1 { _empty: 0 },
                            _of: std::marker::PhantomData,
                        },
                    );
                    let mut parts_54 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let advance_by = get_1_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char1 = get_2_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let char2 = get_3_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let bounds_check_offset = get_4_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_match = get_5_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    let on_no_match = get_6_i16_i16_u16_u16_i32_u32_u32(&raw mut parts_54);
                    while IndexIsInBounds(current.wrapping_add(*bounds_check_offset), subject.length()) {
                        current_char = *subject.op_index(current.wrapping_add(*cp_offset as i32) as usize) as u32;
                        // The two if-statements below are split up intentionally, as combining
                        // them seems to result in register allocation behaving quite
                        // differently and slowing down the resulting code.
                        if *char1 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        if *char2 as u32 == current_char {
                            next_pc = code_base.offset(*on_match as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_no_match as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked => {
                    let argument_tuple = apply_Lambda_ref_tuple_a53f_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1086::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 }, _of: std::marker::PhantomData },
                    );
                    let mut parts_55 = argument_tuple;
                    let cp_offset = get_0_i16_i16_u32_ecb3(&raw mut parts_55);
                    let advance_by = get_1_i16_i16_u32_cefa(&raw mut parts_55);
                    let both_chars = get_2_i16_i16_u32_24ae(&raw mut parts_55);
                    let both_mask = get_3_i16_i16_u32_0fcb(&raw mut parts_55);
                    let max_offset = get_4_i16_i16_u32_90e8(&raw mut parts_55);
                    let chars1 = get_5_i16_i16_u32_4b70(&raw mut parts_55);
                    let mask1 = get_6_i16_i16_u32_f77b(&raw mut parts_55);
                    let chars2 = get_7_i16_i16_u32_c52c(&raw mut parts_55);
                    let mask2 = get_8_i16_i16_u32_c161(&raw mut parts_55);
                    let on_match1 = get_9_i16_i16_u32_96a6(&raw mut parts_55);
                    let on_match2 = get_10_i16_i16_u32_f83d(&raw mut parts_55);
                    let on_failure = get_11_i16_i16_u32_444b(&raw mut parts_55);
                    // We should only get here in 1-byte mode.
                    while IndexIsInBounds(current.wrapping_add(*max_offset), subject.length()) {
                        let mut pos = current.wrapping_add(*cp_offset as i32);
                        current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                        if *both_chars == (current_char & *both_mask) {
                            if *chars1 == (current_char & *mask1) {
                                next_pc = code_base.offset(*on_match1 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            if *chars2 == (current_char & *mask2) {
                                next_pc = code_base.offset(*on_match2 as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        current = current.wrapping_add(*advance_by as i32);
                    }
                    next_pc = code_base.offset(*on_failure as isize);
                    pc = next_pc;
                }
                bytecode::kSkipUntilOneOfMasked3 => {
                    let argument_tuple = apply_Lambda_ref_tuple_8601_ref_1370::<u16>(
                        &mut RawMatch_Lambda_1111::<u16> {
                            pc: &raw mut pc,
                            no_gc: &raw mut no_gc,
                            _of: std::marker::PhantomData,
                        },
                        &mut tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 }, _of: std::marker::PhantomData },
                    );
                    let mut parts_56 = argument_tuple;
                    let bc0_cp_offset = get_0_i16_i16_8377(&raw mut parts_56);
                    let bc0_advance_by = get_1_i16_i16_9658(&raw mut parts_56);
                    let bc0_table = get_2_i16_i16_69b3(&raw mut parts_56);
                    let bc1_bounds_check_offset = get_3_i16_i16_ee6d(&raw mut parts_56);
                    let bc1_on_failure = get_4_i16_i16_48e5(&raw mut parts_56);
                    let bc1_cp_offset = get_5_i16_i16_1dc3(&raw mut parts_56);
                    let bc2_characters = get_6_i16_i16_657a(&raw mut parts_56);
                    let bc2_mask = get_7_i16_i16_0e5b(&raw mut parts_56);
                    let bc3_by = get_8_i16_i16_fc34(&raw mut parts_56);
                    let bc4_bounds_check_offset = get_9_i16_i16_3479(&raw mut parts_56);
                    let bc4_cp_offset = get_10_i16_i16_f85f(&raw mut parts_56);
                    let bc5_characters = get_11_i16_i16_7ab4(&raw mut parts_56);
                    let bc5_mask = get_12_i16_i16_2ddb(&raw mut parts_56);
                    let bc5_on_equal = get_13_i16_i16_d389(&raw mut parts_56);
                    let bc6_characters = get_14_i16_i16_4040(&raw mut parts_56);
                    let bc6_mask = get_15_i16_i16_0c57(&raw mut parts_56);
                    let bc6_on_equal = get_16_i16_i16_ae8f(&raw mut parts_56);
                    let bc7_characters = get_17_i16_i16_476f(&raw mut parts_56);
                    let bc7_mask = get_18_i16_i16_df20(&raw mut parts_56);
                    let fallthrough_jump_target = get_19_i16_i16_a535(&raw mut parts_56);
                    // We should only get here in 1-byte mode.
                    loop {
                        // bc0: kSkipUntilBitInTable
                        // on_match and on_no_match are constrained to jump to bc1.
                        while IndexIsInBounds(current.wrapping_add(*bc0_cp_offset as i32), subject.length()) {
                            current_char =
                                *subject.op_index(current.wrapping_add(*bc0_cp_offset as i32) as usize) as u32;
                            if CheckBitInTable(current_char, *bc0_table) {
                                break;
                            }
                            current = current.wrapping_add(*bc0_advance_by as i32);
                        }
                        // bc1: kLoad4CurrentChars
                        if !IndexIsInBounds(current.wrapping_add(*bc1_bounds_check_offset), subject.length()) {
                            next_pc = code_base.offset(*bc1_on_failure as isize);
                            pc = next_pc;
                            break 'switch_dispatch_continuation;
                        }
                        // Load 4 characters
                        let mut pos = current.wrapping_add(*bc1_cp_offset as i32);
                        current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                        // bc2: AndCheck4Chars
                        // on_equal is constrained to jump to bc4.
                        if *bc2_characters == (current_char & *bc2_mask) {
                            // bc4: Load4CurrentChars
                            // on_failure is constrained to jump to bc3 (AdvanceCpAndGoto).
                            if !IndexIsInBounds(current.wrapping_add(*bc4_bounds_check_offset), subject.length()) {
                                // bc3: AdvanceCpAndGoto
                                // on_goto is constrained to jump back to bc0.
                                current = current.wrapping_add(*bc3_by as i32);
                                continue;
                            }
                            // TODO(jgruber): Usually we can reuse some of the bytes loaded above.
                            pos = current.wrapping_add(*bc4_cp_offset as i32);
                            current_char = Load4Characters_Vector_const_u16_ref(&raw const subject, pos);
                            // bc5: AndCheck4Chars
                            if *bc5_characters == (current_char & *bc5_mask) {
                                next_pc = code_base.offset(*bc5_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc6: AndCheck4Chars
                            if *bc6_characters == (current_char & *bc6_mask) {
                                next_pc = code_base.offset(*bc6_on_equal as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                            // bc7: AndCheckNot4Chars
                            // on_not_equal is constrained to jump to bc3.
                            if *bc7_characters == (current_char & *bc7_mask) {
                                next_pc = code_base.offset(*fallthrough_jump_target as isize);
                                pc = next_pc;
                                break 'switch_dispatch_continuation;
                            }
                        }
                        // bc3: AdvanceCpAndGoto
                        // on_goto is constrained to jump back to bc0.
                        current = current.wrapping_add(*bc3_by as i32);
                    }
                }
                // Lint gets confused a lot if we just use !V8_USE_COMPUTED_GOTO or ifndef
                // V8_USE_COMPUTED_GOTO here.
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        }
        // Label we jump to in DISPATCH(). There must be no instructions between the
        // end of the switch, this label and the end of the loop.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_585<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_585<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<u32> {
        __Cr_make_tuple_T_1148_7d1d1::<u32>(detail_BytecodeOperandsBase_076af::<2, 4>::Get::<u32, 4>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_592<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_592<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u16_StackCheckFlag {
        make_tuple_u16_StackCheckFlag(
            BytecodeOperandsBase_11_7_8::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_11_7_8::Get::<RegExpMacroAssembler_StackCheckFlag, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_600<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_600<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_i32 {
        make_tuple_u16_i32(
            BytecodeOperandsBase_7_7_1::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_7_7_1::Get::<i32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_605<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_605<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u16 {
        make_tuple_u16_u16(
            BytecodeOperandsBase_8_7_7::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_8_7_7::Get::<u16, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_613<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_613<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            BytecodeOperandsBase_9_7_5::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_9_7_5::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_618<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_618<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_i16 {
        make_tuple_u16_i16(
            BytecodeOperandsBase_3_7_5::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_3_7_5::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_623<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_623<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<u16> {
        __Cr_make_tuple_T_1148_7d1d1::<u16>(detail_BytecodeOperandsBase_076af::<4, 7>::Get::<u16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_628<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_628<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<u16> {
        __Cr_make_tuple_T_1148_7d1d1::<u16>(detail_BytecodeOperandsBase_076af::<5, 7>::Get::<u16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_633<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_633<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<u16> {
        __Cr_make_tuple_T_1148_7d1d1::<u16>(detail_BytecodeOperandsBase_076af::<6, 7>::Get::<u16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_643<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_643<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<i16> {
        __Cr_make_tuple_T_1148_7d1d1::<i16>(detail_BytecodeOperandsBase_076af::<36, 0>::Get::<i16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_657<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_657<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<u16> {
        __Cr_make_tuple_T_1148_7d1d1::<u16>(detail_BytecodeOperandsBase_076af::<12, 7>::Get::<u16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_673<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_673<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<i16> {
        __Cr_make_tuple_T_1148_7d1d1::<i16>(detail_BytecodeOperandsBase_076af::<15, 5>::Get::<i16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_678<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_678<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<u32> {
        __Cr_make_tuple_T_1148_7d1d1::<u32>(detail_BytecodeOperandsBase_076af::<16, 4>::Get::<u32, 4>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_682<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_682<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_47_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_47_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_687<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_687<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<u32> {
        __Cr_make_tuple_T_1148_7d1d1::<u32>(detail_BytecodeOperandsBase_076af::<34, 4>::Get::<u32, 4>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_696<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_696<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_17_5_6_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_17_5_6_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_17_5_6_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_705<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_705<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<i16> {
        __Cr_make_tuple_T_1148_7d1d1::<i16>(detail_BytecodeOperandsBase_076af::<37, 5>::Get::<i16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_711<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_711<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_39_5_6_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_39_5_6_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_39_5_6_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_720<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_720<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<i16> {
        __Cr_make_tuple_T_1148_7d1d1::<i16>(detail_BytecodeOperandsBase_076af::<40, 5>::Get::<i16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_726<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_726<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_i16_i32_u32 {
        make_tuple_i16_i32_u32(
            BytecodeOperandsBase_41_5_6_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_41_5_6_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_41_5_6_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_736<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_736<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<i16> {
        __Cr_make_tuple_T_1148_7d1d1::<i16>(detail_BytecodeOperandsBase_076af::<42, 5>::Get::<i16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_743<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_743<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u32_u32 {
        make_tuple_u32_u32(
            BytecodeOperandsBase_43_2_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_43_2_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_751<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_751<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_20_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_20_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_759<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_759<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u32_u32 {
        make_tuple_u32_u32(
            BytecodeOperandsBase_44_2_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_44_2_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_767<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_767<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_21_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_21_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_775<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_775<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u32_u32_u32 {
        make_tuple_u32_u32_u32(
            BytecodeOperandsBase_45_2_2_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_45_2_2_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_45_2_2_4::Get::<u32, 12>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_783<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_783<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_u32_u32 {
        make_tuple_u16_u32_u32(
            BytecodeOperandsBase_22_3_2_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_22_3_2_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_22_3_2_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_791<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_791<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u32_u32_u32 {
        make_tuple_u32_u32_u32(
            BytecodeOperandsBase_46_2_2_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_46_2_2_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_46_2_2_4::Get::<u32, 12>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_799<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_799<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_u32_u32 {
        make_tuple_u16_u32_u32(
            BytecodeOperandsBase_23_3_2_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_23_3_2_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_23_3_2_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_807<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_807<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
    ) -> tuple_u16_u16_u16_u32 {
        make_tuple_u16_u16_u16_u32(
            BytecodeOperandsBase_24_3_3_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get::<u16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get::<u16, 6>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_24_3_3_3_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_816<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_816<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_u16_u32 {
        make_tuple_u16_u16_u32(
            BytecodeOperandsBase_25_3_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_25_3_3_4::Get::<u16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_25_3_3_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_824<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_824<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_u16_u32 {
        make_tuple_u16_u16_u32(
            BytecodeOperandsBase_26_3_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_26_3_3_4::Get::<u16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_26_3_3_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_832<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_832<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_u32_const_u8_ptr {
        make_tuple_u32_const_u8_ptr(
            BytecodeOperandsBase_38_4_10::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_38_4_10::Get_1(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_840<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_840<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_27_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_27_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_848<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_848<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_28_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_28_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_856<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_856<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_i32_u32 {
        make_tuple_u16_i32_u32(
            BytecodeOperandsBase_29_7_1_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_29_7_1_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_29_7_1_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_864<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_864<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) -> tuple_u16_i32_u32 {
        make_tuple_u16_i32_u32(
            BytecodeOperandsBase_30_7_1_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_30_7_1_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_30_7_1_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_872<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_872<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_31_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_31_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_880<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_880<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_48_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_48_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_894<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_894<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_51_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_51_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_908<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_908<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_50_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_50_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_922<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_922<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_49_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_49_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_937<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_937<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_53_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_53_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_952<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_952<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_u16_u32 {
        make_tuple_u16_u32(
            BytecodeOperandsBase_52_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_52_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_967<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_967<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_32_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_32_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_975<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_975<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_33_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_33_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_983<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_983<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) -> __Cr_tuple_39ed7<i16> {
        __Cr_make_tuple_T_1148_7d1d1::<i16>(detail_BytecodeOperandsBase_076af::<35, 5>::Get::<i16, 2>(
            *(*this).pc,
            *(*this).no_gc,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_991<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_991<Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) -> tuple_i16_u32 {
        make_tuple_i16_u32(
            BytecodeOperandsBase_18_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_18_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1000<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1000<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
    ) -> tuple_StandardCharacterSet_u32 {
        make_tuple_StandardCharacterSet_u32(
            BytecodeOperandsBase_19_9_4::Get::<StandardCharacterSet, 1>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_19_9_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1010<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1010<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
    ) -> tuple_i16_i16_u16_i32_u32_u32 {
        make_tuple_i16_i16_u16_i32_u32_u32(
            detail_BytecodeOperandsBase_03665::<56, 3>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<56, 3>::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<56, 3>::Get::<u16, 6>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<56, 3>::Get::<i32, 8>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<56, 3>::Get::<u32, 12>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<56, 3>::Get::<u32, 16>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1023<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1023<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
        make_tuple_i16_i16_u16_u32_i32_u32_u32(
            detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<u16, 6>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<i32, 12>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<u32, 16>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<u32, 20>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1036<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1036<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
    ) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
        make_tuple_i16_i16_const_u8_ptr_i32_u32_u32(
            detail_BytecodeOperandsBase_03665::<54, 10>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<54, 10>::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<54, 10>::Get_2(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<54, 10>::Get::<i32, 24>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<54, 10>::Get::<u32, 28>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_03665::<54, 10>::Get::<u32, 32>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1049<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1049<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) -> tuple_i16_i16_u16_3bcd {
        make_tuple_i16_i16_u16_378e(
            detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<u16, 6>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<58, 10>::Get_3(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<i32, 24>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<u32, 28>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<u32, 32>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1066<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1066<Char> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
        make_tuple_i16_i16_u16_u16_i32_u32_u32(
            detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<u16, 6>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<u16, 8>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<i32, 12>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<u32, 16>(*(*this).pc, *(*this).no_gc),
            detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<u32, 20>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1086<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1086<Char> {
    #[inline]
    pub unsafe fn call(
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
    ) -> tuple_i16_i16_u32_u32_5949 {
        make_tuple_i16_i16_u32_u32_000e(
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 12>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<i32, 16>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 20>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 24>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 28>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 32>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 36>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 40>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, 44>(*(*this).pc, *(*this).no_gc),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawMatch_Lambda_1111<Char> {
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    pub _of: std::marker::PhantomData<Char>,
}

impl<Char: Copy> RawMatch_Lambda_1111<Char> {
    #[inline]
    pub unsafe fn call(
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
    ) -> tuple_i16_i16_3642 {
        make_tuple_i16_i16_d476(
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i16, 2>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i16, 4>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_2(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i32, 24>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 28>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i16, 32>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 36>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 40>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i16, 44>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i32, 48>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i16, 52>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 56>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 60>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 64>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 68>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 72>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 76>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 80>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 84>(*(*this).pc, *(*this).no_gc),
            BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, 88>(*(*this).pc, *(*this).no_gc),
        )
    }
}

impl IrregexpInterpreter {
    pub unsafe fn Match(
        isolate: *mut Isolate,
        regexp_data: internal_Tagged_c3d49<IrRegExpData, Tagged_HeapObject>,
        mut subject_string: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        output_registers: *mut i32,
        output_register_count: i32,
        mut start_position: i32,
        call_origin: RegExp_CallOrigin,
    ) -> i32 {
        if (*v8_flags.p()).regexp_tier_up.to_bool() {
            IrRegExpData::TierUpTick(regexp_data.op_arrow());
        }
        let is_any_unicode =
            IsEitherUnicode(JSRegExp::AsRegExpFlags(RegExpData::flags(regexp_data.op_arrow() as *const RegExpData)));
        let is_one_byte = String_::IsOneByteRepresentationUnderneath(subject_string);
        rt::check!(
            IrRegExpData::has_bytecode(regexp_data.op_arrow(), is_one_byte),
            V8_Fatal,
            c"regexp_data->has_bytecode(is_one_byte)"
        );
        let mut code_array = IrRegExpData::bytecode(regexp_data.op_arrow(), is_one_byte);
        let total_register_count = IrRegExpData::max_register_count(regexp_data.op_arrow());
        // MatchInternal only supports returning a single match per call. In global
        // mode, i.e. when output_registers has space for more than one match, we
        // need to keep running until all matches are filled in.
        let registers_per_match =
            JSRegExp::RegistersForCaptureCount(IrRegExpData::capture_count(regexp_data.op_arrow()));
        let number_of_matches_in_output_registers: i32 = rt::div(output_register_count, registers_per_match);
        let backtrack_limit = IrRegExpData::backtrack_limit(regexp_data.op_arrow());
        let mut num_matches: i32 = 0;
        let mut current_output_registers = output_registers;
        for _ in 0..number_of_matches_in_output_registers {
            let current_result = Self::MatchInternal(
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
            if current_result == Self::SUCCESS {
                // Fall through.
            } else if current_result == Self::FAILURE {
                break;
            } else {
                return current_result;
            }
            // Found a match. Advance the index.

            num_matches = num_matches.wrapping_add(1);
            let mut next_start_position = *current_output_registers.add(1);
            if next_start_position == *current_output_registers.add(0) {
                // Zero-length matches.
                // TODO(jgruber): Use AdvanceStringIndex based on flat contents instead.
                next_start_position =
                    Utils::AdvanceStringIndex(subject_string, next_start_position as usize, is_any_unicode) as i32;
                if next_start_position > String_::length(subject_string.op_arrow()) as i32 {
                    break;
                }
            }
            start_position = next_start_position;
            current_output_registers = current_output_registers.offset(registers_per_match as isize);
        }
        num_matches
    }

    pub unsafe fn MatchInternal(
        isolate: *mut Isolate,
        code_array: *mut internal_Tagged_c3d49<TrustedByteArray, Tagged_HeapObject>,
        subject_string: *mut internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        output_registers: *mut i32,
        output_register_count: i32,
        total_register_count: i32,
        start_position: i32,
        call_origin: RegExp_CallOrigin,
        backtrack_limit: u32,
    ) -> IrregexpInterpreter_Result_ {
        // Note: Heap allocation *is* allowed in two situations if calling from
        // Runtime:
        // 1. When creating & throwing a stack overflow exception. The interpreter
        //    aborts afterwards, and thus possible-moved objects are never used.
        // 2. When handling interrupts. We manually relocate unhandlified references
        //    after interrupts have run.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut previous_char = b'\n' as u16;
        let mut subject_content = rt::room!(String__FlatContent);
        String_::GetFlatContent(&raw mut subject_content, (*subject_string).op_arrow(), &raw const no_gc);
        // Because interrupts can result in GC and string content relocation, the
        // checksum verification in FlatContent may fail even though this code is
        // safe. See (2) above.
        if String__FlatContent::IsOneByte(&raw const subject_content) {
            let subject_vector = String__FlatContent::ToOneByteVector(&raw const subject_content);
            if start_position != 0 {
                previous_char = *subject_vector.op_index(start_position.wrapping_sub(1) as usize) as u16;
            }
            RawMatch_u8(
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
            let subject_vector = String__FlatContent::ToUC16Vector(&raw const subject_content);
            if start_position != 0 {
                previous_char = *subject_vector.op_index(start_position.wrapping_sub(1) as usize);
            }
            RawMatch_u16(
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

    /// In case a StackOverflow occurs, EXCEPTION is returned. The caller is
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
    pub unsafe fn MatchForCallFromJs(
        subject: usize,
        start_position: i32,
        p3: usize,
        p4: usize,
        output_registers: *mut i32,
        output_register_count: i32,
        call_origin: RegExp_CallOrigin,
        isolate: *mut Isolate,
        regexp_data: usize,
    ) -> i32 {
        // TODO(422992937): investigate running the interpreter in sandboxed mode.
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, isolate);
        let _no_js = rt::guard(no_js);
        let subject_string = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            Tagged_Object::new_usize(subject),
            SourceLocation::CurrentIfDebug(),
        );
        let regexp_data_obj = SbxCast::<TrustedObject>(
            internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<TrustedObject>(
                Tagged_Object::new_usize(regexp_data),
                SourceLocation::CurrentIfDebug(),
            ),
            SourceLocation::CurrentIfDebug(),
        );
        if IrRegExpData::MarkedForTierUp(regexp_data_obj.op_arrow()) {
            // Returning RETRY will re-enter through runtime, where actual recompilation
            // for tier-up takes place.
            return Self::RETRY;
        }
        Self::Match(
            isolate,
            regexp_data_obj,
            subject_string,
            output_registers,
            output_register_count,
            start_position,
            call_origin,
        )
    }

    /// In case a StackOverflow occurs, a StackOverflowException is created and
    /// EXCEPTION is returned.
    pub unsafe fn MatchForCallFromRuntime(
        isolate: *mut Isolate,
        regexp_data: DirectHandle<IrRegExpData>,
        subject_string: DirectHandle<String_>,
        output_registers: *mut i32,
        output_register_count: i32,
        start_position: i32,
    ) -> i32 {
        Self::Match(
            isolate,
            regexp_data.internal_op_deref_const_6bcd5(),
            subject_string.internal_op_deref_const_6bcd5(),
            output_registers,
            output_register_count,
            start_position,
            RegExp::kFromRuntime,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrregexpInterpreter {
    pub _empty: u8,
}

pub type IrregexpInterpreter_Result_ = i32;
impl IrregexpInterpreter {
    pub const FAILURE: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpFailure;
    pub const SUCCESS: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpSuccess;
    pub const EXCEPTION: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpException;
    pub const RETRY: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpRetry;
    pub const FALLBACK_TO_EXPERIMENTAL: IrregexpInterpreter_Result_ = RegExp::kInternalRegExpFallbackToExperimental;
}
