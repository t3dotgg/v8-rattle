// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/template-utils.h

use crate::lib::__ranges::transform_view::{ranges_transform_view_iota_view_i32_i32_Lambda_7d220, transform_view};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_092f5, __Cr_integer_sequence_67d9b, __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d,
    __Cr_integer_sequence_b668b, integer_sequence_usize_0,
};
use crate::lib::tuple::{
    __Cr_get_T_1094_2d401, __Cr_get_T_1094_d3529, __Cr_tuple_39ed7, __Cr_tuple_Register_ref_Register_ref_8ec84,
    tuple_0611, tuple_09b5, tuple_1af2, tuple_3902, tuple_411e, tuple_4568, tuple_51a2, tuple_56a8, tuple_7a62,
    tuple_7eb5, tuple_9581, tuple_9834, tuple_9cab, tuple_Handle_Name_a4c2, tuple_Handle_Name_a9a5,
    tuple_Handle_ScopeInfo_u32, tuple_Input_6124, tuple_Input_6f93, tuple_Input_8f1e, tuple_Input_Input,
    tuple_Input_Input_3c3b, tuple_Input_Input_5ff3, tuple_Input_Input_Input, tuple_Input_Input_Input_Input,
    tuple_Input_Input_Register, tuple_Input_Input_Tagged_Smi, tuple_Input_Input_cbec, tuple_Input_Input_d82d,
    tuple_Input_Input_f31f, tuple_Input_Input_i32_4ed5, tuple_Input_Input_i32_91be, tuple_Input_Input_i32_9b4b,
    tuple_Input_Input_i32_bfed, tuple_Input_Input_i32_f137, tuple_Input_Input_i32_i32, tuple_Input_Tagged_Smi,
    tuple_Input_ee41, tuple_Input_f56c, tuple_Input_i32_Handle_BytecodeArray, tuple_Input_i32_Input,
    tuple_Input_i32_Input_70b9, tuple_Input_i32_i32, tuple_Input_ref_12b2, tuple_Input_ref_182f, tuple_Input_ref_2a0c,
    tuple_Input_ref_2fd3, tuple_Input_ref_333e, tuple_Input_ref_3407, tuple_Input_ref_3b20, tuple_Input_ref_439f,
    tuple_Input_ref_57b9, tuple_Input_ref_6539, tuple_Input_ref_684a, tuple_Input_ref_7f6f, tuple_Input_ref_907e,
    tuple_Input_ref_Input_ref, tuple_Input_ref_Input_ref_Input_ref, tuple_Input_ref_Input_ref_Register_ref,
    tuple_Input_ref_Input_ref_u32_ref, tuple_Input_ref_Tagged_Smi_ref, tuple_Input_ref_a288, tuple_Input_ref_a3c0,
    tuple_Input_ref_a606, tuple_Input_ref_a7cc, tuple_Input_ref_b43e, tuple_Input_ref_ba12, tuple_Input_ref_c22c,
    tuple_Input_ref_cb8b, tuple_Input_ref_f246, tuple_Input_ref_fc71, tuple_Input_u32, tuple_Register_Register,
    tuple_Register_Register_Register, tuple_Register_Register_i32, tuple_Register_ba97, tuple_Register_cabd,
    tuple_Register_i32_Register, tuple_Register_ref_551a, tuple_Register_ref_a90c, tuple_Register_ref_ba4c,
    tuple_V_Object_V_Word32_V_Word32, tuple_V_Word64, tuple_a240, tuple_a753, tuple_bbe0, tuple_bool_V_Map,
    tuple_bool_V_Object_V_Word32_V_Word32, tuple_bool_V_Word64, tuple_d722, tuple_f901, tuple_f97c,
    tuple_i32_Input_Input_Input_Input, tuple_i32_Input_Input_af18,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CheckMaglevTypeDescriptor, Compare_WithFeedbackDescriptor, DeletePropertyDescriptor, FastNewClosureDescriptor,
    ForInPrepareDescriptor, StringEqualDescriptor, StringSubstringDescriptor, UnaryOp_WithEmbeddedFeedbackDescriptor,
};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::compiler::turboshaft::index::V;
use crate::src::copies::lib::__utility::integer_sequence::integer_sequence_usize_0_1_2_3_4_5;
use crate::src::copies::lib::tuple::{
    get_0_1c2f, get_0_3316, get_0_3e82, get_0_4148, get_0_4b05, get_0_559f, get_0_7f09, get_0_Handle_Name_0612,
    get_0_Handle_Name_1aef, get_0_Handle_ScopeInfo_u32, get_0_Input_0a1c, get_0_Input_25a0, get_0_Input_3109,
    get_0_Input_6e10, get_0_Input_Input, get_0_Input_Input_0948, get_0_Input_Input_2662, get_0_Input_Input_4225,
    get_0_Input_Input_58c0, get_0_Input_Input_5e12, get_0_Input_Input_6d2e, get_0_Input_Input_Input,
    get_0_Input_Input_Input_Input, get_0_Input_Input_Register, get_0_Input_Input_Tagged_Smi, get_0_Input_Input_b28e,
    get_0_Input_Input_bf8a, get_0_Input_Input_d063, get_0_Input_Input_fef2, get_0_Input_Input_i32_i32,
    get_0_Input_Tagged_Smi, get_0_Input_c734, get_0_Input_i32_06fa, get_0_Input_i32_Handle_BytecodeArray,
    get_0_Input_i32_Input, get_0_Input_i32_i32, get_0_Input_ref_19ab, get_0_Input_ref_27ee,
    get_0_Input_ref_Input_ref_Input_ref, get_0_Input_ref_Tagged_Smi_ref, get_0_Input_u32, get_0_Register_0375,
    get_0_Register_11c8, get_0_Register_Register, get_0_Register_Register_Register, get_0_Register_Register_i32,
    get_0_Register_i32_Register, get_0_Register_ref_1077, get_0_Register_ref_Register_ref_1094,
    get_0_Register_ref_a29d, get_0_Register_ref_bfc8, get_0_abf3, get_0_i32_Input_2d15,
    get_0_i32_Input_Input_Input_Input, get_1_0069, get_1_1b87, get_1_2cd2, get_1_5ad0, get_1_60aa, get_1_64af,
    get_1_7d69, get_1_8199, get_1_81f7, get_1_Handle_Name_8bb1, get_1_Handle_Name_f9e5, get_1_Handle_ScopeInfo_u32,
    get_1_Input_0311, get_1_Input_43cf, get_1_Input_Input, get_1_Input_Input_2f11, get_1_Input_Input_3fd5,
    get_1_Input_Input_6a2f, get_1_Input_Input_6b3f, get_1_Input_Input_86a5, get_1_Input_Input_98bd,
    get_1_Input_Input_9f6e, get_1_Input_Input_Input, get_1_Input_Input_Input_Input, get_1_Input_Input_Register,
    get_1_Input_Input_Tagged_Smi, get_1_Input_Input_a90f, get_1_Input_Input_c367, get_1_Input_Input_d75b,
    get_1_Input_Input_i32_i32, get_1_Input_Tagged_Smi, get_1_Input_b8be, get_1_Input_c20e, get_1_Input_f189,
    get_1_Input_i32_Handle_BytecodeArray, get_1_Input_i32_Input, get_1_Input_i32_ce87, get_1_Input_i32_i32,
    get_1_Input_ref_0fa3, get_1_Input_ref_23d4, get_1_Input_ref_36a4, get_1_Input_ref_37f1, get_1_Input_ref_3f43,
    get_1_Input_ref_58bf, get_1_Input_ref_5e1e, get_1_Input_ref_5f72, get_1_Input_ref_6256, get_1_Input_ref_68dc,
    get_1_Input_ref_6900, get_1_Input_ref_86f9, get_1_Input_ref_8a6e, get_1_Input_ref_Input_ref,
    get_1_Input_ref_Input_ref_Input_ref, get_1_Input_ref_Input_ref_u32_ref, get_1_Input_ref_Tagged_Smi_ref,
    get_1_Input_ref_b689, get_1_Input_ref_b79b, get_1_Input_ref_bfd7, get_1_Input_ref_c4fd, get_1_Input_ref_cf18,
    get_1_Input_ref_d3d9, get_1_Input_ref_d93f, get_1_Input_ref_dae7, get_1_Input_ref_dd58, get_1_Input_ref_ef03,
    get_1_Input_ref_f559, get_1_Input_u32, get_1_Register_81fe, get_1_Register_Register,
    get_1_Register_Register_Register, get_1_Register_Register_i32, get_1_Register_cf41, get_1_Register_i32_Register,
    get_1_Register_ref_0e2a, get_1_Register_ref_2b26, get_1_Register_ref_Register_ref_1094, get_1_Register_ref_f325,
    get_1_a1d2, get_1_a503, get_1_b0a4, get_1_bool_V_Map, get_1_bool_V_Object_f1ae, get_1_bool_V_Word64, get_1_c149,
    get_1_c17e_tuple_a753_ref, get_1_c6e3, get_1_d425, get_1_d9df, get_1_de6a, get_1_ef7b,
    get_1_i32_Input_Input_Input_Input, get_1_i32_Input_b722, get_2_02fd, get_2_36eb, get_2_5105, get_2_584b,
    get_2_679b, get_2_6edc, get_2_7cf2, get_2_8008, get_2_9006, get_2_916b, get_2_Handle_Name_eb0e,
    get_2_Handle_Name_ef4c, get_2_Input_09e4, get_2_Input_1c7e, get_2_Input_51e3, get_2_Input_9920,
    get_2_Input_Input_12d9, get_2_Input_Input_34e8, get_2_Input_Input_369a, get_2_Input_Input_520c,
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
    get_6_Input_ref_d429, get_7_Input_ref_6cdd,
};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    CreateRegExpLiteralDescriptor, DetachContextCellDescriptor, GetIteratorWithFeedbackDescriptor,
    GetTemplateObjectDescriptor, StringFastLocaleCompareDescriptor, StringIndexOfDescriptor,
};
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_assembler::{
    MoveArgumentsForBuiltin_1069_df53_Lambda, MoveArgumentsForBuiltin_1080_e5da_Lambda,
    MoveArgumentsForBuiltin_1128_2bf5_Lambda, MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda,
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda, MoveArgumentsForBuiltin_140_dd20_Lambda,
    MoveArgumentsForBuiltin_1421_8557_Lambda, MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda,
    MoveArgumentsForBuiltin_1460_8a90_Lambda, MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda,
    MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda, MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda,
    MoveArgumentsForBuiltin_437_Input_800b_Lambda, MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda,
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda, MoveArgumentsForBuiltin_461_Input_b4fe_Lambda,
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda, MoveArgumentsForBuiltin_470_Input_80a2_Lambda,
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda, MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda,
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda, MoveArgumentsForBuiltin_64_Input_bb0c_Lambda,
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda, MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda,
    MoveArgumentsForBuiltin_74_Input_842f_Lambda, MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda,
    MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda, MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda,
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9, detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d,
    detail_MoveArgumentsForBuiltin_Lambda_739_73185, detail_MoveArgumentsForBuiltin_Lambda_739_abe35,
    detail_MoveArgumentsForBuiltin_Lambda_739_df6e5, detail_MoveArgumentsForBuiltin_Lambda_739_fe403,
};
use crate::src::maglev::maglev_ir::{
    CallWithSpread_args_no_spread_Lambda, ConstructWithSpread_args_no_spread_Lambda, Input,
};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::literal_objects::ObjectBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Smi, Tagged_TaggedIndex};
use crate::src::objects::templates::FunctionTemplateInfo;

#[inline]
pub unsafe fn tuple_slice_impl_0_cce2(
    tpl: *const tuple_i32_Input_Input_af18,
    p2: __Cr_integer_sequence_092f5<usize>,
) -> tuple_i32_Input_Input_Input_Input {
    tuple_i32_Input_Input_Input_Input::new__And_0_i32_ref(
        *get_0_i32_Input_2d15(tpl),
        *get_1_i32_Input_b722(tpl),
        *get_2_i32_Input_b45c(tpl),
        *get_3_i32_Input_b6eb(tpl),
        *get_4_i32_Input_82de(tpl),
    )
}

#[inline]
pub unsafe fn detail_tuple_slice_impl_T_integer_sequence_usize_0_78_7163b<T: Copy>(
    tpl: *const __Cr_tuple_39ed7<T>,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<T> {
    __Cr_tuple_39ed7::<T>::__Cr_new_T_596_c27a1(*__Cr_get_T_1094_2d401::<T>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_e975(tpl: *const tuple_f97c, p2: __Cr_integer_sequence_b668b<usize>) -> tuple_f97c {
    tuple_f97c::new__And_0_ExternalReference_ref(*get_0_1c2f(tpl), *get_1_a1d2(tpl), *get_2_b148(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1c76(
    tpl: *const tuple_d722,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    __Cr_tuple_39ed7::<Handle<FeedbackVector>>::__Cr_new_T_596_c27a1(*get_0_3316(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_05fb(
    tpl: *const tuple_7a62,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    __Cr_tuple_39ed7::<Handle<FeedbackVector>>::__Cr_new_T_596_c27a1(*get_0_4148(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6dec(tpl: *const tuple_bbe0, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_bbe0 {
    tuple_bbe0::__Cr_new__And_0_Handle_FeedbackVector_ref_Tagged_TaggedIndex_re_71dd5(
        *get_0_abf3(tpl),
        *get_1_1b87(tpl),
        *get_2_8008(tpl),
        *get_3_a8b8(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_038b(tpl: *const tuple_4568, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_4568 {
    tuple_4568::__Cr_new__And_0_Handle_FeedbackVector_ref_Tagged_TaggedIndex_re_f0358(
        *get_0_559f(tpl),
        *get_1_60aa(tpl),
        *get_2_6edc(tpl),
        *get_3_d3ab(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1228(tpl: *const tuple_0611, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_0611 {
    tuple_0611::__Cr_new__And_0_Handle_FeedbackVector_ref_Tagged_TaggedIndex_re_b7aa5(
        *get_0_7f09(tpl),
        *get_1_b0a4(tpl),
        *get_2_679b(tpl),
        *get_3_56eb(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_0a7a(
    tpl: *const tuple_Handle_Name_a4c2,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Handle_Name_a4c2 {
    tuple_Handle_Name_a4c2::new__And_0_Handle_Name_ref(
        *get_0_Handle_Name_1aef(tpl),
        *get_1_Handle_Name_8bb1(tpl),
        *get_2_Handle_Name_eb0e(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_05c5(
    tpl: *const tuple_Handle_Name_a9a5,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Handle_Name_a9a5 {
    tuple_Handle_Name_a9a5::new__And_0_Handle_Name_ref(
        *get_0_Handle_Name_0612(tpl),
        *get_1_Handle_Name_f9e5(tpl),
        *get_2_Handle_Name_ef4c(tpl),
        *get_3_Handle_Name_a47f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Handle_ScopeInfo_u32_0_1(
    tpl: *const tuple_Handle_ScopeInfo_u32,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Handle_ScopeInfo_u32 {
    tuple_Handle_ScopeInfo_u32::new__And_0_Handle_ScopeInfo_ref(
        *get_0_Handle_ScopeInfo_u32(tpl),
        *get_1_Handle_ScopeInfo_u32(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_adc7(tpl: *const tuple_a240, p2: __Cr_integer_sequence_9525d<usize>) -> tuple_a240 {
    tuple_a240::new__And_0_Handle_SharedFunctionInfo_ref(*get_0_4b05(tpl), *get_1_de6a(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_ba17(tpl: *const tuple_411e, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_411e {
    tuple_411e::new__And_0_Handle_SharedFunctionInfo_ref(
        *get_0_3e82(tpl),
        *get_1_d9df(tpl),
        *get_2_5105(tpl),
        *get_3_50d2(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6ee9(
    tpl: *const tuple_Register_ref_ba4c,
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Register_Register {
    tuple_Register_Register::new_Register_ref_Register_ref_0(
        *get_0_Register_ref_Register_ref_1094(tpl),
        *get_1_Register_ref_Register_ref_1094(tpl),
    )
}

#[inline]
pub unsafe fn detail_tuple_slice_impl_T_integer_sequence_usize_0_78_001d5<T: Copy>(
    tpl: *const __Cr_tuple_39ed7<*mut T>,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<T> {
    __Cr_tuple_39ed7::<T>::__Cr_new_T_617_7c417(*__Cr_get_T_1094_d3529::<*mut T>(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_40c1(
    tpl: *const tuple_Register_i32_Register,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Register_i32_Register {
    tuple_Register_i32_Register::new__And_0_Register_ref_i32_ref_Register_ref_596(
        *get_0_Register_i32_Register(tpl),
        *get_1_Register_i32_Register(tpl),
        *get_2_Register_i32_Register(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_985d(
    tpl: *const tuple_Register_cabd,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Register_cabd {
    tuple_Register_cabd::new__And_0_Register_ref(
        *get_0_Register_11c8(tpl),
        *get_1_Register_cf41(tpl),
        *get_2_Register_6be5(tpl),
        *get_3_Register_3fc0(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6a03(
    tpl: *const tuple_Register_Register_i32,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Register_Register_i32 {
    tuple_Register_Register_i32::new__And_0_Register_ref_Register_ref_i32_ref_596(
        *get_0_Register_Register_i32(tpl),
        *get_1_Register_Register_i32(tpl),
        *get_2_Register_Register_i32(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_afcd(
    tpl: *const tuple_Register_ba97,
    p2: __Cr_integer_sequence_092f5<usize>,
) -> tuple_Register_ba97 {
    tuple_Register_ba97::new__And_0_Register_ref(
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
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Register_Register_Register {
    tuple_Register_Register_Register::__Cr_new__And_0_Register_ref_Register_ref_Register_ref_596_c92d8(
        *get_0_Register_Register_Register(tpl),
        *get_1_Register_Register_Register(tpl),
        *get_2_Register_Register_Register(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Register_Register_0_1(
    tpl: *const tuple_Register_Register,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Register_Register {
    tuple_Register_Register::new__And_0_Register_ref_Register_ref_596(
        *get_0_Register_Register(tpl),
        *get_1_Register_Register(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_51fc(
    tpl: *const tuple_Input_ref_f246,
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Input_Tagged_Smi {
    tuple_Input_Tagged_Smi::new_Input_ref_Tagged_Smi_ref_0(
        *get_0_Input_ref_Tagged_Smi_ref(tpl),
        *get_1_Input_ref_Tagged_Smi_ref(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_3f5d(
    tpl: *const tuple_Input_ref_Input_ref_Register_ref,
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_Input_Input {
    tuple_Input_Input_Input::new_Input_ref_Input_ref_Input_ref_0(
        *get_0_Input_ref_Input_ref_Input_ref(tpl),
        *get_1_Input_ref_Input_ref_Input_ref(tpl),
        *get_2_Input_ref_Input_ref_Input_ref(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_i32_i32_0_1_2(
    tpl: *const tuple_Input_i32_i32,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_i32_i32 {
    tuple_Input_i32_i32::new__And_0_Input_ref_i32_ref_i32_ref_596(
        *get_0_Input_i32_i32(tpl),
        *get_1_Input_i32_i32(tpl),
        *get_2_Input_i32_i32(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_7abf(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_Input_i32_Handle_BytecodeArray::new__And_0_Input_ref_i32_ref_Handle_BytecodeArray_ref_596(
        *get_0_Input_i32_Handle_BytecodeArray(tpl),
        *get_1_Input_i32_Handle_BytecodeArray(tpl),
        *get_2_Input_i32_Handle_BytecodeArray(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_fadb(
    tpl: *const tuple_Input_i32_Input_70b9,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_i32_Input {
    tuple_Input_i32_Input::new__And_0_Input_ref_i32_ref_Input_ref_596(
        *get_0_Input_i32_06fa(tpl),
        *get_1_Input_i32_ce87(tpl),
        *get_2_Input_i32_004f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_u32_0_1(
    tpl: *const tuple_Input_u32,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Input_u32 {
    tuple_Input_u32::new__And_0_Input_ref_u32_ref_596(*get_0_Input_u32(tpl), *get_1_Input_u32(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_0_8771(
    tpl: *const tuple_Input_ee41,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_ee41 {
    tuple_Input_ee41::new__And_0_Input_ref_Handle_InternalizedString_ref_Registe(
        *get_0_Input_0a1c(tpl),
        *get_1_Input_0311(tpl),
        *get_2_Input_1c7e(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2b51(
    tpl: *const tuple_Input_6f93,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_6f93 {
    tuple_Input_6f93::new__And_0_Input_ref_Handle_Name_ref_Tagged_TaggedIndex_re(
        *get_0_Input_3109(tpl),
        *get_1_Input_43cf(tpl),
        *get_2_Input_51e3(tpl),
        *get_3_Input_23e0(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2bc3(
    tpl: *const tuple_Input_f56c,
    p2: __Cr_integer_sequence_092f5<usize>,
) -> tuple_Input_f56c {
    tuple_Input_f56c::new__And_0_Input_ref_Handle_Name_ref_Input_ref_Tagged_Tagg(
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
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Input_Tagged_Smi {
    tuple_Input_Tagged_Smi::new__And_0_Input_ref_Tagged_Smi_ref_596(
        *get_0_Input_Tagged_Smi(tpl),
        *get_1_Input_Tagged_Smi(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_e646(
    tpl: *const tuple_Input_6124,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_6124 {
    tuple_Input_6124::new__And_0_Input_ref_Tagged_TaggedIndex_ref_Handle_Feedbac(
        *get_0_Input_25a0(tpl),
        *get_1_Input_c20e(tpl),
        *get_2_Input_09e4(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2a5f(
    tpl: *const tuple_Input_8f1e,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_8f1e {
    tuple_Input_8f1e::new__And_0_Input_ref_Tagged_TaggedIndex_ref_Tagged_TaggedI(
        *get_0_Input_c734(tpl),
        *get_1_Input_f189(tpl),
        *get_2_Input_be21(tpl),
        *get_3_Input_a3ec(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_cd01(
    tpl: *const tuple_Input_Input_i32_f137,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_Input_i32_i32 {
    tuple_Input_Input_i32_i32::new__And_0_Input_ref_Input_ref_i32_ref_i32_ref_596(
        *get_0_Input_Input_b28e(tpl),
        *get_1_Input_Input_6a2f(tpl),
        *get_2_Input_Input_98d5(tpl),
        *get_3_Input_Input_0c0a(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_6088(
    tpl: *const tuple_Input_Input_i32_i32,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_Input_i32_i32 {
    tuple_Input_Input_i32_i32::new__And_0_Input_ref_Input_ref_i32_ref_i32_ref_596(
        *get_0_Input_Input_i32_i32(tpl),
        *get_1_Input_Input_i32_i32(tpl),
        *get_2_Input_Input_i32_i32(tpl),
        *get_3_Input_Input_i32_i32(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_bd43(
    tpl: *const tuple_Input_Input_i32_9b4b,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_Input_i32_9b4b {
    tuple_Input_Input_i32_9b4b::new__And_0_Input_ref_Input_ref_i32_ref_Handle_BytecodeArra(
        *get_0_Input_Input_2662(tpl),
        *get_1_Input_Input_6b3f(tpl),
        *get_2_Input_Input_e927(tpl),
        *get_3_Input_Input_9731(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_1698(
    tpl: *const tuple_Input_Input_i32_bfed,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_Input_i32_bfed {
    tuple_Input_Input_i32_bfed::new__And_0_Input_ref_Input_ref_i32_ref_Handle_FeedbackVect(
        *get_0_Input_Input_6d2e(tpl),
        *get_1_Input_Input_a90f(tpl),
        *get_2_Input_Input_6786(tpl),
        *get_3_Input_Input_fbf6(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_edc5(
    tpl: *const tuple_Input_Input_i32_4ed5,
    p2: __Cr_integer_sequence_092f5<usize>,
) -> tuple_Input_Input_i32_91be {
    tuple_Input_Input_i32_91be::new__And_0_Input_ref_Input_ref_i32_ref_Input_ref_Tagged_Ta(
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
    p2: __Cr_integer_sequence_092f5<usize>,
) -> tuple_Input_Input_f31f {
    tuple_Input_Input_f31f::new__And_0_Input_ref_Input_ref_Handle_Name_ref_Tagged_Tagg(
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
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_Input_Register {
    tuple_Input_Input_Register::new__And_0_Input_ref_Input_ref_Register_ref_596(
        *get_0_Input_Input_Register(tpl),
        *get_1_Input_Input_Register(tpl),
        *get_2_Input_Input_Register(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_2952(
    tpl: *const tuple_Input_Input_Tagged_Smi,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_Input_Tagged_Smi {
    tuple_Input_Input_Tagged_Smi::new__And_0_Input_ref_Input_ref_Tagged_Smi_ref_596(
        *get_0_Input_Input_Tagged_Smi(tpl),
        *get_1_Input_Input_Tagged_Smi(tpl),
        *get_2_Input_Input_Tagged_Smi(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_fb0c(
    tpl: *const tuple_Input_Input_cbec,
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_Input_cbec {
    tuple_Input_Input_cbec::new__And_0_Input_ref_Input_ref_Tagged_TaggedIndex_ref_Hand(
        *get_0_Input_Input_d063(tpl),
        *get_1_Input_Input_86a5(tpl),
        *get_2_Input_Input_8f8a(tpl),
        *get_3_Input_Input_55fb(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_39c6(
    tpl: *const tuple_Input_Input_3c3b,
    p2: __Cr_integer_sequence_092f5<usize>,
) -> tuple_Input_Input_3c3b {
    tuple_Input_Input_3c3b::new__And_0_Input_ref_Input_ref_Input_ref_Tagged_TaggedInde(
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
    p2: __Cr_integer_sequence_092f5<usize>,
) -> tuple_Input_Input_5ff3 {
    tuple_Input_Input_5ff3::new__And_0_Input_ref_Input_ref_Input_ref_Input_ref_Tagged_(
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_Input_Input_Input {
    tuple_Input_Input_Input_Input::new__And_0_Input_ref_Input_ref_Input_ref_Input_ref_596(
        *get_0_Input_Input_Input_Input(tpl),
        *get_1_Input_Input_Input_Input(tpl),
        *get_2_Input_Input_Input_Input(tpl),
        *get_3_Input_Input_Input_Input(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_Input_Input_0_1_2(
    tpl: *const tuple_Input_Input_Input,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_Input_Input {
    tuple_Input_Input_Input::new__And_0_Input_ref_Input_ref_Input_ref_596(
        *get_0_Input_Input_Input(tpl),
        *get_1_Input_Input_Input(tpl),
        *get_2_Input_Input_Input(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_0_tuple_Input_Input_0_1(
    tpl: *const tuple_Input_Input,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Input_Input {
    tuple_Input_Input::new__And_0_Input_ref_Input_ref_596(*get_0_Input_Input(tpl), *get_1_Input_Input(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_tuple_bool_V_Map_0(
    tpl: *const tuple_bool_V_Map,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<V<Map>> {
    __Cr_tuple_39ed7::<V<Map>>::__Cr_new_T_596_c27a1(*get_1_bool_V_Map(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_e923(
    tpl: *const tuple_bool_V_Object_V_Word32_V_Word32,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_V_Object_V_Word32_V_Word32 {
    tuple_V_Object_V_Word32_V_Word32::new__And_0_V_Object_ref(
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
    tuple_V_Word64::__Cr_new_T_596_c27a1(*get_1_bool_V_Word64(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_41e4(
    tpl: *const tuple_d722,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<transform_view<ConstructWithSpread_args_no_spread_Lambda>> {
    __Cr_tuple_39ed7::<transform_view<ConstructWithSpread_args_no_spread_Lambda>>::__Cr_new_T_596_c27a1(*get_1_ef7b(
        tpl,
    ))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_eddf(
    tpl: *const tuple_7a62,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<ranges_transform_view_iota_view_i32_i32_Lambda_7d220> {
    __Cr_tuple_39ed7::<ranges_transform_view_iota_view_i32_i32_Lambda_7d220>::__Cr_new_T_596_c27a1(*get_1_d425(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_b882(tpl: *const tuple_56a8, p2: __Cr_integer_sequence_b668b<usize>) -> tuple_f97c {
    tuple_f97c::new_eb9f(*get_1_81f7(tpl), *get_2_7cf2(tpl), *get_3_1d61(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_5244(tpl: *const tuple_9834, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_bbe0 {
    tuple_bbe0::new_d461(*get_1_a503(tpl), *get_2_cfa2(tpl), *get_3_0ba0(tpl), *get_4_7312(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_8c1c(tpl: *const tuple_09b5, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_4568 {
    tuple_4568::new_cfb2(*get_1_5ad0(tpl), *get_2_02fd(tpl), *get_3_a26d(tpl), *get_4_e92d(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_f9c4(tpl: *const tuple_f901, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_0611 {
    tuple_0611::new_8e71(*get_1_64af(tpl), *get_2_a679(tpl), *get_3_3a62(tpl), *get_4_7a6e(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_0ab4(tpl: *const tuple_51a2, p2: __Cr_integer_sequence_6d1a1<usize>) -> tuple_411e {
    tuple_411e::new_b5c5(*get_1_2cd2(tpl), *get_2_584b(tpl), *get_3_0e49(tpl), *get_4_9e28(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_3e59(
    tpl: *const tuple_9cab,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<Register> {
    __Cr_tuple_39ed7::<Register>::__Cr_new_T_617_7c417(*get_1_7d69(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_d93d(
    tpl: *const tuple_9581,
    p2: __Cr_integer_sequence_b668b<usize>,
) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_Input_i32_Handle_BytecodeArray::new_Input_ref_f066(*get_1_c149(tpl), *get_2_916b(tpl), *get_3_f8d9(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_5757(
    tpl: *const tuple_a753,
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> tuple_Input_Input_Input_Input {
    tuple_Input_Input_Input_Input::new_Input_ref_d7f2(
        *get_1_0069(tpl),
        *get_2_36eb(tpl),
        *get_3_e446(tpl),
        *get_4_62f8(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_97b8(
    tpl: *const tuple_7eb5,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Input_Input {
    tuple_Input_Input::new_Input_ref_Input_ref_0(*get_1_c6e3(tpl), *get_2_c99a(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_d87b(tpl: *const tuple_3902, p2: integer_sequence_usize_0) -> __Cr_tuple_39ed7<Input> {
    __Cr_tuple_39ed7::<Input>::__Cr_new_T_617_7c417(*get_1_8199(tpl))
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
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Handle_ScopeInfo_u32 {
    tuple_Handle_ScopeInfo_u32::new_Handle_ScopeInfo_ref_u32_ref_0(
        *get_1_Input_ref_58bf(tpl),
        *get_2_Input_ref_0a7f(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_143f(
    tpl: *const tuple_Input_ref_2a0c,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_a240 {
    tuple_a240::new_2545(*get_1_Input_ref_d93f(tpl), *get_2_Input_ref_6e55(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_1_dd81(
    tpl: *const tuple_Input_ref_57b9,
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_092f5<usize>,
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
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_Input_u32 {
    tuple_Input_u32::new_Input_ref_u32_ref_0(
        *get_1_Input_ref_Input_ref_u32_ref(tpl),
        *get_2_Input_ref_Input_ref_u32_ref(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_1_07cb(
    tpl: *const tuple_Input_ref_fc71,
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_092f5<usize>,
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
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_67d9b<usize>,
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
    p2: __Cr_integer_sequence_092f5<usize>,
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
    p2: __Cr_integer_sequence_b668b<usize>,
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
    p2: __Cr_integer_sequence_6d1a1<usize>,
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
    p2: __Cr_integer_sequence_092f5<usize>,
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
    p2: __Cr_integer_sequence_9525d<usize>,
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
) -> __Cr_tuple_39ed7<Input> {
    __Cr_tuple_39ed7::<Input>::__Cr_new_T_617_7c417(*get_1_Input_ref_Input_ref(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_3_6661(
    tpl: *const tuple_Input_i32_Input_70b9,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<transform_view<CallWithSpread_args_no_spread_Lambda>> {
    __Cr_tuple_39ed7::<transform_view<CallWithSpread_args_no_spread_Lambda>>::__Cr_new_T_596_c27a1(
        *get_3_Input_i32_c240(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_4_17c5(
    tpl: *const tuple_Input_Input_i32_f137,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_7a62 {
    tuple_7a62::__Cr_new__And_0_Handle_FeedbackVector_ref_transform_view_iota_v_2aac7(
        *get_4_Input_Input_fe30(tpl),
        *get_5_Input_Input_3281(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_5_3d5b(
    tpl: *const tuple_i32_Input_Input_af18,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    __Cr_tuple_39ed7::<Handle<FeedbackVector>>::__Cr_new_T_596_c27a1(*get_5_i32_Input_5f24(tpl))
}

#[inline]
pub unsafe fn tuple_slice_impl_5_f67c(
    tpl: *const tuple_Input_Input_i32_4ed5,
    p2: __Cr_integer_sequence_9525d<usize>,
) -> tuple_d722 {
    tuple_d722::__Cr_new__And_0_Handle_FeedbackVector_ref_transform_view_iota_v_c04a7(
        *get_5_Input_Input_cb28(tpl),
        *get_6_Input_Input_5408(tpl),
    )
}

#[inline]
pub unsafe fn tuple_slice_impl_5_9f80(
    tpl: *const tuple_Input_Input_d82d,
    p2: integer_sequence_usize_0,
) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    __Cr_tuple_39ed7::<Handle<FeedbackVector>>::__Cr_new_T_596_c27a1(*get_5_Input_Input_6bc7(tpl))
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_d99e(
    tpl: *const tuple_i32_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::call_i32_ref_023f(
        function,
        *get_0_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::detail_call_Input_ref_T_const_739_82f67::<1>(
        function,
        get_1_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::detail_call_Input_ref_T_const_739_82f67::<2>(
        function,
        get_2_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::detail_call_Input_ref_T_const_739_82f67::<3>(
        function,
        get_3_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda::detail_call_Input_ref_T_const_739_82f67::<4>(
        function,
        get_4_i32_Input_Input_Input_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_f97c_ref<const N: i32>(
    tpl: *const tuple_f97c,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >::call_ExternalReference_ref(function, *get_0_1c2f(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >::detail_call_i32_ref_integral_constant_usize_1_const_739_a5f85(
        function,
        *get_1_a1d2(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >::call_Handle_FunctionTemplateInfo_ref(function, *get_2_b148(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_bbe0_ref<const N: i32, T: Copy>(
    tpl: *const tuple_bbe0,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<HeapObject>,
        Tagged_Smi,
    >,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<HeapObject>,
        Tagged_Smi,
    >::detail_call_T_T_const_739_0e3d1::<FeedbackVector, T, 0>(
        function,
        *get_0_abf3(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<HeapObject>,
        Tagged_Smi,
    >::call_Tagged_TaggedIndex_ref_T_const_739::<T, 1>(
        function,
        *get_1_1b87(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<HeapObject>,
        Tagged_Smi,
    >::call_Handle_HeapObject_ref::<T>(function, *get_2_8008(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<HeapObject>,
        Tagged_Smi,
    >::call_Tagged_Smi_ref::<T>(function, *get_3_a8b8(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_4568_ref<const N: i32, T: Copy>(
    tpl: *const tuple_4568,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >::detail_call_T_T_const_739_0e3d1::<FeedbackVector, T, 0>(
        function,
        *get_0_559f(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >::call_Tagged_TaggedIndex_ref_T_const_739::<T, 1>(
        function,
        *get_1_60aa(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >::detail_call_T_T_const_739_0e3d1::<ObjectBoilerplateDescription, T, 2>(
        function,
        *get_2_6edc(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >::call_Tagged_Smi_ref::<T>(function, *get_3_d3ab(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7de3(
    tpl: *const tuple_0611,
    function: *mut MoveArgumentsForBuiltin_1069_df53_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_1069_df53_Lambda::detail_call_T_T_const_739_0e3d1::<
        FeedbackVector,
        CreateRegExpLiteralDescriptor,
        0,
    >(function, *get_0_7f09(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1069_df53_Lambda::call_Tagged_TaggedIndex_ref_T_const_739::<CreateRegExpLiteralDescriptor, 1>(
        function,
        *get_1_b0a4(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1069_df53_Lambda::detail_call_T_T_const_739_0e3d1::<
        String_,
        CreateRegExpLiteralDescriptor,
        2,
    >(function, *get_2_679b(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1069_df53_Lambda::call_Tagged_Smi_ref::<CreateRegExpLiteralDescriptor>(
        function,
        *get_3_56eb(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Handle_Name_a4c2_ref<const N: i32>(
    tpl: *const tuple_Handle_Name_a4c2,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        N,
        Input,
        Handle<Name>,
        Tagged_TaggedIndex,
        Handle<FeedbackVector>,
    >,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Input, Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>>::call::<Name, 0>(function, *get_0_Handle_Name_1aef(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Input, Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>>::call_Tagged_TaggedIndex_ref(function, *get_1_Handle_Name_8bb1(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Input, Handle<Name>, Tagged_TaggedIndex, Handle<FeedbackVector>>::call::<FeedbackVector, 2>(function, *get_2_Handle_Name_eb0e(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_cfdb(
    tpl: *const tuple_Handle_Name_a9a5,
    function: *mut MoveArgumentsForBuiltin_470_Input_80a2_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::detail_call_T_T_const_739_55817::<Name, 0>(
        function,
        *get_0_Handle_Name_0612(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::call_Input_ref_96fe(
        function,
        get_1_Handle_Name_f9e5(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::call_9cfc(
        function,
        *get_2_Handle_Name_ef4c(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_470_Input_80a2_Lambda::detail_call_T_T_const_739_55817::<FeedbackVector, 3>(
        function,
        *get_3_Handle_Name_a47f(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Handle_ScopeInfo_u32_ref<const N: i32, T: Copy>(
    tpl: *const tuple_Handle_ScopeInfo_u32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Input, Handle<ScopeInfo>, u32>,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Input, Handle<ScopeInfo>, u32>::call::<ScopeInfo, T, 0>(
        function,
        *get_0_Handle_ScopeInfo_u32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Input, Handle<ScopeInfo>, u32>::detail_call_u32_ref_integral_constant_usize_1_const_739_c5e4f::<T>(function, *get_1_Handle_ScopeInfo_u32(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7cdb(
    tpl: *const tuple_a240,
    function: *mut MoveArgumentsForBuiltin_64_Input_bb0c_Lambda,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    MoveArgumentsForBuiltin_64_Input_bb0c_Lambda::call::<SharedFunctionInfo, FastNewClosureDescriptor, 0>(
        function,
        *get_0_4b05(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_64_Input_bb0c_Lambda::call::<FeedbackCell, FastNewClosureDescriptor, 1>(
        function,
        *get_1_de6a(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_77e6(
    tpl: *const tuple_411e,
    function: *mut MoveArgumentsForBuiltin_1128_2bf5_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::detail_call_T_T_const_739_0e3d1::<
        SharedFunctionInfo,
        GetTemplateObjectDescriptor,
        0,
    >(function, *get_0_3e82(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::detail_call_Input_ref_T_const_739_58fef::<GetTemplateObjectDescriptor, 1>(
        function,
        get_1_d9df(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::call_i32_ref_integral_constant_usize_2_const_739::<
        GetTemplateObjectDescriptor,
    >(function, *get_2_5105(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1128_2bf5_Lambda::detail_call_T_T_const_739_0e3d1::<
        FeedbackVector,
        GetTemplateObjectDescriptor,
        3,
    >(function, *get_3_50d2(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Register_i32_Register_ref<const N: i32, T: Copy>(
    tpl: *const tuple_Register_i32_Register,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Register, i32, *mut Register>,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Register, i32, *mut Register>::call_Register_ref::<T, 0>(
        function,
        *get_0_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Register, i32, *mut Register>::call_i32_ref::<T, 1>(
        function,
        *get_1_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Register, i32, *mut Register>::call_Register_ref::<T, 2>(
        function,
        *get_2_Register_i32_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7f5e(
    tpl: *const tuple_Register_cabd,
    function: *mut MoveArgumentsForBuiltin_437_Input_800b_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::call_Register_ref_36bc(
        function,
        *get_0_Register_11c8(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::detail_call_T_T_const_739_57ef7::<Name, 1>(
        function,
        *get_1_Register_cf41(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::call_Tagged_TaggedIndex_ref_integral_constant_usize_(
        function,
        *get_2_Register_6be5(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_437_Input_800b_Lambda::detail_call_T_T_const_739_57ef7::<FeedbackVector, 3>(
        function,
        *get_3_Register_3fc0(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_8628(
    tpl: *const tuple_Register_Register_i32,
    function: *mut MoveArgumentsForBuiltin_1421_8557_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_1421_8557_Lambda::call_Register_ref::<DetachContextCellDescriptor, 0>(
        function,
        *get_0_Register_Register_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1421_8557_Lambda::call_Register_ref::<DetachContextCellDescriptor, 1>(
        function,
        *get_1_Register_Register_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_1421_8557_Lambda::call_i32_ref::<DetachContextCellDescriptor, 2>(
        function,
        *get_2_Register_Register_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7c3a(
    tpl: *const tuple_Register_ba97,
    function: *mut MoveArgumentsForBuiltin_461_Input_b4fe_Lambda,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::call_Register_ref::<0>(
        function,
        *get_0_Register_0375(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::call_Register_ref::<1>(
        function,
        *get_1_Register_81fe(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::detail_call_T_T_const_739_16f11::<Name, 2>(
        function,
        *get_2_Register_5b33(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::detail_call_Tagged_TaggedIndex_ref_integral_constant_usize__756a9(
        function,
        *get_3_Register_adee(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_461_Input_b4fe_Lambda::detail_call_T_T_const_739_16f11::<FeedbackVector, 4>(
        function,
        *get_4_Register_b1a2(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_a06e(
    tpl: *const tuple_Register_Register_Register,
    function: *mut MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda::call_Register_ref::<StringSubstringDescriptor, 0>(
        function,
        *get_0_Register_Register_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda::call_Register_ref::<StringSubstringDescriptor, 1>(
        function,
        *get_1_Register_Register_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda::call_Register_ref::<StringSubstringDescriptor, 2>(
        function,
        *get_2_Register_Register_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Register_Register_ref<const N: i32>(
    tpl: *const tuple_Register_Register,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<N, *mut Register, *mut Register>,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d::<N, *mut Register, *mut Register>::call::<0>(
        function,
        *get_0_Register_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d::<N, *mut Register, *mut Register>::call::<1>(
        function,
        *get_1_Register_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__65e1a(
    tpl: *const __Cr_tuple_39ed7<Register>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<135, *mut Register>,
    p3: integer_sequence_usize_0,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_df6e5::<135, *mut Register>::call_Register_ref_546b(
        function,
        *__Cr_get_T_1094_2d401::<Register>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__634ef(
    tpl: *const __Cr_tuple_39ed7<Register>,
    function: *mut MoveArgumentsForBuiltin_140_dd20_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_140_dd20_Lambda::call_Register_ref_1a85(
        function,
        *__Cr_get_T_1094_2d401::<Register>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__78b02(
    tpl: *const __Cr_tuple_39ed7<Register>,
    function: *mut MoveArgumentsForBuiltin_1080_e5da_Lambda,
    p3: integer_sequence_usize_0,
) {
    MoveArgumentsForBuiltin_1080_e5da_Lambda::call_Register_ref_384a(
        function,
        *__Cr_get_T_1094_2d401::<Register>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_XMMRegister_Lambda_ref_0(
    tpl: *const __Cr_tuple_39ed7<XMMRegister>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<134, *mut XMMRegister>,
    p3: integer_sequence_usize_0,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_df6e5::<134, *mut XMMRegister>::call_XMMRegister_ref_7ce5(
        function,
        *__Cr_get_T_1094_2d401::<XMMRegister>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_i32_i32_ref<const N: i32>(
    tpl: *const tuple_Input_i32_i32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<N, Input, Input, i32, i32>,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Input, Input, i32, i32>::call_Input_ref_integral_constant_usize_0_const_739(function, get_0_Input_i32_i32(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Input, Input, i32, i32>::call_i32_ref_T_const_739::<1>(
        function,
        *get_1_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Input, Input, i32, i32>::call_i32_ref_T_const_739::<2>(
        function,
        *get_2_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_i32_Handle_BytecodeArray_ref<const N: i32>(
    tpl: *const tuple_Input_i32_Handle_BytecodeArray,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        N,
        Handle<NativeContext>,
        Input,
        i32,
        Handle<BytecodeArray>,
    >,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>::call_Input_ref_T_const_739::<UnaryOp_WithEmbeddedFeedbackDescriptor, 0>(function, get_0_Input_i32_Handle_BytecodeArray(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>::detail_call_i32_ref_integral_constant_usize_1_const_739_cc049(function, *get_1_Input_i32_Handle_BytecodeArray(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_73185::<N, Handle<NativeContext>, Input, i32, Handle<BytecodeArray>>::call_integral_constant_usize_2::<UnaryOp_WithEmbeddedFeedbackDescriptor>(function, *get_2_Input_i32_Handle_BytecodeArray(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_7c68(
    tpl: *const tuple_Input_i32_Input,
    function: *mut MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda::detail_call_Input_ref_T_const_739_e0b55::<0>(
        function,
        get_0_Input_i32_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda::call_i32_ref_ebbf(
        function,
        *get_1_Input_i32_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda::detail_call_Input_ref_T_const_739_e0b55::<2>(
        function,
        get_2_Input_i32_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_u32_ref<const N: i32>(
    tpl: *const tuple_Input_u32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Input, Input, *mut u32>,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Input, Input, *mut u32>::call_Input_ref_integral_constant_usize_0_const_739(function, get_0_Input_u32(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Input, Input, *mut u32>::detail_call_u32_ref_integral_constant_usize_1_const_739_17437(function, *get_1_Input_u32(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_cfdd(
    tpl: *const tuple_Input_ee41,
    function: *mut MoveArgumentsForBuiltin_74_Input_842f_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_74_Input_842f_Lambda::detail_call_Input_ref_T_const_739_7a713::<StringEqualDescriptor, 0>(
        function,
        get_0_Input_0a1c(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_74_Input_842f_Lambda::call::<InternalizedString, StringEqualDescriptor, 1>(
        function,
        *get_1_Input_0311(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_74_Input_842f_Lambda::call_Register_ref::<StringEqualDescriptor, 2>(
        function,
        *get_2_Input_1c7e(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_9dd7(
    tpl: *const tuple_Input_6f93,
    function: *mut MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::call_Input_ref_6fe1(
        function,
        get_0_Input_3109(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::detail_call_T_T_const_739_57ef7::<Name, 1>(
        function,
        *get_1_Input_43cf(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::call_Tagged_TaggedIndex_ref_integral_constant_usize_(
        function,
        *get_2_Input_51e3(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda::detail_call_T_T_const_739_57ef7::<FeedbackVector, 3>(
        function,
        *get_3_Input_23e0(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_f56c_ref<const N: i32>(
    tpl: *const tuple_Input_f56c,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<N, Input, Handle<Name>, Input>,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Handle<Name>, Input>::detail_call_Input_ref_T_const_739_bc695::<0>(function, get_0_Input_6e10(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Handle<Name>, Input>::detail_call_T_T_const_739_825c9::<
        Name,
        1,
    >(function, *get_1_Input_b8be(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Handle<Name>, Input>::detail_call_Input_ref_T_const_739_bc695::<2>(function, get_2_Input_9920(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Handle<Name>, Input>::detail_call_Tagged_TaggedIndex_ref_integral_constant_usize__cb697(function, *get_3_Input_9f63(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Handle<Name>, Input>::detail_call_T_T_const_739_825c9::<
        FeedbackVector,
        4,
    >(function, *get_4_Input_4a19(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3bd8(
    tpl: *const tuple_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda::call_Input_ref::<CheckMaglevTypeDescriptor>(
        function,
        get_0_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda::call_Tagged_Smi_ref_54b7(
        function,
        *get_1_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_3642(
    tpl: *const tuple_Input_6124,
    function: *mut MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda::call_Input_ref_T_const_739::<ForInPrepareDescriptor, 0>(
        function,
        get_0_Input_25a0(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda::call_5dda(
        function,
        *get_1_Input_c20e(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda::call_integral_constant_usize_2::<ForInPrepareDescriptor>(
        function,
        *get_2_Input_09e4(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_ba4a(
    tpl: *const tuple_Input_8f1e,
    function: *mut MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::detail_call_Input_ref_T_const_739_58fef::<
        GetIteratorWithFeedbackDescriptor,
        0,
    >(function, get_0_Input_c734(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::call_Tagged_TaggedIndex_ref_T_const_739::<
        GetIteratorWithFeedbackDescriptor,
        1,
    >(function, *get_1_Input_f189(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::call_Tagged_TaggedIndex_ref_T_const_739::<
        GetIteratorWithFeedbackDescriptor,
        2,
    >(function, *get_2_Input_be21(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda::detail_call_T_T_const_739_0e3d1::<
        FeedbackVector,
        GetIteratorWithFeedbackDescriptor,
        3,
    >(function, *get_3_Input_a3ec(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_657f(
    tpl: *const tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::detail_call_Input_ref_T_const_739_9f4a5::<0>(
        function,
        get_0_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::detail_call_Input_ref_T_const_739_9f4a5::<1>(
        function,
        get_1_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::call::<2>(
        function,
        *get_2_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda::call::<3>(
        function,
        *get_3_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_Input_i32_i32_ref<const N: i32>(
    tpl: *const tuple_Input_Input_i32_i32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<N, Input, Input, Input, i32, i32>,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Input, Input, Input, i32, i32>::detail_call_Input_ref_T_const_739_00d59::<0>(function, get_0_Input_Input_i32_i32(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Input, Input, Input, i32, i32>::detail_call_Input_ref_T_const_739_00d59::<1>(function, get_1_Input_Input_i32_i32(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Input, Input, Input, i32, i32>::call_i32_ref_T_const_739::<2>(
        function,
        *get_2_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Input, Input, Input, i32, i32>::call_i32_ref_T_const_739::<3>(
        function,
        *get_3_Input_Input_i32_i32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_Input_i32_9b4b_ref<const N: i32, T: Copy>(
    tpl: *const tuple_Input_Input_i32_9b4b,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        N,
        Handle<NativeContext>,
        Input,
        Input,
        i32,
        Handle<BytecodeArray>,
    >,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>::detail_call_Input_ref_T_const_739_58fef::<T, 0>(function, get_0_Input_Input_2662(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>::detail_call_Input_ref_T_const_739_58fef::<T, 1>(function, get_1_Input_Input_6b3f(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>::call_i32_ref_integral_constant_usize_2_const_739::<T>(function, *get_2_Input_Input_e927(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_abe35::<N, Handle<NativeContext>, Input, Input, i32, Handle<BytecodeArray>>::detail_call_T_T_const_739_0e3d1::<BytecodeArray, T, 3>(function, *get_3_Input_Input_9731(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_856d(
    tpl: *const tuple_Input_Input_i32_bfed,
    function: *mut MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::detail_call_Input_ref_T_const_739_58fef::<
        Compare_WithFeedbackDescriptor,
        0,
    >(function, get_0_Input_Input_6d2e(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::detail_call_Input_ref_T_const_739_58fef::<
        Compare_WithFeedbackDescriptor,
        1,
    >(function, get_1_Input_Input_a90f(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::call_i32_ref_integral_constant_usize_2_const_739::<
        Compare_WithFeedbackDescriptor,
    >(function, *get_2_Input_Input_6786(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda::detail_call_T_T_const_739_0e3d1::<
        FeedbackVector,
        Compare_WithFeedbackDescriptor,
        3,
    >(function, *get_3_Input_Input_fbf6(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_a214(
    tpl: *const tuple_Input_Input_i32_91be,
    function: *mut MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call::<0>(
        function,
        get_0_Input_Input_5e12(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call::<1>(
        function,
        get_1_Input_Input_2f11(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call_i32_ref_4084(
        function,
        *get_2_Input_Input_b8d3(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call::<3>(
        function,
        get_3_Input_Input_2c34(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda::call_aee5(
        function,
        *get_4_Input_Input_fce7(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_6c4c(
    tpl: *const tuple_Input_Input_f31f,
    function: *mut MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::detail_call_Input_ref_T_const_739_20895::<0>(
        function,
        get_0_Input_Input_bf8a(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::detail_call_Input_ref_T_const_739_20895::<1>(
        function,
        get_1_Input_Input_98bd(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::detail_call_T_T_const_739_16f11::<Name, 2>(
        function,
        *get_2_Input_Input_520c(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::detail_call_Tagged_TaggedIndex_ref_integral_constant_usize__756a9(function, *get_3_Input_Input_ad51(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda::detail_call_T_T_const_739_16f11::<FeedbackVector, 4>(
        function,
        *get_4_Input_Input_3d17(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_9c48(
    tpl: *const tuple_Input_Input_Register,
    function: *mut MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda::detail_call_Input_ref_T_const_739_7a713::<
        StringEqualDescriptor,
        0,
    >(function, get_0_Input_Input_Register(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda::detail_call_Input_ref_T_const_739_7a713::<
        StringEqualDescriptor,
        1,
    >(function, get_1_Input_Input_Register(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda::call_Register_ref::<StringEqualDescriptor, 2>(
        function,
        *get_2_Input_Input_Register(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_f58d(
    tpl: *const tuple_Input_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda::call_Input_ref_T_const_739::<
        DeletePropertyDescriptor,
        0,
    >(function, get_0_Input_Input_Tagged_Smi(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda::call_Input_ref_T_const_739::<
        DeletePropertyDescriptor,
        1,
    >(function, get_1_Input_Input_Tagged_Smi(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda::call_Tagged_Smi_ref_fe5b(
        function,
        *get_2_Input_Input_Tagged_Smi(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_db5f(
    tpl: *const tuple_Input_Input_cbec,
    function: *mut MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::detail_call_Input_ref_T_const_739_33721::<0>(
        function,
        get_0_Input_Input_d063(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::detail_call_Input_ref_T_const_739_33721::<1>(
        function,
        get_1_Input_Input_86a5(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::call_32c9(
        function,
        *get_2_Input_Input_8f8a(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda::call_2b39(
        function,
        *get_3_Input_Input_55fb(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_Input_3c3b_ref<const N: i32>(
    tpl: *const tuple_Input_Input_3c3b,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<N, Input, Input, Input>,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Input, Input>::detail_call_Input_ref_T_const_739_bc695::<
        0,
    >(function, get_0_Input_Input_0948(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Input, Input>::detail_call_Input_ref_T_const_739_bc695::<
        1,
    >(function, get_1_Input_Input_c367(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Input, Input>::detail_call_Input_ref_T_const_739_bc695::<
        2,
    >(function, get_2_Input_Input_12d9(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Input, Input>::detail_call_Tagged_TaggedIndex_ref_integral_constant_usize__cb697(function, *get_3_Input_Input_4429(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9::<N, Input, Input, Input>::detail_call_T_T_const_739_825c9::<
        FeedbackVector,
        4,
    >(function, *get_4_Input_Input_c05f(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_aa82(
    tpl: *const tuple_Input_Input_5ff3,
    function: *mut MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda,
    p3: __Cr_integer_sequence_092f5<usize>,
) {
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::detail_call_Input_ref_T_const_739_2cb27::<0>(
        function,
        get_0_Input_Input_4225(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::detail_call_Input_ref_T_const_739_2cb27::<1>(
        function,
        get_1_Input_Input_3fd5(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::detail_call_Input_ref_T_const_739_2cb27::<2>(
        function,
        get_2_Input_Input_bc32(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::detail_call_Input_ref_T_const_739_2cb27::<3>(
        function,
        get_3_Input_Input_83a5(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda::call_329d(
        function,
        *get_4_Input_Input_5dcb(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_d236(
    tpl: *const tuple_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1460_8a90_Lambda,
    p3: __Cr_integer_sequence_6d1a1<usize>,
) {
    MoveArgumentsForBuiltin_1460_8a90_Lambda::detail_call_Input_ref_T_const_739_58fef::<
        StringFastLocaleCompareDescriptor,
        0,
    >(function, get_0_Input_Input_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1460_8a90_Lambda::detail_call_Input_ref_T_const_739_58fef::<
        StringFastLocaleCompareDescriptor,
        1,
    >(function, get_1_Input_Input_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1460_8a90_Lambda::detail_call_Input_ref_T_const_739_58fef::<
        StringFastLocaleCompareDescriptor,
        2,
    >(function, get_2_Input_Input_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1460_8a90_Lambda::detail_call_Input_ref_T_const_739_58fef::<
        StringFastLocaleCompareDescriptor,
        3,
    >(function, get_3_Input_Input_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_c748(
    tpl: *const tuple_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda,
    p3: __Cr_integer_sequence_b668b<usize>,
) {
    MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda::detail_call_Input_ref_T_const_739_7a713::<
        StringIndexOfDescriptor,
        0,
    >(function, get_0_Input_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda::detail_call_Input_ref_T_const_739_7a713::<
        StringIndexOfDescriptor,
        1,
    >(function, get_1_Input_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
    MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda::detail_call_Input_ref_T_const_739_7a713::<
        StringIndexOfDescriptor,
        2,
    >(function, get_2_Input_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_Input_ref<const N: i32, T: Copy>(
    tpl: *const tuple_Input_Input,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Handle<NativeContext>, Input, Input>,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Handle<NativeContext>, Input, Input>::detail_call_Input_ref_T_const_739_7a713::<T, 0>(function, get_0_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
    detail_MoveArgumentsForBuiltin_Lambda_739_fe403::<N, Handle<NativeContext>, Input, Input>::detail_call_Input_ref_T_const_739_7a713::<T, 1>(function, get_1_Input_Input(tpl), rt::zeroed!(integral_constant<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1(
    tpl: *const tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda,
    p3: __Cr_integer_sequence_9525d<usize>,
) {
    MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda::detail_call_Input_ref_T_const_739_f0223::<0>(
        function,
        get_0_Input_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
    MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda::detail_call_Input_ref_T_const_739_f0223::<1>(
        function,
        get_1_Input_Input(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_ref_Lambda_ref_integer_sequence_usi_5ea3b<
    const N: i32,
    T: Copy,
    U: Copy,
>(
    tpl: *const __Cr_tuple_39ed7<Input>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<N, T, Input>,
    p3: integer_sequence_usize_0,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d::<N, T, Input>::call_Input_ref::<U>(
        function,
        __Cr_get_T_1094_2d401::<Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

#[inline]
pub unsafe fn detail_tuple_for_each_with_index_impl_tuple_Input_ref_Lambda_ref_integer_sequence_usi_4f311<
    const N: i32,
    T: Copy,
>(
    tpl: *const __Cr_tuple_39ed7<Input>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<N, Input>,
    p3: integer_sequence_usize_0,
) {
    detail_MoveArgumentsForBuiltin_Lambda_739_df6e5::<N, Input>::call::<T>(
        function,
        __Cr_get_T_1094_2d401::<Input>(tpl),
        rt::zeroed!(integral_constant<usize>),
    );
}

/// Get the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_head_1_c8f0(tpl: *mut tuple_d722) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    tuple_slice_impl_0_1c76(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_1_ed48(tpl: *mut tuple_7a62) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    tuple_slice_impl_0_05fb(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head<T: Copy>(tpl: *mut __Cr_tuple_39ed7<T>) -> __Cr_tuple_39ed7<T> {
    detail_tuple_slice_impl_T_integer_sequence_usize_0_78_7163b::<T>(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Handle_ScopeInfo_u32_ref(
    tpl: *mut tuple_Handle_ScopeInfo_u32,
) -> tuple_Handle_ScopeInfo_u32 {
    tuple_slice_impl_0_tuple_Handle_ScopeInfo_u32_0_1(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_head_2_1b5d(tpl: *mut tuple_a240) -> tuple_a240 {
    tuple_slice_impl_0_adc7(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Register_Register_ref(tpl: *mut tuple_Register_Register) -> tuple_Register_Register {
    tuple_slice_impl_0_tuple_Register_Register_0_1(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Input_u32_ref(tpl: *mut tuple_Input_u32) -> tuple_Input_u32 {
    tuple_slice_impl_0_tuple_Input_u32_0_1(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Input_Tagged_Smi_ref(tpl: *mut tuple_Input_Tagged_Smi) -> tuple_Input_Tagged_Smi {
    tuple_slice_impl_0_tuple_Input_Tagged_Smi_0_1(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_head_2_tuple_Input_Input_ref(tpl: *mut tuple_Input_Input) -> tuple_Input_Input {
    tuple_slice_impl_0_tuple_Input_Input_0_1(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_6947(tpl: *mut tuple_f97c) -> tuple_f97c {
    tuple_slice_impl_0_e975(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_806d(tpl: *mut tuple_Handle_Name_a4c2) -> tuple_Handle_Name_a4c2 {
    tuple_slice_impl_0_0a7a(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_e841(tpl: *mut tuple_Register_i32_Register) -> tuple_Register_i32_Register {
    tuple_slice_impl_0_40c1(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_0d2d(tpl: *mut tuple_Register_Register_i32) -> tuple_Register_Register_i32 {
    tuple_slice_impl_0_6a03(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_d109(tpl: *mut tuple_Register_Register_Register) -> tuple_Register_Register_Register {
    tuple_slice_impl_0_8003(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_tuple_Input_i32_i32_ref(tpl: *mut tuple_Input_i32_i32) -> tuple_Input_i32_i32 {
    tuple_slice_impl_0_tuple_Input_i32_i32_0_1_2(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_fdc5(
    tpl: *mut tuple_Input_i32_Handle_BytecodeArray,
) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_slice_impl_0_7abf(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_f4e7(tpl: *mut tuple_Input_i32_Input_70b9) -> tuple_Input_i32_Input {
    tuple_slice_impl_0_fadb(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_6425(tpl: *mut tuple_Input_ee41) -> tuple_Input_ee41 {
    tuple_slice_impl_0_8771(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_ef99(tpl: *mut tuple_Input_6124) -> tuple_Input_6124 {
    tuple_slice_impl_0_e646(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_tuple_Input_Input_Register_ref(
    tpl: *mut tuple_Input_Input_Register,
) -> tuple_Input_Input_Register {
    tuple_slice_impl_0_34df(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_fdc1(tpl: *mut tuple_Input_Input_Tagged_Smi) -> tuple_Input_Input_Tagged_Smi {
    tuple_slice_impl_0_2952(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_3_tuple_Input_Input_Input_ref(tpl: *mut tuple_Input_Input_Input) -> tuple_Input_Input_Input {
    tuple_slice_impl_0_tuple_Input_Input_Input_0_1_2(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_798b(tpl: *mut tuple_bbe0) -> tuple_bbe0 {
    tuple_slice_impl_0_6dec(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_4aef(tpl: *mut tuple_4568) -> tuple_4568 {
    tuple_slice_impl_0_038b(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_1385(tpl: *mut tuple_0611) -> tuple_0611 {
    tuple_slice_impl_0_1228(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_6b71(tpl: *mut tuple_Handle_Name_a9a5) -> tuple_Handle_Name_a9a5 {
    tuple_slice_impl_0_05c5(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_aa53(tpl: *mut tuple_411e) -> tuple_411e {
    tuple_slice_impl_0_ba17(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_11ef(tpl: *mut tuple_Register_cabd) -> tuple_Register_cabd {
    tuple_slice_impl_0_985d(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_0ce0(tpl: *mut tuple_Input_6f93) -> tuple_Input_6f93 {
    tuple_slice_impl_0_2b51(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_6236(tpl: *mut tuple_Input_8f1e) -> tuple_Input_8f1e {
    tuple_slice_impl_0_2a5f(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_8161(tpl: *mut tuple_Input_Input_i32_f137) -> tuple_Input_Input_i32_i32 {
    tuple_slice_impl_0_cd01(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_tuple_Input_Input_i32_i32_ref(
    tpl: *mut tuple_Input_Input_i32_i32,
) -> tuple_Input_Input_i32_i32 {
    tuple_slice_impl_0_6088(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_a3aa(tpl: *mut tuple_Input_Input_i32_9b4b) -> tuple_Input_Input_i32_9b4b {
    tuple_slice_impl_0_bd43(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_5b50(tpl: *mut tuple_Input_Input_i32_bfed) -> tuple_Input_Input_i32_bfed {
    tuple_slice_impl_0_1698(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_232b(tpl: *mut tuple_Input_Input_cbec) -> tuple_Input_Input_cbec {
    tuple_slice_impl_0_fb0c(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_4_5008(tpl: *mut tuple_Input_Input_Input_Input) -> tuple_Input_Input_Input_Input {
    tuple_slice_impl_0_acd3(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_head_5_5d35(tpl: *mut tuple_i32_Input_Input_af18) -> tuple_i32_Input_Input_Input_Input {
    tuple_slice_impl_0_cce2(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_head_5_04ae(tpl: *mut tuple_Register_ba97) -> tuple_Register_ba97 {
    tuple_slice_impl_0_afcd(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_head_5_5e09(tpl: *mut tuple_Input_f56c) -> tuple_Input_f56c {
    tuple_slice_impl_0_2bc3(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_head_5_b8db(tpl: *mut tuple_Input_Input_i32_4ed5) -> tuple_Input_Input_i32_91be {
    tuple_slice_impl_0_edc5(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_head_5_5894(tpl: *mut tuple_Input_Input_f31f) -> tuple_Input_Input_f31f {
    tuple_slice_impl_0_211d(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_head_5_f1c9(tpl: *mut tuple_Input_Input_3c3b) -> tuple_Input_Input_3c3b {
    tuple_slice_impl_0_39c6(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_head_5_b22c(tpl: *mut tuple_Input_Input_d82d) -> tuple_Input_Input_5ff3 {
    tuple_slice_impl_0_45a6(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

/// Drop the first N elements from a tuple.
#[inline]
pub unsafe fn tuple_drop_0_dd60(
    tpl: *mut __Cr_tuple_39ed7<transform_view<CallWithSpread_args_no_spread_Lambda>>,
) -> __Cr_tuple_39ed7<transform_view<CallWithSpread_args_no_spread_Lambda>> {
    detail_tuple_slice_impl_T_integer_sequence_usize_0_78_7163b::<transform_view<CallWithSpread_args_no_spread_Lambda>>(
        tpl,
        rt::zeroed!(integer_sequence_usize_0),
    )
}

#[inline]
pub unsafe fn tuple_drop_0_91d6(tpl: *mut tuple_Register_ref_ba4c) -> tuple_Register_i32_Register {
    tuple_slice_impl_0_6ee9(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_0_a8d1(tpl: *mut tuple_Register_ref_a90c) -> tuple_Register_Register_i32 {
    tuple_slice_impl_0_4c12(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_0_87fd(tpl: *mut tuple_Register_ref_551a) -> tuple_Register_Register_Register {
    tuple_slice_impl_0_8848(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_0_203f(tpl: *mut __Cr_tuple_Register_ref_Register_ref_8ec84) -> tuple_Register_Register {
    tuple_slice_impl_0_ef6d(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop<T: Copy>(tpl: *mut __Cr_tuple_39ed7<*mut T>) -> __Cr_tuple_39ed7<T> {
    detail_tuple_slice_impl_T_integer_sequence_usize_0_78_001d5::<T>(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_0_8445(tpl: *mut tuple_Input_ref_f246) -> tuple_Input_ee41 {
    tuple_slice_impl_0_51fc(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_0_192b(tpl: *mut tuple_Input_ref_Tagged_Smi_ref) -> tuple_Input_Tagged_Smi {
    tuple_slice_impl_0_cb35(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_0_330a(tpl: *mut tuple_Input_ref_Input_ref_Register_ref) -> tuple_Input_Input_Register {
    tuple_slice_impl_0_3f5d(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_0_476f(tpl: *mut tuple_Input_ref_Input_ref_Input_ref) -> tuple_Input_Input_Input {
    tuple_slice_impl_0_c218(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_bool_V_Map_ref(tpl: *mut tuple_bool_V_Map) -> __Cr_tuple_39ed7<V<Map>> {
    tuple_slice_impl_1_tuple_bool_V_Map_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_fbf6(tpl: *mut tuple_bool_V_Object_V_Word32_V_Word32) -> tuple_V_Object_V_Word32_V_Word32 {
    tuple_slice_impl_1_e923(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_bool_V_Word64_ref(tpl: *mut tuple_bool_V_Word64) -> tuple_V_Word64 {
    tuple_slice_impl_1_tuple_bool_V_Word64_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_9b39(
    tpl: *mut tuple_d722,
) -> __Cr_tuple_39ed7<transform_view<ConstructWithSpread_args_no_spread_Lambda>> {
    tuple_slice_impl_1_41e4(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_77d1(
    tpl: *mut tuple_7a62,
) -> __Cr_tuple_39ed7<ranges_transform_view_iota_view_i32_i32_Lambda_7d220> {
    tuple_slice_impl_1_eddf(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_0147(tpl: *mut tuple_56a8) -> tuple_f97c {
    tuple_slice_impl_1_b882(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_875a(tpl: *mut tuple_9834) -> tuple_bbe0 {
    tuple_slice_impl_1_5244(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_c8a5(tpl: *mut tuple_09b5) -> tuple_4568 {
    tuple_slice_impl_1_8c1c(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_2308(tpl: *mut tuple_f901) -> tuple_0611 {
    tuple_slice_impl_1_f9c4(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_22f9(tpl: *mut tuple_51a2) -> tuple_411e {
    tuple_slice_impl_1_0ab4(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_40f4(tpl: *mut tuple_9cab) -> __Cr_tuple_39ed7<Register> {
    tuple_slice_impl_1_3e59(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_1512(tpl: *mut tuple_9581) -> tuple_Input_i32_Handle_BytecodeArray {
    tuple_slice_impl_1_d93d(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_de50(tpl: *mut tuple_a753) -> tuple_Input_Input_i32_9b4b {
    tuple_slice_impl_1_5757(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_4d7e(tpl: *mut tuple_1af2) -> tuple_Input_Input_Input_Input {
    tuple_slice_impl_1_245c(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_c030(tpl: *mut tuple_7eb5) -> tuple_Input_Input {
    tuple_slice_impl_1_97b8(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_2fcf(tpl: *mut tuple_3902) -> __Cr_tuple_39ed7<Input> {
    tuple_slice_impl_1_d87b(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_1_8d05(tpl: *mut tuple_Input_ref_7f6f) -> tuple_i32_Input_Input_af18 {
    tuple_slice_impl_1_7f8c(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn tuple_drop_1_76ad(tpl: *mut tuple_Input_ref_cb8b) -> tuple_Handle_Name_a4c2 {
    tuple_slice_impl_1_0555(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_67dd(tpl: *mut tuple_Input_ref_684a) -> tuple_Handle_Name_a9a5 {
    tuple_slice_impl_1_11f2(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_3770(tpl: *mut tuple_Input_ref_c22c) -> tuple_Handle_ScopeInfo_u32 {
    tuple_slice_impl_1_38bf(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_621c(tpl: *mut tuple_Input_ref_2a0c) -> tuple_a240 {
    tuple_slice_impl_1_143f(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_0288(tpl: *mut tuple_Input_ref_57b9) -> tuple_Register_cabd {
    tuple_slice_impl_1_dd81(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_a7a4(tpl: *mut tuple_Input_ref_b43e) -> tuple_Register_ba97 {
    tuple_slice_impl_1_2091(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_5ebb(tpl: *mut tuple_Input_ref_3407) -> tuple_Input_i32_i32 {
    tuple_slice_impl_1_65cb(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_3644(tpl: *mut tuple_Input_ref_a3c0) -> tuple_Input_i32_Input_70b9 {
    tuple_slice_impl_1_bf7d(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_bb58(tpl: *mut tuple_Input_ref_Input_ref_u32_ref) -> tuple_Input_u32 {
    tuple_slice_impl_1_be1e(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_7a8a(tpl: *mut tuple_Input_ref_fc71) -> tuple_Input_6f93 {
    tuple_slice_impl_1_07cb(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_67c3(tpl: *mut tuple_Input_ref_907e) -> tuple_Input_f56c {
    tuple_slice_impl_1_d701(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_4889(tpl: *mut tuple_Input_ref_6539) -> tuple_Input_6124 {
    tuple_slice_impl_1_f4bc(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_981e(tpl: *mut tuple_Input_ref_2fd3) -> tuple_Input_8f1e {
    tuple_slice_impl_1_a768(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_7425(tpl: *mut tuple_Input_ref_3b20) -> tuple_Input_Input_i32_bfed {
    tuple_slice_impl_1_091c(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_c48e(tpl: *mut tuple_Input_ref_a606) -> tuple_Input_Input_i32_f137 {
    tuple_slice_impl_1_6518(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn tuple_drop_1_2124(tpl: *mut tuple_Input_ref_ba12) -> tuple_Input_Input_i32_i32 {
    tuple_slice_impl_1_b496(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_36ee(tpl: *mut tuple_Input_ref_333e) -> tuple_Input_Input_i32_4ed5 {
    tuple_slice_impl_1_40b1(tpl, rt::zeroed!(__Cr_integer_sequence_67d9b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_ce3b(tpl: *mut tuple_Input_ref_a288) -> tuple_Input_Input_f31f {
    tuple_slice_impl_1_a441(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_07bb(tpl: *mut tuple_Input_ref_a7cc) -> tuple_Input_Input_Tagged_Smi {
    tuple_slice_impl_1_11a4(tpl, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_12c6(tpl: *mut tuple_Input_ref_182f) -> tuple_Input_Input_cbec {
    tuple_slice_impl_1_c561(tpl, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_cbc6(tpl: *mut tuple_Input_ref_439f) -> tuple_Input_Input_3c3b {
    tuple_slice_impl_1_4979(tpl, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_4e58(tpl: *mut tuple_Input_ref_12b2) -> tuple_Input_Input_d82d {
    tuple_slice_impl_1_62d1(tpl, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn tuple_drop_1_48c5(tpl: *mut tuple_Input_ref_Input_ref_Input_ref) -> tuple_Input_Input {
    tuple_slice_impl_1_cdce(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_1_tuple_Input_ref_Input_ref_ref(
    tpl: *mut tuple_Input_ref_Input_ref,
) -> __Cr_tuple_39ed7<Input> {
    tuple_slice_impl_1_tuple_Input_ref_Input_ref_0(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_3_16dc(
    tpl: *mut tuple_Input_i32_Input_70b9,
) -> __Cr_tuple_39ed7<transform_view<CallWithSpread_args_no_spread_Lambda>> {
    tuple_slice_impl_3_6661(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_4_cad2(tpl: *mut tuple_Input_Input_i32_f137) -> tuple_7a62 {
    tuple_slice_impl_4_17c5(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_5_4ef2(tpl: *mut tuple_i32_Input_Input_af18) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    tuple_slice_impl_5_3d5b(tpl, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn tuple_drop_5_5436(tpl: *mut tuple_Input_Input_i32_4ed5) -> tuple_d722 {
    tuple_slice_impl_5_f67c(tpl, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn tuple_drop_5_e7fd(tpl: *mut tuple_Input_Input_d82d) -> __Cr_tuple_39ed7<Handle<FeedbackVector>> {
    tuple_slice_impl_5_9f80(tpl, rt::zeroed!(integer_sequence_usize_0))
}

/// Calls `function(v, i)` for each `v` in the tuple, with index `i`. The index
/// `i` is passed as an std::integral_constant<size_t>, rather than a raw size_t,
/// to allow it to be used
#[inline]
pub unsafe fn tuple_for_each_with_index_fd02(
    tpl: *mut tuple_i32_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1129_Input_i32_ed54_Lambda,
) {
    tuple_for_each_with_index_impl_d99e(tpl, function, rt::zeroed!(__Cr_integer_sequence_092f5<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_f97c_ref<const N: i32>(
    tpl: *mut tuple_f97c,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        N,
        Handle<NativeContext>,
        *mut ExternalReference,
        i32,
        Handle<FunctionTemplateInfo>,
    >,
) {
    tuple_for_each_with_index_impl_tuple_f97c_ref::<N>(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_bbe0_ref<const N: i32, T: Copy>(
    tpl: *mut tuple_bbe0,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<HeapObject>,
        Tagged_Smi,
    >,
) {
    tuple_for_each_with_index_impl_tuple_bbe0_ref::<N, T>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index<const N: i32, T: Copy>(
    tpl: *mut tuple_4568,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        N,
        Handle<NativeContext>,
        Handle<FeedbackVector>,
        Tagged_TaggedIndex,
        Handle<ObjectBoilerplateDescription>,
        Tagged_Smi,
    >,
) {
    tuple_for_each_with_index_impl_tuple_4568_ref::<N, T>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_c00c(
    tpl: *mut tuple_0611,
    function: *mut MoveArgumentsForBuiltin_1069_df53_Lambda,
) {
    tuple_for_each_with_index_impl_7de3(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Handle_Name_a4c2_ref<const N: i32>(
    tpl: *mut tuple_Handle_Name_a4c2,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        N,
        Input,
        Handle<Name>,
        Tagged_TaggedIndex,
        Handle<FeedbackVector>,
    >,
) {
    tuple_for_each_with_index_impl_tuple_Handle_Name_a4c2_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_e92a(
    tpl: *mut tuple_Handle_Name_a9a5,
    function: *mut MoveArgumentsForBuiltin_470_Input_80a2_Lambda,
) {
    tuple_for_each_with_index_impl_cfdb(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Handle_ScopeInfo_u32_ref<const N: i32, T: Copy>(
    tpl: *mut tuple_Handle_ScopeInfo_u32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Input, Handle<ScopeInfo>, u32>,
) {
    tuple_for_each_with_index_impl_tuple_Handle_ScopeInfo_u32_ref::<N, T>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_54e6(
    tpl: *mut tuple_a240,
    function: *mut MoveArgumentsForBuiltin_64_Input_bb0c_Lambda,
) {
    tuple_for_each_with_index_impl_7cdb(tpl, function, rt::zeroed!(__Cr_integer_sequence_9525d<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_16fd(
    tpl: *mut tuple_411e,
    function: *mut MoveArgumentsForBuiltin_1128_2bf5_Lambda,
) {
    tuple_for_each_with_index_impl_77e6(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Register_i32_Register_ref<const N: i32, T: Copy>(
    tpl: *mut tuple_Register_i32_Register,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Register, i32, *mut Register>,
) {
    tuple_for_each_with_index_impl_tuple_Register_i32_Register_ref::<N, T>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_2417(
    tpl: *mut tuple_Register_cabd,
    function: *mut MoveArgumentsForBuiltin_437_Input_800b_Lambda,
) {
    tuple_for_each_with_index_impl_7f5e(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_a677(
    tpl: *mut tuple_Register_Register_i32,
    function: *mut MoveArgumentsForBuiltin_1421_8557_Lambda,
) {
    tuple_for_each_with_index_impl_8628(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_ff7b(
    tpl: *mut tuple_Register_ba97,
    function: *mut MoveArgumentsForBuiltin_461_Input_b4fe_Lambda,
) {
    tuple_for_each_with_index_impl_7c3a(tpl, function, rt::zeroed!(__Cr_integer_sequence_092f5<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_34b0(
    tpl: *mut tuple_Register_Register_Register,
    function: *mut MoveArgumentsForBuiltin_82_Register_ref_98fb_Lambda,
) {
    tuple_for_each_with_index_impl_a06e(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Register_Register_ref<const N: i32>(
    tpl: *mut tuple_Register_Register,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<N, *mut Register, *mut Register>,
) {
    tuple_for_each_with_index_impl_tuple_Register_Register_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    );
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_34fa9(
    tpl: *mut __Cr_tuple_39ed7<Register>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<135, *mut Register>,
) {
    detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__65e1a(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_c16ac(
    tpl: *mut __Cr_tuple_39ed7<Register>,
    function: *mut MoveArgumentsForBuiltin_140_dd20_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__634ef(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Register_ref_Lambda_tuple_Register_ref_Lambda_ref_159_e0d80(
    tpl: *mut __Cr_tuple_39ed7<Register>,
    function: *mut MoveArgumentsForBuiltin_1080_e5da_Lambda,
) {
    detail_tuple_for_each_with_index_impl_tuple_Register_Lambda_ref_0_tuple_Register_ref_Lambda_ref_integer_sequence__78b02(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_XMMRegister_ref_Lambda(
    tpl: *mut __Cr_tuple_39ed7<XMMRegister>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<134, *mut XMMRegister>,
) {
    tuple_for_each_with_index_impl_tuple_XMMRegister_Lambda_ref_0(tpl, function, rt::zeroed!(integer_sequence_usize_0));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_i32_i32_ref<const N: i32>(
    tpl: *mut tuple_Input_i32_i32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<N, Input, Input, i32, i32>,
) {
    tuple_for_each_with_index_impl_tuple_Input_i32_i32_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_i32_Handle_BytecodeArray_ref<const N: i32>(
    tpl: *mut tuple_Input_i32_Handle_BytecodeArray,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_73185<
        N,
        Handle<NativeContext>,
        Input,
        i32,
        Handle<BytecodeArray>,
    >,
) {
    tuple_for_each_with_index_impl_tuple_Input_i32_Handle_BytecodeArray_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_b668b<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_i32_Input_ref_Lambda(
    tpl: *mut tuple_Input_i32_Input,
    function: *mut MoveArgumentsForBuiltin_34_Input_Input_530a_Lambda,
) {
    tuple_for_each_with_index_impl_7c68(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_u32_ref<const N: i32>(
    tpl: *mut tuple_Input_u32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Input, Input, *mut u32>,
) {
    tuple_for_each_with_index_impl_tuple_Input_u32_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_7396(
    tpl: *mut tuple_Input_ee41,
    function: *mut MoveArgumentsForBuiltin_74_Input_842f_Lambda,
) {
    tuple_for_each_with_index_impl_cfdd(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_8e88(
    tpl: *mut tuple_Input_6f93,
    function: *mut MoveArgumentsForBuiltin_437_Input_Input_f979_Lambda,
) {
    tuple_for_each_with_index_impl_9dd7(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_f56c_ref<const N: i32>(
    tpl: *mut tuple_Input_f56c,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<N, Input, Handle<Name>, Input>,
) {
    tuple_for_each_with_index_impl_tuple_Input_f56c_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_092f5<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_4fed(
    tpl: *mut tuple_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_917_Input_Tagged_Smi_Lambda,
) {
    tuple_for_each_with_index_impl_3bd8(tpl, function, rt::zeroed!(__Cr_integer_sequence_9525d<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_9fb2(
    tpl: *mut tuple_Input_6124,
    function: *mut MoveArgumentsForBuiltin_734_Input_Input_5af2_Lambda,
) {
    tuple_for_each_with_index_impl_3642(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_5f95(
    tpl: *mut tuple_Input_8f1e,
    function: *mut MoveArgumentsForBuiltin_1131_Input_Input_21bf_Lambda,
) {
    tuple_for_each_with_index_impl_ba4a(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_758d(
    tpl: *mut tuple_Input_Input_i32_i32,
    function: *mut MoveArgumentsForBuiltin_60_Input_Input_db34_Lambda,
) {
    tuple_for_each_with_index_impl_657f(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_Input_i32_i32_ref<const N: i32>(
    tpl: *mut tuple_Input_Input_i32_i32,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<N, Input, Input, Input, i32, i32>,
) {
    tuple_for_each_with_index_impl_tuple_Input_Input_i32_i32_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_Input_i32_9b4b_ref<const N: i32, T: Copy>(
    tpl: *mut tuple_Input_Input_i32_9b4b,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_abe35<
        N,
        Handle<NativeContext>,
        Input,
        Input,
        i32,
        Handle<BytecodeArray>,
    >,
) {
    tuple_for_each_with_index_impl_tuple_Input_Input_i32_9b4b_ref::<N, T>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_0989(
    tpl: *mut tuple_Input_Input_i32_bfed,
    function: *mut MoveArgumentsForBuiltin_731_Input_Input_a353_Lambda,
) {
    tuple_for_each_with_index_impl_856d(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_38c5(
    tpl: *mut tuple_Input_Input_i32_91be,
    function: *mut MoveArgumentsForBuiltin_52_Input_Input_2ef2_Lambda,
) {
    tuple_for_each_with_index_impl_a214(tpl, function, rt::zeroed!(__Cr_integer_sequence_092f5<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_7beb(
    tpl: *mut tuple_Input_Input_f31f,
    function: *mut MoveArgumentsForBuiltin_461_Input_Input_d9ce_Lambda,
) {
    tuple_for_each_with_index_impl_6c4c(tpl, function, rt::zeroed!(__Cr_integer_sequence_092f5<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_eefe(
    tpl: *mut tuple_Input_Input_Register,
    function: *mut MoveArgumentsForBuiltin_74_Input_Input_Register_Lambda,
) {
    tuple_for_each_with_index_impl_9c48(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_1ad9(
    tpl: *mut tuple_Input_Input_Tagged_Smi,
    function: *mut MoveArgumentsForBuiltin_191_Input_Input_Input_Tagged_Smi_Lambda,
) {
    tuple_for_each_with_index_impl_f58d(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_5236(
    tpl: *mut tuple_Input_Input_cbec,
    function: *mut MoveArgumentsForBuiltin_463_Input_Input_881b_Lambda,
) {
    tuple_for_each_with_index_impl_db5f(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_Input_3c3b_ref<const N: i32>(
    tpl: *mut tuple_Input_Input_3c3b,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_1f5a9<N, Input, Input, Input>,
) {
    tuple_for_each_with_index_impl_tuple_Input_Input_3c3b_ref::<N>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_092f5<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_8288(
    tpl: *mut tuple_Input_Input_5ff3,
    function: *mut MoveArgumentsForBuiltin_488_Input_Input_9682_Lambda,
) {
    tuple_for_each_with_index_impl_aa82(tpl, function, rt::zeroed!(__Cr_integer_sequence_092f5<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_aa12(
    tpl: *mut tuple_Input_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1460_8a90_Lambda,
) {
    tuple_for_each_with_index_impl_d236(tpl, function, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_2b94(
    tpl: *mut tuple_Input_Input_Input,
    function: *mut MoveArgumentsForBuiltin_1423_Input_Input_Input_Lambda,
) {
    tuple_for_each_with_index_impl_c748(tpl, function, rt::zeroed!(__Cr_integer_sequence_b668b<usize>));
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_Input_ref<const N: i32, T: Copy>(
    tpl: *mut tuple_Input_Input,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_fe403<N, Handle<NativeContext>, Input, Input>,
) {
    tuple_for_each_with_index_impl_tuple_Input_Input_ref::<N, T>(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    );
}

#[inline]
pub unsafe fn tuple_for_each_with_index_tuple_Input_Input_ref_Lambda(
    tpl: *mut tuple_Input_Input,
    function: *mut MoveArgumentsForBuiltin_37_Input_Input_Input_Lambda,
) {
    tuple_for_each_with_index_impl_tuple_Input_Input_Lambda_ref_0_1(
        tpl,
        function,
        rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
    );
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_ref_159_bcf35<const N: i32, T: Copy, U: Copy>(
    tpl: *mut __Cr_tuple_39ed7<Input>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_4ac2d<N, T, Input>,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_ref_Lambda_ref_integer_sequence_usi_5ea3b::<N, T, U>(
        tpl,
        function,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

#[inline]
pub unsafe fn base_tuple_for_each_with_index_tuple_Input_ref_Lambda_ref_159_da8bb<const N: i32, T: Copy>(
    tpl: *mut __Cr_tuple_39ed7<Input>,
    function: *mut detail_MoveArgumentsForBuiltin_Lambda_739_df6e5<N, Input>,
) {
    detail_tuple_for_each_with_index_impl_tuple_Input_ref_Lambda_ref_integer_sequence_usi_4f311::<N, T>(
        tpl,
        function,
        rt::zeroed!(integer_sequence_usize_0),
    );
}

/// Find SearchT in Ts. SearchT must be present at most once in Ts, and returns
/// sizeof...(Ts) if not found.
pub const base_index_of_type_v_60a18: usize = 1;

pub const base_index_of_type_v_9d5de: usize = 0;

pub const base_index_of_type_v_6f184: usize = 2;

pub const index_of_type_v_e662: usize = 3;
