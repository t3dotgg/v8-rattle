// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::tuple::tuple;
use crate::src::copies::lib::__type_traits::integral_constant::{
    integral_constant_usize_0, integral_constant_usize_1, integral_constant_usize_2, integral_constant_usize_3,
    integral_constant_usize_4,
};
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize, integer_sequence_usize_0_1, integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3,
    integer_sequence_usize_0_1_2_3_4, integer_sequence_usize_0_1_2_3_4_5, integer_sequence_usize_0_1_2_3_4_5_6,
};
use crate::src::copies::lib::tuple::{
    __Cr_tuple_Register_ref_Register_ref_8ec84, get_0_1c2f, get_0_3316, get_0_3e82, get_0_4148, get_0_4b05, get_0_559f,
    get_0_7f09, get_0_Handle_FeedbackVector_1094, get_0_Handle_Name_0612, get_0_Handle_Name_1aef,
    get_0_Handle_ScopeInfo_u32, get_0_Input, get_0_Input_0a1c, get_0_Input_25a0, get_0_Input_3109, get_0_Input_6e10,
    get_0_Input_Input, get_0_Input_Input_0948, get_0_Input_Input_2662, get_0_Input_Input_4225, get_0_Input_Input_58c0,
    get_0_Input_Input_5e12, get_0_Input_Input_6d2e, get_0_Input_Input_Input, get_0_Input_Input_Input_Input,
    get_0_Input_Input_Register, get_0_Input_Input_Tagged_Smi, get_0_Input_Input_b28e, get_0_Input_Input_bf8a,
    get_0_Input_Input_d063, get_0_Input_Input_fef2, get_0_Input_Input_i32_i32, get_0_Input_Tagged_Smi,
    get_0_Input_c734, get_0_Input_i32_06fa, get_0_Input_i32_Handle_BytecodeArray, get_0_Input_i32_Input,
    get_0_Input_i32_i32, get_0_Input_ref, get_0_Input_ref_19ab, get_0_Input_ref_27ee,
    get_0_Input_ref_Input_ref_Input_ref, get_0_Input_ref_Tagged_Smi_ref, get_0_Input_u32, get_0_Register,
    get_0_Register_0375, get_0_Register_11c8, get_0_Register_Register, get_0_Register_Register_Register,
    get_0_Register_Register_i32, get_0_Register_i32_Register, get_0_Register_ref, get_0_Register_ref_1077,
    get_0_Register_ref_Register_ref_1094, get_0_Register_ref_a29d, get_0_Register_ref_bfc8, get_0_XMMRegister,
    get_0_XMMRegister_ref, get_0_abf3, get_0_c677, get_0_i32_Input_2d15, get_0_i32_Input_Input_Input_Input, get_1_0069,
    get_1_1b87, get_1_2cd2, get_1_5ad0, get_1_60aa, get_1_64af, get_1_7d69, get_1_8199, get_1_81f7,
    get_1_Handle_Name_8bb1, get_1_Handle_Name_f9e5, get_1_Handle_ScopeInfo_u32, get_1_Input_0311, get_1_Input_43cf,
    get_1_Input_Input, get_1_Input_Input_2f11, get_1_Input_Input_3fd5, get_1_Input_Input_6a2f, get_1_Input_Input_6b3f,
    get_1_Input_Input_86a5, get_1_Input_Input_98bd, get_1_Input_Input_9f6e, get_1_Input_Input_Input,
    get_1_Input_Input_Input_Input, get_1_Input_Input_Register, get_1_Input_Input_Tagged_Smi, get_1_Input_Input_a90f,
    get_1_Input_Input_c367, get_1_Input_Input_d75b, get_1_Input_Input_i32_i32, get_1_Input_Tagged_Smi,
    get_1_Input_b8be, get_1_Input_c20e, get_1_Input_f189, get_1_Input_i32_Handle_BytecodeArray, get_1_Input_i32_Input,
    get_1_Input_i32_ce87, get_1_Input_i32_i32, get_1_Input_ref_0fa3, get_1_Input_ref_23d4, get_1_Input_ref_36a4,
    get_1_Input_ref_37f1, get_1_Input_ref_3f43, get_1_Input_ref_58bf, get_1_Input_ref_5e1e, get_1_Input_ref_5f72,
    get_1_Input_ref_6256, get_1_Input_ref_68dc, get_1_Input_ref_6900, get_1_Input_ref_86f9, get_1_Input_ref_8a6e,
    get_1_Input_ref_Input_ref, get_1_Input_ref_Input_ref_Input_ref, get_1_Input_ref_Input_ref_u32_ref,
    get_1_Input_ref_Tagged_Smi_ref, get_1_Input_ref_b689, get_1_Input_ref_b79b, get_1_Input_ref_bfd7,
    get_1_Input_ref_c4fd, get_1_Input_ref_cf18, get_1_Input_ref_d3d9, get_1_Input_ref_d93f, get_1_Input_ref_dae7,
    get_1_Input_ref_dd58, get_1_Input_ref_ef03, get_1_Input_ref_f559, get_1_Input_u32, get_1_Register_81fe,
    get_1_Register_Register, get_1_Register_Register_Register, get_1_Register_Register_i32, get_1_Register_cf41,
    get_1_Register_i32_Register, get_1_Register_ref_0e2a, get_1_Register_ref_2b26,
    get_1_Register_ref_Register_ref_1094, get_1_Register_ref_f325, get_1_a1d2, get_1_a503, get_1_b0a4,
    get_1_bool_V_Map, get_1_bool_V_Object_f1ae, get_1_bool_V_Word64, get_1_c149, get_1_c17e_tuple_a753_ref, get_1_c6e3,
    get_1_d425, get_1_d9df, get_1_de6a, get_1_ef7b, get_1_i32_Input_Input_Input_Input, get_1_i32_Input_b722,
    get_2_02fd, get_2_36eb, get_2_5105, get_2_584b, get_2_679b, get_2_6edc, get_2_7cf2, get_2_8008, get_2_9006,
    get_2_916b, get_2_Handle_Name_eb0e, get_2_Handle_Name_ef4c, get_2_Input_09e4, get_2_Input_1c7e, get_2_Input_51e3,
    get_2_Input_9920, get_2_Input_Input_12d9, get_2_Input_Input_34e8, get_2_Input_Input_369a, get_2_Input_Input_520c,
    get_2_Input_Input_6786, get_2_Input_Input_8f8a, get_2_Input_Input_98d5, get_2_Input_Input_Input,
    get_2_Input_Input_Input_Input, get_2_Input_Input_Register, get_2_Input_Input_Tagged_Smi, get_2_Input_Input_b8d3,
    get_2_Input_Input_bc32, get_2_Input_Input_e927, get_2_Input_Input_i32_i32, get_2_Input_be21, get_2_Input_i32_004f,
    get_2_Input_i32_Handle_BytecodeArray, get_2_Input_i32_Input, get_2_Input_i32_i32, get_2_Input_ref_0a64,
    get_2_Input_ref_0a7f, get_2_Input_ref_148f, get_2_Input_ref_1bdc, get_2_Input_ref_275f, get_2_Input_ref_3a69,
    get_2_Input_ref_4353, get_2_Input_ref_581c, get_2_Input_ref_5d32, get_2_Input_ref_6e55, get_2_Input_ref_7233,
    get_2_Input_ref_734a, get_2_Input_ref_89c4, get_2_Input_ref_97d7, get_2_Input_ref_Input_ref_Input_ref,
    get_2_Input_ref_Input_ref_u32_ref, get_2_Input_ref_a019, get_2_Input_ref_a886, get_2_Input_ref_b0b1,
    get_2_Input_ref_b6da, get_2_Input_ref_ca44, get_2_Input_ref_cdb6, get_2_Input_ref_e1fd, get_2_Input_ref_ec50,
    get_2_Input_ref_ee94, get_2_Input_ref_f43f, get_2_Register_5b33, get_2_Register_6be5,
    get_2_Register_Register_Register, get_2_Register_Register_i32, get_2_Register_i32_Register,
    get_2_Register_ref_0282, get_2_Register_ref_5992, get_2_Register_ref_fe2a, get_2_a679, get_2_b148,
    get_2_bool_V_Object_7756, get_2_c99a, get_2_cfa2, get_2_i32_Input_Input_Input_Input, get_2_i32_Input_b45c,
    get_3_0ba0, get_3_0e49, get_3_1d61, get_3_3a62, get_3_50d2, get_3_56eb, get_3_9d84, get_3_Handle_Name_a47f,
    get_3_Input_23e0, get_3_Input_9f63, get_3_Input_Input_0c0a, get_3_Input_Input_2a89, get_3_Input_Input_2c34,
    get_3_Input_Input_3cd2, get_3_Input_Input_4429, get_3_Input_Input_55fb, get_3_Input_Input_83a5,
    get_3_Input_Input_9731, get_3_Input_Input_Input_Input, get_3_Input_Input_ad51, get_3_Input_Input_fbf6,
    get_3_Input_Input_i32_i32, get_3_Input_a3ec, get_3_Input_i32_c240, get_3_Input_ref_01a4, get_3_Input_ref_0410,
    get_3_Input_ref_1351, get_3_Input_ref_182e, get_3_Input_ref_389c, get_3_Input_ref_51fc, get_3_Input_ref_6f1d,
    get_3_Input_ref_9046, get_3_Input_ref_96c8, get_3_Input_ref_a002, get_3_Input_ref_a04b, get_3_Input_ref_a205,
    get_3_Input_ref_af57, get_3_Input_ref_b65a, get_3_Input_ref_b989, get_3_Input_ref_c43d, get_3_Input_ref_d7b2,
    get_3_Input_ref_dadf, get_3_Input_ref_e954, get_3_Input_ref_f305, get_3_Register_3fc0, get_3_Register_adee,
    get_3_a26d, get_3_a8b8, get_3_bool_V_Object_cc51, get_3_d3ab, get_3_e446, get_3_f8d9,
    get_3_i32_Input_Input_Input_Input, get_3_i32_Input_b6eb, get_4_62f8, get_4_7312, get_4_7a6e, get_4_9e28,
    get_4_Input_4a19, get_4_Input_Input_3d17, get_4_Input_Input_5bee, get_4_Input_Input_5dcb, get_4_Input_Input_c05f,
    get_4_Input_Input_d32f, get_4_Input_Input_fce7, get_4_Input_Input_fe30, get_4_Input_ref_0096, get_4_Input_ref_1833,
    get_4_Input_ref_1a7b, get_4_Input_ref_3451, get_4_Input_ref_3c65, get_4_Input_ref_430f, get_4_Input_ref_4c22,
    get_4_Input_ref_4d91, get_4_Input_ref_6368, get_4_Input_ref_7d93, get_4_Input_ref_995b, get_4_Input_ref_a196,
    get_4_Input_ref_b998, get_4_Input_ref_e062, get_4_Input_ref_e12b, get_4_Input_ref_e266, get_4_Register_b1a2,
    get_4_c9a2, get_4_e92d, get_4_i32_Input_82de, get_4_i32_Input_Input_Input_Input, get_5_Input_Input_3281,
    get_5_Input_Input_6bc7, get_5_Input_Input_cb28, get_5_Input_ref_2008, get_5_Input_ref_2743, get_5_Input_ref_38a0,
    get_5_Input_ref_3a7d, get_5_Input_ref_83a5, get_5_Input_ref_b7bc, get_5_Input_ref_e4a8, get_5_Input_ref_eacb,
    get_5_i32_Input_5f24, get_6_Input_Input_5408, get_6_Input_ref_4c32, get_6_Input_ref_54ab, get_6_Input_ref_7872,
    get_6_Input_ref_d429, get_7_Input_ref_6cdd, tuple_0611, tuple_09b5, tuple_1af2, tuple_3902, tuple_411e, tuple_4568,
    tuple_51a2, tuple_56a8, tuple_7a62, tuple_7bad, tuple_7eb5, tuple_9581, tuple_9834, tuple_9cab, tuple_9ccf,
    tuple_Handle_FeedbackVector, tuple_Handle_Name_a4c2, tuple_Handle_Name_a9a5, tuple_Handle_ScopeInfo_u32,
    tuple_Input, tuple_Input_6124, tuple_Input_6f93, tuple_Input_8f1e, tuple_Input_Input, tuple_Input_Input_3c3b,
    tuple_Input_Input_5ff3, tuple_Input_Input_Input, tuple_Input_Input_Input_Input, tuple_Input_Input_Register,
    tuple_Input_Input_Tagged_Smi, tuple_Input_Input_cbec, tuple_Input_Input_d82d, tuple_Input_Input_f31f,
    tuple_Input_Input_i32_4ed5, tuple_Input_Input_i32_91be, tuple_Input_Input_i32_9b4b, tuple_Input_Input_i32_bfed,
    tuple_Input_Input_i32_f137, tuple_Input_Input_i32_i32, tuple_Input_Tagged_Smi, tuple_Input_ee41, tuple_Input_f56c,
    tuple_Input_i32_Handle_BytecodeArray, tuple_Input_i32_Input, tuple_Input_i32_Input_70b9, tuple_Input_i32_i32,
    tuple_Input_ref, tuple_Input_ref_12b2, tuple_Input_ref_182f, tuple_Input_ref_2a0c, tuple_Input_ref_2fd3,
    tuple_Input_ref_333e, tuple_Input_ref_3407, tuple_Input_ref_3b20, tuple_Input_ref_439f, tuple_Input_ref_57b9,
    tuple_Input_ref_6539, tuple_Input_ref_684a, tuple_Input_ref_7f6f, tuple_Input_ref_907e, tuple_Input_ref_Input_ref,
    tuple_Input_ref_Input_ref_Input_ref, tuple_Input_ref_Input_ref_Register_ref, tuple_Input_ref_Input_ref_u32_ref,
    tuple_Input_ref_Tagged_Smi_ref, tuple_Input_ref_a288, tuple_Input_ref_a3c0, tuple_Input_ref_a606,
    tuple_Input_ref_a7cc, tuple_Input_ref_b43e, tuple_Input_ref_ba12, tuple_Input_ref_c22c, tuple_Input_ref_cb8b,
    tuple_Input_ref_f246, tuple_Input_ref_fc71, tuple_Input_u32, tuple_Register, tuple_Register_Register,
    tuple_Register_Register_Register, tuple_Register_Register_i32, tuple_Register_ba97, tuple_Register_cabd,
    tuple_Register_i32_Register, tuple_Register_ref, tuple_Register_ref_551a, tuple_Register_ref_a90c,
    tuple_Register_ref_ba4c, tuple_V_Map, tuple_V_Object_V_Word32_V_Word32, tuple_V_Word64, tuple_XMMRegister,
    tuple_XMMRegister_ref, tuple_a240, tuple_a753, tuple_bb99, tuple_bbe0, tuple_bool, tuple_bool_V_Map,
    tuple_bool_V_Object_V_Word32_V_Word32, tuple_bool_V_Word64, tuple_d722, tuple_f901, tuple_f97c,
    tuple_i32_Input_Input_Input_Input, tuple_i32_Input_Input_af18,
};
use crate::src::maglev::maglev_assembler::{
    MoveArgumentsForBuiltin_1025_daf0_Lambda, MoveArgumentsForBuiltin_1027_b743_Lambda,
    MoveArgumentsForBuiltin_1029_39c0_Lambda, MoveArgumentsForBuiltin_1031_abb6_Lambda,
    MoveArgumentsForBuiltin_1033_9e13_Lambda, MoveArgumentsForBuiltin_1035_f733_Lambda,
    MoveArgumentsForBuiltin_1037_55b4_Lambda, MoveArgumentsForBuiltin_1039_3778_Lambda,
    MoveArgumentsForBuiltin_1041_4391_Lambda, MoveArgumentsForBuiltin_1043_7f1d_Lambda,
    MoveArgumentsForBuiltin_1045_45fe_Lambda, MoveArgumentsForBuiltin_1046_eb5e_Lambda,
    MoveArgumentsForBuiltin_1048_6103_Lambda, MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda,
    MoveArgumentsForBuiltin_1051_Input_Input_Lambda, MoveArgumentsForBuiltin_1052_Input_Input_Lambda,
    MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda,
    MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda, MoveArgumentsForBuiltin_1069_df53_Lambda,
    MoveArgumentsForBuiltin_1070_ff3f_Lambda, MoveArgumentsForBuiltin_1072_c097_Lambda,
    MoveArgumentsForBuiltin_1080_e5da_Lambda, MoveArgumentsForBuiltin_1081_Input_Lambda,
    MoveArgumentsForBuiltin_1082_Input_Lambda, MoveArgumentsForBuiltin_1083_Input_Lambda,
    MoveArgumentsForBuiltin_1088_Input_Input_Lambda, MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda,
    MoveArgumentsForBuiltin_1089_Input_Input_Lambda, MoveArgumentsForBuiltin_1128_2bf5_Lambda,
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda, MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda,
    MoveArgumentsForBuiltin_120_000a_Lambda, MoveArgumentsForBuiltin_121_e687_Lambda,
    MoveArgumentsForBuiltin_134_XMMRegister_ref_Lambda, MoveArgumentsForBuiltin_135_Register_ref_Lambda,
    MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda,
    MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda, MoveArgumentsForBuiltin_140_dd20_Lambda,
    MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda,
    MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda,
    MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda, MoveArgumentsForBuiltin_1421_8557_Lambda,
    MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda, MoveArgumentsForBuiltin_1460_8a90_Lambda,
    MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda, MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda,
    MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda,
    MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda,
    MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda, MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda,
    MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda, MoveArgumentsForBuiltin_255_f7de_Lambda,
    MoveArgumentsForBuiltin_256_393c_Lambda, MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda,
    MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda, MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda,
    MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda, MoveArgumentsForBuiltin_437_Input_800b_Lambda,
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda, MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda,
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda, MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda,
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda, MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda,
    MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda, MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda,
    MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda, MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda,
    MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda, MoveArgumentsForBuiltin_501_Input_e1c2_Lambda,
    MoveArgumentsForBuiltin_502_Input_9d6e_Lambda, MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda,
    MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda,
    MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda, MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda,
    MoveArgumentsForBuiltin_620_6773_Lambda, MoveArgumentsForBuiltin_621_f912_Lambda,
    MoveArgumentsForBuiltin_622_0eee_Lambda, MoveArgumentsForBuiltin_623_4090_Lambda,
    MoveArgumentsForBuiltin_624_5975_Lambda, MoveArgumentsForBuiltin_625_b72e_Lambda,
    MoveArgumentsForBuiltin_626_9142_Lambda, MoveArgumentsForBuiltin_627_5216_Lambda,
    MoveArgumentsForBuiltin_628_790b_Lambda, MoveArgumentsForBuiltin_629_4024_Lambda,
    MoveArgumentsForBuiltin_630_f633_Lambda, MoveArgumentsForBuiltin_631_9e3a_Lambda,
    MoveArgumentsForBuiltin_64_Input_bb0c_Lambda, MoveArgumentsForBuiltin_675_1fe8_Lambda,
    MoveArgumentsForBuiltin_676_e778_Lambda, MoveArgumentsForBuiltin_677_33ac_Lambda,
    MoveArgumentsForBuiltin_678_572a_Lambda, MoveArgumentsForBuiltin_679_d491_Lambda,
    MoveArgumentsForBuiltin_680_cf45_Lambda, MoveArgumentsForBuiltin_698_3add_Lambda,
    MoveArgumentsForBuiltin_699_24be_Lambda, MoveArgumentsForBuiltin_700_329d_Lambda,
    MoveArgumentsForBuiltin_701_6d2f_Lambda, MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda,
    MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda, MoveArgumentsForBuiltin_74_Input_842f_Lambda,
    MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda, MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda,
    MoveArgumentsForBuiltin_906_d3a8_Lambda, MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda,
};

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple(tpl: tuple, p2: integer_sequence_usize) -> tuple { rt::zeroed!(tuple) }

#[inline]
pub unsafe fn tuple_slice_impl_0_cce2(
    tpl: *const tuple_i32_Input_Input_af18,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_i32_Input_Input_Input_Input {
    tuple_i32_Input_Input_Input_Input::new__And_0(
        *get_0_i32_Input_2d15(tpl),
        *get_1_i32_Input_b722(tpl),
        *get_2_i32_Input_b45c(tpl),
        *get_3_i32_Input_b6eb(tpl),
        *get_4_i32_Input_82de(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_f1e2(tpl: *const tuple_9ccf, p2: integer_sequence_usize_0) -> tuple_9ccf {
    tuple_9ccf::new__And_0(*get_0_c677(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_46b8(tpl: *const tuple_9ccf, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_0_e975(tpl: *const tuple_f97c, p2: integer_sequence_usize_0_1_2) -> tuple_f97c {
    tuple_f97c::new__And_0(*get_0_1c2f(tpl), *get_1_a1d2(tpl), *get_2_b148(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1c76(
    tpl: *const tuple_d722,
    p2: integer_sequence_usize_0,
) -> tuple_Handle_FeedbackVector {
    tuple_Handle_FeedbackVector::new__And_0(*get_0_3316(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_05fb(
    tpl: *const tuple_7a62,
    p2: integer_sequence_usize_0,
) -> tuple_Handle_FeedbackVector {
    tuple_Handle_FeedbackVector::new__And_0(*get_0_4148(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6dec(tpl: *const tuple_bbe0, p2: integer_sequence_usize_0_1_2_3) -> tuple_bbe0 {
    tuple_bbe0::new__And_0(*get_0_abf3(tpl), *get_1_1b87(tpl), *get_2_8008(tpl), *get_3_a8b8(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_038b(tpl: *const tuple_4568, p2: integer_sequence_usize_0_1_2_3) -> tuple_4568 {
    tuple_4568::new__And_0(*get_0_559f(tpl), *get_1_60aa(tpl), *get_2_6edc(tpl), *get_3_d3ab(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1228(tpl: *const tuple_0611, p2: integer_sequence_usize_0_1_2_3) -> tuple_0611 {
    tuple_0611::new__And_0(*get_0_7f09(tpl), *get_1_b0a4(tpl), *get_2_679b(tpl), *get_3_56eb(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Handle_FeedbackVector_0(
    tpl: *const tuple_Handle_FeedbackVector,
    p2: integer_sequence_usize_0,
) -> tuple_Handle_FeedbackVector {
    tuple_Handle_FeedbackVector::new__And_0(*get_0_Handle_FeedbackVector_1094(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_0a7a(
    tpl: *const tuple_Handle_Name_a4c2,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Handle_Name_a4c2 {
    tuple_Handle_Name_a4c2::new__And_0(
        *get_0_Handle_Name_1aef(tpl),
        *get_1_Handle_Name_8bb1(tpl),
        *get_2_Handle_Name_eb0e(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_05c5(
    tpl: *const tuple_Handle_Name_a9a5,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Handle_Name_a9a5 {
    tuple_Handle_Name_a9a5::new__And_0(
        *get_0_Handle_Name_0612(tpl),
        *get_1_Handle_Name_f9e5(tpl),
        *get_2_Handle_Name_ef4c(tpl),
        *get_3_Handle_Name_a47f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Handle_ScopeInfo_u32_0_1(
    tpl: *const tuple_Handle_ScopeInfo_u32,
    p2: integer_sequence_usize_0_1,
) -> tuple_Handle_ScopeInfo_u32 {
    tuple_Handle_ScopeInfo_u32::new__And_0(*get_0_Handle_ScopeInfo_u32(tpl), *get_1_Handle_ScopeInfo_u32(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_adc7(tpl: *const tuple_a240, p2: integer_sequence_usize_0_1) -> tuple_a240 {
    tuple_a240::new__And_0(*get_0_4b05(tpl), *get_1_de6a(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_ba17(tpl: *const tuple_411e, p2: integer_sequence_usize_0_1_2_3) -> tuple_411e {
    tuple_411e::new__And_0(*get_0_3e82(tpl), *get_1_d9df(tpl), *get_2_5105(tpl), *get_3_50d2(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6ee9(
    tpl: *const tuple_Register_ref_ba4c,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Register_i32_Register {
    tuple_Register_i32_Register::new_Register_ref_6b20(
        *get_0_Register_ref_a29d(tpl),
        *get_1_Register_ref_2b26(tpl),
        *get_2_Register_ref_5992(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_4c12(
    tpl: *const tuple_Register_ref_a90c,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Register_Register_i32 {
    tuple_Register_Register_i32::new_Register_ref_11e6(
        *get_0_Register_ref_1077(tpl),
        *get_1_Register_ref_f325(tpl),
        *get_2_Register_ref_0282(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_8848(
    tpl: *const tuple_Register_ref_551a,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Register_Register_Register {
    tuple_Register_Register_Register::new_Register_ref_2907(
        *get_0_Register_ref_bfc8(tpl),
        *get_1_Register_ref_0e2a(tpl),
        *get_2_Register_ref_fe2a(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_ef6d(
    tpl: *const __Cr_tuple_Register_ref_Register_ref_8ec84,
    p2: integer_sequence_usize_0_1,
) -> tuple_Register_Register {
    tuple_Register_Register::new_Register_ref_Register_ref_0(
        *get_0_Register_ref_Register_ref_1094(tpl),
        *get_1_Register_ref_Register_ref_1094(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Register_ref_0(
    tpl: *const tuple_Register_ref,
    p2: integer_sequence_usize_0,
) -> tuple_Register {
    tuple_Register::new_Register_ref_0(*get_0_Register_ref(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_40c1(
    tpl: *const tuple_Register_i32_Register,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Register_i32_Register {
    tuple_Register_i32_Register::new__And_0(
        *get_0_Register_i32_Register(tpl),
        *get_1_Register_i32_Register(tpl),
        *get_2_Register_i32_Register(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_985d(
    tpl: *const tuple_Register_cabd,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Register_cabd {
    tuple_Register_cabd::new__And_0(
        *get_0_Register_11c8(tpl),
        *get_1_Register_cf41(tpl),
        *get_2_Register_6be5(tpl),
        *get_3_Register_3fc0(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6a03(
    tpl: *const tuple_Register_Register_i32,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Register_Register_i32 {
    tuple_Register_Register_i32::new__And_0(
        *get_0_Register_Register_i32(tpl),
        *get_1_Register_Register_i32(tpl),
        *get_2_Register_Register_i32(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_afcd(
    tpl: *const tuple_Register_ba97,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Register_ba97 {
    tuple_Register_ba97::new__And_0(
        *get_0_Register_0375(tpl),
        *get_1_Register_81fe(tpl),
        *get_2_Register_5b33(tpl),
        *get_3_Register_adee(tpl),
        *get_4_Register_b1a2(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_8003(
    tpl: *const tuple_Register_Register_Register,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Register_Register_Register {
    tuple_Register_Register_Register::new__And_0(
        *get_0_Register_Register_Register(tpl),
        *get_1_Register_Register_Register(tpl),
        *get_2_Register_Register_Register(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Register_Register_0_1(
    tpl: *const tuple_Register_Register,
    p2: integer_sequence_usize_0_1,
) -> tuple_Register_Register {
    tuple_Register_Register::new__And_0(*get_0_Register_Register(tpl), *get_1_Register_Register(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Register_0(
    tpl: *const tuple_Register,
    p2: integer_sequence_usize_0,
) -> tuple_Register {
    tuple_Register::new__And_0(*get_0_Register(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_XMMRegister_ref_0(
    tpl: *const tuple_XMMRegister_ref,
    p2: integer_sequence_usize_0,
) -> tuple_XMMRegister {
    tuple_XMMRegister::new_XMMRegister_ref_0(*get_0_XMMRegister_ref(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_XMMRegister_0(
    tpl: *const tuple_XMMRegister,
    p2: integer_sequence_usize_0,
) -> tuple_XMMRegister {
    tuple_XMMRegister::new__And_0(*get_0_XMMRegister(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_51fc(
    tpl: *const tuple_Input_ref_f246,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_ee41 {
    tuple_Input_ee41::new_Input_ref_9ad3(
        *get_0_Input_ref_27ee(tpl),
        *get_1_Input_ref_f559(tpl),
        *get_2_Input_ref_89c4(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_cb35(
    tpl: *const tuple_Input_ref_Tagged_Smi_ref,
    p2: integer_sequence_usize_0_1,
) -> tuple_Input_Tagged_Smi {
    tuple_Input_Tagged_Smi::new_Input_ref_Tagged_Smi_ref_0(
        *get_0_Input_ref_Tagged_Smi_ref(tpl),
        *get_1_Input_ref_Tagged_Smi_ref(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_3f5d(
    tpl: *const tuple_Input_ref_Input_ref_Register_ref,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_Input_Register {
    tuple_Input_Input_Register::new_Input_ref_cf1a(
        *get_0_Input_ref_19ab(tpl),
        *get_1_Input_ref_d3d9(tpl),
        *get_2_Input_ref_275f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_c218(
    tpl: *const tuple_Input_ref_Input_ref_Input_ref,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_Input_Input {
    tuple_Input_Input_Input::new_Input_ref_Input_ref_Input_ref_0(
        *get_0_Input_ref_Input_ref_Input_ref(tpl),
        *get_1_Input_ref_Input_ref_Input_ref(tpl),
        *get_2_Input_ref_Input_ref_Input_ref(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_ref_0(
    tpl: *const tuple_Input_ref,
    p2: integer_sequence_usize_0,
) -> tuple_Input {
    tuple_Input::new_Input_ref_0(*get_0_Input_ref(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_i32_i32_0_1_2(
    tpl: *const tuple_Input_i32_i32,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_i32_i32 {
    tuple_Input_i32_i32::new__And_0(*get_0_Input_i32_i32(tpl), *get_1_Input_i32_i32(tpl), *get_2_Input_i32_i32(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_7abf(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_Input_i32_Handle_BytecodeArray::new__And_0(
        *get_0_Input_i32_Handle_BytecodeArray(tpl),
        *get_1_Input_i32_Handle_BytecodeArray(tpl),
        *get_2_Input_i32_Handle_BytecodeArray(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_fadb(
    tpl: *const tuple_Input_i32_Input_70b9,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_i32_Input {
    tuple_Input_i32_Input::new__And_0(
        *get_0_Input_i32_06fa(tpl),
        *get_1_Input_i32_ce87(tpl),
        *get_2_Input_i32_004f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_u32_0_1(
    tpl: *const tuple_Input_u32,
    p2: integer_sequence_usize_0_1,
) -> tuple_Input_u32 {
    tuple_Input_u32::new__And_0(*get_0_Input_u32(tpl), *get_1_Input_u32(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_8771(
    tpl: *const tuple_Input_ee41,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_ee41 {
    tuple_Input_ee41::new__And_0(*get_0_Input_0a1c(tpl), *get_1_Input_0311(tpl), *get_2_Input_1c7e(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2b51(
    tpl: *const tuple_Input_6f93,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_6f93 {
    tuple_Input_6f93::new__And_0(
        *get_0_Input_3109(tpl),
        *get_1_Input_43cf(tpl),
        *get_2_Input_51e3(tpl),
        *get_3_Input_23e0(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2bc3(
    tpl: *const tuple_Input_f56c,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_f56c {
    tuple_Input_f56c::new__And_0(
        *get_0_Input_6e10(tpl),
        *get_1_Input_b8be(tpl),
        *get_2_Input_9920(tpl),
        *get_3_Input_9f63(tpl),
        *get_4_Input_4a19(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_Tagged_Smi_0_1(
    tpl: *const tuple_Input_Tagged_Smi,
    p2: integer_sequence_usize_0_1,
) -> tuple_Input_Tagged_Smi {
    tuple_Input_Tagged_Smi::new__And_0(*get_0_Input_Tagged_Smi(tpl), *get_1_Input_Tagged_Smi(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_e646(
    tpl: *const tuple_Input_6124,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_6124 {
    tuple_Input_6124::new__And_0(*get_0_Input_25a0(tpl), *get_1_Input_c20e(tpl), *get_2_Input_09e4(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2a5f(
    tpl: *const tuple_Input_8f1e,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_8f1e {
    tuple_Input_8f1e::new__And_0(
        *get_0_Input_c734(tpl),
        *get_1_Input_f189(tpl),
        *get_2_Input_be21(tpl),
        *get_3_Input_a3ec(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_cd01(
    tpl: *const tuple_Input_Input_i32_f137,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_i32_i32 {
    tuple_Input_Input_i32_i32::new__And_0(
        *get_0_Input_Input_b28e(tpl),
        *get_1_Input_Input_6a2f(tpl),
        *get_2_Input_Input_98d5(tpl),
        *get_3_Input_Input_0c0a(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6088(
    tpl: *const tuple_Input_Input_i32_i32,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_i32_i32 {
    tuple_Input_Input_i32_i32::new__And_0(
        *get_0_Input_Input_i32_i32(tpl),
        *get_1_Input_Input_i32_i32(tpl),
        *get_2_Input_Input_i32_i32(tpl),
        *get_3_Input_Input_i32_i32(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_bd43(
    tpl: *const tuple_Input_Input_i32_9b4b,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_i32_9b4b {
    tuple_Input_Input_i32_9b4b::new__And_0(
        *get_0_Input_Input_2662(tpl),
        *get_1_Input_Input_6b3f(tpl),
        *get_2_Input_Input_e927(tpl),
        *get_3_Input_Input_9731(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1698(
    tpl: *const tuple_Input_Input_i32_bfed,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_i32_bfed {
    tuple_Input_Input_i32_bfed::new__And_0(
        *get_0_Input_Input_6d2e(tpl),
        *get_1_Input_Input_a90f(tpl),
        *get_2_Input_Input_6786(tpl),
        *get_3_Input_Input_fbf6(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_edc5(
    tpl: *const tuple_Input_Input_i32_4ed5,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_Input_i32_91be {
    tuple_Input_Input_i32_91be::new__And_0(
        *get_0_Input_Input_58c0(tpl),
        *get_1_Input_Input_d75b(tpl),
        *get_2_Input_Input_369a(tpl),
        *get_3_Input_Input_3cd2(tpl),
        *get_4_Input_Input_5bee(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_211d(
    tpl: *const tuple_Input_Input_f31f,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_Input_f31f {
    tuple_Input_Input_f31f::new__And_0(
        *get_0_Input_Input_bf8a(tpl),
        *get_1_Input_Input_98bd(tpl),
        *get_2_Input_Input_520c(tpl),
        *get_3_Input_Input_ad51(tpl),
        *get_4_Input_Input_3d17(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_34df(
    tpl: *const tuple_Input_Input_Register,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_Input_Register {
    tuple_Input_Input_Register::new__And_0(
        *get_0_Input_Input_Register(tpl),
        *get_1_Input_Input_Register(tpl),
        *get_2_Input_Input_Register(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2952(
    tpl: *const tuple_Input_Input_Tagged_Smi,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_Input_Tagged_Smi {
    tuple_Input_Input_Tagged_Smi::new__And_0(
        *get_0_Input_Input_Tagged_Smi(tpl),
        *get_1_Input_Input_Tagged_Smi(tpl),
        *get_2_Input_Input_Tagged_Smi(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_fb0c(
    tpl: *const tuple_Input_Input_cbec,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_cbec {
    tuple_Input_Input_cbec::new__And_0(
        *get_0_Input_Input_d063(tpl),
        *get_1_Input_Input_86a5(tpl),
        *get_2_Input_Input_8f8a(tpl),
        *get_3_Input_Input_55fb(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_39c6(
    tpl: *const tuple_Input_Input_3c3b,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_Input_3c3b {
    tuple_Input_Input_3c3b::new__And_0(
        *get_0_Input_Input_0948(tpl),
        *get_1_Input_Input_c367(tpl),
        *get_2_Input_Input_12d9(tpl),
        *get_3_Input_Input_4429(tpl),
        *get_4_Input_Input_c05f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_45a6(
    tpl: *const tuple_Input_Input_d82d,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_Input_5ff3 {
    tuple_Input_Input_5ff3::new__And_0(
        *get_0_Input_Input_fef2(tpl),
        *get_1_Input_Input_9f6e(tpl),
        *get_2_Input_Input_34e8(tpl),
        *get_3_Input_Input_2a89(tpl),
        *get_4_Input_Input_d32f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_acd3(
    tpl: *const tuple_Input_Input_Input_Input,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_Input_Input {
    tuple_Input_Input_Input_Input::new__And_0(
        *get_0_Input_Input_Input_Input(tpl),
        *get_1_Input_Input_Input_Input(tpl),
        *get_2_Input_Input_Input_Input(tpl),
        *get_3_Input_Input_Input_Input(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_Input_Input_0_1_2(
    tpl: *const tuple_Input_Input_Input,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_Input_Input {
    tuple_Input_Input_Input::new__And_0(
        *get_0_Input_Input_Input(tpl),
        *get_1_Input_Input_Input(tpl),
        *get_2_Input_Input_Input(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_Input_0_1(
    tpl: *const tuple_Input_Input,
    p2: integer_sequence_usize_0_1,
) -> tuple_Input_Input {
    tuple_Input_Input::new__And_0(*get_0_Input_Input(tpl), *get_1_Input_Input(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_0(tpl: *const tuple_Input, p2: integer_sequence_usize_0) -> tuple_Input {
    tuple_Input::new__And_0(*get_0_Input(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_bool_V_Map_0(
    tpl: *const tuple_bool_V_Map,
    p2: integer_sequence_usize_0,
) -> tuple_V_Map {
    tuple_V_Map::new__And_0(*get_1_bool_V_Map(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_e923(
    tpl: *const tuple_bool_V_Object_V_Word32_V_Word32,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_V_Object_V_Word32_V_Word32 {
    tuple_V_Object_V_Word32_V_Word32::new__And_0(
        *get_1_bool_V_Object_f1ae(tpl),
        *get_2_bool_V_Object_7756(tpl),
        *get_3_bool_V_Object_cc51(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_bool_V_Word64_0(
    tpl: *const tuple_bool_V_Word64,
    p2: integer_sequence_usize_0,
) -> tuple_V_Word64 {
    tuple_V_Word64::new__And_0(*get_1_bool_V_Word64(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_bool(tpl: *const tuple_bool, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_1_41e4(tpl: *const tuple_d722, p2: integer_sequence_usize_0) -> tuple_7bad {
    tuple_7bad::new__And_0(*get_1_ef7b(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_eddf(tpl: *const tuple_7a62, p2: integer_sequence_usize_0) -> tuple_bb99 {
    tuple_bb99::new__And_0(*get_1_d425(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_Handle_FeedbackVector(
    tpl: *const tuple_Handle_FeedbackVector,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_1_b882(tpl: *const tuple_56a8, p2: integer_sequence_usize_0_1_2) -> tuple_f97c {
    tuple_f97c::new_eb9f(*get_1_81f7(tpl), *get_2_7cf2(tpl), *get_3_1d61(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_5244(tpl: *const tuple_9834, p2: integer_sequence_usize_0_1_2_3) -> tuple_bbe0 {
    tuple_bbe0::new_d461(*get_1_a503(tpl), *get_2_cfa2(tpl), *get_3_0ba0(tpl), *get_4_7312(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_8c1c(tpl: *const tuple_09b5, p2: integer_sequence_usize_0_1_2_3) -> tuple_4568 {
    tuple_4568::new_cfb2(*get_1_5ad0(tpl), *get_2_02fd(tpl), *get_3_a26d(tpl), *get_4_e92d(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_f9c4(tpl: *const tuple_f901, p2: integer_sequence_usize_0_1_2_3) -> tuple_0611 {
    tuple_0611::new_8e71(*get_1_64af(tpl), *get_2_a679(tpl), *get_3_3a62(tpl), *get_4_7a6e(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_0ab4(tpl: *const tuple_51a2, p2: integer_sequence_usize_0_1_2_3) -> tuple_411e {
    tuple_411e::new_b5c5(*get_1_2cd2(tpl), *get_2_584b(tpl), *get_3_0e49(tpl), *get_4_9e28(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_3e59(tpl: *const tuple_9cab, p2: integer_sequence_usize_0) -> tuple_Register {
    tuple_Register::new_Register_ref_0(*get_1_7d69(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_d93d(
    tpl: *const tuple_9581,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_Input_i32_Handle_BytecodeArray::new_Input_ref_f066(*get_1_c149(tpl), *get_2_916b(tpl), *get_3_f8d9(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_5757(
    tpl: *const tuple_a753,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_i32_9b4b {
    tuple_Input_Input_i32_9b4b::new_Input_ref_ffb7(
        *get_1_c17e_tuple_a753_ref(tpl),
        *get_2_9006(tpl),
        *get_3_9d84(tpl),
        *get_4_c9a2(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_245c(
    tpl: *const tuple_1af2,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_Input_Input {
    tuple_Input_Input_Input_Input::new_Input_ref_d7f2(
        *get_1_0069(tpl),
        *get_2_36eb(tpl),
        *get_3_e446(tpl),
        *get_4_62f8(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_97b8(tpl: *const tuple_7eb5, p2: integer_sequence_usize_0_1) -> tuple_Input_Input {
    tuple_Input_Input::new_Input_ref_Input_ref_0(*get_1_c6e3(tpl), *get_2_c99a(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_d87b(tpl: *const tuple_3902, p2: integer_sequence_usize_0) -> tuple_Input {
    tuple_Input::new_Input_ref_0(*get_1_8199(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_Register(tpl: *const tuple_Register, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_XMMRegister(tpl: *const tuple_XMMRegister, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_1_7f8c(
    tpl: *const tuple_Input_ref_7f6f,
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> tuple_i32_Input_Input_af18 {
    tuple_i32_Input_Input_af18::new_i32_ref_d091(
        *get_1_Input_ref_b689(tpl),
        *get_2_Input_ref_581c(tpl),
        *get_3_Input_ref_b65a(tpl),
        *get_4_Input_ref_430f(tpl),
        *get_5_Input_ref_eacb(tpl),
        *get_6_Input_ref_7872(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_0555(
    tpl: *const tuple_Input_ref_cb8b,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Handle_Name_a4c2 {
    tuple_Handle_Name_a4c2::new_Handle_Name_ref_de1f(
        *get_1_Input_ref_b79b(tpl),
        *get_2_Input_ref_5d32(tpl),
        *get_3_Input_ref_01a4(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_11f2(
    tpl: *const tuple_Input_ref_684a,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Handle_Name_a9a5 {
    tuple_Handle_Name_a9a5::new_Handle_Name_ref_dfb5(
        *get_1_Input_ref_cf18(tpl),
        *get_2_Input_ref_0a64(tpl),
        *get_3_Input_ref_0410(tpl),
        *get_4_Input_ref_3451(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_38bf(
    tpl: *const tuple_Input_ref_c22c,
    p2: integer_sequence_usize_0_1,
) -> tuple_Handle_ScopeInfo_u32 {
    tuple_Handle_ScopeInfo_u32::new_Handle_ScopeInfo_ref_u32_ref_0(
        *get_1_Input_ref_58bf(tpl),
        *get_2_Input_ref_0a7f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_143f(tpl: *const tuple_Input_ref_2a0c, p2: integer_sequence_usize_0_1) -> tuple_a240 {
    tuple_a240::new_2545(*get_1_Input_ref_d93f(tpl), *get_2_Input_ref_6e55(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_dd81(
    tpl: *const tuple_Input_ref_57b9,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Register_cabd {
    tuple_Register_cabd::new_Register_ref_ce88(
        *get_1_Input_ref_36a4(tpl),
        *get_2_Input_ref_148f(tpl),
        *get_3_Input_ref_a04b(tpl),
        *get_4_Input_ref_0096(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_2091(
    tpl: *const tuple_Input_ref_b43e,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Register_ba97 {
    tuple_Register_ba97::new_Register_ref_9627(
        *get_1_Input_ref_dae7(tpl),
        *get_2_Input_ref_97d7(tpl),
        *get_3_Input_ref_dadf(tpl),
        *get_4_Input_ref_3c65(tpl),
        *get_5_Input_ref_2743(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_65cb(
    tpl: *const tuple_Input_ref_3407,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_i32_i32 {
    tuple_Input_i32_i32::new_Input_ref_i32_ref_i32_ref_0(
        *get_1_Input_ref_86f9(tpl),
        *get_2_Input_ref_f43f(tpl),
        *get_3_Input_ref_389c(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_bf7d(
    tpl: *const tuple_Input_ref_a3c0,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_i32_Input_70b9 {
    tuple_Input_i32_Input_70b9::new_Input_ref_4195(
        *get_1_Input_ref_0fa3(tpl),
        *get_2_Input_ref_ec50(tpl),
        *get_3_Input_ref_c43d(tpl),
        *get_4_Input_ref_4c22(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_be1e(
    tpl: *const tuple_Input_ref_Input_ref_u32_ref,
    p2: integer_sequence_usize_0_1,
) -> tuple_Input_u32 {
    tuple_Input_u32::new_Input_ref_u32_ref_0(
        *get_1_Input_ref_Input_ref_u32_ref(tpl),
        *get_2_Input_ref_Input_ref_u32_ref(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_07cb(
    tpl: *const tuple_Input_ref_fc71,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_6f93 {
    tuple_Input_6f93::new_Input_ref_f606(
        *get_1_Input_ref_dd58(tpl),
        *get_2_Input_ref_a019(tpl),
        *get_3_Input_ref_1351(tpl),
        *get_4_Input_ref_7d93(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_d701(
    tpl: *const tuple_Input_ref_907e,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_f56c {
    tuple_Input_f56c::new_Input_ref_e050(
        *get_1_Input_ref_68dc(tpl),
        *get_2_Input_ref_e1fd(tpl),
        *get_3_Input_ref_182e(tpl),
        *get_4_Input_ref_4d91(tpl),
        *get_5_Input_ref_b7bc(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_f4bc(
    tpl: *const tuple_Input_ref_6539,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_6124 {
    tuple_Input_6124::new_Input_ref_c987(
        *get_1_Input_ref_5f72(tpl),
        *get_2_Input_ref_ee94(tpl),
        *get_3_Input_ref_6f1d(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_a768(
    tpl: *const tuple_Input_ref_2fd3,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_8f1e {
    tuple_Input_8f1e::new_Input_ref_68cc(
        *get_1_Input_ref_37f1(tpl),
        *get_2_Input_ref_cdb6(tpl),
        *get_3_Input_ref_a205(tpl),
        *get_4_Input_ref_6368(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_091c(
    tpl: *const tuple_Input_ref_3b20,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_i32_bfed {
    tuple_Input_Input_i32_bfed::new_Input_ref_558f(
        *get_1_Input_ref_6256(tpl),
        *get_2_Input_ref_b0b1(tpl),
        *get_3_Input_ref_51fc(tpl),
        *get_4_Input_ref_1833(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_6518(
    tpl: *const tuple_Input_ref_a606,
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> tuple_Input_Input_i32_f137 {
    tuple_Input_Input_i32_f137::new_Input_ref_c93c(
        *get_1_Input_ref_23d4(tpl),
        *get_2_Input_ref_4353(tpl),
        *get_3_Input_ref_96c8(tpl),
        *get_4_Input_ref_b998(tpl),
        *get_5_Input_ref_38a0(tpl),
        *get_6_Input_ref_4c32(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_b496(
    tpl: *const tuple_Input_ref_ba12,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_i32_i32 {
    tuple_Input_Input_i32_i32::new_Input_ref_a693(
        *get_1_Input_ref_5e1e(tpl),
        *get_2_Input_ref_3a69(tpl),
        *get_3_Input_ref_f305(tpl),
        *get_4_Input_ref_e12b(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_40b1(
    tpl: *const tuple_Input_ref_333e,
    p2: integer_sequence_usize_0_1_2_3_4_5_6,
) -> tuple_Input_Input_i32_4ed5 {
    tuple_Input_Input_i32_4ed5::new_Input_ref_6a7e(
        *get_1_Input_ref_6900(tpl),
        *get_2_Input_ref_7233(tpl),
        *get_3_Input_ref_af57(tpl),
        *get_4_Input_ref_a196(tpl),
        *get_5_Input_ref_2008(tpl),
        *get_6_Input_ref_54ab(tpl),
        *get_7_Input_ref_6cdd(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_a441(
    tpl: *const tuple_Input_ref_a288,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_Input_f31f {
    tuple_Input_Input_f31f::new_Input_ref_8751(
        *get_1_Input_ref_3f43(tpl),
        *get_2_Input_ref_a886(tpl),
        *get_3_Input_ref_b989(tpl),
        *get_4_Input_ref_995b(tpl),
        *get_5_Input_ref_83a5(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_11a4(
    tpl: *const tuple_Input_ref_a7cc,
    p2: integer_sequence_usize_0_1_2,
) -> tuple_Input_Input_Tagged_Smi {
    tuple_Input_Input_Tagged_Smi::new_Input_ref_3b95(
        *get_1_Input_ref_8a6e(tpl),
        *get_2_Input_ref_ca44(tpl),
        *get_3_Input_ref_a002(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_c561(
    tpl: *const tuple_Input_ref_182f,
    p2: integer_sequence_usize_0_1_2_3,
) -> tuple_Input_Input_cbec {
    tuple_Input_Input_cbec::new_Input_ref_06ab(
        *get_1_Input_ref_ef03(tpl),
        *get_2_Input_ref_734a(tpl),
        *get_3_Input_ref_d7b2(tpl),
        *get_4_Input_ref_e266(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_4979(
    tpl: *const tuple_Input_ref_439f,
    p2: integer_sequence_usize_0_1_2_3_4,
) -> tuple_Input_Input_3c3b {
    tuple_Input_Input_3c3b::new_Input_ref_93a0(
        *get_1_Input_ref_bfd7(tpl),
        *get_2_Input_ref_1bdc(tpl),
        *get_3_Input_ref_e954(tpl),
        *get_4_Input_ref_1a7b(tpl),
        *get_5_Input_ref_e4a8(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_62d1(
    tpl: *const tuple_Input_ref_12b2,
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> tuple_Input_Input_d82d {
    tuple_Input_Input_d82d::new_Input_ref_c137(
        *get_1_Input_ref_c4fd(tpl),
        *get_2_Input_ref_b6da(tpl),
        *get_3_Input_ref_9046(tpl),
        *get_4_Input_ref_e062(tpl),
        *get_5_Input_ref_3a7d(tpl),
        *get_6_Input_ref_d429(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_cdce(
    tpl: *const tuple_Input_ref_Input_ref_Input_ref,
    p2: integer_sequence_usize_0_1,
) -> tuple_Input_Input {
    tuple_Input_Input::new_Input_ref_Input_ref_0(
        *get_1_Input_ref_Input_ref_Input_ref(tpl),
        *get_2_Input_ref_Input_ref_Input_ref(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_Input_ref_Input_ref_0(
    tpl: *const tuple_Input_ref_Input_ref,
    p2: integer_sequence_usize_0,
) -> tuple_Input {
    tuple_Input::new_Input_ref_0(*get_1_Input_ref_Input_ref(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_Input(tpl: *const tuple_Input, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_2_tuple_Handle_ScopeInfo_u32(
    tpl: *const tuple_Handle_ScopeInfo_u32,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_2_cc66(tpl: *const tuple_a240, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_2_tuple_Register_Register(
    tpl: *const tuple_Register_Register,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_2_tuple_Input_u32(tpl: *const tuple_Input_u32, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_2_tuple_Input_Tagged_Smi(
    tpl: *const tuple_Input_Tagged_Smi,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_2_tuple_Input_Input(tpl: *const tuple_Input_Input, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_2c92(tpl: *const tuple_f97c, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_1f57(tpl: *const tuple_Handle_Name_a4c2, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_tuple_Register_i32_Register(
    tpl: *const tuple_Register_i32_Register,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_tuple_Register_Register_i32(
    tpl: *const tuple_Register_Register_i32,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_f3d8(
    tpl: *const tuple_Register_Register_Register,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_tuple_Input_i32_i32(
    tpl: *const tuple_Input_i32_i32,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_f185(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_6661(
    tpl: *const tuple_Input_i32_Input_70b9,
    p2: integer_sequence_usize_0,
) -> tuple_9ccf {
    tuple_9ccf::new__And_0(*get_3_Input_i32_c240(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_3_82bc(tpl: *const tuple_Input_ee41, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_1037(tpl: *const tuple_Input_6124, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_tuple_Input_Input_Register(
    tpl: *const tuple_Input_Input_Register,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_tuple_Input_Input_Tagged_Smi(
    tpl: *const tuple_Input_Input_Tagged_Smi,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_3_tuple_Input_Input_Input(
    tpl: *const tuple_Input_Input_Input,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_bf6f(tpl: *const tuple_bbe0, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_52bf(tpl: *const tuple_4568, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_9bd4(tpl: *const tuple_0611, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_2641(tpl: *const tuple_Handle_Name_a9a5, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_22ca(tpl: *const tuple_411e, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_e286(tpl: *const tuple_Register_cabd, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_b9c7(tpl: *const tuple_Input_6f93, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_4f20(tpl: *const tuple_Input_8f1e, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_17c5(
    tpl: *const tuple_Input_Input_i32_f137,
    p2: integer_sequence_usize_0_1,
) -> tuple_7a62 {
    tuple_7a62::new__And_0(*get_4_Input_Input_fe30(tpl), *get_5_Input_Input_3281(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_4_tuple_Input_Input_i32_i32(
    tpl: *const tuple_Input_Input_i32_i32,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_d6cb(tpl: *const tuple_Input_Input_i32_9b4b, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_5e11(tpl: *const tuple_Input_Input_i32_bfed, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_7218(tpl: *const tuple_Input_Input_cbec, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_4_tuple_Input_Input_Input_Input(
    tpl: *const tuple_Input_Input_Input_Input,
    p2: integer_sequence_usize,
) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_5_3d5b(
    tpl: *const tuple_i32_Input_Input_af18,
    p2: integer_sequence_usize_0,
) -> tuple_Handle_FeedbackVector {
    tuple_Handle_FeedbackVector::new__And_0(*get_5_i32_Input_5f24(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_5_3e2d(tpl: *const tuple_Register_ba97, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_5_67ea(tpl: *const tuple_Input_f56c, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_5_f67c(
    tpl: *const tuple_Input_Input_i32_4ed5,
    p2: integer_sequence_usize_0_1,
) -> tuple_d722 {
    tuple_d722::new__And_0(*get_5_Input_Input_cb28(tpl), *get_6_Input_Input_5408(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_5_2347(tpl: *const tuple_Input_Input_f31f, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_5_65d4(tpl: *const tuple_Input_Input_3c3b, p2: integer_sequence_usize) -> tuple {
    rt::zeroed!(tuple)
}

#[inline]
pub unsafe fn tuple_slice_impl_5_9f80(
    tpl: *const tuple_Input_Input_d82d,
    p2: integer_sequence_usize_0,
) -> tuple_Handle_FeedbackVector {
    tuple_Handle_FeedbackVector::new__And_0(*get_5_Input_Input_6bc7(tpl))
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_d99e(
    tpl: *const tuple_i32_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::call_i32_ref_023f(
        function,
        *get_0_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::call_Input_ref_5c68(
        function,
        get_1_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::call_Input_ref_6fe8(
        function,
        get_2_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::call_Input_ref_0492(
        function,
        get_3_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::call_Input_ref_139d(
        function,
        get_4_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_1ff4(
    tpl: *const tuple_f97c,
    function: *mut MoveArgumentsForBuiltin_121_e687_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_121_e687_Lambda::call_7046(
        function,
        *get_0_1c2f(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_121_e687_Lambda::call_i32_ref_543b(
        function,
        *get_1_a1d2(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_121_e687_Lambda::call_83f1(
        function,
        *get_2_b148(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_aef3(
    tpl: *const tuple_f97c,
    function: *mut MoveArgumentsForBuiltin_120_000a_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_120_000a_Lambda::call_b5ae(
        function,
        *get_0_1c2f(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_120_000a_Lambda::call_i32_ref_ee89(
        function,
        *get_1_a1d2(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_120_000a_Lambda::call_fe94(
        function,
        *get_2_b148(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_2d31(
    tpl: *const tuple_bbe0,
    function: *mut MoveArgumentsForBuiltin_1070_ff3f_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_1070_ff3f_Lambda::call_3dd7(
        function,
        *get_0_abf3(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1070_ff3f_Lambda::call_a4c8(
        function,
        *get_1_1b87(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1070_ff3f_Lambda::call_ea71(
        function,
        *get_2_8008(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_1070_ff3f_Lambda::call_Tagged_Smi_ref_9a0a(
        function,
        *get_3_a8b8(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_c2a2(
    tpl: *const tuple_bbe0,
    function: *mut MoveArgumentsForBuiltin_255_f7de_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_255_f7de_Lambda::call_df77(
        function,
        *get_0_abf3(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_255_f7de_Lambda::call_4f2a(
        function,
        *get_1_1b87(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_255_f7de_Lambda::call_6feb(
        function,
        *get_2_8008(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_255_f7de_Lambda::call_Tagged_Smi_ref_ed1b(
        function,
        *get_3_a8b8(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4a36(
    tpl: *const tuple_4568,
    function: *mut MoveArgumentsForBuiltin_1072_c097_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_1072_c097_Lambda::call_12b8(
        function,
        *get_0_559f(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1072_c097_Lambda::call_b6e0(
        function,
        *get_1_60aa(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1072_c097_Lambda::call_f0d1(
        function,
        *get_2_6edc(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_1072_c097_Lambda::call_Tagged_Smi_ref_c734(
        function,
        *get_3_d3ab(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_c0f2(
    tpl: *const tuple_4568,
    function: *mut MoveArgumentsForBuiltin_256_393c_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_256_393c_Lambda::call_798e(
        function,
        *get_0_559f(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_256_393c_Lambda::call_3455(
        function,
        *get_1_60aa(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_256_393c_Lambda::call_b29c(
        function,
        *get_2_6edc(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_256_393c_Lambda::call_Tagged_Smi_ref_2e29(
        function,
        *get_3_d3ab(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7de3(
    tpl: *const tuple_0611,
    function: *mut MoveArgumentsForBuiltin_1069_df53_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_1069_df53_Lambda::call_f807(
        function,
        *get_0_7f09(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1069_df53_Lambda::call_d1af(
        function,
        *get_1_b0a4(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1069_df53_Lambda::call_fa8e(
        function,
        *get_2_679b(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_1069_df53_Lambda::call_Tagged_Smi_ref_8b98(
        function,
        *get_3_56eb(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_6964(
    tpl: *const tuple_Handle_Name_a4c2,
    function: *mut MoveArgumentsForBuiltin_501_Input_e1c2_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_501_Input_e1c2_Lambda::call_Handle_Name_ref_9579(
        function,
        *get_0_Handle_Name_1aef(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_501_Input_e1c2_Lambda::call_751b(
        function,
        *get_1_Handle_Name_8bb1(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_501_Input_e1c2_Lambda::call_0996(
        function,
        *get_2_Handle_Name_eb0e(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4ba1(
    tpl: *const tuple_Handle_Name_a4c2,
    function: *mut MoveArgumentsForBuiltin_502_Input_9d6e_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_502_Input_9d6e_Lambda::call_Handle_Name_ref_ed6c(
        function,
        *get_0_Handle_Name_1aef(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_502_Input_9d6e_Lambda::call_998f(
        function,
        *get_1_Handle_Name_8bb1(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_502_Input_9d6e_Lambda::call_4308(
        function,
        *get_2_Handle_Name_eb0e(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_cfdb(
    tpl: *const tuple_Handle_Name_a9a5,
    function: *mut MoveArgumentsForBuiltin_470_Input_80a2_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::call_Handle_Name_ref_6a81(
        function,
        *get_0_Handle_Name_0612(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::call_Input_ref_96fe(
        function,
        get_1_Handle_Name_f9e5(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::call_9cfc(
        function,
        *get_2_Handle_Name_ef4c(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::call_71ec(
        function,
        *get_3_Handle_Name_a47f(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_22f9(
    tpl: *const tuple_Handle_ScopeInfo_u32,
    function: *mut MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda::call_1d5e(
        function,
        *get_0_Handle_ScopeInfo_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda::call_u32_ref_45de(
        function,
        *get_1_Handle_ScopeInfo_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_c90b(
    tpl: *const tuple_Handle_ScopeInfo_u32,
    function: *mut MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda::call_d36c(
        function,
        *get_0_Handle_ScopeInfo_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda::call_u32_ref_c4ce(
        function,
        *get_1_Handle_ScopeInfo_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7cdb(
    tpl: *const tuple_a240,
    function: *mut MoveArgumentsForBuiltin_64_Input_bb0c_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_64_Input_bb0c_Lambda::call_dc22(
        function,
        *get_0_4b05(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_64_Input_bb0c_Lambda::call_3704(
        function,
        *get_1_de6a(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_77e6(
    tpl: *const tuple_411e,
    function: *mut MoveArgumentsForBuiltin_1128_2bf5_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::call_f169(
        function,
        *get_0_3e82(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::call_Input_ref_fbd0(
        function,
        get_1_d9df(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::call_i32_ref_6a39(
        function,
        *get_2_5105(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::call_633e(
        function,
        *get_3_50d2(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_c968(
    tpl: *const tuple_Register_i32_Register,
    function: *mut MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda::call_Register_ref_3434(
        function,
        *get_0_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda::call_i32_ref_c5fa(
        function,
        *get_1_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda::call_Register_ref_ad82(
        function,
        *get_2_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_f7d8(
    tpl: *const tuple_Register_i32_Register,
    function: *mut MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda::call_Register_ref_35e0(
        function,
        *get_0_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda::call_i32_ref_00ca(
        function,
        *get_1_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda::call_Register_ref_841e(
        function,
        *get_2_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_e840(
    tpl: *const tuple_Register_i32_Register,
    function: *mut MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda::call_Register_ref_71f3(
        function,
        *get_0_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda::call_i32_ref_08e8(
        function,
        *get_1_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda::call_Register_ref_66c3(
        function,
        *get_2_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7f5e(
    tpl: *const tuple_Register_cabd,
    function: *mut MoveArgumentsForBuiltin_437_Input_800b_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::call_Register_ref_36bc(
        function,
        *get_0_Register_11c8(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::call_Handle_Name_ref_7974(
        function,
        *get_1_Register_cf41(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::call_05e7(
        function,
        *get_2_Register_6be5(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::call_a448(
        function,
        *get_3_Register_3fc0(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_8628(
    tpl: *const tuple_Register_Register_i32,
    function: *mut MoveArgumentsForBuiltin_1421_8557_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_1421_8557_Lambda::call_Register_ref_0112(
        function,
        *get_0_Register_Register_i32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1421_8557_Lambda::call_Register_ref_7861(
        function,
        *get_1_Register_Register_i32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1421_8557_Lambda::call_i32_ref_16e7(
        function,
        *get_2_Register_Register_i32(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7c3a(
    tpl: *const tuple_Register_ba97,
    function: *mut MoveArgumentsForBuiltin_461_Input_b4fe_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::call_Register_ref_b381(
        function,
        *get_0_Register_0375(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::call_Register_ref_d180(
        function,
        *get_1_Register_81fe(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::call_Handle_Name_ref_6c47(
        function,
        *get_2_Register_5b33(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::call_14d4(
        function,
        *get_3_Register_adee(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::call_a684(
        function,
        *get_4_Register_b1a2(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_a06e(
    tpl: *const tuple_Register_Register_Register,
    function: *mut MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda::call_Register_ref_e836(
        function,
        *get_0_Register_Register_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda::call_Register_ref_5c80(
        function,
        *get_1_Register_Register_Register(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda::call_Register_ref_8944(
        function,
        *get_2_Register_Register_Register(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_8582(
    tpl: *const tuple_Register_Register,
    function: *mut MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda::call_Register_ref_85fc(
        function,
        *get_0_Register_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda::call_Register_ref_b049(
        function,
        *get_1_Register_Register(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_1dba(
    tpl: *const tuple_Register_Register,
    function: *mut MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda::call_Register_ref_7be9(
        function,
        *get_0_Register_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda::call_Register_ref_b949(
        function,
        *get_1_Register_Register(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__65e1a(
    tpl: *const tuple_Register,
    function: *mut MoveArgumentsForBuiltin_135_Register_ref_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_135_Register_ref_Lambda::call_Register_ref_546b(
        function,
        *get_0_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__634ef(
    tpl: *const tuple_Register,
    function: *mut MoveArgumentsForBuiltin_140_dd20_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_140_dd20_Lambda::call_Register_ref_1a85(
        function,
        *get_0_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__78b02(
    tpl: *const tuple_Register,
    function: *mut MoveArgumentsForBuiltin_1080_e5da_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1080_e5da_Lambda::call_Register_ref_384a(
        function,
        *get_0_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_XMMRegister_Lambda_ref_0(
    tpl: *const tuple_XMMRegister,
    function: *mut MoveArgumentsForBuiltin_134_XMMRegister_ref_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_134_XMMRegister_ref_Lambda::call_XMMRegister_ref_7ce5(
        function,
        *get_0_XMMRegister(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_be84(
    tpl: *const tuple_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda::call_Input_ref_04e5(
        function,
        get_0_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda::call_i32_ref_632d(
        function,
        *get_1_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda::call_i32_ref_dcdb(
        function,
        *get_2_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_f514(
    tpl: *const tuple_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda::call_Input_ref_3d45(
        function,
        get_0_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda::call_i32_ref_93dc(
        function,
        *get_1_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda::call_i32_ref_7d75(
        function,
        *get_2_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3b7e(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_700_329d_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_700_329d_Lambda::call_Input_ref_fdfc(
        function,
        get_0_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_700_329d_Lambda::call_i32_ref_bb0c(
        function,
        *get_1_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_700_329d_Lambda::call_a042(
        function,
        *get_2_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_1046(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_699_24be_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_699_24be_Lambda::call_Input_ref_8d0b(
        function,
        get_0_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_699_24be_Lambda::call_i32_ref_bc02(
        function,
        *get_1_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_699_24be_Lambda::call_7539(
        function,
        *get_2_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_e366(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_698_3add_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_698_3add_Lambda::call_Input_ref_d840(
        function,
        get_0_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_698_3add_Lambda::call_i32_ref_6155(
        function,
        *get_1_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_698_3add_Lambda::call_b6a8(
        function,
        *get_2_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_c043(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_701_6d2f_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_701_6d2f_Lambda::call_Input_ref_5be8(
        function,
        get_0_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_701_6d2f_Lambda::call_i32_ref_cbe0(
        function,
        *get_1_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_701_6d2f_Lambda::call_1518(
        function,
        *get_2_Input_i32_Handle_BytecodeArray(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7c68(
    tpl: *const tuple_Input_i32_Input,
    function: *mut MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda::call_Input_ref_a49e(
        function,
        get_0_Input_i32_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda::call_i32_ref_ebbf(
        function,
        *get_1_Input_i32_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda::call_Input_ref_e7a9(
        function,
        get_2_Input_i32_Input(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_3ae38(
    tpl: *const tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda::call_Input_ref_7c41(
        function,
        get_0_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda::call_u32_ref_3056(
        function,
        *get_1_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_a0c28(
    tpl: *const tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda::call_Input_ref_5340(
        function,
        get_0_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda::call_u32_ref_4d39(
        function,
        *get_1_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_f1588(
    tpl: *const tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda::call_Input_ref_1004(
        function,
        get_0_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda::call_u32_ref_dc0c(
        function,
        *get_1_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_18998(
    tpl: *const tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda::call_Input_ref_887f(
        function,
        get_0_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda::call_u32_ref_a9cd(
        function,
        *get_1_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_543f6(
    tpl: *const tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda::call_Input_ref_50a9(
        function,
        get_0_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda::call_u32_ref_a724(
        function,
        *get_1_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_04c5f(
    tpl: *const tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda::call_Input_ref_9a1a(
        function,
        get_0_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda::call_u32_ref_3446(
        function,
        *get_1_Input_u32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_cfdd(
    tpl: *const tuple_Input_ee41,
    function: *mut MoveArgumentsForBuiltin_74_Input_842f_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_74_Input_842f_Lambda::call_Input_ref_461c(
        function,
        get_0_Input_0a1c(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_74_Input_842f_Lambda::call_bfdc(
        function,
        *get_1_Input_0311(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_74_Input_842f_Lambda::call_Register_ref_d7c3(
        function,
        *get_2_Input_1c7e(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_9dd7(
    tpl: *const tuple_Input_6f93,
    function: *mut MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::call_Input_ref_6fe1(
        function,
        get_0_Input_3109(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::call_Handle_Name_ref_054c(
        function,
        *get_1_Input_43cf(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::call_7740(
        function,
        *get_2_Input_51e3(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::call_9fed(
        function,
        *get_3_Input_23e0(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_b505(
    tpl: *const tuple_Input_f56c,
    function: *mut MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda::call_Input_ref_69ac(
        function,
        get_0_Input_6e10(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda::call_Handle_Name_ref_432a(
        function,
        *get_1_Input_b8be(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda::call_Input_ref_d051(
        function,
        get_2_Input_9920(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda::call_f2d8(
        function,
        *get_3_Input_9f63(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda::call_a009(
        function,
        *get_4_Input_4a19(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_1938(
    tpl: *const tuple_Input_f56c,
    function: *mut MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda::call_Input_ref_3a5f(
        function,
        get_0_Input_6e10(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda::call_Handle_Name_ref_1c21(
        function,
        *get_1_Input_b8be(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda::call_Input_ref_e2a1(
        function,
        get_2_Input_9920(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda::call_fd6b(
        function,
        *get_3_Input_9f63(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda::call_7efc(
        function,
        *get_4_Input_4a19(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_4dd3(
    tpl: *const tuple_Input_f56c,
    function: *mut MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda::call_Input_ref_6fc5(
        function,
        get_0_Input_6e10(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda::call_Handle_Name_ref_a656(
        function,
        *get_1_Input_b8be(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda::call_Input_ref_a84d(
        function,
        get_2_Input_9920(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda::call_b6be(
        function,
        *get_3_Input_9f63(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda::call_f54e(
        function,
        *get_4_Input_4a19(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3bd8(
    tpl: *const tuple_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda::call_Input_ref_7efb(
        function,
        get_0_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda::call_Tagged_Smi_ref_54b7(
        function,
        *get_1_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3642(
    tpl: *const tuple_Input_6124,
    function: *mut MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda::call_Input_ref_c2a9(
        function,
        get_0_Input_25a0(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda::call_5dda(
        function,
        *get_1_Input_c20e(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda::call_b51c(
        function,
        *get_2_Input_09e4(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_ba4a(
    tpl: *const tuple_Input_8f1e,
    function: *mut MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::call_Input_ref_9d9a(
        function,
        get_0_Input_c734(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::call_a4ae(
        function,
        *get_1_Input_f189(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::call_8380(
        function,
        *get_2_Input_be21(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::call_50b2(
        function,
        *get_3_Input_a3ec(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_657f(
    tpl: *const tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::call_Input_ref_c82e(
        function,
        get_0_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::call_Input_ref_f7ff(
        function,
        get_1_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::call_i32_ref_ca3b(
        function,
        *get_2_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::call_i32_ref_bcb8(
        function,
        *get_3_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_d4a2(
    tpl: *const tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda::call_Input_ref_e1ee(
        function,
        get_0_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda::call_Input_ref_91b8(
        function,
        get_1_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda::call_i32_ref_dcb5(
        function,
        *get_2_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda::call_i32_ref_b330(
        function,
        *get_3_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_9b6e(
    tpl: *const tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda::call_Input_ref_497e(
        function,
        get_0_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda::call_Input_ref_2653(
        function,
        get_1_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda::call_i32_ref_ccc3(
        function,
        *get_2_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda::call_i32_ref_6bdf(
        function,
        *get_3_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_98ee(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_623_4090_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_623_4090_Lambda::call_Input_ref_ef7d(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_623_4090_Lambda::call_Input_ref_f067(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_623_4090_Lambda::call_i32_ref_97bb(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_623_4090_Lambda::call_01f1(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_ea6a(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_678_572a_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_678_572a_Lambda::call_Input_ref_881e(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_678_572a_Lambda::call_Input_ref_565b(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_678_572a_Lambda::call_i32_ref_ab95(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_678_572a_Lambda::call_cfdc(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_0243(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_625_b72e_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_625_b72e_Lambda::call_Input_ref_73e1(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_625_b72e_Lambda::call_Input_ref_df99(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_625_b72e_Lambda::call_i32_ref_97e9(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_625_b72e_Lambda::call_4610(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_11fd(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_624_5975_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_624_5975_Lambda::call_Input_ref_a48e(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_624_5975_Lambda::call_Input_ref_0784(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_624_5975_Lambda::call_i32_ref_48fc(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_624_5975_Lambda::call_844b(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_8a49(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_630_f633_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_630_f633_Lambda::call_Input_ref_7ab1(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_630_f633_Lambda::call_Input_ref_a92f(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_630_f633_Lambda::call_i32_ref_9998(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_630_f633_Lambda::call_b6d3(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_221b(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_622_0eee_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_622_0eee_Lambda::call_Input_ref_fe8b(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_622_0eee_Lambda::call_Input_ref_0069(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_622_0eee_Lambda::call_i32_ref_8643(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_622_0eee_Lambda::call_4a20(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_01e8(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_676_e778_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_676_e778_Lambda::call_Input_ref_4fb5(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_676_e778_Lambda::call_Input_ref_00fe(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_676_e778_Lambda::call_i32_ref_83d8(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_676_e778_Lambda::call_f720(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_e687(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_680_cf45_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_680_cf45_Lambda::call_Input_ref_71d5(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_680_cf45_Lambda::call_Input_ref_7c09(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_680_cf45_Lambda::call_i32_ref_98c4(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_680_cf45_Lambda::call_d28c(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_677f(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_621_f912_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_621_f912_Lambda::call_Input_ref_162d(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_621_f912_Lambda::call_Input_ref_5152(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_621_f912_Lambda::call_i32_ref_4887(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_621_f912_Lambda::call_2813(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_988f(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_679_d491_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_679_d491_Lambda::call_Input_ref_0982(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_679_d491_Lambda::call_Input_ref_5cb7(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_679_d491_Lambda::call_i32_ref_5c4a(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_679_d491_Lambda::call_6677(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_04f8(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_675_1fe8_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_675_1fe8_Lambda::call_Input_ref_da96(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_675_1fe8_Lambda::call_Input_ref_8218(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_675_1fe8_Lambda::call_i32_ref_6cf1(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_675_1fe8_Lambda::call_3069(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_a143(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_628_790b_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_628_790b_Lambda::call_Input_ref_4285(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_628_790b_Lambda::call_Input_ref_ed09(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_628_790b_Lambda::call_i32_ref_2b85(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_628_790b_Lambda::call_1992(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_e33c(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_631_9e3a_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_631_9e3a_Lambda::call_Input_ref_2d87(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_631_9e3a_Lambda::call_Input_ref_36eb(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_631_9e3a_Lambda::call_i32_ref_c431(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_631_9e3a_Lambda::call_7865(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_654b(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_677_33ac_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_677_33ac_Lambda::call_Input_ref_1e6d(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_677_33ac_Lambda::call_Input_ref_5abe(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_677_33ac_Lambda::call_i32_ref_438a(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_677_33ac_Lambda::call_e0e6(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_a1c2(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_620_6773_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_620_6773_Lambda::call_Input_ref_b8d6(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_620_6773_Lambda::call_Input_ref_f467(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_620_6773_Lambda::call_i32_ref_fefb(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_620_6773_Lambda::call_414f(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_dbdb(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_629_4024_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_629_4024_Lambda::call_Input_ref_4dcc(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_629_4024_Lambda::call_Input_ref_990f(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_629_4024_Lambda::call_i32_ref_b086(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_629_4024_Lambda::call_d3ac(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_8a36(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_627_5216_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_627_5216_Lambda::call_Input_ref_885d(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_627_5216_Lambda::call_Input_ref_b5d2(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_627_5216_Lambda::call_i32_ref_22c6(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_627_5216_Lambda::call_f395(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_9dc8(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_626_9142_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_626_9142_Lambda::call_Input_ref_f185(
        function,
        get_0_Input_Input_2662(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_626_9142_Lambda::call_Input_ref_fb2b(
        function,
        get_1_Input_Input_6b3f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_626_9142_Lambda::call_i32_ref_fcf5(
        function,
        *get_2_Input_Input_e927(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_626_9142_Lambda::call_2d73(
        function,
        *get_3_Input_Input_9731(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_856d(
    tpl: *const tuple_Input_Input_i32_bfed,
    function: *mut MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::call_Input_ref_e2de(
        function,
        get_0_Input_Input_6d2e(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::call_Input_ref_c265(
        function,
        get_1_Input_Input_a90f(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::call_i32_ref_b246(
        function,
        *get_2_Input_Input_6786(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::call_6441(
        function,
        *get_3_Input_Input_fbf6(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_a214(
    tpl: *const tuple_Input_Input_i32_91be,
    function: *mut MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call_Input_ref_bc37(
        function,
        get_0_Input_Input_5e12(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call_Input_ref_253a(
        function,
        get_1_Input_Input_2f11(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call_i32_ref_4084(
        function,
        *get_2_Input_Input_b8d3(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call_Input_ref_bd0e(
        function,
        get_3_Input_Input_2c34(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call_aee5(
        function,
        *get_4_Input_Input_fce7(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_6c4c(
    tpl: *const tuple_Input_Input_f31f,
    function: *mut MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::call_Input_ref_13c0(
        function,
        get_0_Input_Input_bf8a(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::call_Input_ref_1c32(
        function,
        get_1_Input_Input_98bd(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::call_Handle_Name_ref_4900(
        function,
        *get_2_Input_Input_520c(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::call_3630(
        function,
        *get_3_Input_Input_ad51(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::call_cfec(
        function,
        *get_4_Input_Input_3d17(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_9c48(
    tpl: *const tuple_Input_Input_Register,
    function: *mut MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda::call_Input_ref_d0bf(
        function,
        get_0_Input_Input_Register(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda::call_Input_ref_5e80(
        function,
        get_1_Input_Input_Register(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda::call_Register_ref_c26b(
        function,
        *get_2_Input_Input_Register(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_f58d(
    tpl: *const tuple_Input_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda::call_Input_ref_830a(
        function,
        get_0_Input_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda::call_Input_ref_49b9(
        function,
        get_1_Input_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda::call_Tagged_Smi_ref_fe5b(
        function,
        *get_2_Input_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_db5f(
    tpl: *const tuple_Input_Input_cbec,
    function: *mut MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::call_Input_ref_dc49(
        function,
        get_0_Input_Input_d063(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::call_Input_ref_625f(
        function,
        get_1_Input_Input_86a5(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::call_32c9(
        function,
        *get_2_Input_Input_8f8a(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::call_2b39(
        function,
        *get_3_Input_Input_55fb(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_fc2d(
    tpl: *const tuple_Input_Input_3c3b,
    function: *mut MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda::call_Input_ref_8501(
        function,
        get_0_Input_Input_0948(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda::call_Input_ref_d020(
        function,
        get_1_Input_Input_c367(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda::call_Input_ref_ea3d(
        function,
        get_2_Input_Input_12d9(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda::call_6f99(
        function,
        *get_3_Input_Input_4429(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda::call_eb01(
        function,
        *get_4_Input_Input_c05f(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_9095(
    tpl: *const tuple_Input_Input_3c3b,
    function: *mut MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda::call_Input_ref_9814(
        function,
        get_0_Input_Input_0948(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda::call_Input_ref_aad9(
        function,
        get_1_Input_Input_c367(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda::call_Input_ref_1552(
        function,
        get_2_Input_Input_12d9(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda::call_cbd3(
        function,
        *get_3_Input_Input_4429(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda::call_994b(
        function,
        *get_4_Input_Input_c05f(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_aa82(
    tpl: *const tuple_Input_Input_5ff3,
    function: *mut MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda,
    p3: integer_sequence_usize_0_1_2_3_4,
) {
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::call_Input_ref_84d6(
        function,
        get_0_Input_Input_4225(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::call_Input_ref_fd79(
        function,
        get_1_Input_Input_3fd5(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::call_Input_ref_061e(
        function,
        get_2_Input_Input_bc32(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::call_Input_ref_5745(
        function,
        get_3_Input_Input_83a5(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::call_329d(
        function,
        *get_4_Input_Input_5dcb(tpl),
        rt::zeroed!(integral_constant_usize_4),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_d236(
    tpl: *const tuple_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1460_8a90_Lambda,
    p3: integer_sequence_usize_0_1_2_3,
) {
    MoveArgumentsForBuiltin_1460_8a90_Lambda::call_Input_ref_aab4(
        function,
        get_0_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1460_8a90_Lambda::call_Input_ref_3599(
        function,
        get_1_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1460_8a90_Lambda::call_Input_ref_29b8(
        function,
        get_2_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
    MoveArgumentsForBuiltin_1460_8a90_Lambda::call_Input_ref_a6f4(
        function,
        get_3_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_3),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_c748(
    tpl: *const tuple_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda,
    p3: integer_sequence_usize_0_1_2,
) {
    MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda::call_Input_ref_4aa0(
        function,
        get_0_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda::call_Input_ref_08c5(
        function,
        get_1_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
    MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda::call_Input_ref_e388(
        function,
        get_2_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_2),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_3b72a(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1039_3778_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1039_3778_Lambda::call_Input_ref_c876(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1039_3778_Lambda::call_Input_ref_134e(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_0f878(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1037_55b4_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1037_55b4_Lambda::call_Input_ref_e7c2(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1037_55b4_Lambda::call_Input_ref_3a8b(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_93a49(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1035_f733_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1035_f733_Lambda::call_Input_ref_63aa(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1035_f733_Lambda::call_Input_ref_6d6c(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_38254(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1045_45fe_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1045_45fe_Lambda::call_Input_ref_ed8b(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1045_45fe_Lambda::call_Input_ref_c039(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_4ec19(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1043_7f1d_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1043_7f1d_Lambda::call_Input_ref_fb31(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1043_7f1d_Lambda::call_Input_ref_e4e5(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_6c931(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1048_6103_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1048_6103_Lambda::call_Input_ref_0a56(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1048_6103_Lambda::call_Input_ref_ca26(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_61e91(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1029_39c0_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1029_39c0_Lambda::call_Input_ref_e7cb(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1029_39c0_Lambda::call_Input_ref_09ed(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_d8682(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1033_9e13_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1033_9e13_Lambda::call_Input_ref_e316(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1033_9e13_Lambda::call_Input_ref_e517(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_4c13a(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_906_d3a8_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_906_d3a8_Lambda::call_Input_ref_759a(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_906_d3a8_Lambda::call_Input_ref_6556(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_e5d3c(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda::call_Input_ref_c461(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda::call_Input_ref_cc85(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_58d45(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1041_4391_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1041_4391_Lambda::call_Input_ref_e72b(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1041_4391_Lambda::call_Input_ref_f73f(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_abb21(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1031_abb6_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1031_abb6_Lambda::call_Input_ref_aa0e(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1031_abb6_Lambda::call_Input_ref_57d2(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_e7285(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1027_b743_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1027_b743_Lambda::call_Input_ref_a71d(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1027_b743_Lambda::call_Input_ref_56da(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_1df6c(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1025_daf0_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1025_daf0_Lambda::call_Input_ref_ee6e(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1025_daf0_Lambda::call_Input_ref_d55f(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_3814a(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1046_eb5e_Lambda,
    p3: integer_sequence_usize_0_1,
) {
    MoveArgumentsForBuiltin_1046_eb5e_Lambda::call_Input_ref_2d6d(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
    MoveArgumentsForBuiltin_1046_eb5e_Lambda::call_Input_ref_de00(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant_usize_1),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_31515(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1051_Input_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1051_Input_Input_Lambda::call_Input_ref_cb82(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_5ec56(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1089_Input_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1089_Input_Input_Lambda::call_Input_ref_5c15(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_89501(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda::call_Input_ref_693e(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_800f2(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1082_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1082_Input_Lambda::call_Input_ref_7613(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_8a60d(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1088_Input_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1088_Input_Input_Lambda::call_Input_ref_91d9(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_ff285(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1081_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1081_Input_Lambda::call_Input_ref_4ab7(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_14843(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda::call_Input_ref_9641(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_77fe5(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1052_Input_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1052_Input_Input_Lambda::call_Input_ref_4ae3(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_50fa7(
    tpl: *const tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1083_Input_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1083_Input_Lambda::call_Input_ref_d25c(
        function,
        get_0_Input(tpl),
        rt::zeroed!(integral_constant_usize_0),
    );
}

// Get the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_head_0_tuple_ref(tpl: tuple) -> tuple {
    tuple_slice_impl_0_tuple(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_head_0_c5b1(tpl: *mut tuple_9ccf) -> tuple {
    tuple_slice_impl_0_46b8(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_head_1_c8f0(tpl: *mut tuple_d722) -> tuple_Handle_FeedbackVector {
    tuple_slice_impl_0_1c76(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_1_ed48(tpl: *mut tuple_7a62) -> tuple_Handle_FeedbackVector {
    tuple_slice_impl_0_05fb(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_1_55d6(tpl: *mut tuple_Handle_FeedbackVector) -> tuple_Handle_FeedbackVector {
    tuple_slice_impl_0_tuple_Handle_FeedbackVector_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_1_tuple_Register_ref(tpl: *mut tuple_Register) -> tuple_Register {
    tuple_slice_impl_0_tuple_Register_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_1_tuple_XMMRegister_ref(tpl: *mut tuple_XMMRegister) -> tuple_XMMRegister {
    tuple_slice_impl_0_tuple_XMMRegister_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_1_tuple_Input_ref(tpl: *mut tuple_Input) -> tuple_Input {
    tuple_slice_impl_0_tuple_Input_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Handle_ScopeInfo_u32_ref(
    tpl: *mut tuple_Handle_ScopeInfo_u32,
) -> tuple_Handle_ScopeInfo_u32 {
    tuple_slice_impl_0_tuple_Handle_ScopeInfo_u32_0_1(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_head_2_1b5d(tpl: *mut tuple_a240) -> tuple_a240 {
    tuple_slice_impl_0_adc7(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Register_Register_ref(tpl: *mut tuple_Register_Register) -> tuple_Register_Register {
    tuple_slice_impl_0_tuple_Register_Register_0_1(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Input_u32_ref(tpl: *mut tuple_Input_u32) -> tuple_Input_u32 {
    tuple_slice_impl_0_tuple_Input_u32_0_1(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Input_Tagged_Smi_ref(tpl: *mut tuple_Input_Tagged_Smi) -> tuple_Input_Tagged_Smi {
    tuple_slice_impl_0_tuple_Input_Tagged_Smi_0_1(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Input_Input_ref(tpl: *mut tuple_Input_Input) -> tuple_Input_Input {
    tuple_slice_impl_0_tuple_Input_Input_0_1(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_head_3_6947(tpl: *mut tuple_f97c) -> tuple_f97c {
    tuple_slice_impl_0_e975(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_806d(tpl: *mut tuple_Handle_Name_a4c2) -> tuple_Handle_Name_a4c2 {
    tuple_slice_impl_0_0a7a(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_e841(tpl: *mut tuple_Register_i32_Register) -> tuple_Register_i32_Register {
    tuple_slice_impl_0_40c1(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_0d2d(tpl: *mut tuple_Register_Register_i32) -> tuple_Register_Register_i32 {
    tuple_slice_impl_0_6a03(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_d109(tpl: *mut tuple_Register_Register_Register) -> tuple_Register_Register_Register {
    tuple_slice_impl_0_8003(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_tuple_Input_i32_i32_ref(tpl: *mut tuple_Input_i32_i32) -> tuple_Input_i32_i32 {
    tuple_slice_impl_0_tuple_Input_i32_i32_0_1_2(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_fdc5(
    tpl: *mut tuple_Input_i32_Handle_BytecodeArray,
) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_slice_impl_0_7abf(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_f4e7(tpl: *mut tuple_Input_i32_Input_70b9) -> tuple_Input_i32_Input {
    tuple_slice_impl_0_fadb(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_6425(tpl: *mut tuple_Input_ee41) -> tuple_Input_ee41 {
    tuple_slice_impl_0_8771(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_ef99(tpl: *mut tuple_Input_6124) -> tuple_Input_6124 {
    tuple_slice_impl_0_e646(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_tuple_Input_Input_Register_ref(
    tpl: *mut tuple_Input_Input_Register,
) -> tuple_Input_Input_Register {
    tuple_slice_impl_0_34df(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_fdc1(tpl: *mut tuple_Input_Input_Tagged_Smi) -> tuple_Input_Input_Tagged_Smi {
    tuple_slice_impl_0_2952(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_3_tuple_Input_Input_Input_ref(tpl: *mut tuple_Input_Input_Input) -> tuple_Input_Input_Input {
    tuple_slice_impl_0_tuple_Input_Input_Input_0_1_2(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_head_4_798b(tpl: *mut tuple_bbe0) -> tuple_bbe0 {
    tuple_slice_impl_0_6dec(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_4aef(tpl: *mut tuple_4568) -> tuple_4568 {
    tuple_slice_impl_0_038b(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_1385(tpl: *mut tuple_0611) -> tuple_0611 {
    tuple_slice_impl_0_1228(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_6b71(tpl: *mut tuple_Handle_Name_a9a5) -> tuple_Handle_Name_a9a5 {
    tuple_slice_impl_0_05c5(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_aa53(tpl: *mut tuple_411e) -> tuple_411e {
    tuple_slice_impl_0_ba17(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_11ef(tpl: *mut tuple_Register_cabd) -> tuple_Register_cabd {
    tuple_slice_impl_0_985d(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_0ce0(tpl: *mut tuple_Input_6f93) -> tuple_Input_6f93 {
    tuple_slice_impl_0_2b51(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_6236(tpl: *mut tuple_Input_8f1e) -> tuple_Input_8f1e {
    tuple_slice_impl_0_2a5f(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_8161(tpl: *mut tuple_Input_Input_i32_f137) -> tuple_Input_Input_i32_i32 {
    tuple_slice_impl_0_cd01(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_tuple_Input_Input_i32_i32_ref(
    tpl: *mut tuple_Input_Input_i32_i32,
) -> tuple_Input_Input_i32_i32 {
    tuple_slice_impl_0_6088(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_a3aa(tpl: *mut tuple_Input_Input_i32_9b4b) -> tuple_Input_Input_i32_9b4b {
    tuple_slice_impl_0_bd43(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_5b50(tpl: *mut tuple_Input_Input_i32_bfed) -> tuple_Input_Input_i32_bfed {
    tuple_slice_impl_0_1698(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_232b(tpl: *mut tuple_Input_Input_cbec) -> tuple_Input_Input_cbec {
    tuple_slice_impl_0_fb0c(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_4_5008(tpl: *mut tuple_Input_Input_Input_Input) -> tuple_Input_Input_Input_Input {
    tuple_slice_impl_0_acd3(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_head_5_5d35(tpl: *mut tuple_i32_Input_Input_af18) -> tuple_i32_Input_Input_Input_Input {
    tuple_slice_impl_0_cce2(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_head_5_04ae(tpl: *mut tuple_Register_ba97) -> tuple_Register_ba97 {
    tuple_slice_impl_0_afcd(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_head_5_5e09(tpl: *mut tuple_Input_f56c) -> tuple_Input_f56c {
    tuple_slice_impl_0_2bc3(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_head_5_b8db(tpl: *mut tuple_Input_Input_i32_4ed5) -> tuple_Input_Input_i32_91be {
    tuple_slice_impl_0_edc5(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_head_5_5894(tpl: *mut tuple_Input_Input_f31f) -> tuple_Input_Input_f31f {
    tuple_slice_impl_0_211d(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_head_5_f1c9(tpl: *mut tuple_Input_Input_3c3b) -> tuple_Input_Input_3c3b {
    tuple_slice_impl_0_39c6(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_head_5_b22c(tpl: *mut tuple_Input_Input_d82d) -> tuple_Input_Input_5ff3 {
    tuple_slice_impl_0_45a6(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

// Drop the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_drop_0_tuple_ref(tpl: tuple) -> tuple {
    tuple_slice_impl_0_tuple(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_0_dd60(tpl: *mut tuple_9ccf) -> tuple_9ccf {
    tuple_slice_impl_0_f1e2(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_0_91d6(tpl: *mut tuple_Register_ref_ba4c) -> tuple_Register_i32_Register {
    tuple_slice_impl_0_6ee9(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_0_a8d1(tpl: *mut tuple_Register_ref_a90c) -> tuple_Register_Register_i32 {
    tuple_slice_impl_0_4c12(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_0_87fd(tpl: *mut tuple_Register_ref_551a) -> tuple_Register_Register_Register {
    tuple_slice_impl_0_8848(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_0_203f(tpl: *mut __Cr_tuple_Register_ref_Register_ref_8ec84) -> tuple_Register_Register {
    tuple_slice_impl_0_ef6d(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_0_tuple_Register_ref_ref(tpl: *mut tuple_Register_ref) -> tuple_Register {
    tuple_slice_impl_0_tuple_Register_ref_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_0_tuple_XMMRegister_ref_ref(tpl: *mut tuple_XMMRegister_ref) -> tuple_XMMRegister {
    tuple_slice_impl_0_tuple_XMMRegister_ref_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_0_8445(tpl: *mut tuple_Input_ref_f246) -> tuple_Input_ee41 {
    tuple_slice_impl_0_51fc(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_0_192b(tpl: *mut tuple_Input_ref_Tagged_Smi_ref) -> tuple_Input_Tagged_Smi {
    tuple_slice_impl_0_cb35(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_0_330a(tpl: *mut tuple_Input_ref_Input_ref_Register_ref) -> tuple_Input_Input_Register {
    tuple_slice_impl_0_3f5d(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_0_476f(tpl: *mut tuple_Input_ref_Input_ref_Input_ref) -> tuple_Input_Input_Input {
    tuple_slice_impl_0_c218(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_0_tuple_Input_ref_ref(tpl: *mut tuple_Input_ref) -> tuple_Input {
    tuple_slice_impl_0_tuple_Input_ref_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_bool_V_Map_ref(tpl: *mut tuple_bool_V_Map) -> tuple_V_Map {
    tuple_slice_impl_1_tuple_bool_V_Map_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_fbf6(tpl: *mut tuple_bool_V_Object_V_Word32_V_Word32) -> tuple_V_Object_V_Word32_V_Word32 {
    tuple_slice_impl_1_e923(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_bool_V_Word64_ref(tpl: *mut tuple_bool_V_Word64) -> tuple_V_Word64 {
    tuple_slice_impl_1_tuple_bool_V_Word64_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_bool_ref(tpl: *mut tuple_bool) -> tuple {
    tuple_slice_impl_1_tuple_bool(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_1_9b39(tpl: *mut tuple_d722) -> tuple_7bad {
    tuple_slice_impl_1_41e4(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_77d1(tpl: *mut tuple_7a62) -> tuple_bb99 {
    tuple_slice_impl_1_eddf(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_82d4(tpl: *mut tuple_Handle_FeedbackVector) -> tuple {
    tuple_slice_impl_1_tuple_Handle_FeedbackVector(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_1_0147(tpl: *mut tuple_56a8) -> tuple_f97c {
    tuple_slice_impl_1_b882(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_1_875a(tpl: *mut tuple_9834) -> tuple_bbe0 {
    tuple_slice_impl_1_5244(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_c8a5(tpl: *mut tuple_09b5) -> tuple_4568 {
    tuple_slice_impl_1_8c1c(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_2308(tpl: *mut tuple_f901) -> tuple_0611 {
    tuple_slice_impl_1_f9c4(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_22f9(tpl: *mut tuple_51a2) -> tuple_411e {
    tuple_slice_impl_1_0ab4(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_40f4(tpl: *mut tuple_9cab) -> tuple_Register {
    tuple_slice_impl_1_3e59(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_1512(tpl: *mut tuple_9581) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_slice_impl_1_d93d(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_1_de50(tpl: *mut tuple_a753) -> tuple_Input_Input_i32_9b4b {
    tuple_slice_impl_1_5757(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_4d7e(tpl: *mut tuple_1af2) -> tuple_Input_Input_Input_Input {
    tuple_slice_impl_1_245c(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_c030(tpl: *mut tuple_7eb5) -> tuple_Input_Input {
    tuple_slice_impl_1_97b8(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_1_2fcf(tpl: *mut tuple_3902) -> tuple_Input {
    tuple_slice_impl_1_d87b(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_Register_ref(tpl: *mut tuple_Register) -> tuple {
    tuple_slice_impl_1_tuple_Register(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_XMMRegister_ref(tpl: *mut tuple_XMMRegister) -> tuple {
    tuple_slice_impl_1_tuple_XMMRegister(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_1_8d05(tpl: *mut tuple_Input_ref_7f6f) -> tuple_i32_Input_Input_af18 {
    tuple_slice_impl_1_7f8c(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn tuple_drop_1_76ad(tpl: *mut tuple_Input_ref_cb8b) -> tuple_Handle_Name_a4c2 {
    tuple_slice_impl_1_0555(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_1_67dd(tpl: *mut tuple_Input_ref_684a) -> tuple_Handle_Name_a9a5 {
    tuple_slice_impl_1_11f2(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_3770(tpl: *mut tuple_Input_ref_c22c) -> tuple_Handle_ScopeInfo_u32 {
    tuple_slice_impl_1_38bf(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_1_621c(tpl: *mut tuple_Input_ref_2a0c) -> tuple_a240 {
    tuple_slice_impl_1_143f(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_1_0288(tpl: *mut tuple_Input_ref_57b9) -> tuple_Register_cabd {
    tuple_slice_impl_1_dd81(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_a7a4(tpl: *mut tuple_Input_ref_b43e) -> tuple_Register_ba97 {
    tuple_slice_impl_1_2091(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_drop_1_5ebb(tpl: *mut tuple_Input_ref_3407) -> tuple_Input_i32_i32 {
    tuple_slice_impl_1_65cb(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_1_3644(tpl: *mut tuple_Input_ref_a3c0) -> tuple_Input_i32_Input_70b9 {
    tuple_slice_impl_1_bf7d(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_bb58(tpl: *mut tuple_Input_ref_Input_ref_u32_ref) -> tuple_Input_u32 {
    tuple_slice_impl_1_be1e(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_1_7a8a(tpl: *mut tuple_Input_ref_fc71) -> tuple_Input_6f93 {
    tuple_slice_impl_1_07cb(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_67c3(tpl: *mut tuple_Input_ref_907e) -> tuple_Input_f56c {
    tuple_slice_impl_1_d701(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_drop_1_4889(tpl: *mut tuple_Input_ref_6539) -> tuple_Input_6124 {
    tuple_slice_impl_1_f4bc(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_1_981e(tpl: *mut tuple_Input_ref_2fd3) -> tuple_Input_8f1e {
    tuple_slice_impl_1_a768(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_7425(tpl: *mut tuple_Input_ref_3b20) -> tuple_Input_Input_i32_bfed {
    tuple_slice_impl_1_091c(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_c48e(tpl: *mut tuple_Input_ref_a606) -> tuple_Input_Input_i32_f137 {
    tuple_slice_impl_1_6518(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn tuple_drop_1_2124(tpl: *mut tuple_Input_ref_ba12) -> tuple_Input_Input_i32_i32 {
    tuple_slice_impl_1_b496(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_36ee(tpl: *mut tuple_Input_ref_333e) -> tuple_Input_Input_i32_4ed5 {
    tuple_slice_impl_1_40b1(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6))
}

#[inline]
pub unsafe fn tuple_drop_1_ce3b(tpl: *mut tuple_Input_ref_a288) -> tuple_Input_Input_f31f {
    tuple_slice_impl_1_a441(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_drop_1_07bb(tpl: *mut tuple_Input_ref_a7cc) -> tuple_Input_Input_Tagged_Smi {
    tuple_slice_impl_1_11a4(tpl, rt::zeroed!(integer_sequence_usize_0_1_2))
}

#[inline]
pub unsafe fn tuple_drop_1_12c6(tpl: *mut tuple_Input_ref_182f) -> tuple_Input_Input_cbec {
    tuple_slice_impl_1_c561(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3))
}

#[inline]
pub unsafe fn tuple_drop_1_cbc6(tpl: *mut tuple_Input_ref_439f) -> tuple_Input_Input_3c3b {
    tuple_slice_impl_1_4979(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
}

#[inline]
pub unsafe fn tuple_drop_1_4e58(tpl: *mut tuple_Input_ref_12b2) -> tuple_Input_Input_d82d {
    tuple_slice_impl_1_62d1(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn tuple_drop_1_48c5(tpl: *mut tuple_Input_ref_Input_ref_Input_ref) -> tuple_Input_Input {
    tuple_slice_impl_1_cdce(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_Input_ref_Input_ref_ref(tpl: *mut tuple_Input_ref_Input_ref) -> tuple_Input {
    tuple_slice_impl_1_tuple_Input_ref_Input_ref_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_Input_ref(tpl: *mut tuple_Input) -> tuple {
    tuple_slice_impl_1_tuple_Input(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_2_tuple_Handle_ScopeInfo_u32_ref(tpl: *mut tuple_Handle_ScopeInfo_u32) -> tuple {
    tuple_slice_impl_2_tuple_Handle_ScopeInfo_u32(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_2_b393(tpl: *mut tuple_a240) -> tuple {
    tuple_slice_impl_2_cc66(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_2_tuple_Register_Register_ref(tpl: *mut tuple_Register_Register) -> tuple {
    tuple_slice_impl_2_tuple_Register_Register(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_2_tuple_Input_u32_ref(tpl: *mut tuple_Input_u32) -> tuple {
    tuple_slice_impl_2_tuple_Input_u32(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_2_tuple_Input_Tagged_Smi_ref(tpl: *mut tuple_Input_Tagged_Smi) -> tuple {
    tuple_slice_impl_2_tuple_Input_Tagged_Smi(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_2_tuple_Input_Input_ref(tpl: *mut tuple_Input_Input) -> tuple {
    tuple_slice_impl_2_tuple_Input_Input(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_4070(tpl: *mut tuple_f97c) -> tuple {
    tuple_slice_impl_3_2c92(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_16ff(tpl: *mut tuple_Handle_Name_a4c2) -> tuple {
    tuple_slice_impl_3_1f57(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_1faf(tpl: *mut tuple_Register_i32_Register) -> tuple {
    tuple_slice_impl_3_tuple_Register_i32_Register(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_9a9e(tpl: *mut tuple_Register_Register_i32) -> tuple {
    tuple_slice_impl_3_tuple_Register_Register_i32(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_42d4(tpl: *mut tuple_Register_Register_Register) -> tuple {
    tuple_slice_impl_3_f3d8(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_tuple_Input_i32_i32_ref(tpl: *mut tuple_Input_i32_i32) -> tuple {
    tuple_slice_impl_3_tuple_Input_i32_i32(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_4498(tpl: *mut tuple_Input_i32_Handle_BytecodeArray) -> tuple {
    tuple_slice_impl_3_f185(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_16dc(tpl: *mut tuple_Input_i32_Input_70b9) -> tuple_9ccf {
    tuple_slice_impl_3_6661(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_3_cccb(tpl: *mut tuple_Input_ee41) -> tuple {
    tuple_slice_impl_3_82bc(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_efba(tpl: *mut tuple_Input_6124) -> tuple {
    tuple_slice_impl_3_1037(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_tuple_Input_Input_Register_ref(tpl: *mut tuple_Input_Input_Register) -> tuple {
    tuple_slice_impl_3_tuple_Input_Input_Register(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_3ca3(tpl: *mut tuple_Input_Input_Tagged_Smi) -> tuple {
    tuple_slice_impl_3_tuple_Input_Input_Tagged_Smi(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_3_tuple_Input_Input_Input_ref(tpl: *mut tuple_Input_Input_Input) -> tuple {
    tuple_slice_impl_3_tuple_Input_Input_Input(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_ff6e(tpl: *mut tuple_bbe0) -> tuple {
    tuple_slice_impl_4_bf6f(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_3483(tpl: *mut tuple_4568) -> tuple {
    tuple_slice_impl_4_52bf(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_bdaa(tpl: *mut tuple_0611) -> tuple {
    tuple_slice_impl_4_9bd4(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_9b79(tpl: *mut tuple_Handle_Name_a9a5) -> tuple {
    tuple_slice_impl_4_2641(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_f687(tpl: *mut tuple_411e) -> tuple {
    tuple_slice_impl_4_22ca(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_7c5c(tpl: *mut tuple_Register_cabd) -> tuple {
    tuple_slice_impl_4_e286(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_3bcd(tpl: *mut tuple_Input_6f93) -> tuple {
    tuple_slice_impl_4_b9c7(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_1ed1(tpl: *mut tuple_Input_8f1e) -> tuple {
    tuple_slice_impl_4_4f20(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_cad2(tpl: *mut tuple_Input_Input_i32_f137) -> tuple_7a62 {
    tuple_slice_impl_4_17c5(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_4_tuple_Input_Input_i32_i32_ref(tpl: *mut tuple_Input_Input_i32_i32) -> tuple {
    tuple_slice_impl_4_tuple_Input_Input_i32_i32(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_0c13(tpl: *mut tuple_Input_Input_i32_9b4b) -> tuple {
    tuple_slice_impl_4_d6cb(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_3925(tpl: *mut tuple_Input_Input_i32_bfed) -> tuple {
    tuple_slice_impl_4_5e11(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_479c(tpl: *mut tuple_Input_Input_cbec) -> tuple {
    tuple_slice_impl_4_7218(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_4_d41c(tpl: *mut tuple_Input_Input_Input_Input) -> tuple {
    tuple_slice_impl_4_tuple_Input_Input_Input_Input(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_5_4ef2(tpl: *mut tuple_i32_Input_Input_af18) -> tuple_Handle_FeedbackVector {
    tuple_slice_impl_5_3d5b(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_5_5a39(tpl: *mut tuple_Register_ba97) -> tuple {
    tuple_slice_impl_5_3e2d(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_5_65be(tpl: *mut tuple_Input_f56c) -> tuple {
    tuple_slice_impl_5_67ea(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_5_5436(tpl: *mut tuple_Input_Input_i32_4ed5) -> tuple_d722 {
    tuple_slice_impl_5_f67c(tpl, rt::zeroed!(integer_sequence_usize_0_1))
}

#[inline]
pub unsafe fn tuple_drop_5_721a(tpl: *mut tuple_Input_Input_f31f) -> tuple {
    tuple_slice_impl_5_2347(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_5_c2e9(tpl: *mut tuple_Input_Input_3c3b) -> tuple {
    tuple_slice_impl_5_65d4(tpl, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn tuple_drop_5_e7fd(tpl: *mut tuple_Input_Input_d82d) -> tuple_Handle_FeedbackVector {
    tuple_slice_impl_5_9f80(tpl, rt::zeroed!(integer_sequence_usize_0))
}

// Calls `function(v, i)` for each `v` in the tuple, with index `i`. The index
// `i` is passed as an std::integral_constant<size_t>, rather than a raw size_t,
// to allow it to be used
#[inline]
pub unsafe fn tuple_for_each_with_index_fd02(
    tpl: *mut tuple_i32_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda,
) {
    tuple_for_each_with_index_impl_d99e(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_3308(
    tpl: *mut tuple_f97c,
    function: *mut MoveArgumentsForBuiltin_121_e687_Lambda,
) {
    tuple_for_each_with_index_impl_1ff4(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_0095(
    tpl: *mut tuple_f97c,
    function: *mut MoveArgumentsForBuiltin_120_000a_Lambda,
) {
    tuple_for_each_with_index_impl_aef3(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_8cfc(
    tpl: *mut tuple_bbe0,
    function: *mut MoveArgumentsForBuiltin_1070_ff3f_Lambda,
) {
    tuple_for_each_with_index_impl_2d31(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_3e49(
    tpl: *mut tuple_bbe0,
    function: *mut MoveArgumentsForBuiltin_255_f7de_Lambda,
) {
    tuple_for_each_with_index_impl_c2a2(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_14ef(
    tpl: *mut tuple_4568,
    function: *mut MoveArgumentsForBuiltin_1072_c097_Lambda,
) {
    tuple_for_each_with_index_impl_4a36(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_e352(
    tpl: *mut tuple_4568,
    function: *mut MoveArgumentsForBuiltin_256_393c_Lambda,
) {
    tuple_for_each_with_index_impl_c0f2(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_c00c(
    tpl: *mut tuple_0611,
    function: *mut MoveArgumentsForBuiltin_1069_df53_Lambda,
) {
    tuple_for_each_with_index_impl_7de3(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_3776(
    tpl: *mut tuple_Handle_Name_a4c2,
    function: *mut MoveArgumentsForBuiltin_501_Input_e1c2_Lambda,
) {
    tuple_for_each_with_index_impl_6964(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_7f22(
    tpl: *mut tuple_Handle_Name_a4c2,
    function: *mut MoveArgumentsForBuiltin_502_Input_9d6e_Lambda,
) {
    tuple_for_each_with_index_impl_4ba1(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_e92a(
    tpl: *mut tuple_Handle_Name_a9a5,
    function: *mut MoveArgumentsForBuiltin_470_Input_80a2_Lambda,
) {
    tuple_for_each_with_index_impl_cfdb(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_bb9a(
    tpl: *mut tuple_Handle_ScopeInfo_u32,
    function: *mut MoveArgumentsForBuiltin_1066_Input_Handle_ScopeInfo_u32_Lambda,
) {
    tuple_for_each_with_index_impl_22f9(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_80e7(
    tpl: *mut tuple_Handle_ScopeInfo_u32,
    function: *mut MoveArgumentsForBuiltin_1067_Input_Handle_ScopeInfo_u32_Lambda,
) {
    tuple_for_each_with_index_impl_c90b(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_54e6(
    tpl: *mut tuple_a240,
    function: *mut MoveArgumentsForBuiltin_64_Input_bb0c_Lambda,
) {
    tuple_for_each_with_index_impl_7cdb(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_16fd(
    tpl: *mut tuple_411e,
    function: *mut MoveArgumentsForBuiltin_1128_2bf5_Lambda,
) {
    tuple_for_each_with_index_impl_77e6(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_e0a8(
    tpl: *mut tuple_Register_i32_Register,
    function: *mut MoveArgumentsForBuiltin_1412_Register_i32_Register_ref_Lambda,
) {
    tuple_for_each_with_index_impl_c968(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_9646(
    tpl: *mut tuple_Register_i32_Register,
    function: *mut MoveArgumentsForBuiltin_1414_Register_i32_Register_ref_Lambda,
) {
    tuple_for_each_with_index_impl_f7d8(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_6d1a(
    tpl: *mut tuple_Register_i32_Register,
    function: *mut MoveArgumentsForBuiltin_1413_Register_i32_Register_ref_Lambda,
) {
    tuple_for_each_with_index_impl_e840(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_2417(
    tpl: *mut tuple_Register_cabd,
    function: *mut MoveArgumentsForBuiltin_437_Input_800b_Lambda,
) {
    tuple_for_each_with_index_impl_7f5e(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_a677(
    tpl: *mut tuple_Register_Register_i32,
    function: *mut MoveArgumentsForBuiltin_1421_8557_Lambda,
) {
    tuple_for_each_with_index_impl_8628(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_ff7b(
    tpl: *mut tuple_Register_ba97,
    function: *mut MoveArgumentsForBuiltin_461_Input_b4fe_Lambda,
) {
    tuple_for_each_with_index_impl_7c3a(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_34b0(
    tpl: *mut tuple_Register_Register_Register,
    function: *mut MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda,
) {
    tuple_for_each_with_index_impl_a06e(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_de10(
    tpl: *mut tuple_Register_Register,
    function: *mut MoveArgumentsForBuiltin_137_Register_ref_Register_ref_Lambda,
) {
    tuple_for_each_with_index_impl_8582(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_8732(
    tpl: *mut tuple_Register_Register,
    function: *mut MoveArgumentsForBuiltin_136_Register_ref_Register_ref_Lambda,
) {
    tuple_for_each_with_index_impl_1dba(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_34fa9(
    tpl: *mut tuple_Register,
    function: *mut MoveArgumentsForBuiltin_135_Register_ref_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__65e1a(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_c16ac(
    tpl: *mut tuple_Register,
    function: *mut MoveArgumentsForBuiltin_140_dd20_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__634ef(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_e0d80(
    tpl: *mut tuple_Register,
    function: *mut MoveArgumentsForBuiltin_1080_e5da_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__78b02(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_XMMRegister_ref_Lambda(
    tpl: *mut tuple_XMMRegister,
    function: *mut MoveArgumentsForBuiltin_134_XMMRegister_ref_Lambda,
) {
    tuple_for_each_with_index_impl_tuple_XMMRegister_Lambda_ref_0(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_i32_i32_ref_Lambda_tuple_Input_i32_i32_ref_Lambda_ref_159_21aa9(
    tpl: *mut tuple_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_39_Input_Input_i32_i32_Lambda,
) {
    tuple_for_each_with_index_impl_be84(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_i32_i32_ref_Lambda_tuple_Input_i32_i32_ref_Lambda_ref_159_d8e50(
    tpl: *mut tuple_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_40_Input_Input_i32_i32_Lambda,
) {
    tuple_for_each_with_index_impl_f514(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_22c1(
    tpl: *mut tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_700_329d_Lambda,
) {
    tuple_for_each_with_index_impl_3b7e(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_ff11(
    tpl: *mut tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_699_24be_Lambda,
) {
    tuple_for_each_with_index_impl_1046(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_d7bf(
    tpl: *mut tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_698_3add_Lambda,
) {
    tuple_for_each_with_index_impl_e366(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_1d38(
    tpl: *mut tuple_Input_i32_Handle_BytecodeArray,
    function: *mut MoveArgumentsForBuiltin_701_6d2f_Lambda,
) {
    tuple_for_each_with_index_impl_c043(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_i32_Input_ref_Lambda(
    tpl: *mut tuple_Input_i32_Input,
    function: *mut MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda,
) {
    tuple_for_each_with_index_impl_7c68(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_946f4(
    tpl: *mut tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_21_Input_Input_u32_ref_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_3ae38(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_c0753(
    tpl: *mut tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_20_Input_Input_u32_ref_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_a0c28(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_250de(
    tpl: *mut tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_17_Input_Input_u32_ref_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_f1588(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_4fc8b(
    tpl: *mut tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_22_Input_Input_u32_ref_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_18998(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_d9ea7(
    tpl: *mut tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_15_Input_Input_u32_ref_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_543f6(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_u32_ref_Lambda_tuple_Input_u32_ref_Lambda_ref_159_03941(
    tpl: *mut tuple_Input_u32,
    function: *mut MoveArgumentsForBuiltin_16_Input_Input_u32_ref_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_u32_Lambda_ref_0_1_tuple_Input_u32_ref_Lambda_ref_integer_sequence_04c5f(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_7396(
    tpl: *mut tuple_Input_ee41,
    function: *mut MoveArgumentsForBuiltin_74_Input_842f_Lambda,
) {
    tuple_for_each_with_index_impl_cfdd(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_8e88(
    tpl: *mut tuple_Input_6f93,
    function: *mut MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda,
) {
    tuple_for_each_with_index_impl_9dd7(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_31b0(
    tpl: *mut tuple_Input_f56c,
    function: *mut MoveArgumentsForBuiltin_473_Input_Input_dfcc_Lambda,
) {
    tuple_for_each_with_index_impl_b505(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_f050(
    tpl: *mut tuple_Input_f56c,
    function: *mut MoveArgumentsForBuiltin_478_Input_Input_8464_Lambda,
) {
    tuple_for_each_with_index_impl_1938(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_7e71(
    tpl: *mut tuple_Input_f56c,
    function: *mut MoveArgumentsForBuiltin_481_Input_Input_4490_Lambda,
) {
    tuple_for_each_with_index_impl_4dd3(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_4fed(
    tpl: *mut tuple_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda,
) {
    tuple_for_each_with_index_impl_3bd8(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_9fb2(
    tpl: *mut tuple_Input_6124,
    function: *mut MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda,
) {
    tuple_for_each_with_index_impl_3642(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_5f95(
    tpl: *mut tuple_Input_8f1e,
    function: *mut MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda,
) {
    tuple_for_each_with_index_impl_ba4a(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_758d(
    tpl: *mut tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda,
) {
    tuple_for_each_with_index_impl_657f(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_1dd1(
    tpl: *mut tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_58_Input_Input_Input_i32_i32_Lambda,
) {
    tuple_for_each_with_index_impl_d4a2(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_e283(
    tpl: *mut tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_54_Input_Input_Input_i32_i32_Lambda,
) {
    tuple_for_each_with_index_impl_9b6e(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_9e50(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_623_4090_Lambda,
) {
    tuple_for_each_with_index_impl_98ee(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_30e4(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_678_572a_Lambda,
) {
    tuple_for_each_with_index_impl_ea6a(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_3884(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_625_b72e_Lambda,
) {
    tuple_for_each_with_index_impl_0243(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_cf69(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_624_5975_Lambda,
) {
    tuple_for_each_with_index_impl_11fd(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_d5a5(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_630_f633_Lambda,
) {
    tuple_for_each_with_index_impl_8a49(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_ca4d(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_622_0eee_Lambda,
) {
    tuple_for_each_with_index_impl_221b(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_a131(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_676_e778_Lambda,
) {
    tuple_for_each_with_index_impl_01e8(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_1086(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_680_cf45_Lambda,
) {
    tuple_for_each_with_index_impl_e687(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_3ea8(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_621_f912_Lambda,
) {
    tuple_for_each_with_index_impl_677f(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_0fe2(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_679_d491_Lambda,
) {
    tuple_for_each_with_index_impl_988f(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_a8f2(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_675_1fe8_Lambda,
) {
    tuple_for_each_with_index_impl_04f8(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_080f(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_628_790b_Lambda,
) {
    tuple_for_each_with_index_impl_a143(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_5aa7(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_631_9e3a_Lambda,
) {
    tuple_for_each_with_index_impl_e33c(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_e355(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_677_33ac_Lambda,
) {
    tuple_for_each_with_index_impl_654b(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_6c38(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_620_6773_Lambda,
) {
    tuple_for_each_with_index_impl_a1c2(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_50bd(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_629_4024_Lambda,
) {
    tuple_for_each_with_index_impl_dbdb(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_ec98(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_627_5216_Lambda,
) {
    tuple_for_each_with_index_impl_8a36(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_eb0b(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut MoveArgumentsForBuiltin_626_9142_Lambda,
) {
    tuple_for_each_with_index_impl_9dc8(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_0989(
    tpl: *mut tuple_Input_Input_i32_bfed,
    function: *mut MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda,
) {
    tuple_for_each_with_index_impl_856d(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_38c5(
    tpl: *mut tuple_Input_Input_i32_91be,
    function: *mut MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda,
) {
    tuple_for_each_with_index_impl_a214(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_7beb(
    tpl: *mut tuple_Input_Input_f31f,
    function: *mut MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda,
) {
    tuple_for_each_with_index_impl_6c4c(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_eefe(
    tpl: *mut tuple_Input_Input_Register,
    function: *mut MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda,
) {
    tuple_for_each_with_index_impl_9c48(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_1ad9(
    tpl: *mut tuple_Input_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda,
) {
    tuple_for_each_with_index_impl_f58d(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_5236(
    tpl: *mut tuple_Input_Input_cbec,
    function: *mut MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda,
) {
    tuple_for_each_with_index_impl_db5f(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_93b2(
    tpl: *mut tuple_Input_Input_3c3b,
    function: *mut MoveArgumentsForBuiltin_484_Input_Input_3df6_Lambda,
) {
    tuple_for_each_with_index_impl_fc2d(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_df14(
    tpl: *mut tuple_Input_Input_3c3b,
    function: *mut MoveArgumentsForBuiltin_491_Input_Input_5f1c_Lambda,
) {
    tuple_for_each_with_index_impl_9095(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_8288(
    tpl: *mut tuple_Input_Input_5ff3,
    function: *mut MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda,
) {
    tuple_for_each_with_index_impl_aa82(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3_4));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_aa12(
    tpl: *mut tuple_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1460_8a90_Lambda,
) {
    tuple_for_each_with_index_impl_d236(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2_3));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_2b94(
    tpl: *mut tuple_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda,
) {
    tuple_for_each_with_index_impl_c748(tpl, function, rt::zeroed!(integer_sequence_usize_0_1_2));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_40a8a(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1039_3778_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_3b72a(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_8e70b(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1037_55b4_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_0f878(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_e1489(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1035_f733_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_93a49(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_12319(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1045_45fe_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_38254(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_c33e8(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1043_7f1d_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_4ec19(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_20c2e(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1048_6103_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_6c931(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_ffb4c(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1029_39c0_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_61e91(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_46809(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1033_9e13_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_d8682(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_b033b(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_906_d3a8_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_4c13a(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_2a07b(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_e5d3c(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_c86c0(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1041_4391_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_58d45(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_005bf(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1031_abb6_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_abb21(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_8519b(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1027_b743_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_e7285(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_fcfc7(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1025_daf0_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_1df6c(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_Input_ref_Lambda_tuple_Input_Input_ref_Lambda_ref_159_674ed(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1046_eb5e_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1_tuple_Input_Input_ref_Lambda_ref_integer_sequen_3814a(tpl, function, rt::zeroed!(integer_sequence_usize_0_1));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_5754f(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1051_Input_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_31515(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_a8272(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1089_Input_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_5ec56(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_bb3ea(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1050_Handle_NativeContext_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_89501(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_7b787(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1082_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_800f2(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_dcdf7(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1088_Input_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_8a60d(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_f2381(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1081_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_ff285(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_e82c9(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1089_Handle_NativeContext_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_14843(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_68ed4(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1052_Input_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_77fe5(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_tuple_Input_ref_Lambda_ref_159_5b06c(
    tpl: *mut tuple_Input,
    function: *mut MoveArgumentsForBuiltin_1083_Input_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_Lambda_ref_0_tuple_Input_ref_Lambda_ref_integer_sequence_usi_50fa7(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

// Find SearchT in Ts. SearchT must be present at most once in Ts, and returns
// sizeof...(Ts) if not found.
pub const index_of_type_v_0a18: usize = 1;

pub const index_of_type_v_d5de: usize = 0;

pub const index_of_type_v_f184: usize = 2;

pub const index_of_type_v_e662: usize = 3;

pub const index_of_type_v_ff0f: usize = 2;

pub const index_of_type_v_2344: usize = 1;

pub const index_of_type_v_cf80: usize = 0;
