// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/regexp/regexp-bytecodes-inl.h, src/regexp/regexp-bytecodes.cc, src/regexp/regexp-bytecodes.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8, ostream};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_67d9b, __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d, __Cr_integer_sequence_b4991,
    __Cr_integer_sequence_b668b, integer_sequence_usize_0,
};
use crate::lib::array::{
    array_string_view_1, array_string_view_12, array_string_view_2, array_string_view_20, array_string_view_3,
    array_string_view_4, array_string_view_6, array_string_view_7,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr___tuple_impl_44bd7, __Cr___tuple_impl_4d5b3, __Cr___tuple_impl_5f673, __Cr___tuple_impl_880d1,
    __Cr___tuple_impl_a259d, __Cr_apply_Lambda_ref_T_1370_19b2b, __Cr_apply_Lambda_ref_T_1370_5cc45,
    __Cr_apply_Lambda_ref_T_1370_82b0d, __Cr_apply_Lambda_ref_T_1370_ba005,
    __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_ebc93, __Cr_tuple_3e009, tuple_1b0e, tuple_8601,
    tuple_a53f, tuple_ab11, tuple_b53e, tuple_c3a7, tuple_e09b,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::label::Label;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1_2_3_4_5, integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11,
    integer_sequence_usize_0_1_2_3_4_8db0,
};
use crate::src::copies::lib::tuple::{
    __tuple_impl_1cb3, __tuple_impl_209a, __tuple_impl_2582, __tuple_impl_2e8e, __tuple_impl_3e9c, __tuple_impl_7230,
    __tuple_impl_8f24, __tuple_impl_92d4, __tuple_impl_eb53, __tuple_impl_fdf0, apply_Lambda_05c5, apply_Lambda_0b99,
    apply_Lambda_0ba0, apply_Lambda_0e28, apply_Lambda_1510, apply_Lambda_17bb, apply_Lambda_1a15, apply_Lambda_1a9e,
    apply_Lambda_2ef8, apply_Lambda_3a19, apply_Lambda_3ce6, apply_Lambda_3fb1, apply_Lambda_403e, apply_Lambda_40ea,
    apply_Lambda_4313, apply_Lambda_4887, apply_Lambda_5104, apply_Lambda_5116, apply_Lambda_5579, apply_Lambda_589c,
    apply_Lambda_5997, apply_Lambda_59e6, apply_Lambda_5f4f, apply_Lambda_6032, apply_Lambda_688f, apply_Lambda_720e,
    apply_Lambda_75a3, apply_Lambda_77da, apply_Lambda_829d, apply_Lambda_83d0, apply_Lambda_88ba, apply_Lambda_8cd0,
    apply_Lambda_8d27, apply_Lambda_8d54, apply_Lambda_9614, apply_Lambda_9927, apply_Lambda_9b8e, apply_Lambda_a142,
    apply_Lambda_a5b0, apply_Lambda_a725, apply_Lambda_afb4, apply_Lambda_b3ed, apply_Lambda_b44f, apply_Lambda_b81b,
    apply_Lambda_bb81, apply_Lambda_c335, apply_Lambda_c5da, apply_Lambda_c79f, apply_Lambda_c805, apply_Lambda_cace,
    apply_Lambda_cc98, apply_Lambda_d2f4, apply_Lambda_d342, apply_Lambda_d8e3, apply_Lambda_dd6d, apply_Lambda_e54a,
    apply_Lambda_e7cd, apply_Lambda_e981, apply_Lambda_f7d3, apply_Lambda_fe77,
};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::regexp::regexp_ast::{StandardCharacterSet, standard_character_set};
use crate::src::regexp::regexp_bytecode_generator::{
    BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda, BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_18_i32_Label_ptr_Lambda, BytecodeWriter_Emit_19_c001_Lambda,
    BytecodeWriter_Emit_20_u32_Label_ptr_Lambda, BytecodeWriter_Emit_21_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda, BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda, BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda,
    BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda, BytecodeWriter_Emit_27_u16_Label_ptr_Lambda,
    BytecodeWriter_Emit_28_u16_Label_ptr_Lambda, BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda, BytecodeWriter_Emit_31_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_32_i32_Label_ptr_Lambda, BytecodeWriter_Emit_33_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda, BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_3_i32_i32_Lambda, BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_43_u32_Label_ptr_Lambda, BytecodeWriter_Emit_44_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda, BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda,
    BytecodeWriter_Emit_47_i32_Label_ptr_Lambda, BytecodeWriter_Emit_48_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_49_i32_Label_ptr_Lambda, BytecodeWriter_Emit_50_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_51_i32_Label_ptr_Lambda, BytecodeWriter_Emit_52_i32_Label_ptr_Lambda,
    BytecodeWriter_Emit_53_i32_Label_ptr_Lambda, BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda,
    BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda, BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda,
    BytecodeWriter_Emit_60_i32_i32_68af_Lambda, BytecodeWriter_Emit_7_i32_i32_Lambda,
    BytecodeWriter_Emit_8_i32_i32_Lambda, BytecodeWriter_Emit_9_i32_i32_Lambda,
    regexp_BytecodeWriter_Emit_Lambda_114_3d8f9, regexp_BytecodeWriter_Emit_Lambda_114_440fd,
    regexp_BytecodeWriter_Emit_Lambda_114_78147, regexp_BytecodeWriter_Emit_Lambda_114_95dbb,
    regexp_BytecodeWriter_Emit_Lambda_114_b9613,
};
use crate::src::regexp::regexp_code_generator::{
    CodeGenerator_PreVisitBytecodes_Lambda, CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda,
    CodeGenerator_VisitBytecodes_Lambda,
};
use crate::src::regexp::regexp_macro_assembler::{
    RegExpMacroAssembler_StackCheckFlag, reg_exp_macro_assembler_stack_check_flag,
};
use crate::src::utils::ostreams::{AsHex, AsUC32, StdoutStream, op_shl_AsUC32_ref};
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_3 {
    pub _empty: u8,
}

impl OperandTypeTraits_3 {
    pub const kMaxValue: u16 = u16::MAX;

    pub const kSize: u8 = size_of::<u16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_0 {
    pub _empty: u8,
}

impl OperandTypeTraits_0 {
    pub const kSize: u8 = size_of::<i16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_1 {
    pub _empty: u8,
}

impl OperandTypeTraits_1 {
    pub const kSize: u8 = size_of::<i32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_4 {
    pub _empty: u8,
}

impl OperandTypeTraits_4 {
    pub const kSize: u8 = size_of::<u32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_2 {
    pub _empty: u8,
}

impl OperandTypeTraits_2 {
    pub const kSize: u8 = size_of::<u32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_6 {
    pub _empty: u8,
}

impl OperandTypeTraits_6 {
    pub const kSize: u8 = size_of::<i32>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_5 {
    pub _empty: u8,
}

impl OperandTypeTraits_5 {
    pub const kSize: u8 = size_of::<i16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_7 {
    pub _empty: u8,
}

impl OperandTypeTraits_7 {
    pub const kSize: u8 = size_of::<u16>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_8 {
    pub _empty: u8,
}

impl OperandTypeTraits_8 {
    pub const kSize: u8 = size_of::<RegExpMacroAssembler_StackCheckFlag>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_9 {
    pub _empty: u8,
}

impl OperandTypeTraits_9 {
    pub const kSize: u8 = size_of::<StandardCharacterSet>() as u8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandTypeTraits_10 {
    pub _empty: u8,
}

impl OperandTypeTraits_10 {
    pub const kSize: u8 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsTraits_86479 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_3_3_3_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsTraits_052d7<const OPS0: u8, const OPS1: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsTraits_518bf<const OPS0: u8, const OPS1: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsTraits_e0a11<const OPS0: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsTraits_35d2d<const OPS2: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_10_6_4_5_2_2_47d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsTraits_fea9f<const OPS3: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsTraits_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub _empty: u8,
}

pub const detail_kSize_0099a: i32 = 4;

pub const detail_kSize_c2d2b: i32 = 12;

pub const detail_kSize_524a8: i32 = 8;

pub const detail_kSize_8c184: i32 = 24;

pub const detail_kSize_216bc: i32 = 36;

impl BytecodeOperandsTraits_5_5_10_6_4_5_2_2_47d6 {
    pub const kSize: i32 = 92;
}

impl detail_BytecodeOperandsTraits_35d2d<3> {
    pub const kSize: i32 = 20;
}

impl BytecodeOperandsTraits_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub const kSize: i32 = 48;
}

impl detail_BytecodeOperandsTraits_052d7<2, 2> {
    pub const kSize: i32 = 16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_47 {
    pub _empty: u8,
}

impl BytecodeOperandNames_47 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_47_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_47_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_47_Operand = i32;
pub mod bytecode_operand_names_47_operand {
    pub const by: i32 = 0;
    pub const on_goto: i32 = 1;
}

pub static BytecodeOperandNames_47_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(by, on_goto)".as_ptr().add(1),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(by, on_goto)".as_ptr().add(5),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_15 {
    pub _empty: u8,
}

impl BytecodeOperandNames_15 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_15_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_15_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_15_Operand = i32;
pub mod bytecode_operand_names_15_operand {
    pub const by: i32 = 0;
}

pub static BytecodeOperandNames_15_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(by)".as_ptr().add(1),
            __size_: 2,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_9 {
    pub _empty: u8,
}

impl BytecodeOperandNames_9 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_9_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_9_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_9_Operand = i32;
pub mod bytecode_operand_names_9_operand {
    pub const register_index: i32 = 0;
    pub const by: i32 = 1;
}

pub static BytecodeOperandNames_9_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, by)".as_ptr().add(1),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, by)".as_ptr().add(17),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_45 {
    pub _empty: u8,
}

impl BytecodeOperandNames_45 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_45_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_45_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_45_Operand = i32;
pub mod bytecode_operand_names_45_operand {
    pub const characters: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_equal: i32 = 2;
}

pub static BytecodeOperandNames_45_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, mask, on_equal)".as_ptr().add(1),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, mask, on_equal)".as_ptr().add(13),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, mask, on_equal)".as_ptr().add(19),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_46 {
    pub _empty: u8,
}

impl BytecodeOperandNames_46 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_46_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_46_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_46_Operand = i32;
pub mod bytecode_operand_names_46_operand {
    pub const characters: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_not_equal: i32 = 2;
}

pub static BytecodeOperandNames_46_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, mask, on_not_equal)".as_ptr().add(1),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, mask, on_not_equal)".as_ptr().add(13),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, mask, on_not_equal)".as_ptr().add(19),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_36 {
    pub _empty: u8,
}

impl BytecodeOperandNames_36 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_36_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_36_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_36_Operand = i32;
pub mod bytecode_operand_names_36_operand {
    pub const return_code: i32 = 0;
}

pub static BytecodeOperandNames_36_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(return_code)".as_ptr().add(1),
            __size_: 11,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_43 {
    pub _empty: u8,
}

impl BytecodeOperandNames_43 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_43_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_43_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_43_Operand = i32;
pub mod bytecode_operand_names_43_operand {
    pub const characters: i32 = 0;
    pub const on_equal: i32 = 1;
}

pub static BytecodeOperandNames_43_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, on_equal)".as_ptr().add(1),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, on_equal)".as_ptr().add(13),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_32 {
    pub _empty: u8,
}

impl BytecodeOperandNames_32 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_32_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_32_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_32_Operand = i32;
pub mod bytecode_operand_names_32_operand {
    pub const cp_offset: i32 = 0;
    pub const on_at_start: i32 = 1;
}

pub static BytecodeOperandNames_32_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, on_at_start)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, on_at_start)".as_ptr().add(12),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_38 {
    pub _empty: u8,
}

impl BytecodeOperandNames_38 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_38_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_38_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_38_Operand = i32;
pub mod bytecode_operand_names_38_operand {
    pub const on_bit_set: i32 = 0;
    pub const table: i32 = 1;
}

pub static BytecodeOperandNames_38_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(on_bit_set, table)".as_ptr().add(1),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(on_bit_set, table)".as_ptr().add(13),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_20 {
    pub _empty: u8,
}

impl BytecodeOperandNames_20 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_20_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_20_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_20_Operand = i32;
pub mod bytecode_operand_names_20_operand {
    pub const character: i32 = 0;
    pub const on_equal: i32 = 1;
}

pub static BytecodeOperandNames_20_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, on_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, on_equal)".as_ptr().add(12),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_22 {
    pub _empty: u8,
}

impl BytecodeOperandNames_22 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_22_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_22_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_22_Operand = i32;
pub mod bytecode_operand_names_22_operand {
    pub const character: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_equal: i32 = 2;
}

pub static BytecodeOperandNames_22_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, mask, on_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, mask, on_equal)".as_ptr().add(12),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, mask, on_equal)".as_ptr().add(18),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_28 {
    pub _empty: u8,
}

impl BytecodeOperandNames_28 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_28_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_28_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_28_Operand = i32;
pub mod bytecode_operand_names_28_operand {
    pub const limit: i32 = 0;
    pub const on_greater: i32 = 1;
}

pub static BytecodeOperandNames_28_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(limit, on_greater)".as_ptr().add(1),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(limit, on_greater)".as_ptr().add(8),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_25 {
    pub _empty: u8,
}

impl BytecodeOperandNames_25 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_25_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_25_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_25_Operand = i32;
pub mod bytecode_operand_names_25_operand {
    pub const from: i32 = 0;
    pub const to: i32 = 1;
    pub const on_in_range: i32 = 2;
}

pub static BytecodeOperandNames_25_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from, to, on_in_range)".as_ptr().add(1),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from, to, on_in_range)".as_ptr().add(7),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from, to, on_in_range)".as_ptr().add(11),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_27 {
    pub _empty: u8,
}

impl BytecodeOperandNames_27 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_27_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_27_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_27_Operand = i32;
pub mod bytecode_operand_names_27_operand {
    pub const limit: i32 = 0;
    pub const on_less: i32 = 1;
}

pub static BytecodeOperandNames_27_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(limit, on_less)".as_ptr().add(1),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(limit, on_less)".as_ptr().add(8),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_26 {
    pub _empty: u8,
}

impl BytecodeOperandNames_26 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_26_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_26_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_26_Operand = i32;
pub mod bytecode_operand_names_26_operand {
    pub const from: i32 = 0;
    pub const to: i32 = 1;
    pub const on_not_in_range: i32 = 2;
}

pub static BytecodeOperandNames_26_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from, to, on_not_in_range)".as_ptr().add(1),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from, to, on_not_in_range)".as_ptr().add(7),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from, to, on_not_in_range)".as_ptr().add(11),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_34 {
    pub _empty: u8,
}

impl BytecodeOperandNames_34 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_34_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_34_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_34_Operand = i32;
pub mod bytecode_operand_names_34_operand {
    pub const on_tos_equals_current_position: i32 = 0;
}

pub static BytecodeOperandNames_34_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(on_tos_equals_current_position)".as_ptr().add(1),
            __size_: 30,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_44 {
    pub _empty: u8,
}

impl BytecodeOperandNames_44 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_44_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_44_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_44_Operand = i32;
pub mod bytecode_operand_names_44_operand {
    pub const characters: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_44_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, on_not_equal)".as_ptr().add(1),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(characters, on_not_equal)".as_ptr().add(13),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_33 {
    pub _empty: u8,
}

impl BytecodeOperandNames_33 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_33_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_33_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_33_Operand = i32;
pub mod bytecode_operand_names_33_operand {
    pub const cp_offset: i32 = 0;
    pub const on_not_at_start: i32 = 1;
}

pub static BytecodeOperandNames_33_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, on_not_at_start)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, on_not_at_start)".as_ptr().add(12),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_48 {
    pub _empty: u8,
}

impl BytecodeOperandNames_48 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_48_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_48_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_48_Operand = i32;
pub mod bytecode_operand_names_48_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_48_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_51 {
    pub _empty: u8,
}

impl BytecodeOperandNames_51 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_51_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_51_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_51_Operand = i32;
pub mod bytecode_operand_names_51_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_51_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_49 {
    pub _empty: u8,
}

impl BytecodeOperandNames_49 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_49_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_49_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_49_Operand = i32;
pub mod bytecode_operand_names_49_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_49_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_52 {
    pub _empty: u8,
}

impl BytecodeOperandNames_52 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_52_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_52_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_52_Operand = i32;
pub mod bytecode_operand_names_52_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_52_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_50 {
    pub _empty: u8,
}

impl BytecodeOperandNames_50 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_50_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_50_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_50_Operand = i32;
pub mod bytecode_operand_names_50_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_50_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_53 {
    pub _empty: u8,
}

impl BytecodeOperandNames_53 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_53_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_53_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_53_Operand = i32;
pub mod bytecode_operand_names_53_operand {
    pub const start_reg: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_53_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(start_reg, on_not_equal)".as_ptr().add(12),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_21 {
    pub _empty: u8,
}

impl BytecodeOperandNames_21 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_21_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_21_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_21_Operand = i32;
pub mod bytecode_operand_names_21_operand {
    pub const character: i32 = 0;
    pub const on_not_equal: i32 = 1;
}

pub static BytecodeOperandNames_21_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, on_not_equal)".as_ptr().add(12),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_23 {
    pub _empty: u8,
}

impl BytecodeOperandNames_23 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_23_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_23_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_23_Operand = i32;
pub mod bytecode_operand_names_23_operand {
    pub const character: i32 = 0;
    pub const mask: i32 = 1;
    pub const on_not_equal: i32 = 2;
}

pub static BytecodeOperandNames_23_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, mask, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, mask, on_not_equal)".as_ptr().add(12),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, mask, on_not_equal)".as_ptr().add(18),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_24 {
    pub _empty: u8,
}

impl BytecodeOperandNames_24 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_24_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_4::op_index_const(BytecodeOperandNames_24_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_24_Operand = i32;
pub mod bytecode_operand_names_24_operand {
    pub const character: i32 = 0;
    pub const minus: i32 = 1;
    pub const mask: i32 = 2;
    pub const on_not_equal: i32 = 3;
}

pub static BytecodeOperandNames_24_kNames: rt::Const<array_string_view_4> = rt::Const::new(unsafe {
    array_string_view_4 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(12),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(19),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character, minus, mask, on_not_equal)".as_ptr().add(25),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_18 {
    pub _empty: u8,
}

impl BytecodeOperandNames_18 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_18_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_18_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_18_Operand = i32;
pub mod bytecode_operand_names_18_operand {
    pub const cp_offset: i32 = 0;
    pub const on_failure: i32 = 1;
}

pub static BytecodeOperandNames_18_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, on_failure)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, on_failure)".as_ptr().add(12),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_19 {
    pub _empty: u8,
}

impl BytecodeOperandNames_19 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_19_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_19_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_19_Operand = i32;
pub mod bytecode_operand_names_19_operand {
    pub const character_set: i32 = 0;
    pub const on_no_match: i32 = 1;
}

pub static BytecodeOperandNames_19_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character_set, on_no_match)".as_ptr().add(1),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(character_set, on_no_match)".as_ptr().add(16),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_8 {
    pub _empty: u8,
}

impl BytecodeOperandNames_8 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_8_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_8_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_8_Operand = i32;
pub mod bytecode_operand_names_8_operand {
    pub const from_register: i32 = 0;
    pub const to_register: i32 = 1;
}

pub static BytecodeOperandNames_8_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from_register, to_register)".as_ptr().add(1),
                __size_: 13,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(from_register, to_register)".as_ptr().add(16),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_16 {
    pub _empty: u8,
}

impl BytecodeOperandNames_16 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_16_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_16_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_16_Operand = i32;
pub mod bytecode_operand_names_16_operand {
    pub const label: i32 = 0;
}

pub static BytecodeOperandNames_16_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(label)".as_ptr().add(1),
            __size_: 5,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_31 {
    pub _empty: u8,
}

impl BytecodeOperandNames_31 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_31_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_31_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_31_Operand = i32;
pub mod bytecode_operand_names_31_operand {
    pub const register_index: i32 = 0;
    pub const on_eq: i32 = 1;
}

pub static BytecodeOperandNames_31_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, on_eq)".as_ptr().add(1),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, on_eq)".as_ptr().add(17),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_30 {
    pub _empty: u8,
}

impl BytecodeOperandNames_30 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_30_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_30_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_30_Operand = i32;
pub mod bytecode_operand_names_30_operand {
    pub const register_index: i32 = 0;
    pub const comparand: i32 = 1;
    pub const on_greater_or_equal: i32 = 2;
}

pub static BytecodeOperandNames_30_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(1),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(17),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, comparand, on_greater_or_equal)".as_ptr().add(28),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_29 {
    pub _empty: u8,
}

impl BytecodeOperandNames_29 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_29_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_29_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_29_Operand = i32;
pub mod bytecode_operand_names_29_operand {
    pub const register_index: i32 = 0;
    pub const comparand: i32 = 1;
    pub const on_less_than: i32 = 2;
}

pub static BytecodeOperandNames_29_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, comparand, on_less_than)".as_ptr().add(1),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, comparand, on_less_than)".as_ptr().add(17),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, comparand, on_less_than)".as_ptr().add(28),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_39 {
    pub _empty: u8,
}

impl BytecodeOperandNames_39 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_39_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_39_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_39_Operand = i32;
pub mod bytecode_operand_names_39_operand {
    pub const cp_offset: i32 = 0;
    pub const bounds_check_offset: i32 = 1;
    pub const on_failure: i32 = 2;
}

pub static BytecodeOperandNames_39_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_40 {
    pub _empty: u8,
}

impl BytecodeOperandNames_40 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_40_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_40_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_40_Operand = i32;
pub mod bytecode_operand_names_40_operand {
    pub const cp_offset: i32 = 0;
}

pub static BytecodeOperandNames_40_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(cp_offset)".as_ptr().add(1),
            __size_: 9,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_41 {
    pub _empty: u8,
}

impl BytecodeOperandNames_41 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_41_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_41_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_41_Operand = i32;
pub mod bytecode_operand_names_41_operand {
    pub const cp_offset: i32 = 0;
    pub const bounds_check_offset: i32 = 1;
    pub const on_failure: i32 = 2;
}

pub static BytecodeOperandNames_41_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_42 {
    pub _empty: u8,
}

impl BytecodeOperandNames_42 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_42_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_42_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_42_Operand = i32;
pub mod bytecode_operand_names_42_operand {
    pub const cp_offset: i32 = 0;
}

pub static BytecodeOperandNames_42_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(cp_offset)".as_ptr().add(1),
            __size_: 9,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_17 {
    pub _empty: u8,
}

impl BytecodeOperandNames_17 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_17_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_3::op_index_const(BytecodeOperandNames_17_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_17_Operand = i32;
pub mod bytecode_operand_names_17_operand {
    pub const cp_offset: i32 = 0;
    pub const bounds_check_offset: i32 = 1;
    pub const on_failure: i32 = 2;
}

pub static BytecodeOperandNames_17_kNames: rt::Const<array_string_view_3> = rt::Const::new(unsafe {
    array_string_view_3 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(12),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, bounds_check_offset, on_failure)".as_ptr().add(33),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_37 {
    pub _empty: u8,
}

impl BytecodeOperandNames_37 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_37_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_37_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_37_Operand = i32;
pub mod bytecode_operand_names_37_operand {
    pub const cp_offset: i32 = 0;
}

pub static BytecodeOperandNames_37_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(cp_offset)".as_ptr().add(1),
            __size_: 9,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_12 {
    pub _empty: u8,
}

impl BytecodeOperandNames_12 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_12_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_12_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_12_Operand = i32;
pub mod bytecode_operand_names_12_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_12_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(register_index)".as_ptr().add(1),
            __size_: 14,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_2 {
    pub _empty: u8,
}

impl BytecodeOperandNames_2 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_2_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_2_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_2_Operand = i32;
pub mod bytecode_operand_names_2_operand {
    pub const label: i32 = 0;
}

pub static BytecodeOperandNames_2_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(label)".as_ptr().add(1),
            __size_: 5,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_11 {
    pub _empty: u8,
}

impl BytecodeOperandNames_11 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_11_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_11_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_11_Operand = i32;
pub mod bytecode_operand_names_11_operand {
    pub const register_index: i32 = 0;
    pub const stack_check: i32 = 1;
}

pub static BytecodeOperandNames_11_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, stack_check)".as_ptr().add(1),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, stack_check)".as_ptr().add(17),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_4 {
    pub _empty: u8,
}

impl BytecodeOperandNames_4 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_4_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_4_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_4_Operand = i32;
pub mod bytecode_operand_names_4_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_4_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(register_index)".as_ptr().add(1),
            __size_: 14,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_6 {
    pub _empty: u8,
}

impl BytecodeOperandNames_6 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_6_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_6_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_6_Operand = i32;
pub mod bytecode_operand_names_6_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_6_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(register_index)".as_ptr().add(1),
            __size_: 14,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_35 {
    pub _empty: u8,
}

impl BytecodeOperandNames_35 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_35_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_35_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_35_Operand = i32;
pub mod bytecode_operand_names_35_operand {
    pub const by: i32 = 0;
}

pub static BytecodeOperandNames_35_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(by)".as_ptr().add(1),
            __size_: 2,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_7 {
    pub _empty: u8,
}

impl BytecodeOperandNames_7 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_7_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_7_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_7_Operand = i32;
pub mod bytecode_operand_names_7_operand {
    pub const register_index: i32 = 0;
    pub const value: i32 = 1;
}

pub static BytecodeOperandNames_7_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, value)".as_ptr().add(1),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, value)".as_ptr().add(17),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_54 {
    pub _empty: u8,
}

impl BytecodeOperandNames_54 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_54_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_6::op_index_const(BytecodeOperandNames_54_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_54_Operand = i32;
pub mod bytecode_operand_names_54_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const table: i32 = 2;
    pub const bounds_check_offset: i32 = 3;
    pub const on_match: i32 = 4;
    pub const on_no_match: i32 = 5;
}

pub static BytecodeOperandNames_54_kNames: rt::Const<array_string_view_6> = rt::Const::new(unsafe {
    array_string_view_6 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(12),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(24),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(31),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(52),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, table, bounds_check_offset, on_match, on_no_match)".as_ptr().add(62),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_56 {
    pub _empty: u8,
}

impl BytecodeOperandNames_56 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_56_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_6::op_index_const(BytecodeOperandNames_56_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_56_Operand = i32;
pub mod bytecode_operand_names_56_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const character: i32 = 2;
    pub const bounds_check_offset: i32 = 3;
    pub const on_match: i32 = 4;
    pub const on_no_match: i32 = 5;
}

pub static BytecodeOperandNames_56_kNames: rt::Const<array_string_view_6> = rt::Const::new(unsafe {
    array_string_view_6 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(56),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(66),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_55 {
    pub _empty: u8,
}

impl BytecodeOperandNames_55 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_55_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_7::op_index_const(BytecodeOperandNames_55_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_55_Operand = i32;
pub mod bytecode_operand_names_55_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const character: i32 = 2;
    pub const mask: i32 = 3;
    pub const bounds_check_offset: i32 = 4;
    pub const on_match: i32 = 5;
    pub const on_no_match: i32 = 6;
}

pub static BytecodeOperandNames_55_kNames: rt::Const<array_string_view_7> = rt::Const::new(unsafe {
    array_string_view_7 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(41),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(62),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, mask, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(72),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_57 {
    pub _empty: u8,
}

impl BytecodeOperandNames_57 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_57_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_7::op_index_const(BytecodeOperandNames_57_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_57_Operand = i32;
pub mod bytecode_operand_names_57_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const char1: i32 = 2;
    pub const char2: i32 = 3;
    pub const bounds_check_offset: i32 = 4;
    pub const on_match: i32 = 5;
    pub const on_no_match: i32 = 6;
}

pub static BytecodeOperandNames_57_kNames: rt::Const<array_string_view_7> = rt::Const::new(unsafe {
    array_string_view_7 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(31),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(38),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(59),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, char1, char2, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(69),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_58 {
    pub _empty: u8,
}

impl BytecodeOperandNames_58 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_58_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_7::op_index_const(BytecodeOperandNames_58_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_58_Operand = i32;
pub mod bytecode_operand_names_58_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const character: i32 = 2;
    pub const table: i32 = 3;
    pub const bounds_check_offset: i32 = 4;
    pub const on_match: i32 = 5;
    pub const on_no_match: i32 = 6;
}

pub static BytecodeOperandNames_58_kNames: rt::Const<array_string_view_7> = rt::Const::new(unsafe {
    array_string_view_7 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(1),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(12),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(24),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(35),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(42),
                __size_: 19,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(63),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(cp_offset, advance_by, character, table, bounds_check_offset, on_match, on_no_match)"
                    .as_ptr()
                    .add(73),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_60 {
    pub _empty: u8,
}

impl BytecodeOperandNames_60 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_60_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_20::op_index_const(BytecodeOperandNames_60_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_60_Operand = i32;
pub mod bytecode_operand_names_60_operand {
    pub const bc0_cp_offset: i32 = 0;
    pub const bc0_advance_by: i32 = 1;
    pub const bc0_table: i32 = 2;
    pub const bc1_bounds_check_offset: i32 = 3;
    pub const bc1_on_failure: i32 = 4;
    pub const bc1_cp_offset: i32 = 5;
    pub const bc2_characters: i32 = 6;
    pub const bc2_mask: i32 = 7;
    pub const bc3_by: i32 = 8;
    pub const bc4_bounds_check_offset: i32 = 9;
    pub const bc4_cp_offset: i32 = 10;
    pub const bc5_characters: i32 = 11;
    pub const bc5_mask: i32 = 12;
    pub const bc5_on_equal: i32 = 13;
    pub const bc6_characters: i32 = 14;
    pub const bc6_mask: i32 = 15;
    pub const bc6_on_equal: i32 = 16;
    pub const bc7_characters: i32 = 17;
    pub const bc7_mask: i32 = 18;
    pub const fallthrough_jump_target: i32 = 19;
}

pub static BytecodeOperandNames_60_kNames: rt::Const<array_string_view_20> = rt::Const::new(unsafe {
    array_string_view_20 { __elems_: [
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(1), __size_: 13, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(16), __size_: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(32), __size_: 9, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(43), __size_: 23, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(68), __size_: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(84), __size_: 13, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(99), __size_: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(115), __size_: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(125), __size_: 6, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(133), __size_: 23, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(158), __size_: 13, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(173), __size_: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(189), __size_: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(199), __size_: 12, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(213), __size_: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(229), __size_: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(239), __size_: 12, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(253), __size_: 14, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(269), __size_: 8, _of: std::marker::PhantomData },
    basic_string_view::<i8, char_traits_i8> { __data_: c"(bc0_cp_offset, bc0_advance_by, bc0_table, bc1_bounds_check_offset, bc1_on_failure, bc1_cp_offset, bc2_characters, bc2_mask, bc3_by, bc4_bounds_check_offset, bc4_cp_offset, bc5_characters, bc5_mask, bc5_on_equal, bc6_characters, bc6_mask, bc6_on_equal, bc7_characters, bc7_mask, fallthrough_jump_target)".as_ptr().add(279), __size_: 23, _of: std::marker::PhantomData },
] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_59 {
    pub _empty: u8,
}

impl BytecodeOperandNames_59 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_59_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_12::op_index_const(BytecodeOperandNames_59_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_59_Operand = i32;
pub mod bytecode_operand_names_59_operand {
    pub const cp_offset: i32 = 0;
    pub const advance_by: i32 = 1;
    pub const both_chars: i32 = 2;
    pub const both_mask: i32 = 3;
    pub const max_offset: i32 = 4;
    pub const chars1: i32 = 5;
    pub const mask1: i32 = 6;
    pub const chars2: i32 = 7;
    pub const mask2: i32 = 8;
    pub const on_match1: i32 = 9;
    pub const on_match2: i32 = 10;
    pub const on_failure: i32 = 11;
}

pub static BytecodeOperandNames_59_kNames: rt::Const<array_string_view_12> = rt::Const::new(unsafe {
    array_string_view_12 { __elems_: [basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(1), __size_: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(12), __size_: 10, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(24), __size_: 10, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(36), __size_: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(47), __size_: 10, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(59), __size_: 6, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(67), __size_: 5, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(74), __size_: 6, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(82), __size_: 5, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(89), __size_: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(100), __size_: 9, _of: std::marker::PhantomData }, basic_string_view::<i8, char_traits_i8> { __data_: c"(cp_offset, advance_by, both_chars, both_mask, max_offset, chars1, mask1, chars2, mask2, on_match1, on_match2, on_failure)".as_ptr().add(111), __size_: 10, _of: std::marker::PhantomData }] }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_3 {
    pub _empty: u8,
}

impl BytecodeOperandNames_3 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_3_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_2::op_index_const(BytecodeOperandNames_3_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_3_Operand = i32;
pub mod bytecode_operand_names_3_operand {
    pub const register_index: i32 = 0;
    pub const cp_offset: i32 = 1;
}

pub static BytecodeOperandNames_3_kNames: rt::Const<array_string_view_2> = rt::Const::new(unsafe {
    array_string_view_2 {
        __elems_: [
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, cp_offset)".as_ptr().add(1),
                __size_: 14,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"(register_index, cp_offset)".as_ptr().add(17),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandNames_5 {
    pub _empty: u8,
}

impl BytecodeOperandNames_5 {
    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_5_Operand) -> basic_string_view<i8, char_traits_i8> {
        *array_string_view_1::op_index_const(BytecodeOperandNames_5_kNames.p(), op as usize)
    }
}

pub type BytecodeOperandNames_5_Operand = i32;
pub mod bytecode_operand_names_5_operand {
    pub const register_index: i32 = 0;
}

pub static BytecodeOperandNames_5_kNames: rt::Const<array_string_view_1> = rt::Const::new(unsafe {
    array_string_view_1 {
        __elems_: [basic_string_view::<i8, char_traits_i8> {
            __data_: c"(register_index)".as_ptr().add(1),
            __size_: 14,
            _of: std::marker::PhantomData,
        }],
    }
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_6a15d<const BC: u8, const OpTypes0: u8, const OpTypes1: u8> {
    pub _empty: u8,
}

pub type BytecodeOperandsBase_47_5_4 = detail_BytecodeOperandsBase_6a15d<47, 5, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_076af<const BC: u8, const OpTypes0: u8> {
    pub _empty: u8,
}

pub type BytecodeOperandsBase_9_7_5 = detail_BytecodeOperandsBase_6a15d<9, 7, 5>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_05177<const BC: u8, const OpTypes0: u8, const OpTypes1: u8> {
    pub _empty: u8,
}

pub type BytecodeOperandsBase_45_2_2_4 = detail_BytecodeOperandsBase_05177<45, 2, 2>;

pub type BytecodeOperandsBase_46_2_2_4 = detail_BytecodeOperandsBase_05177<46, 2, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_dbcd1<const BC: u8> {
    pub _empty: u8,
}

pub type BytecodeOperandsBase_43_2_4 = detail_BytecodeOperandsBase_6a15d<43, 2, 4>;

pub type BytecodeOperandsBase_32_5_4 = detail_BytecodeOperandsBase_6a15d<32, 5, 4>;

pub type BytecodeOperandsBase_38_4_10 = detail_BytecodeOperandsBase_6a15d<38, 4, 10>;

pub type BytecodeOperandsBase_20_3_4 = detail_BytecodeOperandsBase_6a15d<20, 3, 4>;

pub type BytecodeOperandsBase_22_3_2_4 = detail_BytecodeOperandsBase_05177<22, 3, 2>;

pub type BytecodeOperandsBase_28_3_4 = detail_BytecodeOperandsBase_6a15d<28, 3, 4>;

pub type BytecodeOperandsBase_25_3_3_4 = detail_BytecodeOperandsBase_05177<25, 3, 3>;

pub type BytecodeOperandsBase_27_3_4 = detail_BytecodeOperandsBase_6a15d<27, 3, 4>;

pub type BytecodeOperandsBase_26_3_3_4 = detail_BytecodeOperandsBase_05177<26, 3, 3>;

pub type BytecodeOperandsBase_44_2_4 = detail_BytecodeOperandsBase_6a15d<44, 2, 4>;

pub type BytecodeOperandsBase_33_5_4 = detail_BytecodeOperandsBase_6a15d<33, 5, 4>;

pub type BytecodeOperandsBase_48_7_4 = detail_BytecodeOperandsBase_6a15d<48, 7, 4>;

pub type BytecodeOperandsBase_51_7_4 = detail_BytecodeOperandsBase_6a15d<51, 7, 4>;

pub type BytecodeOperandsBase_49_7_4 = detail_BytecodeOperandsBase_6a15d<49, 7, 4>;

pub type BytecodeOperandsBase_52_7_4 = detail_BytecodeOperandsBase_6a15d<52, 7, 4>;

pub type BytecodeOperandsBase_50_7_4 = detail_BytecodeOperandsBase_6a15d<50, 7, 4>;

pub type BytecodeOperandsBase_53_7_4 = detail_BytecodeOperandsBase_6a15d<53, 7, 4>;

pub type BytecodeOperandsBase_21_3_4 = detail_BytecodeOperandsBase_6a15d<21, 3, 4>;

pub type BytecodeOperandsBase_23_3_2_4 = detail_BytecodeOperandsBase_05177<23, 3, 2>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_24_3_3_3_4 {
    pub _empty: u8,
}

pub type BytecodeOperandsBase_18_5_4 = detail_BytecodeOperandsBase_6a15d<18, 5, 4>;

pub type BytecodeOperandsBase_19_9_4 = detail_BytecodeOperandsBase_6a15d<19, 9, 4>;

pub type BytecodeOperandsBase_8_7_7 = detail_BytecodeOperandsBase_6a15d<8, 7, 7>;

pub type BytecodeOperandsBase_31_7_4 = detail_BytecodeOperandsBase_6a15d<31, 7, 4>;

pub type BytecodeOperandsBase_30_7_1_4 = detail_BytecodeOperandsBase_05177<30, 7, 1>;

pub type BytecodeOperandsBase_29_7_1_4 = detail_BytecodeOperandsBase_05177<29, 7, 1>;

pub type BytecodeOperandsBase_39_5_6_4 = detail_BytecodeOperandsBase_05177<39, 5, 6>;

pub type BytecodeOperandsBase_41_5_6_4 = detail_BytecodeOperandsBase_05177<41, 5, 6>;

pub type BytecodeOperandsBase_17_5_6_4 = detail_BytecodeOperandsBase_05177<17, 5, 6>;

pub type BytecodeOperandsBase_11_7_8 = detail_BytecodeOperandsBase_6a15d<11, 7, 8>;

pub type BytecodeOperandsBase_7_7_1 = detail_BytecodeOperandsBase_6a15d<7, 7, 1>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_03665<const BC: u8, const OpTypes2: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_d20ab<const BC: u8, const OpTypes3: u8> {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    pub _empty: u8,
}

pub type BytecodeOperandsBase_3_7_5 = detail_BytecodeOperandsBase_6a15d<3, 7, 5>;

pub const detail_kTotalSize_44dbf: i32 = detail_kSize_524a8;

pub const detail_kTotalSize_d2366: i32 = detail_kSize_0099a;

pub const detail_kTotalSize_e7351: i32 = detail_kSize_524a8;

pub const detail_kTotalSize_858e6: i32 = detail_BytecodeOperandsTraits_052d7::<2, 2>::kSize;

impl detail_BytecodeOperandsBase_076af<36, 0> {
    pub const kTotalSize: i32 = detail_kSize_0099a;

    #[inline]
    pub unsafe fn detail_Name_Operand_a9dcf(
        op: BytecodeOperandNames_36_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_36::Name(op)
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
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_5d417(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<36>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_d342(&mut BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

pub const detail_kTotalSize_9f062: i32 = detail_kSize_0099a;

pub const detail_kTotalSize_d9a2e: i32 = detail_kSize_c2d2b;

impl BytecodeOperandsBase_38_4_10 {
    pub const detail_kTotalSize_7dad5: i32 = detail_kSize_8c184;

    #[inline]
    pub unsafe fn detail_Name_Operand_516b5(
        op: BytecodeOperandNames_38_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_38::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_f4cff(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<38>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_77da(
            &mut detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295 { f },
            &raw const filtered_ops,
        );
    }

    /// Similar to ForEachOperand, but additionally provides the current index as
    /// a template argument. The index is a sequential index of operands.
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_8150d(
        f: *mut BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda,
    ) {
        BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda::detail_call_0_1_integer_sequence_usize_0_1_const_225_39b89(&BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda { f }, __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn Get_1(pc: *const u8, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn Get_1_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::internal_new_T_T_Zone_ptr_102_9f7c7(start, end, zone);
    }
}

pub const detail_kTotalSize_5033b: i32 = detail_kSize_524a8;

pub const detail_kTotalSize_e64aa: i32 = detail_kSize_c2d2b;

pub const detail_kTotalSize_6553f: i32 = detail_kSize_c2d2b;

pub const detail_kTotalSize_83e82: i32 = detail_kSize_524a8;

pub const detail_kTotalSize_2e33c: i32 = detail_kSize_524a8;

impl BytecodeOperandsBase_24_3_3_3_4 {
    pub const kTotalSize: i32 = detail_kSize_c2d2b;

    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_24_Operand) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_24::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_01f04(
        f: *mut BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_0e28(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f::<
                BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8613d(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<24>,
    ) {
        let filtered_ops = tuple_b53e { __base_: __tuple_impl_2e8e { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_b81b(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f::<
                RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<24>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda) {
        BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3(
            &BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda { f },
            __Cr_integer_sequence_6d1a1::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    /// Similar to above, but calls |f| only for operands of a given type.
    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<24>) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_01f04(
            &mut BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_19_9_4 {
    pub const detail_kTotalSize_227ae: i32 = detail_kSize_524a8;

    #[inline]
    pub unsafe fn detail_Name_Operand_4eff8(
        op: BytecodeOperandNames_19_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_19::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_efd65(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<19>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_5f4f(
            &mut detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_35cfb(
        f: *mut BytecodeWriter_Emit_19_c001_Lambda,
    ) {
        BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda::detail_call_0_1_integer_sequence_usize_0_1_const_225_6f8fd(&BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda { f }, __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }
}

impl BytecodeOperandsBase_8_7_7 {
    pub const detail_kTotalSize_411ea: i32 = detail_kSize_524a8;

    #[inline]
    pub unsafe fn detail_Name_Operand_3fae1(
        op: BytecodeOperandNames_8_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_8::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4dd07(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<8>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_e981(&mut BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_375ae(
        f: *mut BytecodeWriter_Emit_8_i32_i32_Lambda,
    ) {
        BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda::detail_call_0_1_integer_sequence_usize_0_1_const_225_33817(&BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda { f }, __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }
}

pub const detail_kTotalSize_8699f: i32 = detail_kSize_c2d2b;

pub const detail_kTotalSize_6f9c7: i32 = detail_kSize_c2d2b;

pub const detail_kTotalSize_7b7a8: i32 = detail_kSize_0099a;

impl BytecodeOperandsBase_11_7_8 {
    pub const detail_kTotalSize_6dc11: i32 = detail_kSize_524a8;

    #[inline]
    pub unsafe fn detail_Name_Operand_64702(
        op: BytecodeOperandNames_11_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_11::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_ce445(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<11>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_403e(&mut BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_1762c(
        f: *mut BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda,
    ) {
        BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda::detail_call_0_1_integer_sequence_usize_0_1_const_225_44c06(&BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda { f }, __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }
}

impl BytecodeOperandsBase_7_7_1 {
    pub const detail_kTotalSize_311e8: i32 = detail_kSize_524a8;

    #[inline]
    pub unsafe fn detail_Name_Operand_6e98b(
        op: BytecodeOperandNames_7_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_7::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_1aec5(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<7>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_c335(&mut BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_780d9(
        f: *mut BytecodeWriter_Emit_7_i32_i32_Lambda,
    ) {
        BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda::detail_call_0_1_integer_sequence_usize_0_1_const_225_57cfc(&BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda { f }, __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }
}

impl detail_BytecodeOperandsBase_03665<54, 10> {
    pub const detail_kTotalSize_55a23: i32 = detail_kSize_216bc;

    #[inline]
    pub unsafe fn detail_Name_Operand_39d33(
        op: BytecodeOperandNames_54_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_54::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_a176d(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<54>,
    ) {
        let filtered_ops = tuple_c3a7 { __base_: __Cr___tuple_impl_5f673 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_3ce6(
            &mut detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_1bc0e(
        f: *mut BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda,
    ) {
        BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda::detail_call_0_1_2_3_4_5_integer_sequence_usize_0_1_2_3_4_5_const_225_60362(&BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda { f }, integer_sequence_usize_0_1_2_3_4_5 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::internal_new_T_T_Zone_ptr_102_9f7c7(start, end, zone);
    }
}

impl detail_BytecodeOperandsBase_03665<56, 3> {
    pub const detail_kTotalSize_c7b4d: i32 = detail_BytecodeOperandsTraits_35d2d::<3>::kSize;

    #[inline]
    pub unsafe fn detail_Name_Operand_75c94(
        op: BytecodeOperandNames_56_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_56::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_17028(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<56>,
    ) {
        let filtered_ops = tuple_c3a7 { __base_: __Cr___tuple_impl_5f673 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_1a15(
            &mut detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_33fa9(
        f: *mut BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda,
    ) {
        BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda::detail_call_0_1_2_3_4_5_integer_sequence_usize_0_1_2_3_4_5_const_225_f3581(&BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda { f }, integer_sequence_usize_0_1_2_3_4_5 { _empty: 0 });
    }
}

impl detail_BytecodeOperandsBase_d20ab<55, 2> {
    pub const detail_kTotalSize_4f3f6: i32 = detail_kSize_8c184;

    #[inline]
    pub unsafe fn detail_Name_Operand_0914b(
        op: BytecodeOperandNames_55_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_55::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_da94c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<55>,
    ) {
        let filtered_ops = tuple_1b0e { __base_: __Cr___tuple_impl_880d1 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_a142(
            &mut detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_8110a(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_440fd<55>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_ef5cf::<55, 2>::detail_call_0_1_2_3_4_5_6_integer_sequence_usize_0_1_2_3_4_5_6_const_225_88830(&detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_ef5cf::<55, 2> { f }, __Cr_integer_sequence_67d9b::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }
}

impl detail_BytecodeOperandsBase_d20ab<57, 3> {
    pub const detail_kTotalSize_847d2: i32 = detail_kSize_8c184;

    #[inline]
    pub unsafe fn detail_Name_Operand_19e04(
        op: BytecodeOperandNames_57_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_57::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_893ad(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<57>,
    ) {
        let filtered_ops = tuple_1b0e { __base_: __Cr___tuple_impl_880d1 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_c805(
            &mut detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_Lambda_ref_223_0879e(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_440fd<57>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_ef5cf::<57, 3>::detail_call_0_1_2_3_4_5_6_integer_sequence_usize_0_1_2_3_4_5_6_const_225_0a1f6(&detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_ef5cf::<57, 3> { f }, __Cr_integer_sequence_67d9b::<usize> { _empty: 0, _of: std::marker::PhantomData });
    }
}

impl detail_BytecodeOperandsBase_d20ab<58, 10> {
    pub const detail_kTotalSize_ee875: i32 = detail_kSize_216bc;

    #[inline]
    pub unsafe fn detail_Name_Operand_2e134(
        op: BytecodeOperandNames_58_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_58::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_357ca(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<58>,
    ) {
        let filtered_ops = tuple_1b0e { __base_: __Cr___tuple_impl_880d1 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_0b99(
            &mut detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn Get_3(pc: *const u8, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn Get_3_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::internal_new_T_T_Zone_ptr_102_9f7c7(start, end, zone);
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_2_2_6_2_2_2_2_4_4_4::kSize;

    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_59_Operand) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_59::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_c851e(
        f: *mut BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_a5b0(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981::<
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_ccf0f(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<59>,
    ) {
        let filtered_ops = tuple_a53f { __base_: __tuple_impl_7230 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_d2f4(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981::<
                RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<59>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda) {
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5_6_7_8_9_10_11(&BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda { f }, integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11 { _empty: 0 });
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<59>) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_c851e(
            &mut BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1 {
    pub const kTotalSize: i32 = BytecodeOperandsTraits_5_5_10_6_4_5_2_2_47d6::kSize;

    #[inline]
    pub unsafe fn Name(op: BytecodeOperandNames_60_Operand) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_60::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_99a16(
        f: *mut BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
    ) {
        let filtered_ops = tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_8d27(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1::<
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_bd361(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<60>,
    ) {
        let filtered_ops = tuple_8601 { __base_: __tuple_impl_1cb3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_05c5(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1::<
                RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<60>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandWithIndex_Lambda(f: *mut BytecodeWriter_Emit_60_i32_i32_68af_Lambda) {
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda::call_0_1_2_3_4_5_6_7_bf24(
            &BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda { f },
            integer_sequence_usize_0_1_2_3_4_8db0 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<60>) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_99a16(
            &mut BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda { f },
        );
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }

    #[inline]
    pub unsafe fn Get_2(pc: *const u8, no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>) -> *const u8 {
        let offset: i32 = 8;
        pc.offset(offset as isize)
    }

    #[inline]
    pub unsafe fn Get_2_DirectHandle_TrustedByteArray(
        ret: *mut ZoneVector<u8>,
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) {
        let op_offset: i32 = 8;
        let start = PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
            bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_TrustedByteArray_4388,
        )
        .offset(offset as isize)
        .offset(op_offset as isize) as *const u8;
        let end = start.add(16);
        *ret = ZoneVector::<u8>::internal_new_T_T_Zone_ptr_102_9f7c7(start, end, zone);
    }
}

impl BytecodeOperandsBase_47_5_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_baf59(
        op: BytecodeOperandNames_47_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_47::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_3c2fa(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<47>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_1510(
            &mut detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529 { f },
            &raw const filtered_ops,
        );
    }
}

impl detail_BytecodeOperandsBase_076af<15, 5> {
    #[inline]
    pub unsafe fn detail_Name_Operand_c59a8(
        op: BytecodeOperandNames_15_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_15::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_de5db(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<15>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_75a3(&mut BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_9_7_5 {
    #[inline]
    pub unsafe fn detail_Name_Operand_fc829(
        op: BytecodeOperandNames_9_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_9::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8bcb1(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<9>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_e7cd(&mut BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_45_2_2_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_4c129(
        op: BytecodeOperandNames_45_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_45::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_c501a(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<45>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_9614(
            &mut detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_46_2_2_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_5faef(
        op: BytecodeOperandNames_46_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_46::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_80d80(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<46>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_3a19(
            &mut detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_43_2_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_82238(
        op: BytecodeOperandNames_43_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_43::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_6eaf9(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<43>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_5579(
            &mut detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_32_5_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_250c5(
        op: BytecodeOperandNames_32_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_32::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_5bc86(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<32>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_f7d3(
            &mut detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_20_3_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_ccffb(
        op: BytecodeOperandNames_20_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_20::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_c546b(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<20>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_e54a(
            &mut detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_22_3_2_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_8e9c6(
        op: BytecodeOperandNames_22_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_22::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_a75b3(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<22>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_5104(
            &mut detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_28_3_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_2c2e3(
        op: BytecodeOperandNames_28_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_28::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_2628a(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<28>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_688f(
            &mut detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_25_3_3_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_8adff(
        op: BytecodeOperandNames_25_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_25::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_beb27(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<25>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_c5da(
            &mut detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_27_3_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_c9132(
        op: BytecodeOperandNames_27_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_27::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_8b2fe(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<27>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_bb81(
            &mut detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_26_3_3_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_e3f30(
        op: BytecodeOperandNames_26_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_26::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4cf8b(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<26>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_afb4(
            &mut detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009 { f },
            &raw const filtered_ops,
        );
    }
}

impl detail_BytecodeOperandsBase_076af<34, 4> {
    #[inline]
    pub unsafe fn detail_Name_Operand_34429(
        op: BytecodeOperandNames_34_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_34::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_baedb(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<34>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_cc98(
            &mut detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_44_2_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_67522(
        op: BytecodeOperandNames_44_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_44::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_b90c8(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<44>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_d8e3(
            &mut detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_33_5_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_29577(
        op: BytecodeOperandNames_33_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_33::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_1f5a7(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<33>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_5997(
            &mut detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_48_7_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_31706(
        op: BytecodeOperandNames_48_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_48::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_ae8d6(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<48>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_720e(
            &mut detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_51_7_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_08ebe(
        op: BytecodeOperandNames_51_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_51::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_42093(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<51>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_2ef8(
            &mut detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_49_7_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_703a6(
        op: BytecodeOperandNames_49_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_49::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_93c03(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<49>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_9b8e(
            &mut detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_52_7_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_cbe44(
        op: BytecodeOperandNames_52_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_52::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_cd56f(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<52>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_88ba(
            &mut detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_50_7_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_07fe6(
        op: BytecodeOperandNames_50_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_50::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_923f8(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<50>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_b3ed(
            &mut detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_53_7_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_c69e3(
        op: BytecodeOperandNames_53_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_53::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_f4f37(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<53>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_dd6d(
            &mut detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_21_3_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_d5b6d(
        op: BytecodeOperandNames_21_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_21::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_fbd27(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<21>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_0ba0(
            &mut detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_23_3_2_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_023bd(
        op: BytecodeOperandNames_23_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_23::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_66372(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<23>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_cace(
            &mut detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_18_5_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_e42ff(
        op: BytecodeOperandNames_18_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_18::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_0032c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<18>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_4887(
            &mut detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16 { f },
            &raw const filtered_ops,
        );
    }
}

impl detail_BytecodeOperandsBase_076af<16, 4> {
    #[inline]
    pub unsafe fn detail_Name_Operand_ad000(
        op: BytecodeOperandNames_16_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_16::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4f58c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<16>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_b44f(
            &mut detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_31_7_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_d334b(
        op: BytecodeOperandNames_31_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_31::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_47233(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<31>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_a725(
            &mut detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_30_7_1_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_8dc96(
        op: BytecodeOperandNames_30_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_30::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_e152c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<30>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_8d54(
            &mut detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_29_7_1_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_43047(
        op: BytecodeOperandNames_29_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_29::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_3a58f(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<29>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_8cd0(
            &mut detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99 { f },
            &raw const filtered_ops,
        );
    }
}

impl BytecodeOperandsBase_39_5_6_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_af866(
        op: BytecodeOperandNames_39_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_39::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4ab86(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<39>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_83d0(
            &mut detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118 { f },
            &raw const filtered_ops,
        );
    }
}

impl detail_BytecodeOperandsBase_076af<40, 5> {
    #[inline]
    pub unsafe fn detail_Name_Operand_5f850(
        op: BytecodeOperandNames_40_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_40::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_9ee17(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<40>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_9927(&mut BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_41_5_6_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_78283(
        op: BytecodeOperandNames_41_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_41::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_e174b(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<41>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_5116(
            &mut detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf { f },
            &raw const filtered_ops,
        );
    }
}

impl detail_BytecodeOperandsBase_076af<42, 5> {
    #[inline]
    pub unsafe fn detail_Name_Operand_dc168(
        op: BytecodeOperandNames_42_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_42::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_e3cb0(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<42>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_6032(&mut BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_17_5_6_4 {
    #[inline]
    pub unsafe fn detail_Name_Operand_87926(
        op: BytecodeOperandNames_17_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_17::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_49d87(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<17>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_4313(
            &mut detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504 { f },
            &raw const filtered_ops,
        );
    }
}

impl detail_BytecodeOperandsBase_076af<37, 5> {
    #[inline]
    pub unsafe fn detail_Name_Operand_cd491(
        op: BytecodeOperandNames_37_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_37::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_a5a2c(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<37>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_829d(&mut BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl detail_BytecodeOperandsBase_076af<12, 7> {
    #[inline]
    pub unsafe fn detail_Name_Operand_46640(
        op: BytecodeOperandNames_12_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_12::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_9b810(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<12>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_59e6(&mut BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl detail_BytecodeOperandsBase_076af<2, 4> {
    #[inline]
    pub unsafe fn detail_Name_Operand_52f08(
        op: BytecodeOperandNames_2_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_2::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_12455(
        f: *mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<2>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_40ea(
            &mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204 { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4643e(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<2>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_589c(
            &mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e { f },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType_4_Lambda_ref(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<2>) {
        Self::detail_ForEachOperand_Lambda_Lambda_ref_214_12455(
            &mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b::<2> { f },
        );
    }
}

impl detail_BytecodeOperandsBase_076af<4, 7> {
    #[inline]
    pub unsafe fn detail_Name_Operand_b4490(
        op: BytecodeOperandNames_4_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_4::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_4a5e5(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<4>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_1a9e(&mut BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl detail_BytecodeOperandsBase_076af<6, 7> {
    #[inline]
    pub unsafe fn detail_Name_Operand_b6132(
        op: BytecodeOperandNames_6_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_6::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_9e06b(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<6>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_17bb(&mut BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl detail_BytecodeOperandsBase_076af<35, 5> {
    #[inline]
    pub unsafe fn detail_Name_Operand_7c3db(
        op: BytecodeOperandNames_35_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_35::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_653cf(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<35>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_c79f(&mut BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl BytecodeOperandsBase_3_7_5 {
    #[inline]
    pub unsafe fn detail_Name_Operand_5a844(
        op: BytecodeOperandNames_3_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_3::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_37ebb(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<3>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        apply_Lambda_3fb1(&mut BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl detail_BytecodeOperandsBase_076af<5, 7> {
    #[inline]
    pub unsafe fn detail_Name_Operand_5b09d(
        op: BytecodeOperandNames_5_Operand,
    ) -> basic_string_view<i8, char_traits_i8> {
        BytecodeOperandNames_5::Name(op)
    }

    #[inline]
    pub unsafe fn detail_ForEachOperand_Lambda_Lambda_ref_214_711b4(
        f: *mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<5>,
    ) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        apply_Lambda_fe77(&mut BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda { f }, &raw const filtered_ops);
    }
}

impl<const BC: u8, const OpTypes0: u8, const OpTypes1: u8> detail_BytecodeOperandsBase_6a15d<BC, OpTypes0, OpTypes1> {
    #[inline]
    pub unsafe fn ForEachOperand<const N: i32>(
        f: *mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<BC, OpTypes0, OpTypes1>,
    ) {
        let filtered_ops = tuple_e09b { __base_: __Cr___tuple_impl_a259d { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_19b2b::<BC, OpTypes0, OpTypes1, N>(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3::<
                BC,
                OpTypes0,
                OpTypes1,
                detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<BC, OpTypes0, OpTypes1>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType<const N: i32>(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>) {
        Self::ForEachOperand::<N>(&mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d::<
            BC,
            OpTypes0,
            OpTypes1,
        > {
            f,
        });
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OpTypes0: u8, const OpTypes1: u8> detail_BytecodeOperandsBase_05177<BC, OpTypes0, OpTypes1> {
    #[inline]
    pub unsafe fn ForEachOperand<const N: i32>(
        f: *mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<BC, OpTypes0, OpTypes1>,
    ) {
        let filtered_ops = tuple_ab11 { __base_: __Cr___tuple_impl_4d5b3 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_82b0d::<BC, OpTypes0, OpTypes1, N>(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685::<
                BC,
                OpTypes0,
                OpTypes1,
                detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<BC, OpTypes0, OpTypes1>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType<const N: i32>(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>) {
        Self::ForEachOperand::<N>(&mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1::<
            BC,
            OpTypes0,
            OpTypes1,
        > {
            f,
        });
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_076af<BC, 4> {
    #[inline]
    pub unsafe fn ForEachOperand(f: *mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<BC>) {
        let filtered_ops = __Cr_tuple_3e009 { __base_: __Cr___tuple_impl_44bd7 { _empty: 0 } };
        __Cr_apply_Lambda_ref_tuple_integral_constant_Operand_0_re_ebc93::<BC>(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd::<
                BC,
                4,
                detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<BC>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_75fe3(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, *mut Label>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b::<
            BC,
            4,
            regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, *mut Label>,
        >::detail_call_integer_sequence_usize_0_const_225_b34f9(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b::<
                BC,
                4,
                regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, *mut Label>,
            > {
                f,
            },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType(f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>) {
        Self::ForEachOperand(&mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b::<BC> { f });
    }
}

impl<const BC: u8, const OpTypes2: u8> detail_BytecodeOperandsBase_03665<BC, OpTypes2> {
    #[inline]
    pub unsafe fn ForEachOperand<const N: i32, const M: i32>(
        f: *mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<BC, OpTypes2>,
    ) {
        let filtered_ops = tuple_c3a7 { __base_: __Cr___tuple_impl_5f673 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_5cc45::<BC, OpTypes2, N, M>(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad::<
                BC,
                OpTypes2,
                detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<BC, OpTypes2>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType<const N: i32, const M: i32>(
        f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>,
    ) {
        Self::ForEachOperand::<N, M>(&mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59::<
            BC,
            OpTypes2,
        > {
            f,
        });
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8, const OpTypes3: u8> detail_BytecodeOperandsBase_d20ab<BC, OpTypes3> {
    #[inline]
    pub unsafe fn ForEachOperand<const N: i32, const M: i32>(
        f: *mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<BC, OpTypes3>,
    ) {
        let filtered_ops = tuple_1b0e { __base_: __Cr___tuple_impl_880d1 { _empty: 0 }, _of: std::marker::PhantomData };
        __Cr_apply_Lambda_ref_T_1370_ba005::<BC, OpTypes3, N, M>(
            &mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b::<
                BC,
                OpTypes3,
                detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<BC, OpTypes3>,
            > {
                f,
            },
            &raw const filtered_ops,
        );
    }

    #[inline]
    pub unsafe fn ForEachOperandOfType<const N: i32, const M: i32>(
        f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>,
    ) {
        Self::ForEachOperand::<N, M>(&mut detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3::<
            BC,
            OpTypes3,
        > {
            f,
        });
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<const BC: u8, const OpTypes0: u8, Func> {
    pub f: *mut Func,
}

pub type BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        5,
        7,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<5>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
    const BC: u8,
    const OpTypes0: u8,
    const OpTypes1: u8,
    Func,
> {
    pub f: *mut Func,
}

pub type detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_5035f =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        31,
        7,
        4,
        BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
    const BC: u8,
    const OpTypes0: u8,
    const OpTypes1: u8,
    Func,
> {
    pub f: *mut Func,
}

pub type detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_a37dc =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        39,
        5,
        6,
        BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_6db11 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        48,
        7,
        4,
        BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_f809c =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        26,
        3,
        3,
        BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        45,
        2,
        2,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<45>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<const BC: u8, const OpTypes3: u8, Func> {
    pub f: *mut Func,
}

pub type detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_aa955 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        58,
        10,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<58, 10>,
    >;

pub type detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        28,
        3,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<28>,
    >;

pub type BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        12,
        7,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<12>,
    >;

pub type BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        37,
        5,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<37>,
    >;

pub type detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_fd134 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        22,
        3,
        2,
        BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        36,
        0,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<36>,
    >;

pub type detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_34419 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        49,
        7,
        4,
        BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        19,
        9,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<19>,
    >;

pub type detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        27,
        3,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<27>,
    >;

pub type detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_2b98f =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        28,
        3,
        4,
        BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_83b9f =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        57,
        3,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<57, 3>,
    >;

pub type detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_c09bc =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        32,
        5,
        4,
        BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        18,
        5,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<18>,
    >;

pub type detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_5e21c =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        19,
        9,
        4,
        BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<const BC: u8, const OpTypes2: u8, Func> {
    pub f: *mut Func,
}

pub type detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        54,
        10,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<54>,
    >;

pub type BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        6,
        7,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<6>,
    >;

pub type detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_0196c =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        34,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<34>,
    >;

pub type detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_05d5c =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        54,
        10,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<54, 10>,
    >;

pub type detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        25,
        3,
        3,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<25>,
    >;

pub type detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        22,
        3,
        2,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<22>,
    >;

pub type BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        40,
        5,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<40>,
    >;

pub type detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        47,
        5,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<47>,
    >;

pub type detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_49620 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        46,
        2,
        2,
        BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        11,
        7,
        8,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<11>,
    >;

pub type detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_3fdd6 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        41,
        5,
        6,
        BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        50,
        7,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<50>,
    >;

pub type BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        35,
        5,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<35>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f<Func> {
    pub f: *mut Func,
}

pub type BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        15,
        5,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<15>,
    >;

pub type detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        23,
        3,
        2,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<23>,
    >;

pub type detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        43,
        2,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<43>,
    >;

pub type detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_88e69 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        55,
        2,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<55, 2>,
    >;

pub type detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        38,
        4,
        10,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<38>,
    >;

pub type detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_98058 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        23,
        3,
        2,
        BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        3,
        7,
        5,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<3>,
    >;

pub type detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_bf769 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        18,
        5,
        4,
        BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_babbb =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        56,
        3,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<56, 3>,
    >;

pub type detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        56,
        3,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<56>,
    >;

pub type BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        42,
        5,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<42>,
    >;

pub type detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        31,
        7,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<31>,
    >;

pub type detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_1c73a =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        47,
        5,
        4,
        BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        48,
        7,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<48>,
    >;

pub type detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        21,
        3,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<21>,
    >;

pub type detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_c39d2 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        25,
        3,
        3,
        BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        34,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<34>,
    >;

pub type detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        30,
        7,
        1,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<30>,
    >;

pub type detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        29,
        7,
        1,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<29>,
    >;

pub type BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        4,
        7,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<4>,
    >;

pub type detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        39,
        5,
        6,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<39>,
    >;

pub type detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        53,
        7,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<53>,
    >;

pub type detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_61e28 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        43,
        2,
        4,
        BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        57,
        3,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<57>,
    >;

pub type detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        58,
        10,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<58>,
    >;

pub type detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_12f2b =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        30,
        7,
        1,
        BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        41,
        5,
        6,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<41>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981<Func> {
    pub f: *mut Func,
}

pub type detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_a03fd =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        16,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<16>,
    >;

pub type detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_6af83 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        50,
        7,
        4,
        BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        52,
        7,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<52>,
    >;

pub type detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_08fe5 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        20,
        3,
        4,
        BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_ec200 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        17,
        5,
        6,
        BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_a204d =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        38,
        4,
        10,
        BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        55,
        2,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<55>,
    >;

pub type detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        26,
        3,
        3,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<26>,
    >;

pub type detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        16,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<16>,
    >;

pub type detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_afe65 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        27,
        3,
        4,
        BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_bc159 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        21,
        3,
        4,
        BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        8,
        7,
        7,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<8>,
    >;

pub type detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        20,
        3,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<20>,
    >;

pub type detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        51,
        7,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<51>,
    >;

pub type BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        9,
        7,
        5,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<9>,
    >;

pub type detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        33,
        5,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<33>,
    >;

pub type detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_77ccb =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        51,
        7,
        4,
        BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        2,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<2>,
    >;

pub type detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_10b39 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        33,
        5,
        4,
        BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        7,
        7,
        1,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<7>,
    >;

pub type detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_40272 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        53,
        7,
        4,
        BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        44,
        2,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<44>,
    >;

pub type detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        32,
        5,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<32>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1<Func> {
    pub f: *mut Func,
}

pub type detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        2,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<2>,
    >;

pub type detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        46,
        2,
        2,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<46>,
    >;

pub type detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_8b7bc =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        45,
        2,
        2,
        BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        49,
        7,
        4,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<49>,
    >;

pub type detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_ecb30 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        29,
        7,
        1,
        BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_c2b5a =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        52,
        7,
        4,
        BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_ce3b0 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        44,
        2,
        4,
        BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >;

pub type detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504 =
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        17,
        5,
        6,
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<17>,
    >;

impl<const BC: u8, const OpTypes0: u8, const OpTypes1: u8>
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_6f8f3<
        BC,
        OpTypes0,
        OpTypes1,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<BC, OpTypes0, OpTypes1>,
    >
{
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d::<BC, OpTypes0, OpTypes1>::call::<N>(
            (*this).f,
        );
    }
}

impl detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529 {
    #[inline]
    pub unsafe fn call_5684(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<47>::regexp_call_0_const_64_f43df((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<47>::regexp_call_1_const_64_ff7dd((*this).f);
    }
}

impl BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_b2df2(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<15>::regexp_call_0_const_64_d7a3f((*this).f);
    }
}

impl BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_e7d1(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<9>::regexp_call_0_const_64_f14e5((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<9>::regexp_call_1_const_64_1d525((*this).f);
    }
}

impl<const BC: u8, const OpTypes0: u8, const OpTypes1: u8>
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_54685<
        BC,
        OpTypes0,
        OpTypes1,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<BC, OpTypes0, OpTypes1>,
    >
{
    #[inline]
    pub unsafe fn call<const N: i32>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1::<BC, OpTypes0, OpTypes1>::call::<N>(
            (*this).f,
        );
    }
}

impl detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a {
    #[inline]
    pub unsafe fn call_47d4(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<45>::regexp_call_const_64_3038f::<0, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<45>::regexp_call_const_64_3038f::<1, 8>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<45>::regexp_call_const_64_3038f::<2, 12>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163 {
    #[inline]
    pub unsafe fn call_ca57(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<46>::regexp_call_const_64_8c833::<0, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<46>::regexp_call_const_64_8c833::<1, 8>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<46>::regexp_call_const_64_8c833::<2, 12>((*this).f);
    }
}

impl BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_da998(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<36>::regexp_call_0_const_64_a858b((*this).f);
    }
}

impl detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0 {
    #[inline]
    pub unsafe fn call_aa7b(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<43>::regexp_call_const_64_0b71b::<0, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<43>::regexp_call_const_64_0b71b::<1, 8>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27 {
    #[inline]
    pub unsafe fn call_887d(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<32>::regexp_call_0_const_64_8ff63((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<32>::regexp_call_1_const_64_df9a9((*this).f);
    }
}

impl detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295 {
    #[inline]
    pub unsafe fn call_9f1b(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<38>::regexp_call_0_const_64_74158((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<38>::regexp_call_1_const_64_34989((*this).f);
    }
}

impl detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f {
    #[inline]
    pub unsafe fn call_df66(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<20>::regexp_call_0_const_64_a7024((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<20>::regexp_call_1_const_64_89f96((*this).f);
    }
}

impl detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992 {
    #[inline]
    pub unsafe fn call_0d72(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<22>::regexp_call_0_const_64_94760((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<22>::regexp_call_const_64_636e7::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<22>::regexp_call_const_64_636e7::<2, 8>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96 {
    #[inline]
    pub unsafe fn call_079c(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<28>::regexp_call_0_const_64_cbdc9((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<28>::regexp_call_1_const_64_087ce((*this).f);
    }
}

impl detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914 {
    #[inline]
    pub unsafe fn call_5492(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<25>::regexp_call_const_64_b0237::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<25>::regexp_call_const_64_b0237::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<25>::regexp_call_2_const_64_a94b7((*this).f);
    }
}

impl detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1 {
    #[inline]
    pub unsafe fn call_5da6(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<27>::regexp_call_0_const_64_d6c5c((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<27>::regexp_call_1_const_64_16bc3((*this).f);
    }
}

impl detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009 {
    #[inline]
    pub unsafe fn call_887d(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<26>::regexp_call_const_64_0d2ff::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<26>::regexp_call_const_64_0d2ff::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<26>::regexp_call_2_const_64_580d7((*this).f);
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_38abd<
        BC,
        4,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<BC>,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, ops: integral_constant<i32>) {
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b::<BC>::call((*this).f);
    }
}

impl detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_fa034(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<34>::regexp_call_0_const_64_f6aee((*this).f);
    }
}

impl detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0 {
    #[inline]
    pub unsafe fn call_b7d0(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<44>::regexp_call_const_64_368d5::<0, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<44>::regexp_call_const_64_368d5::<1, 8>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a {
    #[inline]
    pub unsafe fn call_88cb(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<33>::regexp_call_0_const_64_19135((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<33>::regexp_call_1_const_64_e9a25((*this).f);
    }
}

impl detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0 {
    #[inline]
    pub unsafe fn call_6a1d(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<48>::regexp_call_0_const_64_51bef((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<48>::regexp_call_1_const_64_e3386((*this).f);
    }
}

impl detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb {
    #[inline]
    pub unsafe fn call_b151(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<51>::regexp_call_0_const_64_fe458((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<51>::regexp_call_1_const_64_361be((*this).f);
    }
}

impl detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c {
    #[inline]
    pub unsafe fn call_2c80(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<49>::regexp_call_0_const_64_83c48((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<49>::regexp_call_1_const_64_e69f8((*this).f);
    }
}

impl detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04 {
    #[inline]
    pub unsafe fn call_f699(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<52>::regexp_call_0_const_64_b70b2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<52>::regexp_call_1_const_64_ea01f((*this).f);
    }
}

impl detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6 {
    #[inline]
    pub unsafe fn call_8acb(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<50>::regexp_call_0_const_64_c10a1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<50>::regexp_call_1_const_64_1810e((*this).f);
    }
}

impl detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2 {
    #[inline]
    pub unsafe fn call_5837(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<53>::regexp_call_0_const_64_eb442((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<53>::regexp_call_1_const_64_f192e((*this).f);
    }
}

impl detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2 {
    #[inline]
    pub unsafe fn call_1d77(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<21>::regexp_call_0_const_64_2b404((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<21>::regexp_call_1_const_64_1d97b((*this).f);
    }
}

impl detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692 {
    #[inline]
    pub unsafe fn call_275e(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<23>::regexp_call_0_const_64_2eeee((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<23>::regexp_call_const_64_c8bab::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<23>::regexp_call_const_64_c8bab::<2, 8>((*this).f);
    }
}

impl
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f<
        BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >
{
    #[inline]
    pub unsafe fn call_9d81(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
    ) {
        BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call_3((*this).f);
    }
}

impl
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f<RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<24>>
{
    #[inline]
    pub unsafe fn call_7069(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<24>::regexp_call_const_64_64271::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<24>::regexp_call_const_64_64271::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<24>::regexp_call_const_64_64271::<2, 6>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<24>::regexp_call_3_const_64_3c342((*this).f);
    }
}

impl detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16 {
    #[inline]
    pub unsafe fn call_8291(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<18>::regexp_call_0_const_64_13253((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<18>::regexp_call_1_const_64_60c79((*this).f);
    }
}

impl detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4 {
    #[inline]
    pub unsafe fn call_e0a6(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<19>::regexp_call_0_const_64_f37c0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<19>::regexp_call_1_const_64_86829((*this).f);
    }
}

impl BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_a265(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<8>::regexp_call_const_64_bca0f::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<8>::regexp_call_const_64_bca0f::<1, 4>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1 {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_d453c(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<16>::regexp_call_0_const_64_8b1ce((*this).f);
    }
}

impl detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca {
    #[inline]
    pub unsafe fn call_3256(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<31>::regexp_call_0_const_64_3d8da((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<31>::regexp_call_1_const_64_536ad((*this).f);
    }
}

impl detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24 {
    #[inline]
    pub unsafe fn call_2dfc(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<30>::regexp_call_0_const_64_d9331((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<30>::regexp_call_1_const_64_86bce((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<30>::regexp_call_2_const_64_35a89((*this).f);
    }
}

impl detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99 {
    #[inline]
    pub unsafe fn call_cd7f(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<29>::regexp_call_0_const_64_d2948((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<29>::regexp_call_1_const_64_9170f((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<29>::regexp_call_2_const_64_0745f((*this).f);
    }
}

impl detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118 {
    #[inline]
    pub unsafe fn call_1dff(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<39>::regexp_call_0_const_64_73de2((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<39>::regexp_call_1_const_64_b72a0((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<39>::regexp_call_2_const_64_86a1b((*this).f);
    }
}

impl BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_b2a5b(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<40>::regexp_call_0_const_64_a740d((*this).f);
    }
}

impl detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf {
    #[inline]
    pub unsafe fn call_a738(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<41>::regexp_call_0_const_64_31074((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<41>::regexp_call_1_const_64_e3387((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<41>::regexp_call_2_const_64_5e5d8((*this).f);
    }
}

impl BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_3fb9f(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<42>::regexp_call_0_const_64_8755b((*this).f);
    }
}

impl detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504 {
    #[inline]
    pub unsafe fn call_db79(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<17>::regexp_call_0_const_64_bdf3b((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<17>::regexp_call_1_const_64_d3d9d((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<17>::regexp_call_2_const_64_5f7a8((*this).f);
    }
}

impl BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_d2f76(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<37>::regexp_call_0_const_64_4edea((*this).f);
    }
}

impl BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_30343(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<12>::regexp_call_0_const_64_49156((*this).f);
    }
}

impl detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204 {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_ff639(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b::<2>::call_0((*this).f);
    }
}

impl detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_4cdaf(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<2>::regexp_call_0_const_64_6f6b3((*this).f);
    }
}

impl BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0ea8(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<11>::regexp_call_0_const_64_16c6c((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<11>::regexp_call_1_const_64_fd31f((*this).f);
    }
}

impl BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_6ffe6(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<4>::regexp_call_0_const_64_93186((*this).f);
    }
}

impl BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_fcf4c(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<6>::regexp_call_0_const_64_2e019((*this).f);
    }
}

impl BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_fed43(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<35>::regexp_call_0_const_64_a7d0f((*this).f);
    }
}

impl BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_3466(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<7>::regexp_call_0_const_64_f5de5((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<7>::regexp_call_1_const_64_652f9((*this).f);
    }
}

impl<const BC: u8, const OpTypes2: u8>
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_b08ad<
        BC,
        OpTypes2,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<BC, OpTypes2>,
    >
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59::<BC, OpTypes2>::call::<N>((*this).f);
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59::<BC, OpTypes2>::call::<M>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2 {
    #[inline]
    pub unsafe fn call_2440(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<54>::regexp_call_const_64_7faa3::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<54>::regexp_call_const_64_7faa3::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<54>::regexp_call_2_const_64_fa932((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<54>::regexp_call_3_const_64_a3433((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<54>::regexp_call_const_64_4b213::<4, 28>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<54>::regexp_call_const_64_4b213::<5, 32>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f {
    #[inline]
    pub unsafe fn call_cb5d(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<56>::regexp_call_const_64_4dec3::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<56>::regexp_call_const_64_4dec3::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<56>::regexp_call_2_const_64_9871a((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<56>::regexp_call_3_const_64_9e872((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<56>::regexp_call_const_64_c13f7::<4, 12>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<56>::regexp_call_const_64_c13f7::<5, 16>((*this).f);
    }
}

impl<const BC: u8, const OpTypes3: u8>
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_83e3b<
        BC,
        OpTypes3,
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<BC, OpTypes3>,
    >
{
    #[inline]
    pub unsafe fn call<const N: i32, const M: i32>(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3::<BC, OpTypes3>::call::<N>((*this).f);
        detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3::<BC, OpTypes3>::call::<M>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad {
    #[inline]
    pub unsafe fn call_c746(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55>::regexp_call_const_64_4e1bf::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55>::regexp_call_const_64_4e1bf::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55>::regexp_call_2_const_64_6d90b((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55>::regexp_call_const_64_9806b::<3, 8>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55>::regexp_call_4_const_64_4dc15((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55>::regexp_call_const_64_9806b::<5, 16>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55>::regexp_call_const_64_9806b::<6, 20>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26 {
    #[inline]
    pub unsafe fn call_e268(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57>::regexp_call_const_64_12e33::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57>::regexp_call_const_64_12e33::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57>::regexp_call_const_64_2beeb::<2, 6>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57>::regexp_call_const_64_2beeb::<3, 8>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57>::regexp_call_4_const_64_ed5aa((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57>::regexp_call_const_64_e00bd::<5, 16>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57>::regexp_call_const_64_e00bd::<6, 20>((*this).f);
    }
}

impl detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e {
    #[inline]
    pub unsafe fn call_35ab(
        this: *const Self,
        ops: integral_constant<i32>,
        ops_2: integral_constant<i32>,
        ops_3: integral_constant<i32>,
        ops_4: integral_constant<i32>,
        ops_5: integral_constant<i32>,
        ops_6: integral_constant<i32>,
        ops_7: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58>::regexp_call_const_64_632a1::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58>::regexp_call_const_64_632a1::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58>::regexp_call_2_const_64_b1cf8((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58>::regexp_call_3_const_64_0c3b1((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58>::regexp_call_4_const_64_7c932((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58>::regexp_call_const_64_23ca5::<5, 28>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58>::regexp_call_const_64_23ca5::<6, 32>((*this).f);
    }
}

impl
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981<
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >
{
    #[inline]
    pub unsafe fn call_9cd9(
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
    ) {
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call::<36>((*this).f);
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call::<40>((*this).f);
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda::call::<44>((*this).f);
    }
}

impl
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981<RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<59>>
{
    #[inline]
    pub unsafe fn call_2e6b(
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
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_0b681::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_0b681::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<2, 8>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<3, 12>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_4_const_64_9d084((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<5, 20>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<6, 24>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<7, 28>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<8, 32>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<9, 36>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<10, 40>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59>::regexp_call_const_64_09af3::<11, 44>((*this).f);
    }
}

impl
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1<
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >
{
    #[inline]
    pub unsafe fn call_a6df(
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
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call::<28>((*this).f);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call::<64>((*this).f);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call::<76>((*this).f);
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda::call::<88>((*this).f);
    }
}

impl
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1<RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<60>>
{
    #[inline]
    pub unsafe fn call_a4a6(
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
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3b2a1::<0, 2>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3b2a1::<1, 4>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_2_const_64_4439c((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_923b3::<3, 24>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<4, 28>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3b2a1::<5, 32>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<6, 36>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<7, 40>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3b2a1::<8, 44>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_923b3::<9, 48>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3b2a1::<10, 52>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<11, 56>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<12, 60>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<13, 64>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<14, 68>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<15, 72>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<16, 76>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<17, 80>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<18, 84>((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60>::regexp_call_const_64_3a5b7::<19, 88>((*this).f);
    }
}

impl BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_36c4(this: *const Self, ops: integral_constant<i32>, ops_2: integral_constant<i32>) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<3>::regexp_call_0_const_64_7c76c((*this).f);
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<3>::regexp_call_1_const_64_5af64((*this).f);
    }
}

impl BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_c298b(
        this: *const Self,
        ops: integral_constant<i32>,
    ) {
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<5>::regexp_call_0_const_64_d863b((*this).f);
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_6a15d<BC, 5, 4> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_9201b(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
            BC,
            5,
            4,
            regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
        >::detail_call_integer_sequence_usize_0_1_const_225_c1e0d(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
                BC,
                5,
                4,
                regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
            > {
                f,
            },
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8, const OpTypes0: u8> detail_BytecodeOperandsBase_076af<BC, OpTypes0> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_f34cb(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b::<
            BC,
            OpTypes0,
            regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
        >::detail_call_integer_sequence_usize_0_const_225_e9f2d(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b::<
                BC,
                OpTypes0,
                regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
            > {
                f,
            },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Get<T: Copy, const N: i32>(
        pc: *const u8,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> T {
        let offset: i32 = N;
        *(pc.offset(offset as isize) as *const T)
    }

    #[inline]
    pub unsafe fn Get_DirectHandle_TrustedByteArray<T: Copy, const N: i32>(
        bytecode: DirectHandle<TrustedByteArray>,
        offset: i32,
        zone: *mut Zone,
    ) -> T {
        // Basic operand types won't allocate, so we can always fallback to the
        // GC-unsafe version.
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        Self::Get::<T, N>(
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                bytecode.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            )
            .offset(offset as isize),
            no_gc,
        )
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_6a15d<BC, 7, 5> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_1bc03(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, i32, __tuple_impl_8f24>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
            BC,
            7,
            5,
            regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, i32, __tuple_impl_8f24>,
        >::detail_call_integer_sequence_usize_0_1_const_225_08159(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
                BC,
                7,
                5,
                regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, i32, __tuple_impl_8f24>,
            > {
                f,
            },
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_05177<BC, 2, 2> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_f894b(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
            BC,
            2,
            2,
            regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
        >::detail_call_integer_sequence_usize_0_1_2_const_225_4a4e7(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
                BC,
                2,
                2,
                regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
            > {
                f,
            },
            __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_6a15d<BC, 2, 4> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_12247(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
            BC,
            2,
            4,
            regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
        >::detail_call_integer_sequence_usize_0_1_const_225_9291b(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
                BC,
                2,
                4,
                regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
            > {
                f,
            },
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_6a15d<BC, 3, 4> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_c1bbf(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
            BC,
            3,
            4,
            regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
        >::detail_call_integer_sequence_usize_0_1_const_225_b6299(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
                BC,
                3,
                4,
                regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
            > {
                f,
            },
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_eeb83(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u16, *mut Label, __tuple_impl_2582>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
            BC,
            3,
            4,
            regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u16, *mut Label, __tuple_impl_2582>,
        >::detail_call_integer_sequence_usize_0_1_const_225_c37c1(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
                BC,
                3,
                4,
                regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u16, *mut Label, __tuple_impl_2582>,
            > {
                f,
            },
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_05177<BC, 3, 2> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_739c5(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
            BC,
            3,
            2,
            regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
        >::detail_call_integer_sequence_usize_0_1_2_const_225_bebd5(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
                BC,
                3,
                2,
                regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
            > {
                f,
            },
            __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_05177<BC, 3, 3> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_51049(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u16, __tuple_impl_3e9c>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
            BC,
            3,
            3,
            regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u16, __tuple_impl_3e9c>,
        >::detail_call_integer_sequence_usize_0_1_2_const_225_458f5(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
                BC,
                3,
                3,
                regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u16, __tuple_impl_3e9c>,
            > {
                f,
            },
            __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_6a15d<BC, 7, 4> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_1d07d(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
            BC,
            7,
            4,
            regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
        >::detail_call_integer_sequence_usize_0_1_const_225_6f537(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63::<
                BC,
                7,
                4,
                regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
            > {
                f,
            },
            __Cr_integer_sequence_9525d::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_dbcd1<BC> {
    #[inline]
    pub unsafe fn ForEachOperandWithIndex(f: *mut regexp_BytecodeWriter_Emit_Lambda_114_78147<BC>) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_94765::<BC>::call(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_94765::<BC> { f },
            __Cr_integer_sequence_b4991::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_05177<BC, 7, 1> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_1c049(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
            BC,
            7,
            1,
            regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
        >::detail_call_integer_sequence_usize_0_1_2_const_225_cdbb5(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
                BC,
                7,
                1,
                regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
            > {
                f,
            },
            __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_05177<BC, 5, 6> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_7061b(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
            BC,
            5,
            6,
            regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
        >::detail_call_integer_sequence_usize_0_1_2_const_225_a72ef(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f::<
                BC,
                5,
                6,
                regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
            > {
                f,
            },
            __Cr_integer_sequence_b668b::<usize> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_076af<BC, 7> {
    #[inline]
    pub unsafe fn detail_ForEachOperandWithIndex_Lambda_ref_223_9ab11(
        f: *mut regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
    ) {
        detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b::<
            BC,
            7,
            regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
        >::detail_call_integer_sequence_usize_0_const_225_18b27(
            &detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b::<
                BC,
                7,
                regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
            > {
                f,
            },
            integer_sequence_usize_0 { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
    const BC: u8,
    const OpTypes0: u8,
    const OpTypes1: u8,
    Func,
> {
    pub f: *mut Func,
}

pub type BytecodeOperandsBase_53_7_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        53,
        7,
        4,
        BytecodeWriter_Emit_53_i32_Label_ptr_Lambda,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_8003b<const BC: u8, const OpTypes2: u8, Func>
{
    pub f: *mut Func,
}

pub type BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_8003b<
        56,
        3,
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
    const BC: u8,
    const OpTypes0: u8,
    const OpTypes1: u8,
    Func,
> {
    pub f: *mut Func,
}

pub type BytecodeOperandsBase_26_3_3_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        26,
        3,
        3,
        BytecodeWriter_Emit_26_u16_u16_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_3_7_5_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<3, 7, 5, BytecodeWriter_Emit_3_i32_i32_Lambda>;

pub type BytecodeOperandsBase_29_7_1_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        29,
        7,
        1,
        BytecodeWriter_Emit_29_i32_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<7, 7, 1, BytecodeWriter_Emit_7_i32_i32_Lambda>;

pub type BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<8, 7, 7, BytecodeWriter_Emit_8_i32_i32_Lambda>;

pub type BytecodeOperandsBase_30_7_1_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        30,
        7,
        1,
        BytecodeWriter_Emit_30_i32_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_17_5_6_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        17,
        5,
        6,
        BytecodeWriter_Emit_17_i32_i32_Label_ptr_Lambda,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<const BC: u8, const OpTypes0: u8, Func>
{
    pub f: *mut Func,
}

pub type BytecodeOperandsBase_16_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        16,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<16, *mut Label>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_94765<const BC: u8> {
    pub f: *mut regexp_BytecodeWriter_Emit_Lambda_114_78147<BC>,
}

pub type BytecodeOperandsBase_23_3_2_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        23,
        3,
        2,
        BytecodeWriter_Emit_23_u32_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_25_3_3_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        25,
        3,
        3,
        BytecodeWriter_Emit_25_u16_u16_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_49_7_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        49,
        7,
        4,
        BytecodeWriter_Emit_49_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_42_5_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        42,
        5,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<42, i32>,
    >;

pub type BytecodeOperandsBase_21_3_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        21,
        3,
        4,
        BytecodeWriter_Emit_21_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_34_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        34,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<34, *mut Label>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_ef5cf<const BC: u8, const OpTypes3: u8> {
    pub f: *mut regexp_BytecodeWriter_Emit_Lambda_114_440fd<BC>,
}

pub type BytecodeOperandsBase_46_2_2_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        46,
        2,
        2,
        BytecodeWriter_Emit_46_u32_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_43_2_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        43,
        2,
        4,
        BytecodeWriter_Emit_43_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_39_5_6_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        39,
        5,
        6,
        BytecodeWriter_Emit_39_i32_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_22_3_2_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        22,
        3,
        2,
        BytecodeWriter_Emit_22_u32_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_44_2_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        44,
        2,
        4,
        BytecodeWriter_Emit_44_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_41_5_6_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        41,
        5,
        6,
        BytecodeWriter_Emit_41_i32_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_12_7_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        12,
        7,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<12, i32>,
    >;

pub type BytecodeOperandsBase_32_5_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        32,
        5,
        4,
        BytecodeWriter_Emit_32_i32_Label_ptr_Lambda,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_60_i32_i32_68af_Lambda,
}

pub type BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<19, 9, 4, BytecodeWriter_Emit_19_c001_Lambda>;

pub type BytecodeOperandsBase_40_5_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        40,
        5,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<40, i32>,
    >;

pub type BytecodeOperandsBase_5_7_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        5,
        7,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<5, i32>,
    >;

pub type BytecodeOperandsBase_52_7_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        52,
        7,
        4,
        BytecodeWriter_Emit_52_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        11,
        7,
        8,
        BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda,
    >;

pub type BytecodeOperandsBase_6_7_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        6,
        7,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<6, i32>,
    >;

pub type BytecodeOperandsBase_18_5_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        18,
        5,
        4,
        BytecodeWriter_Emit_18_i32_Label_ptr_Lambda,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda,
}

pub type BytecodeOperandsBase_35_5_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        35,
        5,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<35, i32>,
    >;

pub type BytecodeOperandsBase_31_7_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        31,
        7,
        4,
        BytecodeWriter_Emit_31_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_27_3_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        27,
        3,
        4,
        BytecodeWriter_Emit_27_u16_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_47_5_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        47,
        5,
        4,
        BytecodeWriter_Emit_47_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_50_7_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        50,
        7,
        4,
        BytecodeWriter_Emit_50_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_9_7_5_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<9, 7, 5, BytecodeWriter_Emit_9_i32_i32_Lambda>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    pub f: *mut BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda,
}

pub type BytecodeOperandsBase_15_5_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        15,
        5,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<15, i32>,
    >;

pub type BytecodeOperandsBase_2_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        2,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<2, *mut Label>,
    >;

pub type BytecodeOperandsBase_33_5_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        33,
        5,
        4,
        BytecodeWriter_Emit_33_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        38,
        4,
        10,
        BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda,
    >;

pub type BytecodeOperandsBase_51_7_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        51,
        7,
        4,
        BytecodeWriter_Emit_51_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_45_2_2_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        45,
        2,
        2,
        BytecodeWriter_Emit_45_u32_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_20_3_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        20,
        3,
        4,
        BytecodeWriter_Emit_20_u32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_37_5_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        37,
        5,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<37, i32>,
    >;

pub type BytecodeOperandsBase_4_7_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        4,
        7,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<4, i32>,
    >;

pub type BytecodeOperandsBase_36_0_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        36,
        0,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<36, i32>,
    >;

pub type BytecodeOperandsBase_28_3_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        28,
        3,
        4,
        BytecodeWriter_Emit_28_u16_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_48_7_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        48,
        7,
        4,
        BytecodeWriter_Emit_48_i32_Label_ptr_Lambda,
    >;

pub type BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_8003b<
        54,
        10,
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda,
    >;

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        BC,
        5,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_const_225_c1e0d(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, i32, *mut Label, __tuple_impl_fdf0>::regexp_call_const_114_33a77((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, i32, *mut Label, __tuple_impl_fdf0>::regexp_call_const_114_9f073((*this).f);
    }
}

impl<const BC: u8, const OpTypes0: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        BC,
        OpTypes0,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_const_225_e9f2d(
        this: *const Self,
        p1: integer_sequence_usize_0,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_b9613::<BC, i32>::regexp_call_const_114_829e3((*this).f);
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        BC,
        7,
        5,
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, i32, __tuple_impl_8f24>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_const_225_08159(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, i32, i32, __tuple_impl_8f24>::regexp_call_const_114_ebe5b(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, i32, i32, __tuple_impl_8f24>::regexp_call_const_114_3d84f(
            (*this).f,
        );
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        BC,
        2,
        2,
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_2_const_225_4a4e7(
        this: *const Self,
        p1: __Cr_integer_sequence_b668b<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u32, __tuple_impl_eb53>::regexp_call_const_114_3344d(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u32, __tuple_impl_eb53>::regexp_call_const_114_86415::<8>(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u32, __tuple_impl_eb53>::regexp_call_const_114_754d7::<12>(
            (*this).f,
        );
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        BC,
        2,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_const_225_9291b(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, u32, *mut Label, __tuple_impl_92d4>::regexp_call_const_114_3075f((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, u32, *mut Label, __tuple_impl_92d4>::regexp_call_const_114_6a487::<8>((*this).f);
    }
}

impl BytecodeOperandsBase_38_4_10_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_0_1_integer_sequence_usize_0_1_const_225_39b89(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda::regexp_call_0_0_const_114_a6521((*this).f);
        BytecodeWriter_Emit_38_Label_ptr_Handle_ByteArray_Lambda::regexp_call_1_1_const_114_e6246((*this).f);
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        BC,
        3,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u32, *mut Label, __tuple_impl_92d4>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_const_225_b6299(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, u32, *mut Label, __tuple_impl_92d4>::regexp_call_const_114_0dc39((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, u32, *mut Label, __tuple_impl_92d4>::regexp_call_const_114_6a487::<4>((*this).f);
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        BC,
        3,
        2,
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u32, __tuple_impl_eb53>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_2_const_225_bebd5(
        this: *const Self,
        p1: __Cr_integer_sequence_b668b<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u32, __tuple_impl_eb53>::regexp_call_const_114_11d73(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u32, __tuple_impl_eb53>::regexp_call_const_114_86415::<4>(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u32, __tuple_impl_eb53>::regexp_call_const_114_754d7::<8>(
            (*this).f,
        );
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        BC,
        3,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, u16, *mut Label, __tuple_impl_2582>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_const_225_c37c1(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, u16, *mut Label, __tuple_impl_2582>::regexp_call_const_114_c9a55((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, u16, *mut Label, __tuple_impl_2582>::regexp_call_const_114_47e3b((*this).f);
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        BC,
        3,
        3,
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, u16, __tuple_impl_3e9c>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_2_const_225_458f5(
        this: *const Self,
        p1: __Cr_integer_sequence_b668b<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u16, __tuple_impl_3e9c>::regexp_call_const_114_bbaa5(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u16, __tuple_impl_3e9c>::regexp_call_const_114_d6af1(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, u16, __tuple_impl_3e9c>::regexp_call_const_114_26acd(
            (*this).f,
        );
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        BC,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, *mut Label>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_const_225_b34f9(
        this: *const Self,
        p1: integer_sequence_usize_0,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_b9613::<BC, *mut Label>::regexp_call_const_114_69d3f((*this).f);
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_62d63<
        BC,
        7,
        4,
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb<BC, i32, *mut Label, __tuple_impl_fdf0>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_const_225_6f537(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, i32, *mut Label, __tuple_impl_fdf0>::regexp_call_const_114_a0995((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_95dbb::<BC, i32, *mut Label, __tuple_impl_fdf0>::regexp_call_const_114_9f073((*this).f);
    }
}

impl BytecodeOperandsBase_24_3_3_3_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3(this: *const Self, p1: __Cr_integer_sequence_6d1a1<usize>) {
        // Operand
        // Index
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_24_u16_u16_u16_Label_ptr_Lambda::call_3_3((*this).f);
    }
}

impl BytecodeOperandsBase_19_9_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_0_1_integer_sequence_usize_0_1_const_225_6f8fd(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_19_c001_Lambda::regexp_call_0_0_const_114_a35d7((*this).f);
        BytecodeWriter_Emit_19_c001_Lambda::regexp_call_1_1_const_114_842a1((*this).f);
    }
}

impl BytecodeOperandsBase_8_7_7_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_0_1_integer_sequence_usize_0_1_const_225_33817(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_8_i32_i32_Lambda::regexp_call_const_114_ebe5b((*this).f);
        BytecodeWriter_Emit_8_i32_i32_Lambda::regexp_call_1_1_const_114_be6c1((*this).f);
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_94765<BC> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: __Cr_integer_sequence_b4991<usize>) {}
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        BC,
        7,
        1,
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_2_const_225_cdbb5(
        this: *const Self,
        p1: __Cr_integer_sequence_b668b<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, i32, __tuple_impl_209a>::regexp_call_const_114_a9825(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, i32, __tuple_impl_209a>::regexp_call_const_114_93871(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, i32, __tuple_impl_209a>::regexp_call_const_114_9de7f(
            (*this).f,
        );
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_5e42f<
        BC,
        5,
        6,
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9<BC, i32, __tuple_impl_209a>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_1_2_const_225_a72ef(
        this: *const Self,
        p1: __Cr_integer_sequence_b668b<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, i32, __tuple_impl_209a>::regexp_call_const_114_adef9(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, i32, __tuple_impl_209a>::regexp_call_const_114_93871(
            (*this).f,
        );
        regexp_BytecodeWriter_Emit_Lambda_114_3d8f9::<BC, i32, __tuple_impl_209a>::regexp_call_const_114_9de7f(
            (*this).f,
        );
    }
}

impl<const BC: u8>
    detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_06a0b<
        BC,
        7,
        regexp_BytecodeWriter_Emit_Lambda_114_b9613<BC, i32>,
    >
{
    #[inline]
    pub unsafe fn detail_call_integer_sequence_usize_0_const_225_18b27(
        this: *const Self,
        p1: integer_sequence_usize_0,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_b9613::<BC, i32>::regexp_call_const_114_497cd((*this).f);
    }
}

impl BytecodeOperandsBase_11_7_8_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_0_1_integer_sequence_usize_0_1_const_225_44c06(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda::regexp_call_0_0_const_114_f37f2((*this).f);
        BytecodeWriter_Emit_11_i32_StackCheckFlag_Lambda::regexp_call_1_1_const_114_d7e47((*this).f);
    }
}

impl BytecodeOperandsBase_7_7_1_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_0_1_integer_sequence_usize_0_1_const_225_57cfc(
        this: *const Self,
        p1: __Cr_integer_sequence_9525d<usize>,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_7_i32_i32_Lambda::regexp_call_const_114_ebe5b((*this).f);
        BytecodeWriter_Emit_7_i32_i32_Lambda::regexp_call_1_1_const_114_1a828((*this).f);
    }
}

impl BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_0_1_2_3_4_5_integer_sequence_usize_0_1_2_3_4_5_const_225_60362(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_5,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::regexp_call_0_0_const_114_4fa19((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::regexp_call_1_1_const_114_7f216((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::regexp_call_2_2_const_114_13f59((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::regexp_call_3_3_const_114_f418b((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::regexp_call_4_4_const_114_f41fa((*this).f);
        BytecodeWriter_Emit_54_i32_i32_d4b5_Lambda::regexp_call_5_5_const_114_6b9b7((*this).f);
    }
}

impl BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn detail_call_0_1_2_3_4_5_integer_sequence_usize_0_1_2_3_4_5_const_225_f3581(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_5,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::regexp_call_0_0_const_114_77a9f((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::regexp_call_1_1_const_114_c2c8f((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::regexp_call_2_2_const_114_dcc2b((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::regexp_call_3_3_const_114_dba4c((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::regexp_call_4_4_const_114_c2553((*this).f);
        BytecodeWriter_Emit_56_i32_i32_u32_d910_Lambda::regexp_call_5_5_const_114_2f733((*this).f);
    }
}

impl detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_ef5cf<55, 2> {
    #[inline]
    pub unsafe fn detail_call_0_1_2_3_4_5_6_integer_sequence_usize_0_1_2_3_4_5_6_const_225_88830(
        this: *const Self,
        p1: __Cr_integer_sequence_67d9b<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<55>::regexp_call_const_114_d31d1((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<55>::regexp_call_const_114_23a39((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<55>::regexp_call_const_114_5a141((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<55>::regexp_call_3_3_const_114_30bbc((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<55>::regexp_call_const_114_25005((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<55>::regexp_call_const_114_3edd3((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<55>::regexp_call_const_114_5239f((*this).f);
    }
}

impl detail_BytecodeOperandsBase_ForEachOperandWithIndex_Lambda_225_ef5cf<57, 3> {
    #[inline]
    pub unsafe fn detail_call_0_1_2_3_4_5_6_integer_sequence_usize_0_1_2_3_4_5_6_const_225_0a1f6(
        this: *const Self,
        p1: __Cr_integer_sequence_67d9b<usize>,
    ) {
        // Operand
        // Index
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<57>::regexp_call_const_114_d31d1((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<57>::regexp_call_const_114_23a39((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<57>::regexp_call_const_114_5a141((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<57>::regexp_call_3_3_const_114_f6d12((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<57>::regexp_call_const_114_25005((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<57>::regexp_call_const_114_3edd3((*this).f);
        regexp_BytecodeWriter_Emit_Lambda_114_440fd::<57>::regexp_call_const_114_5239f((*this).f);
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5_6_7_8_9_10_11(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_5_6_7_8_9_10_11,
    ) {
        // Operand
        // Index
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_5_5((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_6_6((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_7_7((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_8_8((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_9_9((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_10_10((*this).f);
        BytecodeWriter_Emit_59_i32_i32_u32_7bde_Lambda::call_11_11((*this).f);
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandWithIndex_Lambda_Lambda {
    #[inline]
    pub unsafe fn call_0_1_2_3_4_5_6_7_bf24(this: *const Self, p1: integer_sequence_usize_0_1_2_3_4_8db0) {
        // Operand
        // Index
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_0_0((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_1_1((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_2_2((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_3_3((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_4_4((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_5_5((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_6_6((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_7_7((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_8_8((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_9_9((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_10_10((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_11_11((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_12_12((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_13_13((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_14_14((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_15_15((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_16_16((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_17_17((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_18_18((*this).f);
        BytecodeWriter_Emit_60_i32_i32_68af_Lambda::call_19_19((*this).f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<
    const BC: u8,
    const OpTypes0: u8,
    const OpTypes1: u8,
> {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>,
}

pub type BytecodeOperandsBase_44_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<44, 2, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<
    const BC: u8,
    const OpTypes0: u8,
    const OpTypes1: u8,
> {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>,
}

pub type BytecodeOperandsBase_17_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<17, 5, 6>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<24>,
}

pub type BytecodeOperandsBase_18_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<18, 5, 4>;

pub type BytecodeOperandsBase_46_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<46, 2, 2>;

pub type BytecodeOperandsBase_30_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<30, 7, 1>;

pub type BytecodeOperandsBase_25_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<25, 3, 3>;

pub type BytecodeOperandsBase_45_2_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<45, 2, 2>;

pub type BytecodeOperandsBase_51_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<51, 7, 4>;

pub type BytecodeOperandsBase_39_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<39, 5, 6>;

pub type BytecodeOperandsBase_19_9_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<19, 9, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<60>,
}

pub type BytecodeOperandsBase_50_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<50, 7, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<const BC: u8, const OpTypes3: u8> {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>,
}

pub type BytecodeOperandsBase_53_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<53, 7, 4>;

pub type BytecodeOperandsBase_26_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<26, 3, 3>;

pub type BytecodeOperandsBase_33_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<33, 5, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<const BC: u8, const OpTypes2: u8> {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<const BC: u8> {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<BC>,
}

pub type BytecodeOperandsBase_27_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<27, 3, 4>;

pub type BytecodeOperandsBase_43_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<43, 2, 4>;

pub type BytecodeOperandsBase_21_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<21, 3, 4>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    pub f: *mut CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda<59>,
}

pub type BytecodeOperandsBase_31_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<31, 7, 4>;

pub type BytecodeOperandsBase_49_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<49, 7, 4>;

pub type BytecodeOperandsBase_41_5_6_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<41, 5, 6>;

pub type BytecodeOperandsBase_32_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<32, 5, 4>;

pub type BytecodeOperandsBase_22_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<22, 3, 2>;

pub type BytecodeOperandsBase_23_3_2_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<23, 3, 2>;

pub type BytecodeOperandsBase_20_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<20, 3, 4>;

pub type BytecodeOperandsBase_28_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<28, 3, 4>;

pub type BytecodeOperandsBase_38_4_10_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<38, 4, 10>;

pub type BytecodeOperandsBase_48_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<48, 7, 4>;

pub type BytecodeOperandsBase_47_5_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<47, 5, 4>;

pub type BytecodeOperandsBase_29_7_1_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<29, 7, 1>;

pub type BytecodeOperandsBase_52_7_4_ForEachOperandOfType_4_Lambda_ref_Lambda =
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<52, 7, 4>;

impl<const BC: u8, const OpTypes0: u8, const OpTypes1: u8>
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_10b8d<BC, OpTypes0, OpTypes1>
{
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC>::regexp_call_const_506_f5375::<OpTypes0, OpTypes1, N>(
            (*this).f,
        );
    }
}

impl<const BC: u8, const OpTypes0: u8, const OpTypes1: u8>
    detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_db9c1<BC, OpTypes0, OpTypes1>
{
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC>::regexp_call_const_506_cd8ab::<OpTypes0, OpTypes1, N>(
            (*this).f,
        );
    }
}

impl<const BC: u8> detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<BC> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC>::regexp_call_const_506_ccb8f((*this).f);
    }
}

impl BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<24>::call_3((*this).f);
    }
}

impl detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_3344b<2> {
    #[inline]
    pub unsafe fn call_0(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<2>::call_0((*this).f);
    }
}

impl<const BC: u8, const OpTypes2: u8> detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_8bd59<BC, OpTypes2> {
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC>::regexp_call_const_506_c6b5d::<OpTypes2, N>((*this).f);
    }
}

impl<const BC: u8, const OpTypes3: u8> detail_BytecodeOperandsBase_ForEachOperandOfType_Lambda_236_070e3<BC, OpTypes3> {
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<BC>::regexp_call_const_506_0c3ab::<OpTypes3, N>((*this).f);
    }
}

impl BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<59>::regexp_call_const_506_e64fb::<N>((*this).f);
    }
}

impl BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda {
    #[inline]
    pub unsafe fn call<const N: i32>(this: *const Self) {
        CodeGenerator_PreVisitBytecodes_Lambda_call_Lambda::<60>::regexp_call_const_506_f7021::<N>((*this).f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_53 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_23 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_37 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_55 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_58 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_59 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeOperands_5 {
    pub _empty: u8,
}

pub static kBytecodeNames: rt::Const<[*const i8; 61]> = rt::Const::new([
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

pub static kBytecodeSizes: rt::Const<[u8; 61]> = rt::Const::new([
    detail_kTotalSize_9f062 as u8,
    detail_kTotalSize_9f062 as u8,
    detail_kTotalSize_83e82 as u8,
    detail_kTotalSize_e7351 as u8,
    detail_kTotalSize_7b7a8 as u8,
    detail_kTotalSize_7b7a8 as u8,
    detail_kTotalSize_7b7a8 as u8,
    BytecodeOperandsBase_7_7_1::detail_kTotalSize_311e8 as u8,
    BytecodeOperandsBase_8_7_7::detail_kTotalSize_411ea as u8,
    detail_kTotalSize_e7351 as u8,
    detail_kTotalSize_9f062 as u8,
    BytecodeOperandsBase_11_7_8::detail_kTotalSize_6dc11 as u8,
    detail_kTotalSize_7b7a8 as u8,
    detail_kTotalSize_9f062 as u8,
    detail_kTotalSize_9f062 as u8,
    detail_kTotalSize_d2366 as u8,
    detail_kTotalSize_83e82 as u8,
    detail_kTotalSize_6f9c7 as u8,
    detail_kTotalSize_44dbf as u8,
    BytecodeOperandsBase_19_9_4::detail_kTotalSize_227ae as u8,
    detail_kTotalSize_5033b as u8,
    detail_kTotalSize_5033b as u8,
    detail_kTotalSize_e64aa as u8,
    detail_kTotalSize_e64aa as u8,
    BytecodeOperandsBase_24_3_3_3_4::kTotalSize as u8,
    detail_kTotalSize_6553f as u8,
    detail_kTotalSize_6553f as u8,
    detail_kTotalSize_5033b as u8,
    detail_kTotalSize_5033b as u8,
    detail_kTotalSize_8699f as u8,
    detail_kTotalSize_8699f as u8,
    detail_kTotalSize_2e33c as u8,
    detail_kTotalSize_44dbf as u8,
    detail_kTotalSize_44dbf as u8,
    detail_kTotalSize_83e82 as u8,
    detail_kTotalSize_d2366 as u8,
    detail_BytecodeOperandsBase_076af::<36, 0>::kTotalSize as u8,
    detail_kTotalSize_d2366 as u8,
    BytecodeOperandsBase_38_4_10::detail_kTotalSize_7dad5 as u8,
    detail_kTotalSize_6f9c7 as u8,
    detail_kTotalSize_d2366 as u8,
    detail_kTotalSize_6f9c7 as u8,
    detail_kTotalSize_d2366 as u8,
    detail_kTotalSize_d9a2e as u8,
    detail_kTotalSize_d9a2e as u8,
    detail_kTotalSize_858e6 as u8,
    detail_kTotalSize_858e6 as u8,
    detail_kTotalSize_44dbf as u8,
    detail_kTotalSize_2e33c as u8,
    detail_kTotalSize_2e33c as u8,
    detail_kTotalSize_2e33c as u8,
    detail_kTotalSize_2e33c as u8,
    detail_kTotalSize_2e33c as u8,
    detail_kTotalSize_2e33c as u8,
    detail_BytecodeOperandsBase_03665::<54, 10>::detail_kTotalSize_55a23 as u8,
    detail_BytecodeOperandsBase_d20ab::<55, 2>::detail_kTotalSize_4f3f6 as u8,
    detail_BytecodeOperandsBase_03665::<56, 3>::detail_kTotalSize_c7b4d as u8,
    detail_BytecodeOperandsBase_d20ab::<57, 3>::detail_kTotalSize_847d2 as u8,
    detail_BytecodeOperandsBase_d20ab::<58, 10>::detail_kTotalSize_ee875 as u8,
    BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::kTotalSize as u8,
    BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::kTotalSize as u8,
]);

pub static kOperandTypeSizes: rt::Const<[u8; 11]> = rt::Const::new([
    OperandTypeTraits_0::kSize,
    OperandTypeTraits_1::kSize,
    OperandTypeTraits_2::kSize,
    OperandTypeTraits_3::kSize,
    OperandTypeTraits_4::kSize,
    OperandTypeTraits_5::kSize,
    OperandTypeTraits_6::kSize,
    OperandTypeTraits_7::kSize,
    OperandTypeTraits_8::kSize,
    OperandTypeTraits_9::kSize,
    OperandTypeTraits_10::kSize,
]);

impl Bytecodes {
    /// Calls |f| templatized by Bytecode. This allows the usage of the
    /// functions template argument in other templates.
    /// Example:
    /// Bytecode bc = <runtime value>;
    /// DispatchOnBytecode(bc, []<Bytecode bc>() { DoFancyStuff<bc>(); });
    pub unsafe fn regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_0b8a5(
        bytecode: Bytecode,
        f: *mut RegExpBytecodeDisassembleSingle_Lambda,
    ) {
        match bytecode {
            bytecode::kBreak => return,
            bytecode::kPushCurrentPosition => return,
            bytecode::kPushBacktrack => {
                RegExpBytecodeDisassembleSingle_Lambda::call_2(f);
                return;
            }
            bytecode::kWriteCurrentPositionToRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_3(f);
                return;
            }
            bytecode::kReadCurrentPositionFromRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_4(f);
                return;
            }
            bytecode::kWriteStackPointerToRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_5(f);
                return;
            }
            bytecode::kReadStackPointerFromRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_6(f);
                return;
            }
            bytecode::kSetRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_7(f);
                return;
            }
            bytecode::kClearRegisters => {
                RegExpBytecodeDisassembleSingle_Lambda::call_8(f);
                return;
            }
            bytecode::kAdvanceRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_9(f);
                return;
            }
            bytecode::kPopCurrentPosition => return,
            bytecode::kPushRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_11(f);
                return;
            }
            bytecode::kPopRegister => {
                RegExpBytecodeDisassembleSingle_Lambda::call_12(f);
                return;
            }
            bytecode::kFail => return,
            bytecode::kSucceed => return,
            bytecode::kAdvanceCurrentPosition => {
                RegExpBytecodeDisassembleSingle_Lambda::call_15(f);
                return;
            }
            bytecode::kGoTo => {
                RegExpBytecodeDisassembleSingle_Lambda::call_16(f);
                return;
            }
            bytecode::kLoadCurrentCharacter => {
                RegExpBytecodeDisassembleSingle_Lambda::call_17(f);
                return;
            }
            bytecode::kCheckPosition => {
                RegExpBytecodeDisassembleSingle_Lambda::call_18(f);
                return;
            }
            bytecode::kCheckSpecialClassRanges => {
                RegExpBytecodeDisassembleSingle_Lambda::call_19(f);
                return;
            }
            bytecode::kCheckCharacter => {
                RegExpBytecodeDisassembleSingle_Lambda::call_20(f);
                return;
            }
            bytecode::kCheckNotCharacter => {
                RegExpBytecodeDisassembleSingle_Lambda::call_21(f);
                return;
            }
            bytecode::kCheckCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_22(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_23(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterMinusAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_24(f);
                return;
            }
            bytecode::kCheckCharacterInRange => {
                RegExpBytecodeDisassembleSingle_Lambda::call_25(f);
                return;
            }
            bytecode::kCheckCharacterNotInRange => {
                RegExpBytecodeDisassembleSingle_Lambda::call_26(f);
                return;
            }
            bytecode::kCheckCharacterLT => {
                RegExpBytecodeDisassembleSingle_Lambda::call_27(f);
                return;
            }
            bytecode::kCheckCharacterGT => {
                RegExpBytecodeDisassembleSingle_Lambda::call_28(f);
                return;
            }
            bytecode::kIfRegisterLT => {
                RegExpBytecodeDisassembleSingle_Lambda::call_29(f);
                return;
            }
            bytecode::kIfRegisterGE => {
                RegExpBytecodeDisassembleSingle_Lambda::call_30(f);
                return;
            }
            bytecode::kIfRegisterEqPos => {
                RegExpBytecodeDisassembleSingle_Lambda::call_31(f);
                return;
            }
            bytecode::kCheckAtStart => {
                RegExpBytecodeDisassembleSingle_Lambda::call_32(f);
                return;
            }
            bytecode::kCheckNotAtStart => {
                RegExpBytecodeDisassembleSingle_Lambda::call_33(f);
                return;
            }
            bytecode::kCheckFixedLengthLoop => {
                RegExpBytecodeDisassembleSingle_Lambda::call_34(f);
                return;
            }
            bytecode::kSetCurrentPositionFromEnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_35(f);
                return;
            }
            bytecode::kBacktrack => {
                RegExpBytecodeDisassembleSingle_Lambda::call_36(f);
                return;
            }
            bytecode::kLoadCurrentCharacterUnchecked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_37(f);
                return;
            }
            bytecode::kCheckBitInTable => {
                RegExpBytecodeDisassembleSingle_Lambda::call_38(f);
                return;
            }
            bytecode::kLoad2CurrentChars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_39(f);
                return;
            }
            bytecode::kLoad2CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_40(f);
                return;
            }
            bytecode::kLoad4CurrentChars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_41(f);
                return;
            }
            bytecode::kLoad4CurrentCharsUnchecked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_42(f);
                return;
            }
            bytecode::kCheck4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_43(f);
                return;
            }
            bytecode::kCheckNot4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_44(f);
                return;
            }
            bytecode::kAndCheck4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_45(f);
                return;
            }
            bytecode::kAndCheckNot4Chars => {
                RegExpBytecodeDisassembleSingle_Lambda::call_46(f);
                return;
            }
            bytecode::kAdvanceCpAndGoto => {
                RegExpBytecodeDisassembleSingle_Lambda::call_47(f);
                return;
            }
            bytecode::kCheckNotBackRef => {
                RegExpBytecodeDisassembleSingle_Lambda::call_48(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCase => {
                RegExpBytecodeDisassembleSingle_Lambda::call_49(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicode => {
                RegExpBytecodeDisassembleSingle_Lambda::call_50(f);
                return;
            }
            bytecode::kCheckNotBackRefBackward => {
                RegExpBytecodeDisassembleSingle_Lambda::call_51(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseBackward => {
                RegExpBytecodeDisassembleSingle_Lambda::call_52(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                RegExpBytecodeDisassembleSingle_Lambda::call_53(f);
                return;
            }
            bytecode::kSkipUntilBitInTable => {
                RegExpBytecodeDisassembleSingle_Lambda::call_54(f);
                return;
            }
            bytecode::kSkipUntilCharAnd => {
                RegExpBytecodeDisassembleSingle_Lambda::call_55(f);
                return;
            }
            bytecode::kSkipUntilChar => {
                RegExpBytecodeDisassembleSingle_Lambda::call_56(f);
                return;
            }
            bytecode::kSkipUntilCharOrChar => {
                RegExpBytecodeDisassembleSingle_Lambda::call_57(f);
                return;
            }
            bytecode::kSkipUntilGtOrNotBitInTable => {
                RegExpBytecodeDisassembleSingle_Lambda::call_58(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked => {
                RegExpBytecodeDisassembleSingle_Lambda::call_59(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked3 => {
                RegExpBytecodeDisassembleSingle_Lambda::call_60(f);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn DispatchOnBytecode_Lambda_ref(bytecode: Bytecode, f: *mut CodeGenerator_PreVisitBytecodes_Lambda) {
        match bytecode {
            bytecode::kBreak => return,
            bytecode::kPushCurrentPosition => return,
            bytecode::kPushBacktrack => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_2(f);
                return;
            }
            bytecode::kWriteCurrentPositionToRegister => return,
            bytecode::kReadCurrentPositionFromRegister => return,
            bytecode::kWriteStackPointerToRegister => return,
            bytecode::kReadStackPointerFromRegister => return,
            bytecode::kSetRegister => return,
            bytecode::kClearRegisters => return,
            bytecode::kAdvanceRegister => return,
            bytecode::kPopCurrentPosition => return,
            bytecode::kPushRegister => return,
            bytecode::kPopRegister => return,
            bytecode::kFail => return,
            bytecode::kSucceed => return,
            bytecode::kAdvanceCurrentPosition => return,
            bytecode::kGoTo => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_7bbfb::<16>(f);
                return;
            }
            bytecode::kLoadCurrentCharacter => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<17, 5, 6, 8>(f);
                return;
            }
            bytecode::kCheckPosition => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<18, 5, 4, 4>(f);
                return;
            }
            bytecode::kCheckSpecialClassRanges => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<19, 9, 4, 4>(f);
                return;
            }
            bytecode::kCheckCharacter => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<20, 3, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotCharacter => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<21, 3, 4, 4>(f);
                return;
            }
            bytecode::kCheckCharacterAfterAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<22, 3, 2, 8>(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<23, 3, 2, 8>(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterMinusAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_24(f);
                return;
            }
            bytecode::kCheckCharacterInRange => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<25, 3, 3, 8>(f);
                return;
            }
            bytecode::kCheckCharacterNotInRange => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<26, 3, 3, 8>(f);
                return;
            }
            bytecode::kCheckCharacterLT => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<27, 3, 4, 4>(f);
                return;
            }
            bytecode::kCheckCharacterGT => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<28, 3, 4, 4>(f);
                return;
            }
            bytecode::kIfRegisterLT => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<29, 7, 1, 8>(f);
                return;
            }
            bytecode::kIfRegisterGE => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<30, 7, 1, 8>(f);
                return;
            }
            bytecode::kIfRegisterEqPos => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<31, 7, 4, 4>(f);
                return;
            }
            bytecode::kCheckAtStart => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<32, 5, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotAtStart => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<33, 5, 4, 4>(f);
                return;
            }
            bytecode::kCheckFixedLengthLoop => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_7bbfb::<34>(f);
                return;
            }
            bytecode::kSetCurrentPositionFromEnd => return,
            bytecode::kBacktrack => return,
            bytecode::kLoadCurrentCharacterUnchecked => return,
            bytecode::kCheckBitInTable => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<38, 4, 10, 4>(f);
                return;
            }
            bytecode::kLoad2CurrentChars => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<39, 5, 6, 8>(f);
                return;
            }
            bytecode::kLoad2CurrentCharsUnchecked => return,
            bytecode::kLoad4CurrentChars => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<41, 5, 6, 8>(f);
                return;
            }
            bytecode::kLoad4CurrentCharsUnchecked => return,
            bytecode::kCheck4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<43, 2, 4, 8>(f);
                return;
            }
            bytecode::kCheckNot4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<44, 2, 4, 8>(f);
                return;
            }
            bytecode::kAndCheck4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<45, 2, 2, 12>(f);
                return;
            }
            bytecode::kAndCheckNot4Chars => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_fa909::<46, 2, 2, 12>(f);
                return;
            }
            bytecode::kAdvanceCpAndGoto => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<47, 5, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotBackRef => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<48, 7, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCase => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<49, 7, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicode => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<50, 7, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotBackRefBackward => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<51, 7, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseBackward => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<52, 7, 4, 4>(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_95fc5::<53, 7, 4, 4>(f);
                return;
            }
            bytecode::kSkipUntilBitInTable => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_8c79d::<54, 10, 28, 32>(f);
                return;
            }
            bytecode::kSkipUntilCharAnd => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_302b7::<55, 2, 16, 20>(f);
                return;
            }
            bytecode::kSkipUntilChar => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_8c79d::<56, 3, 12, 16>(f);
                return;
            }
            bytecode::kSkipUntilCharOrChar => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_302b7::<57, 3, 16, 20>(f);
                return;
            }
            bytecode::kSkipUntilGtOrNotBitInTable => {
                CodeGenerator_PreVisitBytecodes_Lambda::regexp_call_const_504_302b7::<58, 10, 28, 32>(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_59(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked3 => {
                CodeGenerator_PreVisitBytecodes_Lambda::call_60(f);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_91527(
        bytecode: Bytecode,
        f: *mut CodeGenerator_VisitBytecodes_Lambda,
    ) {
        match bytecode {
            bytecode::kBreak => {
                CodeGenerator_VisitBytecodes_Lambda::call_0(f);
                return;
            }
            bytecode::kPushCurrentPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_1(f);
                return;
            }
            bytecode::kPushBacktrack => {
                CodeGenerator_VisitBytecodes_Lambda::call_2(f);
                return;
            }
            bytecode::kWriteCurrentPositionToRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_3(f);
                return;
            }
            bytecode::kReadCurrentPositionFromRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_4(f);
                return;
            }
            bytecode::kWriteStackPointerToRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_5(f);
                return;
            }
            bytecode::kReadStackPointerFromRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_6(f);
                return;
            }
            bytecode::kSetRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_7(f);
                return;
            }
            bytecode::kClearRegisters => {
                CodeGenerator_VisitBytecodes_Lambda::call_8(f);
                return;
            }
            bytecode::kAdvanceRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_9(f);
                return;
            }
            bytecode::kPopCurrentPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_10(f);
                return;
            }
            bytecode::kPushRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_11(f);
                return;
            }
            bytecode::kPopRegister => {
                CodeGenerator_VisitBytecodes_Lambda::call_12(f);
                return;
            }
            bytecode::kFail => {
                CodeGenerator_VisitBytecodes_Lambda::call_13(f);
                return;
            }
            bytecode::kSucceed => {
                CodeGenerator_VisitBytecodes_Lambda::call_14(f);
                return;
            }
            bytecode::kAdvanceCurrentPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_15(f);
                return;
            }
            bytecode::kGoTo => {
                CodeGenerator_VisitBytecodes_Lambda::call_16(f);
                return;
            }
            bytecode::kLoadCurrentCharacter => {
                CodeGenerator_VisitBytecodes_Lambda::call_17(f);
                return;
            }
            bytecode::kCheckPosition => {
                CodeGenerator_VisitBytecodes_Lambda::call_18(f);
                return;
            }
            bytecode::kCheckSpecialClassRanges => {
                CodeGenerator_VisitBytecodes_Lambda::call_19(f);
                return;
            }
            bytecode::kCheckCharacter => {
                CodeGenerator_VisitBytecodes_Lambda::call_20(f);
                return;
            }
            bytecode::kCheckNotCharacter => {
                CodeGenerator_VisitBytecodes_Lambda::call_21(f);
                return;
            }
            bytecode::kCheckCharacterAfterAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_22(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_23(f);
                return;
            }
            bytecode::kCheckNotCharacterAfterMinusAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_24(f);
                return;
            }
            bytecode::kCheckCharacterInRange => {
                CodeGenerator_VisitBytecodes_Lambda::call_25(f);
                return;
            }
            bytecode::kCheckCharacterNotInRange => {
                CodeGenerator_VisitBytecodes_Lambda::call_26(f);
                return;
            }
            bytecode::kCheckCharacterLT => {
                CodeGenerator_VisitBytecodes_Lambda::call_27(f);
                return;
            }
            bytecode::kCheckCharacterGT => {
                CodeGenerator_VisitBytecodes_Lambda::call_28(f);
                return;
            }
            bytecode::kIfRegisterLT => {
                CodeGenerator_VisitBytecodes_Lambda::call_29(f);
                return;
            }
            bytecode::kIfRegisterGE => {
                CodeGenerator_VisitBytecodes_Lambda::call_30(f);
                return;
            }
            bytecode::kIfRegisterEqPos => {
                CodeGenerator_VisitBytecodes_Lambda::call_31(f);
                return;
            }
            bytecode::kCheckAtStart => {
                CodeGenerator_VisitBytecodes_Lambda::call_32(f);
                return;
            }
            bytecode::kCheckNotAtStart => {
                CodeGenerator_VisitBytecodes_Lambda::call_33(f);
                return;
            }
            bytecode::kCheckFixedLengthLoop => {
                CodeGenerator_VisitBytecodes_Lambda::call_34(f);
                return;
            }
            bytecode::kSetCurrentPositionFromEnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_35(f);
                return;
            }
            bytecode::kBacktrack => {
                CodeGenerator_VisitBytecodes_Lambda::call_36(f);
                return;
            }
            bytecode::kLoadCurrentCharacterUnchecked => {
                CodeGenerator_VisitBytecodes_Lambda::call_37(f);
                return;
            }
            bytecode::kCheckBitInTable => {
                CodeGenerator_VisitBytecodes_Lambda::call_38(f);
                return;
            }
            bytecode::kLoad2CurrentChars => {
                CodeGenerator_VisitBytecodes_Lambda::call_39(f);
                return;
            }
            bytecode::kLoad2CurrentCharsUnchecked => {
                CodeGenerator_VisitBytecodes_Lambda::call_40(f);
                return;
            }
            bytecode::kLoad4CurrentChars => {
                CodeGenerator_VisitBytecodes_Lambda::call_41(f);
                return;
            }
            bytecode::kLoad4CurrentCharsUnchecked => {
                CodeGenerator_VisitBytecodes_Lambda::call_42(f);
                return;
            }
            bytecode::kCheck4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_43(f);
                return;
            }
            bytecode::kCheckNot4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_44(f);
                return;
            }
            bytecode::kAndCheck4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_45(f);
                return;
            }
            bytecode::kAndCheckNot4Chars => {
                CodeGenerator_VisitBytecodes_Lambda::call_46(f);
                return;
            }
            bytecode::kAdvanceCpAndGoto => {
                CodeGenerator_VisitBytecodes_Lambda::call_47(f);
                return;
            }
            bytecode::kCheckNotBackRef => {
                CodeGenerator_VisitBytecodes_Lambda::call_48(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCase => {
                CodeGenerator_VisitBytecodes_Lambda::call_49(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicode => {
                CodeGenerator_VisitBytecodes_Lambda::call_50(f);
                return;
            }
            bytecode::kCheckNotBackRefBackward => {
                CodeGenerator_VisitBytecodes_Lambda::call_51(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseBackward => {
                CodeGenerator_VisitBytecodes_Lambda::call_52(f);
                return;
            }
            bytecode::kCheckNotBackRefNoCaseUnicodeBackward => {
                CodeGenerator_VisitBytecodes_Lambda::call_53(f);
                return;
            }
            bytecode::kSkipUntilBitInTable => {
                CodeGenerator_VisitBytecodes_Lambda::call_54(f);
                return;
            }
            bytecode::kSkipUntilCharAnd => {
                CodeGenerator_VisitBytecodes_Lambda::call_55(f);
                return;
            }
            bytecode::kSkipUntilChar => {
                CodeGenerator_VisitBytecodes_Lambda::call_56(f);
                return;
            }
            bytecode::kSkipUntilCharOrChar => {
                CodeGenerator_VisitBytecodes_Lambda::call_57(f);
                return;
            }
            bytecode::kSkipUntilGtOrNotBitInTable => {
                CodeGenerator_VisitBytecodes_Lambda::call_58(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked => {
                CodeGenerator_VisitBytecodes_Lambda::call_59(f);
                return;
            }
            bytecode::kSkipUntilOneOfMasked3 => {
                CodeGenerator_VisitBytecodes_Lambda::call_60(f);
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Name_Bytecode(bytecode: Bytecode) -> *const i8 { Self::Name(Self::ToByte(bytecode)) }

    #[inline]
    pub unsafe fn Name(bytecode: u8) -> *const i8 {
        *(kBytecodeNames.p() as *const *const i8).offset(bytecode as isize)
    }

    #[inline]
    pub unsafe fn Size_Bytecode(bytecode: Bytecode) -> u8 { Self::Size(Self::ToByte(bytecode)) }

    // The interpreter asks this of bytecodes that it knows. By an index Rattle takes the number out of the table then, by a pointer that the bytecode is added to it doesn't.
    #[inline(always)]
    pub unsafe fn Size(bytecode: u8) -> u8 { (*kBytecodeSizes.p())[bytecode as usize] }

    #[inline]
    pub unsafe fn Size_BytecodeOperandType(type_: BytecodeOperandType) -> u8 {
        *(kOperandTypeSizes.p() as *const u8).offset(type_ as isize)
    }
}

pub unsafe fn op_shl(os: *mut ostream, val: RegExpMacroAssembler_StackCheckFlag) -> *mut ostream {
    match val {
        reg_exp_macro_assembler_stack_check_flag::kNoStackLimitCheck => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NoCheck".as_ptr());
        }
        reg_exp_macro_assembler_stack_check_flag::kCheckStackLimit => {
            return op_shl_char_traits_i8_i8_ptr(os, c"Check".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_StandardCharacterSet(os: *mut ostream, val: StandardCharacterSet) -> *mut ostream {
    match val {
        standard_character_set::kWhitespace => return op_shl_char_traits_i8_i8_ptr(os, c"Whitespace".as_ptr()),
        standard_character_set::kNotWhitespace => return op_shl_char_traits_i8_i8_ptr(os, c"NotWhitespace".as_ptr()),
        standard_character_set::kDigit => return op_shl_char_traits_i8_i8_ptr(os, c"Digit".as_ptr()),
        standard_character_set::kNotDigit => return op_shl_char_traits_i8_i8_ptr(os, c"NotDigit".as_ptr()),
        standard_character_set::kLineTerminator => return op_shl_char_traits_i8_i8_ptr(os, c"LineTerminator".as_ptr()),
        standard_character_set::kNotLineTerminator => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NotLineTerminator".as_ptr());
        }
        standard_character_set::kWord => return op_shl_char_traits_i8_i8_ptr(os, c"Word".as_ptr()),
        standard_character_set::kNotWord => return op_shl_char_traits_i8_i8_ptr(os, c"NotWord".as_ptr()),
        standard_character_set::kEverything => return op_shl_char_traits_i8_i8_ptr(os, c"Everything".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn RegExpBytecodeDisassembleSingle(code_base: *const u8, mut pc: *const u8) {
    rt::local!(os, StdoutStream);
    StdoutStream::ctor(os);
    let _os = rt::guard(os);
    let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let bytecode = Bytecodes::FromPtr(pc as *const rt::c_void);
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, Bytecodes::Name_Bytecode(bytecode));
    Bytecodes::regexp_DispatchOnBytecode_Lambda_Bytecode_Lambda_ref_334_0b8a5(
        bytecode,
        &mut RegExpBytecodeDisassembleSingle_Lambda { os, pc: &raw mut pc, no_gc: &raw mut no_gc },
    );
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl RegExpBytecodeDisassembleSingle_Lambda {
    #[inline]
    pub unsafe fn call_47(this: *const Self) {
        BytecodeOperandsBase_47_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_3c2fa(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<47> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_15(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<15, 5>::detail_ForEachOperand_Lambda_Lambda_ref_214_de5db(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<15> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_9(this: *const Self) {
        BytecodeOperandsBase_9_7_5::detail_ForEachOperand_Lambda_Lambda_ref_214_8bcb1(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<9> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_45(this: *const Self) {
        BytecodeOperandsBase_45_2_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_c501a(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<45> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_46(this: *const Self) {
        BytecodeOperandsBase_46_2_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_80d80(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<46> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_36(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<36, 0>::detail_ForEachOperand_Lambda_Lambda_ref_214_5d417(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<36> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_43(this: *const Self) {
        BytecodeOperandsBase_43_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_6eaf9(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<43> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_32(this: *const Self) {
        BytecodeOperandsBase_32_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_5bc86(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<32> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_38(this: *const Self) {
        BytecodeOperandsBase_38_4_10::detail_ForEachOperand_Lambda_Lambda_ref_214_f4cff(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<38> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_20(this: *const Self) {
        BytecodeOperandsBase_20_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_c546b(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<20> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_22(this: *const Self) {
        BytecodeOperandsBase_22_3_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_a75b3(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<22> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_28(this: *const Self) {
        BytecodeOperandsBase_28_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_2628a(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<28> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_25(this: *const Self) {
        BytecodeOperandsBase_25_3_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_beb27(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<25> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_27(this: *const Self) {
        BytecodeOperandsBase_27_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_8b2fe(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<27> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_26(this: *const Self) {
        BytecodeOperandsBase_26_3_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_4cf8b(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<26> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_34(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<34, 4>::detail_ForEachOperand_Lambda_Lambda_ref_214_baedb(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<34> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_44(this: *const Self) {
        BytecodeOperandsBase_44_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_b90c8(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<44> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_33(this: *const Self) {
        BytecodeOperandsBase_33_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_1f5a7(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<33> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_48(this: *const Self) {
        BytecodeOperandsBase_48_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_ae8d6(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<48> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_51(this: *const Self) {
        BytecodeOperandsBase_51_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_42093(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<51> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_49(this: *const Self) {
        BytecodeOperandsBase_49_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_93c03(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<49> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_52(this: *const Self) {
        BytecodeOperandsBase_52_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_cd56f(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<52> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_50(this: *const Self) {
        BytecodeOperandsBase_50_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_923f8(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<50> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_53(this: *const Self) {
        BytecodeOperandsBase_53_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_f4f37(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<53> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_21(this: *const Self) {
        BytecodeOperandsBase_21_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_fbd27(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<21> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_23(this: *const Self) {
        BytecodeOperandsBase_23_3_2_4::detail_ForEachOperand_Lambda_Lambda_ref_214_66372(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<23> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_24(this: *const Self) {
        BytecodeOperandsBase_24_3_3_3_4::detail_ForEachOperand_Lambda_Lambda_ref_214_8613d(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<24> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_18(this: *const Self) {
        BytecodeOperandsBase_18_5_4::detail_ForEachOperand_Lambda_Lambda_ref_214_0032c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<18> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_19(this: *const Self) {
        BytecodeOperandsBase_19_9_4::detail_ForEachOperand_Lambda_Lambda_ref_214_efd65(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<19> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_8(this: *const Self) {
        BytecodeOperandsBase_8_7_7::detail_ForEachOperand_Lambda_Lambda_ref_214_4dd07(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<8> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_16(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<16, 4>::detail_ForEachOperand_Lambda_Lambda_ref_214_4f58c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<16> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_31(this: *const Self) {
        BytecodeOperandsBase_31_7_4::detail_ForEachOperand_Lambda_Lambda_ref_214_47233(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<31> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_30(this: *const Self) {
        BytecodeOperandsBase_30_7_1_4::detail_ForEachOperand_Lambda_Lambda_ref_214_e152c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<30> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_29(this: *const Self) {
        BytecodeOperandsBase_29_7_1_4::detail_ForEachOperand_Lambda_Lambda_ref_214_3a58f(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<29> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_39(this: *const Self) {
        BytecodeOperandsBase_39_5_6_4::detail_ForEachOperand_Lambda_Lambda_ref_214_4ab86(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<39> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_40(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<40, 5>::detail_ForEachOperand_Lambda_Lambda_ref_214_9ee17(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<40> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_41(this: *const Self) {
        BytecodeOperandsBase_41_5_6_4::detail_ForEachOperand_Lambda_Lambda_ref_214_e174b(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<41> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_42(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<42, 5>::detail_ForEachOperand_Lambda_Lambda_ref_214_e3cb0(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<42> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_17(this: *const Self) {
        BytecodeOperandsBase_17_5_6_4::detail_ForEachOperand_Lambda_Lambda_ref_214_49d87(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<17> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_37(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<37, 5>::detail_ForEachOperand_Lambda_Lambda_ref_214_a5a2c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<37> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_12(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<12, 7>::detail_ForEachOperand_Lambda_Lambda_ref_214_9b810(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<12> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_2(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<2, 4>::detail_ForEachOperand_Lambda_Lambda_ref_214_4643e(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<2> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_11(this: *const Self) {
        BytecodeOperandsBase_11_7_8::detail_ForEachOperand_Lambda_Lambda_ref_214_ce445(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<11> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_4(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<4, 7>::detail_ForEachOperand_Lambda_Lambda_ref_214_4a5e5(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<4> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_6(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<6, 7>::detail_ForEachOperand_Lambda_Lambda_ref_214_9e06b(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<6> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_35(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<35, 5>::detail_ForEachOperand_Lambda_Lambda_ref_214_653cf(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<35> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_7(this: *const Self) {
        BytecodeOperandsBase_7_7_1::detail_ForEachOperand_Lambda_Lambda_ref_214_1aec5(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<7> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_54(this: *const Self) {
        detail_BytecodeOperandsBase_03665::<54, 10>::detail_ForEachOperand_Lambda_Lambda_ref_214_a176d(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<54> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_56(this: *const Self) {
        detail_BytecodeOperandsBase_03665::<56, 3>::detail_ForEachOperand_Lambda_Lambda_ref_214_17028(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<56> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_55(this: *const Self) {
        detail_BytecodeOperandsBase_d20ab::<55, 2>::detail_ForEachOperand_Lambda_Lambda_ref_214_da94c(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<55> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_57(this: *const Self) {
        detail_BytecodeOperandsBase_d20ab::<57, 3>::detail_ForEachOperand_Lambda_Lambda_ref_214_893ad(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<57> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_58(this: *const Self) {
        detail_BytecodeOperandsBase_d20ab::<58, 10>::detail_ForEachOperand_Lambda_Lambda_ref_214_357ca(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<58> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_60(this: *const Self) {
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::detail_ForEachOperand_Lambda_Lambda_ref_214_bd361(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<60> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_59(this: *const Self) {
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::detail_ForEachOperand_Lambda_Lambda_ref_214_ccf0f(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<59> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_3(this: *const Self) {
        BytecodeOperandsBase_3_7_5::detail_ForEachOperand_Lambda_Lambda_ref_214_37ebb(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<3> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }

    #[inline]
    pub unsafe fn call_5(this: *const Self) {
        detail_BytecodeOperandsBase_076af::<5, 7>::detail_ForEachOperand_Lambda_Lambda_ref_214_711b4(
            &mut RegExpBytecodeDisassembleSingle_Lambda_call_Lambda::<5> {
                os: (*this).os,
                pc: (*this).pc,
                no_gc: (*this).no_gc,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<const BC: u8> {
    pub os: *mut StdoutStream,
    pub pc: *mut *const u8,
    pub no_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<47> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_f43df(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_47_5_4::detail_Name_Operand_baf59(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_47_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_ff7dd(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_47_5_4::detail_Name_Operand_baf59(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_47_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<15> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_d7a3f(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<15, 5>::detail_Name_Operand_c59a8(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<15, 5>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<9> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_1d525(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_9_7_5::detail_Name_Operand_fc829(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_9_7_5::Get::<i16, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_f14e5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_9_7_5::detail_Name_Operand_fc829(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_9_7_5::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<45> {
    #[inline]
    pub unsafe fn regexp_call_const_64_3038f<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_45_2_2_4::detail_Name_Operand_4c129(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_45_2_2_4::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<46> {
    #[inline]
    pub unsafe fn regexp_call_const_64_8c833<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_46_2_2_4::detail_Name_Operand_5faef(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_46_2_2_4::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<36> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_a858b(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<36, 0>::detail_Name_Operand_a9dcf(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<36, 0>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<43> {
    #[inline]
    pub unsafe fn regexp_call_const_64_0b71b<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_43_2_4::detail_Name_Operand_82238(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_43_2_4::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<32> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_8ff63(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_32_5_4::detail_Name_Operand_250c5(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_32_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_df9a9(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_32_5_4::detail_Name_Operand_250c5(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_32_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<38> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_74158(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_38_4_10::detail_Name_Operand_516b5(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_38_4_10::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_34989(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_38_4_10::detail_Name_Operand_516b5(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_38_4_10::Get_1(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<20> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_a7024(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_20_3_4::detail_Name_Operand_ccffb(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_20_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_89f96(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_20_3_4::detail_Name_Operand_ccffb(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_20_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<22> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_94760(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_22_3_2_4::detail_Name_Operand_8e9c6(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_22_3_2_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_636e7<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_22_3_2_4::detail_Name_Operand_8e9c6(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_22_3_2_4::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<28> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_cbdc9(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_28_3_4::detail_Name_Operand_2c2e3(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_28_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_087ce(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_28_3_4::detail_Name_Operand_2c2e3(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_28_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<25> {
    #[inline]
    pub unsafe fn regexp_call_const_64_b0237<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_25_3_3_4::detail_Name_Operand_8adff(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_25_3_3_4::Get::<u16, N>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_a94b7(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_25_3_3_4::detail_Name_Operand_8adff(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_25_3_3_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<27> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_d6c5c(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_27_3_4::detail_Name_Operand_c9132(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_27_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_16bc3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_27_3_4::detail_Name_Operand_c9132(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_27_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<26> {
    #[inline]
    pub unsafe fn regexp_call_const_64_0d2ff<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_26_3_3_4::detail_Name_Operand_e3f30(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_26_3_3_4::Get::<u16, N>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_580d7(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_26_3_3_4::detail_Name_Operand_e3f30(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_26_3_3_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<34> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_f6aee(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<34, 4>::detail_Name_Operand_34429(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<34, 4>::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<44> {
    #[inline]
    pub unsafe fn regexp_call_const_64_368d5<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_44_2_4::detail_Name_Operand_67522(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_44_2_4::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<33> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_19135(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_33_5_4::detail_Name_Operand_29577(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_33_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_e9a25(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_33_5_4::detail_Name_Operand_29577(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_33_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<48> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_e3386(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_48_7_4::detail_Name_Operand_31706(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_48_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_51bef(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_48_7_4::detail_Name_Operand_31706(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_48_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<51> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_361be(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_51_7_4::detail_Name_Operand_08ebe(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_51_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_fe458(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_51_7_4::detail_Name_Operand_08ebe(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_51_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<49> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_e69f8(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_49_7_4::detail_Name_Operand_703a6(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_49_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_83c48(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_49_7_4::detail_Name_Operand_703a6(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_49_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<52> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_ea01f(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_52_7_4::detail_Name_Operand_cbe44(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_52_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_b70b2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_52_7_4::detail_Name_Operand_cbe44(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_52_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<50> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_1810e(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_50_7_4::detail_Name_Operand_07fe6(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_50_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_c10a1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_50_7_4::detail_Name_Operand_07fe6(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_50_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<53> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_f192e(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_53_7_4::detail_Name_Operand_c69e3(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_53_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_eb442(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_53_7_4::detail_Name_Operand_c69e3(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_53_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<21> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_2b404(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_21_3_4::detail_Name_Operand_d5b6d(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_21_3_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_1d97b(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_21_3_4::detail_Name_Operand_d5b6d(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_21_3_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<23> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_2eeee(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_23_3_2_4::detail_Name_Operand_023bd(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_23_3_2_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_c8bab<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_23_3_2_4::detail_Name_Operand_023bd(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_23_3_2_4::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<24> {
    #[inline]
    pub unsafe fn regexp_call_const_64_64271<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_24_3_3_3_4::Name(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_24_3_3_3_4::Get::<u16, N>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_3_const_64_3c342(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_24_3_3_3_4::Name(3),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_24_3_3_3_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<18> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_13253(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_18_5_4::detail_Name_Operand_e42ff(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_18_5_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_60c79(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_18_5_4::detail_Name_Operand_e42ff(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_18_5_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<19> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_f37c0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_19_9_4::detail_Name_Operand_4eff8(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_19_9_4::Get::<StandardCharacterSet, 1>(*(*this).pc, *(*this).no_gc);
        op_shl_StandardCharacterSet((*this).os as *mut ostream, val);
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_86829(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_19_9_4::detail_Name_Operand_4eff8(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_19_9_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<8> {
    #[inline]
    pub unsafe fn regexp_call_const_64_bca0f<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_8_7_7::detail_Name_Operand_3fae1(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_8_7_7::Get::<u16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<16> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_8b1ce(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<16, 4>::detail_Name_Operand_ad000(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<16, 4>::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<31> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_536ad(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_31_7_4::detail_Name_Operand_d334b(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_31_7_4::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_3d8da(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_31_7_4::detail_Name_Operand_d334b(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_31_7_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<30> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_86bce(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_30_7_1_4::detail_Name_Operand_8dc96(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_30_7_1_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_35a89(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_30_7_1_4::detail_Name_Operand_8dc96(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_30_7_1_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_d9331(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_30_7_1_4::detail_Name_Operand_8dc96(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_30_7_1_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<29> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_9170f(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_29_7_1_4::detail_Name_Operand_43047(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_29_7_1_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_0745f(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_29_7_1_4::detail_Name_Operand_43047(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_29_7_1_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_d2948(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_29_7_1_4::detail_Name_Operand_43047(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_29_7_1_4::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<39> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_b72a0(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_39_5_6_4::detail_Name_Operand_af866(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_39_5_6_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_73de2(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_39_5_6_4::detail_Name_Operand_af866(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_39_5_6_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_86a1b(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_39_5_6_4::detail_Name_Operand_af866(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_39_5_6_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<40> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_a740d(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<40, 5>::detail_Name_Operand_5f850(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<40, 5>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<41> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_e3387(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_41_5_6_4::detail_Name_Operand_78283(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_41_5_6_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_31074(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_41_5_6_4::detail_Name_Operand_78283(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_41_5_6_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_5e5d8(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_41_5_6_4::detail_Name_Operand_78283(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_41_5_6_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<42> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_8755b(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<42, 5>::detail_Name_Operand_dc168(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<42, 5>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<17> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_d3d9d(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_17_5_6_4::detail_Name_Operand_87926(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_17_5_6_4::Get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_bdf3b(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_17_5_6_4::detail_Name_Operand_87926(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_17_5_6_4::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_5f7a8(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_17_5_6_4::detail_Name_Operand_87926(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_17_5_6_4::Get::<u32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<37> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_4edea(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<37, 5>::detail_Name_Operand_cd491(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<37, 5>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<12> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_49156(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<12, 7>::detail_Name_Operand_46640(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<12, 7>::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<2> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_6f6b3(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<2, 4>::detail_Name_Operand_52f08(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<2, 4>::Get::<u32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<11> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_16c6c(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_11_7_8::detail_Name_Operand_64702(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_11_7_8::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_fd31f(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_11_7_8::detail_Name_Operand_64702(1),
            ),
            c": ".as_ptr(),
        );
        let val =
            BytecodeOperandsBase_11_7_8::Get::<RegExpMacroAssembler_StackCheckFlag, 4>(*(*this).pc, *(*this).no_gc);
        op_shl((*this).os as *mut ostream, val);
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<4> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_93186(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<4, 7>::detail_Name_Operand_b4490(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<4, 7>::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<6> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_2e019(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<6, 7>::detail_Name_Operand_b6132(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<6, 7>::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<35> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_a7d0f(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<35, 5>::detail_Name_Operand_7c3db(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<35, 5>::Get::<i16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<7> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_f5de5(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_7_7_1::detail_Name_Operand_6e98b(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_7_7_1::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_1_const_64_652f9(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_7_7_1::detail_Name_Operand_6e98b(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_7_7_1::Get::<i32, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<54> {
    #[inline]
    pub unsafe fn regexp_call_const_64_7faa3<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<54, 10>::detail_Name_Operand_39d33(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<54, 10>::Get::<i16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_4b213<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<54, 10>::detail_Name_Operand_39d33(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<54, 10>::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_3_const_64_a3433(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<54, 10>::detail_Name_Operand_39d33(3),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<54, 10>::Get::<i32, 24>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_fa932(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<54, 10>::detail_Name_Operand_39d33(2),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<54, 10>::Get_2(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<56> {
    #[inline]
    pub unsafe fn regexp_call_const_64_4dec3<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<56, 3>::detail_Name_Operand_75c94(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<56, 3>::Get::<i16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_c13f7<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<56, 3>::detail_Name_Operand_75c94(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<56, 3>::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_3_const_64_9e872(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<56, 3>::detail_Name_Operand_75c94(3),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<56, 3>::Get::<i32, 8>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_9871a(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_03665::<56, 3>::detail_Name_Operand_75c94(2),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_03665::<56, 3>::Get::<u16, 6>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<55> {
    #[inline]
    pub unsafe fn regexp_call_const_64_4e1bf<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<55, 2>::detail_Name_Operand_0914b(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<i16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_9806b<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<55, 2>::detail_Name_Operand_0914b(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_4_const_64_4dc15(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<55, 2>::detail_Name_Operand_0914b(4),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<i32, 12>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_6d90b(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<55, 2>::detail_Name_Operand_0914b(2),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<55, 2>::Get::<u16, 6>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<57> {
    #[inline]
    pub unsafe fn regexp_call_const_64_12e33<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<57, 3>::detail_Name_Operand_19e04(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<i16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_2beeb<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<57, 3>::detail_Name_Operand_19e04(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<u16, N>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_e00bd<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<57, 3>::detail_Name_Operand_19e04(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_4_const_64_ed5aa(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<57, 3>::detail_Name_Operand_19e04(4),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<57, 3>::Get::<i32, 12>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<58> {
    #[inline]
    pub unsafe fn regexp_call_const_64_632a1<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<58, 10>::detail_Name_Operand_2e134(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<i16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_23ca5<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<58, 10>::detail_Name_Operand_2e134(OP),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_4_const_64_7c932(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<58, 10>::detail_Name_Operand_2e134(4),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<i32, 24>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_b1cf8(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<58, 10>::detail_Name_Operand_2e134(2),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<58, 10>::Get::<u16, 6>(*(*this).pc, *(*this).no_gc);
        op_shl_AsUC32_ref((*this).os as *mut ostream, &AsUC32::new(val as i32));
    }

    #[inline]
    pub unsafe fn regexp_call_3_const_64_0c3b1(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_d20ab::<58, 10>::detail_Name_Operand_2e134(3),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_d20ab::<58, 10>::Get_3(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<60> {
    #[inline]
    pub unsafe fn regexp_call_const_64_3b2a1<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_923b3<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<i32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_3a5b7<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_2_const_64_4439c(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Name(2),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1::Get_2(*(*this).pc, *(*this).no_gc);
        let mut i: i32 = 0;
        while i < 16 {
            crate::src::utils::ostreams::op_shl(
                (*this).os as *mut ostream,
                &AsHex::new(*val.offset(i as isize) as usize, 2, false),
            );
            i = i.wrapping_add(1);
        }
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<59> {
    #[inline]
    pub unsafe fn regexp_call_const_64_0b681<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<i16, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_const_64_09af3<const OP: i32, const N: i32>(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(OP),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<u32, N>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_4_const_64_9d084(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Name(4),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4::Get::<i32, 16>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<3> {
    #[inline]
    pub unsafe fn regexp_call_1_const_64_5af64(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3_7_5::detail_Name_Operand_5a844(1),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3_7_5::Get::<i16, 4>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }

    #[inline]
    pub unsafe fn regexp_call_0_const_64_7c76c(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                BytecodeOperandsBase_3_7_5::detail_Name_Operand_5a844(0),
            ),
            c": ".as_ptr(),
        );
        let val = BytecodeOperandsBase_3_7_5::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

impl RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<5> {
    #[inline]
    pub unsafe fn regexp_call_0_const_64_d863b(this: *const Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os as *mut ostream, c", ".as_ptr()),
                detail_BytecodeOperandsBase_076af::<5, 7>::detail_Name_Operand_5b09d(0),
            ),
            c": ".as_ptr(),
        );
        let val = detail_BytecodeOperandsBase_076af::<5, 7>::Get::<u16, 2>(*(*this).pc, *(*this).no_gc);
        crate::src::utils::ostreams::op_shl((*this).os as *mut ostream, &AsHex::new(val as usize, 2, false));
    }
}

pub unsafe fn RegExpBytecodeDisassemble(code_base: *const u8, length: u32, pattern: *const i8) {
    PrintF(c"[generated bytecode for regexp pattern: '%s']\n".as_ptr(), rt::va!(pattern));
    let mut offset: u32 = 0;
    // TODO(pthier): Consider using the BytecodeIterator.
    while offset < length {
        let pc = code_base.offset(offset as isize);
        PrintF(c"%p  %4x  ".as_ptr(), rt::va!(pc, offset));
        RegExpBytecodeDisassembleSingle(code_base, pc);
        offset = offset.wrapping_add(Bytecodes::Size_Bytecode(Bytecodes::FromPtr(pc as *const rt::c_void)) as u32);
    }
}

pub type BytecodeOperandType = u8;
pub mod bytecode_operand_type {
    pub const kInt16: u8 = 0;
    pub const kInt32: u8 = 1;
    pub const kUint32: u8 = 2;
    pub const kChar: u8 = 3;
    pub const kJumpTarget: u8 = 4;
    pub const kOffset: u8 = 5;
    pub const kBoundsCheckOffset: u8 = 6;
    pub const kRegister: u8 = 7;
    pub const kStackCheckFlag: u8 = 8;
    pub const kStandardCharacterSet: u8 = 9;
    pub const kBitTable: u8 = 10;
}

pub type Bytecode = u8;
pub mod bytecode {
    pub const kBreak: u8 = 0;
    pub const kPushCurrentPosition: u8 = 1;
    pub const kPushBacktrack: u8 = 2;
    pub const kWriteCurrentPositionToRegister: u8 = 3;
    pub const kReadCurrentPositionFromRegister: u8 = 4;
    pub const kWriteStackPointerToRegister: u8 = 5;
    pub const kReadStackPointerFromRegister: u8 = 6;
    pub const kSetRegister: u8 = 7;
    pub const kClearRegisters: u8 = 8;
    pub const kAdvanceRegister: u8 = 9;
    pub const kPopCurrentPosition: u8 = 10;
    pub const kPushRegister: u8 = 11;
    pub const kPopRegister: u8 = 12;
    pub const kFail: u8 = 13;
    pub const kSucceed: u8 = 14;
    pub const kAdvanceCurrentPosition: u8 = 15;
    pub const kGoTo: u8 = 16;
    pub const kLoadCurrentCharacter: u8 = 17;
    pub const kCheckPosition: u8 = 18;
    pub const kCheckSpecialClassRanges: u8 = 19;
    pub const kCheckCharacter: u8 = 20;
    pub const kCheckNotCharacter: u8 = 21;
    pub const kCheckCharacterAfterAnd: u8 = 22;
    pub const kCheckNotCharacterAfterAnd: u8 = 23;
    pub const kCheckNotCharacterAfterMinusAnd: u8 = 24;
    pub const kCheckCharacterInRange: u8 = 25;
    pub const kCheckCharacterNotInRange: u8 = 26;
    pub const kCheckCharacterLT: u8 = 27;
    pub const kCheckCharacterGT: u8 = 28;
    pub const kIfRegisterLT: u8 = 29;
    pub const kIfRegisterGE: u8 = 30;
    pub const kIfRegisterEqPos: u8 = 31;
    pub const kCheckAtStart: u8 = 32;
    pub const kCheckNotAtStart: u8 = 33;
    pub const kCheckFixedLengthLoop: u8 = 34;
    pub const kSetCurrentPositionFromEnd: u8 = 35;
    pub const kBacktrack: u8 = 36;
    pub const kLoadCurrentCharacterUnchecked: u8 = 37;
    pub const kCheckBitInTable: u8 = 38;
    pub const kLoad2CurrentChars: u8 = 39;
    pub const kLoad2CurrentCharsUnchecked: u8 = 40;
    pub const kLoad4CurrentChars: u8 = 41;
    pub const kLoad4CurrentCharsUnchecked: u8 = 42;
    pub const kCheck4Chars: u8 = 43;
    pub const kCheckNot4Chars: u8 = 44;
    pub const kAndCheck4Chars: u8 = 45;
    pub const kAndCheckNot4Chars: u8 = 46;
    pub const kAdvanceCpAndGoto: u8 = 47;
    pub const kCheckNotBackRef: u8 = 48;
    pub const kCheckNotBackRefNoCase: u8 = 49;
    pub const kCheckNotBackRefNoCaseUnicode: u8 = 50;
    pub const kCheckNotBackRefBackward: u8 = 51;
    pub const kCheckNotBackRefNoCaseBackward: u8 = 52;
    pub const kCheckNotBackRefNoCaseUnicodeBackward: u8 = 53;
    pub const kSkipUntilBitInTable: u8 = 54;
    pub const kSkipUntilCharAnd: u8 = 55;
    pub const kSkipUntilChar: u8 = 56;
    pub const kSkipUntilCharOrChar: u8 = 57;
    pub const kSkipUntilGtOrNotBitInTable: u8 = 58;
    pub const kSkipUntilOneOfMasked: u8 = 59;
    pub const kSkipUntilOneOfMasked3: u8 = 60;
    /// The COUNT_BYTECODE macro will turn this into kLast = -1 +1 +1... which will
    /// evaluate to the same value as the last real bytecode.
    pub const kLast: u8 = 60;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bytecodes {
    pub _empty: u8,
}

impl Bytecodes {
    pub const kCount: i32 = bytecode::kLast as i32 + 1;

    #[inline]
    pub unsafe fn ToByte(bc: Bytecode) -> u8 { bc }

    #[inline]
    pub unsafe fn FromByte(byte: u8) -> Bytecode { byte }

    /// Extract the bytecode from the given `ptr`, which must point at the
    /// word32-aligned region containing the bytecode. Endian-ness independent.
    #[inline]
    pub unsafe fn FromPtr(ptr: *const rt::c_void) -> Bytecode { Self::FromByte(*(ptr as *const u8)) }

    #[inline]
    pub unsafe fn IsValid(byte: u8) -> bool { (byte as i32) < Self::kCount }

    #[inline]
    pub unsafe fn IsValidJumpTarget(byte: u8) -> bool {
        Self::IsValid(byte) && Self::FromByte(byte) != bytecode::kBreak
    }
}
