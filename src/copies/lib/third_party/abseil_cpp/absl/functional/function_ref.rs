// Copyright 2019 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: function_ref.h
// -----------------------------------------------------------------------------
//
// This header file defines the `absl::FunctionRef` type for holding a
// non-owning reference to an object of any invocable type. This function
// reference is typically most useful as a type-erased argument type for
// accepting function types that neither take ownership nor copy the type; using
// the reference type in this case avoids a copy and an allocation. Best
// practices of other non-owning reference-like objects (such as
// `absl::string_view`) apply here.
//
//  An `absl::FunctionRef` is similar in usage to a `std::function` but has the
//  following differences:
//
//  * It doesn't own the underlying object.
//  * It doesn't have a null or empty state.
//  * It never performs deep copies or allocations.
//  * It's much faster and cheaper to construct.
//  * It's trivially copyable and destructable.
//
// Generally, `absl::FunctionRef` should not be used as a return value, data
// member, or to initialize a `std::function`. Such usages will often lead to
// problematic lifetime issues. Once you convert something to an
// `absl::FunctionRef` you cannot make a deep copy later.
//
// This class is suitable for use wherever a "const std::function<>&"
// would be used without making a copy. ForEach functions and other versions of
// the visitor pattern are a good example of when this class should be used.
//
// This class is trivial to copy and should be passed by value.
//
// From third_party/abseil-cpp/absl/functional/function_ref.h

use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::{
    absl_FunctionRef_fn_22b1b, absl_FunctionRef_fn_280ac,
};
use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::VoidPtr;
use crate::src::api::api::Isolate_RetryCustomAllocate_Lambda;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::heap_refs::JSFunctionRef;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
};
use crate::src::copies::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::{
    InvokeObject_00c1_plain, InvokeObject_00cf_plain, InvokeObject_01f9_plain, InvokeObject_0228_plain,
    InvokeObject_026f_plain, InvokeObject_02ae_plain, InvokeObject_0367_plain, InvokeObject_038b_plain,
    InvokeObject_03b5_plain, InvokeObject_04b5_plain, InvokeObject_0588_plain, InvokeObject_0592_plain,
    InvokeObject_05cc_plain, InvokeObject_0600_plain, InvokeObject_06ca_plain, InvokeObject_07df_plain,
    InvokeObject_0902_plain, InvokeObject_098b_plain, InvokeObject_0a44_plain, InvokeObject_0aea_plain,
    InvokeObject_0d1a_plain, InvokeObject_0eb5_plain, InvokeObject_0f06_plain, InvokeObject_0f0e_plain,
    InvokeObject_1069_plain, InvokeObject_11ad_plain, InvokeObject_11d3_plain, InvokeObject_11ea_plain,
    InvokeObject_1375_plain, InvokeObject_13d9_plain, InvokeObject_14c4_plain, InvokeObject_15ad_plain,
    InvokeObject_15e0_plain, InvokeObject_165a_plain, InvokeObject_1753_plain, InvokeObject_17c4_plain,
    InvokeObject_183f_plain, InvokeObject_1953_plain, InvokeObject_195a_plain, InvokeObject_19a1_plain,
    InvokeObject_19cc_plain, InvokeObject_1b77_plain, InvokeObject_1cde_plain, InvokeObject_1db4_plain,
    InvokeObject_1e45_plain, InvokeObject_1e8f_plain, InvokeObject_1f82_plain, InvokeObject_209b_plain,
    InvokeObject_20a6_plain, InvokeObject_2145_plain, InvokeObject_2147_plain, InvokeObject_2166_plain,
    InvokeObject_21af_plain, InvokeObject_2278_plain, InvokeObject_23bc_plain, InvokeObject_23bf_plain,
    InvokeObject_23fb_plain, InvokeObject_2413_plain, InvokeObject_2511_plain, InvokeObject_285e_plain,
    InvokeObject_2a67_plain, InvokeObject_2ac3_plain, InvokeObject_2afb_plain, InvokeObject_2b1e_plain,
    InvokeObject_2bab_plain, InvokeObject_2bd8_plain, InvokeObject_2c7a_plain, InvokeObject_2ccc_plain,
    InvokeObject_2db4_plain, InvokeObject_2fc9_plain, InvokeObject_311a_plain, InvokeObject_313f_plain,
    InvokeObject_31e6_plain, InvokeObject_33d5_plain, InvokeObject_36a0_plain, InvokeObject_384a_plain,
    InvokeObject_3899_plain, InvokeObject_389b_plain, InvokeObject_38c7_plain, InvokeObject_391e_plain,
    InvokeObject_39a7_plain, InvokeObject_3afb_plain, InvokeObject_3b18_plain, InvokeObject_3bcc_plain,
    InvokeObject_3c6a_plain, InvokeObject_3dae_plain, InvokeObject_3de2_plain, InvokeObject_3e83_plain,
    InvokeObject_3f27_plain, InvokeObject_3f38_plain, InvokeObject_401b_plain, InvokeObject_406b_plain,
    InvokeObject_41fd_plain, InvokeObject_4478_plain, InvokeObject_4499_plain, InvokeObject_4709_plain,
    InvokeObject_47a2_plain, InvokeObject_47bf_plain, InvokeObject_47f8_plain, InvokeObject_4815_plain,
    InvokeObject_4823_plain, InvokeObject_4872_plain, InvokeObject_4978_plain, InvokeObject_497b_plain,
    InvokeObject_4a82_plain, InvokeObject_4ae9_plain, InvokeObject_4b8f_plain, InvokeObject_4b96_plain,
    InvokeObject_4bfd_plain, InvokeObject_4c2c_plain, InvokeObject_4e03_plain, InvokeObject_4e39_plain,
    InvokeObject_4e47_plain, InvokeObject_4f29_plain, InvokeObject_5081_plain, InvokeObject_5082_plain,
    InvokeObject_5083_plain, InvokeObject_5333_plain, InvokeObject_550e_plain, InvokeObject_55ae_plain,
    InvokeObject_5640_plain, InvokeObject_5680_plain, InvokeObject_577a_plain, InvokeObject_580e_plain,
    InvokeObject_5881_plain, InvokeObject_59cb_plain, InvokeObject_59d8_plain, InvokeObject_5a6e_plain,
    InvokeObject_5b24_plain, InvokeObject_5f89_plain, InvokeObject_6063_plain, InvokeObject_60d8_plain,
    InvokeObject_61d6_plain, InvokeObject_632c_plain, InvokeObject_63e5_plain, InvokeObject_64a4_plain,
    InvokeObject_6599_plain, InvokeObject_67b9_plain, InvokeObject_686c_plain, InvokeObject_6936_plain,
    InvokeObject_69af_plain, InvokeObject_6b0f_plain, InvokeObject_6b34_plain, InvokeObject_6b6d_plain,
    InvokeObject_6b8d_plain, InvokeObject_6cc9_plain, InvokeObject_6cff_plain, InvokeObject_6d54_plain,
    InvokeObject_6d9a_plain, InvokeObject_6dd7_plain, InvokeObject_6e30_plain, InvokeObject_6fc3_plain,
    InvokeObject_7049_plain, InvokeObject_70a8_plain, InvokeObject_70d6_plain, InvokeObject_7155_plain,
    InvokeObject_7236_plain, InvokeObject_7239_plain, InvokeObject_7329_plain, InvokeObject_7342_plain,
    InvokeObject_7409_plain, InvokeObject_7459_plain, InvokeObject_749c_plain, InvokeObject_74c7_plain,
    InvokeObject_74dd_plain, InvokeObject_7526_plain, InvokeObject_78f8_plain, InvokeObject_790a_plain,
    InvokeObject_79ee_plain, InvokeObject_7a03_plain, InvokeObject_7b2b_plain, InvokeObject_7c9d_plain,
    InvokeObject_7ccf_plain, InvokeObject_7d0e_plain, InvokeObject_7d89_plain, InvokeObject_7e76_plain,
    InvokeObject_7f01_plain, InvokeObject_7fdc_plain, InvokeObject_8016_plain, InvokeObject_804c_plain,
    InvokeObject_8060_plain, InvokeObject_809e_plain, InvokeObject_80d2_plain, InvokeObject_815d_plain,
    InvokeObject_8191_plain, InvokeObject_819a_plain, InvokeObject_81e5_plain, InvokeObject_8254_plain,
    InvokeObject_8278_plain, InvokeObject_82e0_plain, InvokeObject_83e7_plain, InvokeObject_8560_plain,
    InvokeObject_857c_plain, InvokeObject_85e6_plain, InvokeObject_868a_plain, InvokeObject_8756_plain,
    InvokeObject_8814_plain, InvokeObject_8836_plain, InvokeObject_897d_plain, InvokeObject_89e4_plain,
    InvokeObject_8a23_plain, InvokeObject_8a7d_plain, InvokeObject_8c46_plain, InvokeObject_8d93_plain,
    InvokeObject_8e05_plain, InvokeObject_8ed2_plain, InvokeObject_8ee3_plain, InvokeObject_8f11_plain,
    InvokeObject_8f47_plain, InvokeObject_8f49_plain, InvokeObject_8fdc_plain, InvokeObject_90f0_plain,
    InvokeObject_92b5_plain, InvokeObject_9378_plain, InvokeObject_948b_plain, InvokeObject_94f7_plain,
    InvokeObject_950c_plain, InvokeObject_9573_plain, InvokeObject_95a2_plain, InvokeObject_961b_plain,
    InvokeObject_9672_plain, InvokeObject_96c7_plain, InvokeObject_97d7_plain, InvokeObject_980a_plain,
    InvokeObject_9858_plain, InvokeObject_98a2_plain, InvokeObject_98fc_plain, InvokeObject_9951_plain,
    InvokeObject_9953_plain, InvokeObject_9959_plain, InvokeObject_9981_plain, InvokeObject_9b26_plain,
    InvokeObject_9bc4_plain, InvokeObject_9cbc_plain, InvokeObject_9d39_plain, InvokeObject_9e91_plain,
    InvokeObject_9eb1_plain, InvokeObject_9eb4_plain, InvokeObject_9eb7_plain, InvokeObject_9f16_plain,
    InvokeObject_9fff_plain, InvokeObject_Lambda_ref_1bfc_plain, InvokeObject_Lambda_ref_1d60_plain,
    InvokeObject_Lambda_ref_262f_plain, InvokeObject_Lambda_ref_26b8_plain, InvokeObject_Lambda_ref_2c6e_plain,
    InvokeObject_Lambda_ref_4e66_plain, InvokeObject_Lambda_ref_50f6_plain, InvokeObject_Lambda_ref_53ab_plain,
    InvokeObject_Lambda_ref_54c6_plain, InvokeObject_Lambda_ref_5a2e_plain, InvokeObject_Lambda_ref_5edf_plain,
    InvokeObject_Lambda_ref_6680_plain, InvokeObject_Lambda_ref_6ca2_plain, InvokeObject_Lambda_ref_9c30_plain,
    InvokeObject_Lambda_ref_9c54_plain, InvokeObject_Lambda_ref_a19d_plain, InvokeObject_Lambda_ref_ab7c_plain,
    InvokeObject_Lambda_ref_ac0e_plain, InvokeObject_Lambda_ref_b05c_plain, InvokeObject_Lambda_ref_ba80_plain,
    InvokeObject_Lambda_ref_bd8c_plain, InvokeObject_Lambda_ref_bool_ValueNode_ptr_plain,
    InvokeObject_Lambda_ref_cbcf_plain, InvokeObject_Lambda_ref_d223_plain, InvokeObject_Lambda_ref_e675_plain,
    InvokeObject_Lambda_ref_f5f4_plain, InvokeObject_Lambda_ref_f8ad_plain, InvokeObject_Lambda_ref_fac6_plain,
    InvokeObject_Lambda_ref_fe2c_plain, InvokeObject_Lambda_ref_void_6806_plain,
    InvokeObject_Lambda_ref_void_753f_plain, InvokeObject_Lambda_ref_void_8f00_plain, InvokeObject_a004_plain,
    InvokeObject_a071_plain, InvokeObject_a0a8_plain, InvokeObject_a0d3_plain, InvokeObject_a0e4_plain,
    InvokeObject_a12e_plain, InvokeObject_a1d9_plain, InvokeObject_a212_plain, InvokeObject_a220_plain,
    InvokeObject_a24c_plain, InvokeObject_a2ee_plain, InvokeObject_a2fa_plain, InvokeObject_a393_plain,
    InvokeObject_a493_plain, InvokeObject_a531_plain, InvokeObject_a5d3_plain, InvokeObject_a65b_plain,
    InvokeObject_a714_plain, InvokeObject_a73e_plain, InvokeObject_a74f_plain, InvokeObject_a7db_plain,
    InvokeObject_a960_plain, InvokeObject_aab7_plain, InvokeObject_ab3d_plain, InvokeObject_ad0b_plain,
    InvokeObject_aee7_plain, InvokeObject_af51_plain, InvokeObject_b017_plain, InvokeObject_b20d_plain,
    InvokeObject_b2de_plain, InvokeObject_b2f2_plain, InvokeObject_b2fa_plain, InvokeObject_b307_plain,
    InvokeObject_b3d2_plain, InvokeObject_b41f_plain, InvokeObject_b471_plain, InvokeObject_b5a4_plain,
    InvokeObject_b632_plain, InvokeObject_b795_plain, InvokeObject_b799_plain, InvokeObject_b86f_plain,
    InvokeObject_b931_plain, InvokeObject_b9fb_plain, InvokeObject_bb58_plain, InvokeObject_bbbb_plain,
    InvokeObject_bbd5_plain, InvokeObject_bbd7_plain, InvokeObject_bd8e_plain, InvokeObject_bdb8_plain,
    InvokeObject_bf7e_plain, InvokeObject_bfd8_plain, InvokeObject_c029_plain, InvokeObject_c0af_plain,
    InvokeObject_c115_plain, InvokeObject_c133_plain, InvokeObject_c1e7_plain, InvokeObject_c2e0_plain,
    InvokeObject_c2e1_plain, InvokeObject_c335_plain, InvokeObject_c451_plain, InvokeObject_c459_plain,
    InvokeObject_c48b_plain, InvokeObject_c61e_plain, InvokeObject_c63d_plain, InvokeObject_c6f8_plain,
    InvokeObject_c76d_plain, InvokeObject_c993_plain, InvokeObject_ca1a_plain, InvokeObject_ca7d_plain,
    InvokeObject_ca7e_plain, InvokeObject_cabd_plain, InvokeObject_cafc_plain, InvokeObject_cb9d_plain,
    InvokeObject_cba2_plain, InvokeObject_cba6_plain, InvokeObject_cbff_plain, InvokeObject_cc9e_plain,
    InvokeObject_cd63_plain, InvokeObject_cd86_plain, InvokeObject_cdb2_plain, InvokeObject_ce77_plain,
    InvokeObject_ce83_plain, InvokeObject_ceb5_plain, InvokeObject_cff6_plain, InvokeObject_d0bb_plain,
    InvokeObject_d109_plain, InvokeObject_d144_plain, InvokeObject_d1a2_plain, InvokeObject_d1bb_plain,
    InvokeObject_d215_plain, InvokeObject_d252_plain, InvokeObject_d2b0_plain, InvokeObject_d32b_plain,
    InvokeObject_d4c9_plain, InvokeObject_d504_plain, InvokeObject_d50d_plain, InvokeObject_d51e_plain,
    InvokeObject_d5e3_plain, InvokeObject_d5fc_plain, InvokeObject_d6ed_plain, InvokeObject_d842_plain,
    InvokeObject_d851_plain, InvokeObject_d8b3_plain, InvokeObject_d95d_plain, InvokeObject_dbc3_plain,
    InvokeObject_dbf9_plain, InvokeObject_dc13_plain, InvokeObject_dd04_plain, InvokeObject_dd7b_plain,
    InvokeObject_dda4_plain, InvokeObject_ddeb_plain, InvokeObject_de66_plain, InvokeObject_dee3_plain,
    InvokeObject_deef_plain, InvokeObject_df5d_plain, InvokeObject_dfd6_plain, InvokeObject_e063_plain,
    InvokeObject_e1c0_plain, InvokeObject_e252_plain, InvokeObject_e36a_plain, InvokeObject_e470_plain,
    InvokeObject_e563_plain, InvokeObject_e76a_plain, InvokeObject_e7ed_plain, InvokeObject_e846_plain,
    InvokeObject_e871_plain, InvokeObject_e9a9_plain, InvokeObject_ea68_plain, InvokeObject_ea6a_plain,
    InvokeObject_ea90_plain, InvokeObject_eaa7_plain, InvokeObject_ead5_plain, InvokeObject_eb38_plain,
    InvokeObject_eb5b_plain, InvokeObject_ebed_plain, InvokeObject_eca0_plain, InvokeObject_eccd_plain,
    InvokeObject_edb8_plain, InvokeObject_edc6_plain, InvokeObject_edca_plain, InvokeObject_edeb_plain,
    InvokeObject_eeb0_plain, InvokeObject_ef40_plain, InvokeObject_eff6_plain, InvokeObject_f074_plain,
    InvokeObject_f169_plain, InvokeObject_f1f8_plain, InvokeObject_f297_plain, InvokeObject_f2ae_plain,
    InvokeObject_f3ca_plain, InvokeObject_f48e_plain, InvokeObject_f4f2_plain, InvokeObject_f5c3_plain,
    InvokeObject_f5cc_plain, InvokeObject_f5e2_plain, InvokeObject_f6fc_plain, InvokeObject_f887_plain,
    InvokeObject_f8bb_plain, InvokeObject_f8c1_plain, InvokeObject_f938_plain, InvokeObject_fa39_plain,
    InvokeObject_fb03_plain, InvokeObject_fb55_plain, InvokeObject_fb81_plain, InvokeObject_fcec_plain,
    InvokeObject_fd2d_plain, InvokeObject_fdce_plain, InvokeObject_fdf2_plain, InvokeObject_fe57_plain,
    InvokeObject_fea2_plain, InvokeObject_fed9_plain, InvokeObject_ff27_plain, InvokeObject_ff84_plain,
    InvokeObject_ff99_plain, functional_internal_InvokeObject_250d_plain_VoidPtr_usize_73_0d095,
    functional_internal_InvokeObject_250d_plain_VoidPtr_usize_73_6966f,
    functional_internal_InvokeObject_2bd7_plain_VoidPtr_usize_73_4b4a1,
    functional_internal_InvokeObject_2bd7_plain_VoidPtr_usize_73_d244c,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_0a212,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_44f4e,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_a2890,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_01ed1,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0251b,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0460e,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_060dc,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_06103,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0666e,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_07998,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0866f,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0920c,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0d1ea,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0dccf,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1293c,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_12dfe,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_16030,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_16c1c,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1afbe,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1c607,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1f7a4,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_22aa8,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_23950,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_278ce,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_27da9,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_28d08,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_29415,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_29f7d,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_2ab90,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_2cd3b,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_30cc3,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_33b16,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_370c5,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_37df4,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_3b63a,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4102a,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_43d98,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4b336,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4ba63,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4ebbd,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_51495,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_51f9b,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_546b2,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5a8e8,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5b429,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5c2e7,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5eb58,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_62909,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_65619,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_659c7,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_66738,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6aa05,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6c16d,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6f0f0,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6fb0a,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_70671,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_719fc,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_73bd4,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7595e,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_794f3,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7b480,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7ba7e,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7d015,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7d706,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_813de,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8150b,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_89ee9,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8eae1,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8f73f,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_93ac5,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_95aca,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_99eee,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a1e00,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a2d50,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a4fca,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a4ffb,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a814b,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_aea96,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_aead2,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b32b1,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b32e7,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b7bdb,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b8a23,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bc233,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bd1c3,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bd574,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c0f66,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c1139,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c1552,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c72af,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c9f39,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ca1d2,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ca525,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ccb93,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ccf54,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_cec99,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_cf511,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_d4f8b,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_d7ca9,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_dabea,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_df391,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_e371e,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_e5082,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ea39b,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_eadd5,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_eb08f,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ebf51,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ec72d,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ee165,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ee45d,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f01be,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f1d50,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f53b7,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f737f,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f9948,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_fc24a,
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_fe1d9,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_0e7c2,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_1373b,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_335b8,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_36ece,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_5be26,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_73d0b,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_9276f,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_99921,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_ab04a,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_ec14b,
    functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_f8cd2,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_0b7ff,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_31bc2,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_4d4d0,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_4e4ae,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_6c223,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_89aff,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_ac808,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_b4e35,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_b9e9f,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_d5451,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_eaa99,
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_f9782,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_8aa7, HashKey_96a3, HashKey_Hash_023b, HashKey_Hash_0358, HashKey_Hash_05a1, HashKey_Hash_085d,
    HashKey_Hash_08b6, HashKey_Hash_09ae, HashKey_Hash_0ba6, HashKey_Hash_0e9a, HashKey_Hash_0ef8, HashKey_Hash_0f0e,
    HashKey_Hash_0f34, HashKey_Hash_1082, HashKey_Hash_10c6, HashKey_Hash_11e3, HashKey_Hash_1367, HashKey_Hash_1443,
    HashKey_Hash_15de, HashKey_Hash_1650, HashKey_Hash_1817, HashKey_Hash_1a35, HashKey_Hash_1abf, HashKey_Hash_1bc7,
    HashKey_Hash_1d54, HashKey_Hash_1f32, HashKey_Hash_1f99, HashKey_Hash_225d, HashKey_Hash_2283, HashKey_Hash_240e,
    HashKey_Hash_2910, HashKey_Hash_2a64, HashKey_Hash_2a7e, HashKey_Hash_2c09, HashKey_Hash_2cb1, HashKey_Hash_2db9,
    HashKey_Hash_30c5, HashKey_Hash_30d6, HashKey_Hash_30d9, HashKey_Hash_30fa, HashKey_Hash_31ea, HashKey_Hash_3269,
    HashKey_Hash_3710, HashKey_Hash_3c15, HashKey_Hash_3d57, HashKey_Hash_3e90, HashKey_Hash_413b, HashKey_Hash_43ad,
    HashKey_Hash_455f, HashKey_Hash_457d, HashKey_Hash_4743, HashKey_Hash_4871, HashKey_Hash_496f, HashKey_Hash_4a8f,
    HashKey_Hash_4afa, HashKey_Hash_4d49, HashKey_Hash_4d9e, HashKey_Hash_54dd, HashKey_Hash_5519, HashKey_Hash_5624,
    HashKey_Hash_5678, HashKey_Hash_5746, HashKey_Hash_5763, HashKey_Hash_5784, HashKey_Hash_58f8, HashKey_Hash_5958,
    HashKey_Hash_5b5a, HashKey_Hash_5cd2, HashKey_Hash_5db1, HashKey_Hash_6315, HashKey_Hash_6345, HashKey_Hash_659b,
    HashKey_Hash_65c4, HashKey_Hash_680a, HashKey_Hash_6a1f, HashKey_Hash_6a3e, HashKey_Hash_6a83, HashKey_Hash_6b5d,
    HashKey_Hash_6dd0, HashKey_Hash_6f2c, HashKey_Hash_6f70, HashKey_Hash_702c, HashKey_Hash_7145, HashKey_Hash_73c4,
    HashKey_Hash_743b, HashKey_Hash_74d4, HashKey_Hash_75d3, HashKey_Hash_75e8, HashKey_Hash_75ee, HashKey_Hash_760f,
    HashKey_Hash_77aa, HashKey_Hash_77ee, HashKey_Hash_789b, HashKey_Hash_79b9, HashKey_Hash_7a0e, HashKey_Hash_7e5d,
    HashKey_Hash_8271, HashKey_Hash_8377, HashKey_Hash_8440, HashKey_Hash_84d8, HashKey_Hash_876d, HashKey_Hash_88ad,
    HashKey_Hash_89f8, HashKey_Hash_8a1e, HashKey_Hash_8a9a, HashKey_Hash_8bee, HashKey_Hash_8ea2, HashKey_Hash_8f0e,
    HashKey_Hash_8f1e, HashKey_Hash_8f59, HashKey_Hash_901d, HashKey_Hash_9160, HashKey_Hash_9445, HashKey_Hash_986c,
    HashKey_Hash_9909, HashKey_Hash_9963, HashKey_Hash_9987, HashKey_Hash_9ab0, HashKey_Hash_9b15, HashKey_Hash_9f32,
    HashKey_Hash_Abort_ptr_1_0, HashKey_Hash_AllocationBlock_ptr_1_0, HashKey_Hash_ArgumentsElements_ptr_1_0,
    HashKey_Hash_ArgumentsLength_ptr_1_0, HashKey_Hash_AssertInt32_ptr_1_0, HashKey_Hash_AssertPeeled_ptr_1_0,
    HashKey_Hash_AssertRangeFloat64_ptr_1_0, HashKey_Hash_AssertRangeInt32_ptr_1_0, HashKey_Hash_AssumeMap_ptr_1_0,
    HashKey_Hash_AssumeType_ptr_1_0, HashKey_Hash_BasicBlock_ptr_1_0, HashKey_Hash_BigIntCompare_ptr_1_0,
    HashKey_Hash_BigIntNegate_ptr_1_0, HashKey_Hash_BlockIndex_BlockIndex_1_0, HashKey_Hash_Block_ptr_1_0,
    HashKey_Hash_BranchIfJSReceiver_ptr_1_0, HashKey_Hash_BranchIfSmi_ptr_1_0, HashKey_Hash_CallBuiltin_ptr_1_0,
    HashKey_Hash_CallForwardVarargs_ptr_1_0, HashKey_Hash_CallKnownBuiltin_ptr_1_0,
    HashKey_Hash_CallKnownJSFunction_ptr_1_0, HashKey_Hash_CallRuntime_ptr_1_0, HashKey_Hash_CallSelf_ptr_1_0,
    HashKey_Hash_CallWithArrayLike_ptr_1_0, HashKey_Hash_CallWithSpread_ptr_1_0, HashKey_Hash_Call_ptr_1_0,
    HashKey_Hash_CheckDynamicValue_ptr_1_0, HashKey_Hash_CheckFloat64IsSmi_ptr_1_0,
    HashKey_Hash_CheckHeapObject_ptr_1_0, HashKey_Hash_CheckHomomorphicMap_ptr_1_0,
    HashKey_Hash_CheckInstanceType_ptr_1_0, HashKey_Hash_CheckInt32Condition_ptr_1_0,
    HashKey_Hash_CheckInt32IsSmi_ptr_1_0, HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0, HashKey_Hash_CheckMaglevType_ptr_1_0,
    HashKey_Hash_CheckMaps_ptr_1_0, HashKey_Hash_CheckNotHole_ptr_1_0, HashKey_Hash_CheckNotUndefined_ptr_1_0,
    HashKey_Hash_CheckNumber_ptr_1_0, HashKey_Hash_CheckSmi_ptr_1_0, HashKey_Hash_CheckString_ptr_1_0,
    HashKey_Hash_CheckSymbol_ptr_1_0, HashKey_Hash_CheckUint32IsSmi_ptr_1_0, HashKey_Hash_CheckValue_ptr_1_0,
    HashKey_Hash_CheckedSmiDecrement_ptr_1_0, HashKey_Hash_CheckedSmiIncrement_ptr_1_0,
    HashKey_Hash_CheckedSmiTagInt32_ptr_1_0, HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0,
    HashKey_Hash_CheckedSmiTagUint32_ptr_1_0, HashKey_Hash_CheckedSmiUntag_ptr_1_0,
    HashKey_Hash_CheckpointedJump_ptr_1_0, HashKey_Hash_ConsStringMap_ptr_1_0, HashKey_Hash_ConstantGapMove_ptr_1_0,
    HashKey_Hash_ConstructWithSpread_ptr_1_0, HashKey_Hash_Construct_ptr_1_0, HashKey_Hash_ConvertReceiver_ptr_1_0,
    HashKey_Hash_CreateArrayLiteral_ptr_1_0, HashKey_Hash_CreateClosure_ptr_1_0,
    HashKey_Hash_CreateObjectLiteral_ptr_1_0, HashKey_Hash_CreateRegExpLiteral_ptr_1_0, HashKey_Hash_DeadValue_ptr_1_0,
    HashKey_Hash_Dead_ptr_1_0, HashKey_Hash_DebugBreak_ptr_1_0, HashKey_Hash_DeleteProperty_ptr_1_0,
    HashKey_Hash_DeoptFrame_ptr_1_0, HashKey_Hash_Deopt_ptr_1_0, HashKey_Hash_FastCreateClosure_ptr_1_0,
    HashKey_Hash_Float64Abs_ptr_1_0, HashKey_Hash_Float64Add_ptr_1_0, HashKey_Hash_Float64Compare_ptr_1_0,
    HashKey_Hash_Float64Constant_ptr_1_0, HashKey_Hash_Float64Divide_ptr_1_0, HashKey_Hash_Float64Exponentiate_ptr_1_0,
    HashKey_Hash_Float64Ieee754Unary_ptr_1_0, HashKey_Hash_Float64Max_ptr_1_0, HashKey_Hash_Float64Min_ptr_1_0,
    HashKey_Hash_Float64Modulus_ptr_1_0, HashKey_Hash_Float64Multiply_ptr_1_0, HashKey_Hash_Float64Negate_ptr_1_0,
    HashKey_Hash_Float64Round_ptr_1_0, HashKey_Hash_Float64SameValue_ptr_1_0, HashKey_Hash_Float64Sqrt_ptr_1_0,
    HashKey_Hash_Float64Subtract_ptr_1_0, HashKey_Hash_Float64ToBoolean_ptr_1_0, HashKey_Hash_Float64ToString_ptr_1_0,
    HashKey_Hash_Float64ToTagged_ptr_1_0, HashKey_Hash_ForInNext_ptr_1_0, HashKey_Hash_ForInPrepare_ptr_1_0,
    HashKey_Hash_FulfillPromise_ptr_1_0, HashKey_Hash_GapMove_ptr_1_0, HashKey_Hash_GeneratorStore_ptr_1_0,
    HashKey_Hash_GenericAdd_ptr_1_0, HashKey_Hash_GenericBitwiseAnd_ptr_1_0, HashKey_Hash_GenericBitwiseNot_ptr_1_0,
    HashKey_Hash_GenericBitwiseOr_ptr_1_0, HashKey_Hash_GenericBitwiseXor_ptr_1_0,
    HashKey_Hash_GenericDecrement_ptr_1_0, HashKey_Hash_GenericDivide_ptr_1_0, HashKey_Hash_GenericEqual_ptr_1_0,
    HashKey_Hash_GenericExponentiate_ptr_1_0, HashKey_Hash_GenericGreaterThan_ptr_1_0,
    HashKey_Hash_GenericIncrement_ptr_1_0, HashKey_Hash_GenericLessThan_ptr_1_0, HashKey_Hash_GenericModulus_ptr_1_0,
    HashKey_Hash_GenericMultiply_ptr_1_0, HashKey_Hash_GenericNegate_ptr_1_0, HashKey_Hash_GenericShiftLeft_ptr_1_0,
    HashKey_Hash_GenericShiftRight_ptr_1_0, HashKey_Hash_GenericStrictEqual_ptr_1_0,
    HashKey_Hash_GenericSubtract_ptr_1_0, HashKey_Hash_GetIterator_ptr_1_0, HashKey_Hash_GetKeyedGeneric_ptr_1_0,
    HashKey_Hash_GetTemplateObject_ptr_1_0, HashKey_Hash_HasInPrototypeChain_ptr_1_0,
    HashKey_Hash_HeapConstant_ptr_1_0, HashKey_Hash_Identity_ptr_1_0, HashKey_Hash_InitialValue_ptr_1_0,
    HashKey_Hash_InlinedAllocation_ptr_1_0, HashKey_Hash_Int32Add_ptr_1_0, HashKey_Hash_Int32BitwiseAnd_ptr_1_0,
    HashKey_Hash_Int32BitwiseNot_ptr_1_0, HashKey_Hash_Int32BitwiseOr_ptr_1_0, HashKey_Hash_Int32BitwiseXor_ptr_1_0,
    HashKey_Hash_Int32Compare_ptr_1_0, HashKey_Hash_Int32Constant_ptr_1_0, HashKey_Hash_Int32Decrement_ptr_1_0,
    HashKey_Hash_Int32Divide_ptr_1_0, HashKey_Hash_Int32Increment_ptr_1_0, HashKey_Hash_Int32Multiply_ptr_1_0,
    HashKey_Hash_Int32ShiftLeft_ptr_1_0, HashKey_Hash_Int32ShiftRight_ptr_1_0, HashKey_Hash_Int32Subtract_ptr_1_0,
    HashKey_Hash_Int32ToBoolean_ptr_1_0, HashKey_Hash_Int32ToNumber_ptr_1_0, HashKey_Hash_Int32ToString_ptr_1_0,
    HashKey_Hash_Int32ToUint8Clamped_ptr_1_0, HashKey_Hash_IntPtrConstant_ptr_1_0,
    HashKey_Hash_IntPtrToBoolean_ptr_1_0, HashKey_Hash_IntPtrToNumber_ptr_1_0, HashKey_Hash_Isolate_ptr_1_0,
    HashKey_Hash_JumpLoop_ptr_1_0, HashKey_Hash_Jump_ptr_1_0, HashKey_Hash_LoadContextSlot_ptr_1_0,
    HashKey_Hash_LoadDictionaryField_ptr_1_0, HashKey_Hash_LoadEnumCacheLength_ptr_1_0,
    HashKey_Hash_LoadFloat64_ptr_1_0, HashKey_Hash_LoadGlobal_ptr_1_0, HashKey_Hash_LoadInt32_ptr_1_0,
    HashKey_Hash_LoadNamedGeneric_ptr_1_0, HashKey_Hash_LogicalNot_ptr_1_0, HashKey_Hash_MapPrototypeGet_ptr_1_0,
    HashKey_Hash_MigrateMapIfNeeded_ptr_1_0, HashKey_Hash_NewConsString_ptr_1_0, HashKey_Hash_NormalPage_ptr_1_0,
    HashKey_Hash_NumberToString_ptr_1_0, HashKey_Hash_ObjectField_ObjectField_1_0, HashKey_Hash_ObjectIsArray_ptr_1_0,
    HashKey_Hash_OpIndex_OpIndex_1_0, HashKey_Hash_ProcessWasmArgument_ptr_1_0, HashKey_Hash_RegisterInput_ptr_1_0,
    HashKey_Hash_RestLength_ptr_1_0, HashKey_Hash_Retain_ptr_1_0, HashKey_Hash_Return_ptr_1_0,
    HashKey_Hash_ReturnedValue_ptr_1_0, HashKey_Hash_RootConstant_ptr_1_0, HashKey_Hash_SetKeyedGeneric_ptr_1_0,
    HashKey_Hash_SetNamedGeneric_ptr_1_0, HashKey_Hash_SetPendingMessage_ptr_1_0, HashKey_Hash_SetPrototypeHas_ptr_1_0,
    HashKey_Hash_SmiConstant_ptr_1_0, HashKey_Hash_SmiToString_ptr_1_0, HashKey_Hash_StoreFloat64_ptr_1_0,
    HashKey_Hash_StoreGlobal_ptr_1_0, HashKey_Hash_StoreInt32_ptr_1_0, HashKey_Hash_StoreMap_ptr_1_0,
    HashKey_Hash_StoreSmiContextCell_ptr_1_0, HashKey_Hash_StringAt_ptr_1_0, HashKey_Hash_StringConcat_ptr_1_0,
    HashKey_Hash_StringEqual_ptr_1_0, HashKey_Hash_StringIndexOf_ptr_1_0, HashKey_Hash_StringLength_ptr_1_0,
    HashKey_Hash_StringSlice_ptr_1_0, HashKey_Hash_StringSubstring_ptr_1_0, HashKey_Hash_Switch_ptr_1_0,
    HashKey_Hash_TaggedEqual_ptr_1_0, HashKey_Hash_TaggedIndexConstant_ptr_1_0, HashKey_Hash_TaggedNotEqual_ptr_1_0,
    HashKey_Hash_TestInstanceOf_ptr_1_0, HashKey_Hash_TestTypeOf_ptr_1_0, HashKey_Hash_TestUndetectable_ptr_1_0,
    HashKey_Hash_ThrowIfNotCallable_ptr_1_0, HashKey_Hash_Throw_ptr_1_0, HashKey_Hash_ToBooleanLogicalNot_ptr_1_0,
    HashKey_Hash_ToBoolean_ptr_1_0, HashKey_Hash_ToName_ptr_1_0, HashKey_Hash_ToNumberOrNumeric_ptr_1_0,
    HashKey_Hash_ToObject_ptr_1_0, HashKey_Hash_ToString_ptr_1_0, HashKey_Hash_Trap_ptr_1_0,
    HashKey_Hash_TrustedConstant_ptr_1_0, HashKey_Hash_Uint32Constant_ptr_1_0, HashKey_Hash_Uint32ToNumber_ptr_1_0,
    HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0, HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0,
    HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0, HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0,
    HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0, HashKey_Hash_UnsafeSmiUntag_ptr_1_0,
    HashKey_Hash_UnwrapStringWrapper_ptr_1_0, HashKey_Hash_UpdateJSArrayLength_ptr_1_0,
    HashKey_Hash_V_None__V_None__1_0, HashKey_Hash_V_String__V_String__1_0, HashKey_Hash_ValueNode_ptr_1_0,
    HashKey_Hash_WeakMapPrototypeGet_ptr_1_0, HashKey_Hash_a21e, HashKey_Hash_a3fd, HashKey_Hash_a507,
    HashKey_Hash_a900, HashKey_Hash_a94a, HashKey_Hash_a9dc, HashKey_Hash_ab4e, HashKey_Hash_ae49, HashKey_Hash_b218,
    HashKey_Hash_b365, HashKey_Hash_b3e4, HashKey_Hash_b739, HashKey_Hash_bfcc, HashKey_Hash_c041, HashKey_Hash_c3d4,
    HashKey_Hash_c614, HashKey_Hash_c6c4, HashKey_Hash_c6f9, HashKey_Hash_c7bb, HashKey_Hash_c8af, HashKey_Hash_cbeb,
    HashKey_Hash_cd65, HashKey_Hash_cde9, HashKey_Hash_cf4b, HashKey_Hash_const_AllocateOp_ptr_1_0,
    HashKey_Hash_const_AstRawString_ptr_1_0, HashKey_Hash_const_BasicBlock_ptr_1_0,
    HashKey_Hash_const_Instruction_ptr_1_0, HashKey_Hash_const_NodeBase_ptr_1_0, HashKey_Hash_const_PackNode_ptr_1_0,
    HashKey_Hash_d36a, HashKey_Hash_d3cf, HashKey_Hash_d3ea, HashKey_Hash_d6f9, HashKey_Hash_d7d3, HashKey_Hash_db35,
    HashKey_Hash_dd00, HashKey_Hash_dd82, HashKey_Hash_df4c, HashKey_Hash_e132, HashKey_Hash_e137, HashKey_Hash_e1b1,
    HashKey_Hash_e2a5, HashKey_Hash_e4ff, HashKey_Hash_e533, HashKey_Hash_e8bf, HashKey_Hash_e9e4, HashKey_Hash_ea4a,
    HashKey_Hash_eade, HashKey_Hash_eafa, HashKey_Hash_ecd3, HashKey_Hash_ed95, HashKey_Hash_ef4b, HashKey_Hash_ef65,
    HashKey_Hash_f08b, HashKey_Hash_f44b, HashKey_Hash_f4e9, HashKey_Hash_f6d3, HashKey_Hash_f7a3, HashKey_Hash_f7d6,
    HashKey_Hash_fa41, HashKey_Hash_fb54, HashKey_Hash_ff0f, HashKey_Hash_ff29, HashKey_Hash_i32_i32_1_0,
    HashKey_Hash_u32_u32_1_0, HashKey_Hash_usize_usize_1_0, HashKey_Hasher_93d2,
    HashKey_Hasher_Tagged_ExternalString_0_8, HashKey_Hasher_Tagged_HeapObject_0_8, HashKey_Hasher_Tagged_JSObject_0_8,
    HashKey_Hasher_Tagged_String__0_8, HashKey_Hasher_c28c, HashKey_StringHash_string_view_1_0, HashKey_d413,
    HashKey_d41a, HashKey_e0ec, container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6,
    container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be,
    container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4,
    container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f, container_internal_HashKey_Hash_Phi_ptr_1_0_63fad,
    container_internal_HashKey_Hash_Phi_ptr_1_0_700d5, container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328,
    container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda;
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocator_OutOfLineAllocateImpl_Lambda_184, ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
};
use crate::src::heap::factory_base::{
    FactoryBase_Factory_NewJSDispatchHandle_Lambda, FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda,
};
use crate::src::heap::heap::{Heap_AllocateExternalBackingStore_Lambda, Heap_CollectGarbageWithRetry_Lambda};
use crate::src::heap::heap_allocator::HeapAllocator_AllocateRawSlowPath_Lambda;
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115, MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135, MaglevGraphBuilder_Lambda_1172,
    MaglevGraphBuilder_Lambda_1182, MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950, MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844, MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908, MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929, MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920, MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929, MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595, MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611, MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631, MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169, MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176, MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
    MaglevGraphBuilder_VisitSetKeyedProperty_Lambda, MaglevGraphBuilder_VisitSetPrivateField_Lambda,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
};
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer_VisitCall_Lambda_1724;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda;
use crate::src::maglev::maglev_reducer::{
    BranchResult, MaglevReducer_MaglevGraphBuilder_BranchBuilder,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535,
    MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope, MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908, ReduceResult,
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb,
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23,
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c,
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7,
    maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9,
    maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
};
use crate::src::objects::backing_store::{
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
};
use crate::src::regexp::x64::regexp_macro_assembler_x64::{
    RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756, RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
};
use crate::src::wasm::stacks::{
    GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda, GetBufferSizeAndAlignmentFor_ValueType_Lambda,
    StackMemory_IterateWasmFXRoots_Lambda,
};
use crate::src::wasm::turboshaft_graph_interface::{
    TurboshaftGraphBuildingInterface_ContBind_Lambda, TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
    TurboshaftGraphBuildingInterface_Resume_Lambda, TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
    TurboshaftGraphBuildingInterface_Suspend_Lambda_4544, TurboshaftGraphBuildingInterface_Switch_Lambda,
    TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
};
use crate::src::wasm::wasm_code_manager::WasmCodeManager_NewNativeModule_Lambda;

// FunctionRef
//
// An `absl::FunctionRef` is a lightweight wrapper to any invocable object with
// a compatible signature. Generally, an `absl::FunctionRef` should only be used
// as an argument type and should be preferred as an argument over a const
// reference to a `std::function`. `absl::FunctionRef` itself does not allocate,
// although the wrapped invocable may.
//
// Example:
//
//   // The following function takes a function callback by const reference
//   bool Visitor(const std::function<void(my_proto&,
//                                         absl::string_view)>& callback);
//
//   // Assuming that the function is not stored or otherwise copied, it can be
//   // replaced by an `absl::FunctionRef`:
//   bool Visitor(absl::FunctionRef<void(my_proto&, absl::string_view)>
//                  callback);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_17741 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_b6fa5 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, *mut ValueNode) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_c4602 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder) -> BranchResult>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_b749b {
    pub ptr_: VoidPtr,
    pub invoker_: Option<
        unsafe fn(
            *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
            usize,
            usize,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
        ),
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_ef926 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<
        unsafe fn(
            *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
            usize,
            usize,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
        ),
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_279b1 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize) -> ReduceResult>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_eae47 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, i32) -> ReduceResult>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_97513 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, *mut ValueNode) -> ReduceResult>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_c8a8f {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_ebb7a {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, u32)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_4df43 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, usize, i32)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct absl_FunctionRef_fn_3f958 {
    pub ptr_: VoidPtr,
    pub invoker_: Option<unsafe fn(usize, u8, u8)>,
}

impl absl_FunctionRef_fn_17741 {
    // Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_fd4fc(
        p1: in_place_t,
        f: *const Isolate_RetryCustomAllocate_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_ec14b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d0bf3(
        p1: in_place_t,
        f: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_184,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_0e7c2),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_2cd8a(
        p1: in_place_t,
        f: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_1373b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_76e42(
        p1: in_place_t,
        f: *const FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_9276f),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5b772(
        p1: in_place_t,
        f: *const FactoryBase_Factory_NewJSDispatchHandle_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_f8cd2),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_03ab2(
        p1: in_place_t,
        f: *const HeapAllocator_AllocateRawSlowPath_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_36ece),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4ccfe(
        p1: in_place_t,
        f: *const Heap_CollectGarbageWithRetry_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_73d0b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_928ee(
        p1: in_place_t,
        f: *const Heap_AllocateExternalBackingStore_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_99921),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4333a(
        p1: in_place_t,
        f: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_ab04a),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ec4d6(
        p1: in_place_t,
        f: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_5be26),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_33b00(
        p1: in_place_t,
        f: *const WasmCodeManager_NewNativeModule_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_335b8),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_b6fa5 {
    #[inline]
    pub unsafe fn new_Lambda_ref(
        p1: in_place_t,
        f: *const MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    ) -> Self {
        let mut this =
            Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_bool_ValueNode_ptr_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_280ac {
    #[inline]
    pub unsafe fn new_8a7e(p1: in_place_t, f: *mut HashKey_Hash_8f1e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b41f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_012a(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d252_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cb64(p1: in_place_t, f: *mut HashKey_Hash_const_AstRawString_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e36a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4564(p1: in_place_t, f: *mut HashKey_Hash_const_Instruction_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_edb8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_035a(p1: in_place_t, f: *mut HashKey_Hash_const_AllocateOp_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dd04_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e77a(p1: in_place_t, f: *mut HashKey_Hash_const_PackNode_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ff84_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_30fd(p1: in_place_t, f: *mut HashKey_Hash_const_BasicBlock_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4bfd_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0925(p1: in_place_t, f: *mut HashKey_Hash_const_NodeBase_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c335_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6560(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1b77_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Isolate_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Isolate_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7409_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_NormalPage_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_NormalPage_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_03b5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Block_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Block_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_60d8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_BasicBlock_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_BasicBlock_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0902_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_DeoptFrame_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_DeoptFrame_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_47a2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5544(p1: in_place_t, f: *mut HashKey_Hash_InlinedAllocation_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_23bc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f315(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d851_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Abort_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Abort_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0228_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_792d(p1: in_place_t, f: *mut HashKey_Hash_30d6) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d2b0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_02b1(p1: in_place_t, f: *mut HashKey_Hash_AllocationBlock_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_497b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_bef0(p1: in_place_t, f: *mut HashKey_Hash_ArgumentsElements_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d1a2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_74e0(p1: in_place_t, f: *mut HashKey_Hash_ArgumentsLength_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1753_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_AssertInt32_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_AssertInt32_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bd8e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6ba8(p1: in_place_t, f: *mut HashKey_Hash_AssertPeeled_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_550e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b99e(p1: in_place_t, f: *mut HashKey_Hash_AssertRangeFloat64_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_eff6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c4df(p1: in_place_t, f: *mut HashKey_Hash_AssertRangeInt32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a714_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_AssumeMap_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_AssumeMap_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d144_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_AssumeType_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_AssumeType_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1db4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5ed3(p1: in_place_t, f: *mut HashKey_Hash_e1b1) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8016_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_12d0(p1: in_place_t, f: *mut HashKey_Hash_BigIntCompare_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_11ad_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f731(p1: in_place_t, f: *mut HashKey_Hash_BigIntNegate_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dbc3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_860f(p1: in_place_t, f: *mut HashKey_Hash_0f34) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4a82_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4f01(p1: in_place_t, f: *mut HashKey_Hash_89f8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_05cc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3468(p1: in_place_t, f: *mut HashKey_Hash_cde9) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_82e0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_137b(p1: in_place_t, f: *mut HashKey_Hash_225d) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8a7d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_55bf(p1: in_place_t, f: *mut HashKey_Hash_2a7e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1cde_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_46fa(p1: in_place_t, f: *mut HashKey_Hash_30d9) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7a03_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b044(p1: in_place_t, f: *mut HashKey_Hash_4743) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e470_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6889(p1: in_place_t, f: *mut HashKey_Hash_2db9) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5640_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d4b7(p1: in_place_t, f: *mut HashKey_Hash_9987) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9573_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ba8f(p1: in_place_t, f: *mut HashKey_Hash_BranchIfJSReceiver_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6936_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5c8d(p1: in_place_t, f: *mut HashKey_Hash_9160) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_857c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_97c3(p1: in_place_t, f: *mut HashKey_Hash_6a1f) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3899_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_BranchIfSmi_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_BranchIfSmi_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2bd8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7b6f(p1: in_place_t, f: *mut HashKey_Hash_5763) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a1d9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1bfe(p1: in_place_t, f: *mut HashKey_Hash_eafa) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_23fb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_647a(p1: in_place_t, f: *mut HashKey_Hash_6315) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_21af_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_02a1(p1: in_place_t, f: *mut HashKey_Hash_5784) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2413_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3bfb(p1: in_place_t, f: *mut HashKey_Hash_4d49) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a0a8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9bb3(p1: in_place_t, f: *mut HashKey_Hash_54dd) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_790a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7913(p1: in_place_t, f: *mut HashKey_Hash_6a83) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_02ae_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Call_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Call_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bb58_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CallBuiltin_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_CallBuiltin_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9378_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_18a0(p1: in_place_t, f: *mut HashKey_Hash_CallForwardVarargs_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_eb38_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c739(p1: in_place_t, f: *mut HashKey_Hash_5db1) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8d93_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2df2(p1: in_place_t, f: *mut HashKey_Hash_CallKnownBuiltin_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8278_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c891(p1: in_place_t, f: *mut HashKey_Hash_CallKnownJSFunction_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dee3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CallRuntime_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_CallRuntime_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1e45_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CallSelf_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_CallSelf_ptr_1_0) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_250d_plain_VoidPtr_usize_73_6966f),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2ace(p1: in_place_t, f: *mut HashKey_Hash_CallWithArrayLike_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_74dd_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b146(p1: in_place_t, f: *mut HashKey_Hash_CallWithSpread_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3c6a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_417b(p1: in_place_t, f: *mut HashKey_Hash_a3fd) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3afb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8135(p1: in_place_t, f: *mut HashKey_Hash_cd65) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ddeb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ce7c(p1: in_place_t, f: *mut HashKey_Hash_702c) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_11ea_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_bc81(p1: in_place_t, f: *mut HashKey_Hash_74d4) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_94f7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_73db(p1: in_place_t, f: *mut HashKey_Hash_fb54) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fcec_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6950(p1: in_place_t, f: *mut HashKey_Hash_0f0e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e871_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_47f8(p1: in_place_t, f: *mut HashKey_Hash_659b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_41fd_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_bb4b(p1: in_place_t, f: *mut HashKey_Hash_8f0e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_df5d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_bf48(p1: in_place_t, f: *mut HashKey_Hash_8a9a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6d9a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_49bb(p1: in_place_t, f: *mut HashKey_Hash_3c15) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a12e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5cd9(p1: in_place_t, f: *mut HashKey_Hash_CheckDynamicValue_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c76d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c132(p1: in_place_t, f: *mut HashKey_Hash_CheckFloat64IsSmi_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7f01_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_96f1(p1: in_place_t, f: *mut HashKey_Hash_a21e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_401b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3e29(p1: in_place_t, f: *mut HashKey_Hash_CheckHeapObject_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1953_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3a7e(p1: in_place_t, f: *mut HashKey_Hash_1443) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_af51_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b3f8(p1: in_place_t, f: *mut HashKey_Hash_73c4) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c2e0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6e6e(p1: in_place_t, f: *mut HashKey_Hash_CheckHomomorphicMap_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9b26_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_42c3(p1: in_place_t, f: *mut HashKey_Hash_CheckInstanceType_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e252_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_03b9(p1: in_place_t, f: *mut HashKey_Hash_CheckInt32Condition_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5b24_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_50e3(p1: in_place_t, f: *mut HashKey_Hash_CheckInt32IsSmi_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f6fc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c6e8(p1: in_place_t, f: *mut HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_20a6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6a58(p1: in_place_t, f: *mut HashKey_Hash_08b6) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b799_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_61c6(p1: in_place_t, f: *mut HashKey_Hash_3269) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0aea_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b493(p1: in_place_t, f: *mut HashKey_Hash_CheckMaglevType_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4f29_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CheckMaps_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_CheckMaps_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1e8f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_811c(p1: in_place_t, f: *mut HashKey_Hash_e2a5) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6d54_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7c59(p1: in_place_t, f: *mut HashKey_Hash_ef4b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8c46_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1fcc(p1: in_place_t, f: *mut HashKey_Hash_f08b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_868a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_dbc1(p1: in_place_t, f: *mut HashKey_Hash_CheckNotHole_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cbff_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a7f6(p1: in_place_t, f: *mut HashKey_Hash_CheckNotUndefined_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b632_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CheckNumber_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_CheckNumber_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7239_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CheckSmi_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_CheckSmi_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_aee7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CheckString_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_CheckString_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8560_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_eb21(p1: in_place_t, f: *mut HashKey_Hash_986c) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b5a4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b07e(p1: in_place_t, f: *mut HashKey_Hash_023b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_165a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CheckSymbol_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_CheckSymbol_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2166_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7d85(p1: in_place_t, f: *mut HashKey_Hash_c8af) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6b0f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ab44(p1: in_place_t, f: *mut HashKey_Hash_6345) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cabd_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a1f0(p1: in_place_t, f: *mut HashKey_Hash_CheckUint32IsSmi_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7fdc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_CheckValue_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_CheckValue_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4478_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cc8a(p1: in_place_t, f: *mut HashKey_Hash_4871) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d95d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_819a(p1: in_place_t, f: *mut HashKey_Hash_1d54) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0f06_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8655(p1: in_place_t, f: *mut HashKey_Hash_5678) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9953_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7674(p1: in_place_t, f: *mut HashKey_Hash_e132) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a5d3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b9af(p1: in_place_t, f: *mut HashKey_Hash_d3cf) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c993_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0df4(p1: in_place_t, f: *mut HashKey_Hash_085d) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3b18_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_605e(p1: in_place_t, f: *mut HashKey_Hash_dd82) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9959_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_db75(p1: in_place_t, f: *mut HashKey_Hash_9909) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0eb5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ba1d(p1: in_place_t, f: *mut HashKey_Hash_d36a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dd7b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fba1(p1: in_place_t, f: *mut HashKey_Hash_4a8f) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_098b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cec4(p1: in_place_t, f: *mut HashKey_Hash_cbeb) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7526_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c2d3(p1: in_place_t, f: *mut HashKey_Hash_ea4a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c63d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cbca(p1: in_place_t, f: *mut HashKey_Hash_1a35) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a493_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4297(p1: in_place_t, f: *mut HashKey_Hash_30fa) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a0e4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_60c0(p1: in_place_t, f: *mut HashKey_Hash_b739) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_eccd_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a06c(p1: in_place_t, f: *mut HashKey_Hash_5624) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_59cb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9340(p1: in_place_t, f: *mut HashKey_Hash_0ba6) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ea90_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d869(p1: in_place_t, f: *mut HashKey_Hash_ed95) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ca7d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6198(p1: in_place_t, f: *mut HashKey_Hash_a900) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8ee3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fe1e(p1: in_place_t, f: *mut HashKey_Hash_CheckedSmiDecrement_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fb03_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_283f(p1: in_place_t, f: *mut HashKey_Hash_CheckedSmiIncrement_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fea2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_40e6(p1: in_place_t, f: *mut HashKey_Hash_2cb1) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_14c4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_dc4f(p1: in_place_t, f: *mut HashKey_Hash_fa41) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_31e6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_93be(p1: in_place_t, f: *mut HashKey_Hash_1f99) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_eaa7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b4cd(p1: in_place_t, f: *mut HashKey_Hash_CheckedSmiTagInt32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b017_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5cc0(p1: in_place_t, f: *mut HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6e30_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0b09(p1: in_place_t, f: *mut HashKey_Hash_CheckedSmiTagUint32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_69af_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6235(p1: in_place_t, f: *mut HashKey_Hash_CheckedSmiUntag_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f8bb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4fbd(p1: in_place_t, f: *mut HashKey_Hash_5519) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_749c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_eb4e(p1: in_place_t, f: *mut HashKey_Hash_CheckpointedJump_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_815d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5d61(p1: in_place_t, f: *mut HashKey_Hash_ConsStringMap_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dbf9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4d32(p1: in_place_t, f: *mut HashKey_Hash_ConstantGapMove_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2147_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Construct_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Construct_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2afb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e9b6(p1: in_place_t, f: *mut HashKey_Hash_760f) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_eb5b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_51b0(p1: in_place_t, f: *mut HashKey_Hash_ConstructWithSpread_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_81e5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f3f1(p1: in_place_t, f: *mut HashKey_Hash_eade) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d109_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a561(p1: in_place_t, f: *mut HashKey_Hash_ConvertReceiver_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c2e1_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0492(p1: in_place_t, f: *mut HashKey_Hash_CreateArrayLiteral_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c48b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_80de(p1: in_place_t, f: *mut HashKey_Hash_CreateClosure_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0d1a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5ae3(p1: in_place_t, f: *mut HashKey_Hash_457d) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4872_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9f40(p1: in_place_t, f: *mut HashKey_Hash_2910) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cba6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_16c4(p1: in_place_t, f: *mut HashKey_Hash_CreateObjectLiteral_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cb9d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7bf2(p1: in_place_t, f: *mut HashKey_Hash_CreateRegExpLiteral_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cafc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6a7a(p1: in_place_t, f: *mut HashKey_Hash_c614) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_92b5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_be73(p1: in_place_t, f: *mut HashKey_Hash_ecd3) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_89e4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Dead_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Dead_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7049_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_DeadValue_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_DeadValue_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f2ae_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_DebugBreak_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_DebugBreak_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_eeb0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_db81(p1: in_place_t, f: *mut HashKey_Hash_8ea2) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3f27_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3963(p1: in_place_t, f: *mut HashKey_Hash_5b5a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0592_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_522e(p1: in_place_t, f: *mut HashKey_Hash_DeleteProperty_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5a6e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Deopt_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Deopt_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6fc3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_38c2(p1: in_place_t, f: *mut HashKey_Hash_b365) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8191_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1f0f(p1: in_place_t, f: *mut HashKey_Hash_c7bb) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b9fb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_66be(p1: in_place_t, f: *mut HashKey_Hash_FastCreateClosure_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bbd7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Float64Abs_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Float64Abs_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6dd7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Float64Add_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Float64Add_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8f49_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4796(p1: in_place_t, f: *mut HashKey_Hash_Float64Compare_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_edeb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3c53(p1: in_place_t, f: *mut HashKey_Hash_Float64Constant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_70a8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_34aa(p1: in_place_t, f: *mut HashKey_Hash_3e90) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8254_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b435(p1: in_place_t, f: *mut HashKey_Hash_Float64Divide_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_95a2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9b87(p1: in_place_t, f: *mut HashKey_Hash_Float64Exponentiate_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d50d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e725(p1: in_place_t, f: *mut HashKey_Hash_2c09) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b931_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c264(p1: in_place_t, f: *mut HashKey_Hash_Float64Ieee754Unary_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d842_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Float64Max_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Float64Max_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_00c1_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Float64Min_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Float64Min_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_55ae_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3e26(p1: in_place_t, f: *mut HashKey_Hash_Float64Modulus_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4499_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9d01(p1: in_place_t, f: *mut HashKey_Hash_Float64Multiply_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f074_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_096f(p1: in_place_t, f: *mut HashKey_Hash_Float64Negate_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bdb8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fbbd(p1: in_place_t, f: *mut HashKey_Hash_Float64Round_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fb55_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f6fd(p1: in_place_t, f: *mut HashKey_Hash_5cd2) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_13d9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1c43(p1: in_place_t, f: *mut HashKey_Hash_Float64SameValue_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9981_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_eee0(p1: in_place_t, f: *mut HashKey_Hash_4d9e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a212_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Float64Sqrt_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_Float64Sqrt_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2ccc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fb76(p1: in_place_t, f: *mut HashKey_Hash_Float64Subtract_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fb81_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3a26(p1: in_place_t, f: *mut HashKey_Hash_Float64ToBoolean_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d32b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b2c4(p1: in_place_t, f: *mut HashKey_Hash_ae49) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d0bb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fa2e(p1: in_place_t, f: *mut HashKey_Hash_Float64ToString_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a24c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e09b(p1: in_place_t, f: *mut HashKey_Hash_Float64ToTagged_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3bcc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ce37(p1: in_place_t, f: *mut HashKey_Hash_240e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fdf2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_ForInNext_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_ForInNext_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e9a9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ac8f(p1: in_place_t, f: *mut HashKey_Hash_ForInPrepare_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7236_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d345(p1: in_place_t, f: *mut HashKey_Hash_FulfillPromise_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_edc6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0735(p1: in_place_t, f: *mut HashKey_Hash_df4c) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4823_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_GapMove_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_GapMove_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_79ee_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_62f1(p1: in_place_t, f: *mut HashKey_Hash_15de) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f1f8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f1f7(p1: in_place_t, f: *mut HashKey_Hash_GeneratorStore_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9858_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_GenericAdd_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_GenericAdd_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6599_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_bca5(p1: in_place_t, f: *mut HashKey_Hash_GenericBitwiseAnd_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_961b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f8ed(p1: in_place_t, f: *mut HashKey_Hash_GenericBitwiseNot_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c6f8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cf4d(p1: in_place_t, f: *mut HashKey_Hash_GenericBitwiseOr_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9eb1_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b12f(p1: in_place_t, f: *mut HashKey_Hash_GenericBitwiseXor_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7e76_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f1c1(p1: in_place_t, f: *mut HashKey_Hash_GenericDecrement_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5f89_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_21e1(p1: in_place_t, f: *mut HashKey_Hash_GenericDivide_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_63e5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_783c(p1: in_place_t, f: *mut HashKey_Hash_GenericEqual_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d8b3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_25f0(p1: in_place_t, f: *mut HashKey_Hash_GenericExponentiate_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_61d6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_44e5(p1: in_place_t, f: *mut HashKey_Hash_GenericGreaterThan_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_47f8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6d3b(p1: in_place_t, f: *mut HashKey_Hash_6dd0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_195a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a7b6(p1: in_place_t, f: *mut HashKey_Hash_GenericIncrement_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0a44_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e5ce(p1: in_place_t, f: *mut HashKey_Hash_GenericLessThan_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_de66_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_afb7(p1: in_place_t, f: *mut HashKey_Hash_680a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a220_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1d1f(p1: in_place_t, f: *mut HashKey_Hash_GenericModulus_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_98a2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_aa5d(p1: in_place_t, f: *mut HashKey_Hash_GenericMultiply_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_183f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_59b3(p1: in_place_t, f: *mut HashKey_Hash_GenericNegate_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ef40_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7be6(p1: in_place_t, f: *mut HashKey_Hash_GenericShiftLeft_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e563_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8470(p1: in_place_t, f: *mut HashKey_Hash_GenericShiftRight_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fd2d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a043(p1: in_place_t, f: *mut HashKey_Hash_6f70) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1069_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c33a(p1: in_place_t, f: *mut HashKey_Hash_GenericStrictEqual_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d51e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c94d(p1: in_place_t, f: *mut HashKey_Hash_GenericSubtract_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d1bb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9c78(p1: in_place_t, f: *mut HashKey_Hash_2a64) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2fc9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_GetIterator_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_GetIterator_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_deef_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8ebd(p1: in_place_t, f: *mut HashKey_Hash_GetKeyedGeneric_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_819a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_77c5(p1: in_place_t, f: *mut HashKey_Hash_ff0f) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9e91_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9b39(p1: in_place_t, f: *mut HashKey_Hash_GetTemplateObject_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6b34_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cefa(p1: in_place_t, f: *mut HashKey_Hash_9f32) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_389b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7a8b(p1: in_place_t, f: *mut HashKey_Hash_HasInPrototypeChain_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ebed_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d190(p1: in_place_t, f: *mut HashKey_Hash_HeapConstant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a2ee_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_51aa(p1: in_place_t, f: *mut HashKey_Hash_8bee) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_026f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e189(p1: in_place_t, f: *mut HashKey_Hash_31ea) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c459_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_da03(p1: in_place_t, f: *mut HashKey_Hash_e9e4) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0600_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Identity_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Identity_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_23bf_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_11bb(p1: in_place_t, f: *mut HashKey_Hash_InitialValue_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_038b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a054(p1: in_place_t, f: *mut HashKey_Hash_8271) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_39a7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Int32Add_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Int32Add_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f8c1_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_939e(p1: in_place_t, f: *mut HashKey_Hash_c6f9) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_384a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6865(p1: in_place_t, f: *mut HashKey_Hash_Int32BitwiseAnd_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8a23_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_995a(p1: in_place_t, f: *mut HashKey_Hash_Int32BitwiseNot_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b3d2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7a92(p1: in_place_t, f: *mut HashKey_Hash_Int32BitwiseOr_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9bc4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c26a(p1: in_place_t, f: *mut HashKey_Hash_Int32BitwiseXor_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bbd5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_84f6(p1: in_place_t, f: *mut HashKey_Hash_Int32Compare_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2db4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_08df(p1: in_place_t, f: *mut HashKey_Hash_Int32Constant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_97d7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8d0d(p1: in_place_t, f: *mut HashKey_Hash_b3e4) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6cc9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d7d3(p1: in_place_t, f: *mut HashKey_Hash_Int32Decrement_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5082_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fdfb(p1: in_place_t, f: *mut HashKey_Hash_84d8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_313f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Int32Divide_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_Int32Divide_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9672_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f458(p1: in_place_t, f: *mut HashKey_Hash_0358) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a65b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1c96(p1: in_place_t, f: *mut HashKey_Hash_Int32Increment_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8fdc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f583(p1: in_place_t, f: *mut HashKey_Hash_dd00) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3f38_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a58c(p1: in_place_t, f: *mut HashKey_Hash_77aa) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8f11_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4268(p1: in_place_t, f: *mut HashKey_Hash_Int32Multiply_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fed9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b330(p1: in_place_t, f: *mut HashKey_Hash_1abf) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f3ca_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f199(p1: in_place_t, f: *mut HashKey_Hash_f7a3) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e063_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_62f9(p1: in_place_t, f: *mut HashKey_Hash_1f32) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e7ed_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5e8b(p1: in_place_t, f: *mut HashKey_Hash_Int32ShiftLeft_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_17c4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3312(p1: in_place_t, f: *mut HashKey_Hash_Int32ShiftRight_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b2fa_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_78ed(p1: in_place_t, f: *mut HashKey_Hash_5958) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_07df_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0b3d(p1: in_place_t, f: *mut HashKey_Hash_Int32Subtract_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7c9d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_aeba(p1: in_place_t, f: *mut HashKey_Hash_7145) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b471_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ffc4(p1: in_place_t, f: *mut HashKey_Hash_Int32ToBoolean_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4e47_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ab24(p1: in_place_t, f: *mut HashKey_Hash_Int32ToNumber_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_06ca_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0c4b(p1: in_place_t, f: *mut HashKey_Hash_Int32ToString_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cdb2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f637(p1: in_place_t, f: *mut HashKey_Hash_Int32ToUint8Clamped_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6063_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cd14(p1: in_place_t, f: *mut HashKey_Hash_IntPtrConstant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c451_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9f5b(p1: in_place_t, f: *mut HashKey_Hash_IntPtrToBoolean_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5680_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3684(p1: in_place_t, f: *mut HashKey_Hash_IntPtrToNumber_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2bab_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Jump_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Jump_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d215_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_JumpLoop_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_JumpLoop_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8836_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6757(p1: in_place_t, f: *mut HashKey_Hash_LoadContextSlot_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_580e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c16f(p1: in_place_t, f: *mut HashKey_Hash_3d57) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4e03_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a1df(p1: in_place_t, f: *mut HashKey_Hash_743b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9f16_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_5006(p1: in_place_t, f: *mut HashKey_Hash_75ee) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7d89_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d71d(p1: in_place_t, f: *mut HashKey_Hash_LoadDictionaryField_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3dae_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2e43(p1: in_place_t, f: *mut HashKey_Hash_9963) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_19a1_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b1c5(p1: in_place_t, f: *mut HashKey_Hash_2283) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fa39_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_06b9(p1: in_place_t, f: *mut HashKey_Hash_5746) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0367_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7dd4(p1: in_place_t, f: *mut HashKey_Hash_LoadEnumCacheLength_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2a67_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6efb(p1: in_place_t, f: *mut HashKey_Hash_0e9a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d504_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3468_HashKey_Hash_cf4b_ref(p1: in_place_t, f: *mut HashKey_Hash_cf4b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_aab7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_LoadFloat64_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_LoadFloat64_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0588_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_LoadGlobal_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_LoadGlobal_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b307_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2df7(p1: in_place_t, f: *mut HashKey_Hash_d3ea) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ceb5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_LoadInt32_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_LoadInt32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_59d8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8391(p1: in_place_t, f: *mut HashKey_Hash_58f8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_209b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fd8b(p1: in_place_t, f: *mut HashKey_Hash_496f) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_78f8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7699(p1: in_place_t, f: *mut HashKey_Hash_LoadNamedGeneric_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4b8f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9ce2(p1: in_place_t, f: *mut HashKey_Hash_05a1) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b20d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ce0f(p1: in_place_t, f: *mut HashKey_Hash_f6d3) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d5e3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_be68(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f4f2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_39f0(p1: in_place_t, f: *mut HashKey_Hash_ff29) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7329_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e5c9(p1: in_place_t, f: *mut HashKey_Hash_f44b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c0af_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6de9(p1: in_place_t, f: *mut HashKey_Hash_09ae) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a73e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2831(p1: in_place_t, f: *mut HashKey_Hash_75d3) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_809e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_770c(p1: in_place_t, f: *mut HashKey_Hash_9b15) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4c2c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_LogicalNot_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_LogicalNot_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6b6d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_85fd(p1: in_place_t, f: *mut HashKey_Hash_7e5d) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_980a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_ebd2(p1: in_place_t, f: *mut HashKey_Hash_MapPrototypeGet_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4b96_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fd79(p1: in_place_t, f: *mut HashKey_Hash_d7d3) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5333_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1456(p1: in_place_t, f: *mut HashKey_Hash_8f59) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ab3d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0243(p1: in_place_t, f: *mut HashKey_Hash_MigrateMapIfNeeded_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_83e7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9a62(p1: in_place_t, f: *mut HashKey_Hash_NewConsString_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_311a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_aea6(p1: in_place_t, f: *mut HashKey_Hash_NumberToString_ptr_1_0) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_250d_plain_VoidPtr_usize_73_0d095),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a352(p1: in_place_t, f: *mut HashKey_Hash_ObjectIsArray_ptr_1_0) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_2bd7_plain_VoidPtr_usize_73_4b4a1),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9804(p1: in_place_t, f: *mut HashKey_Hash_ProcessWasmArgument_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9eb4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_80e9(p1: in_place_t, f: *mut HashKey_Hash_876d) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7b2b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6df0(p1: in_place_t, f: *mut HashKey_Hash_75e8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a7db_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6522(p1: in_place_t, f: *mut HashKey_Hash_RegisterInput_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5081_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_RestLength_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_RestLength_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4815_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Retain_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Retain_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9d39_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Return_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Return_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_948b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_bfcd(p1: in_place_t, f: *mut HashKey_Hash_ReturnedValue_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4978_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_cc4d(p1: in_place_t, f: *mut HashKey_Hash_RootConstant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7459_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0dea(p1: in_place_t, f: *mut HashKey_Hash_65c4) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6cff_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_21f3(p1: in_place_t, f: *mut HashKey_Hash_SetKeyedGeneric_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fdce_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fd48(p1: in_place_t, f: *mut HashKey_Hash_SetNamedGeneric_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_85e6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0d1f(p1: in_place_t, f: *mut HashKey_Hash_SetPendingMessage_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9951_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_de24(p1: in_place_t, f: *mut HashKey_Hash_SetPrototypeHas_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_897d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_SmiConstant_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_SmiConstant_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f48e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_SmiToString_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_SmiToString_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_391e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9491(p1: in_place_t, f: *mut HashKey_Hash_a9dc) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4ae9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f044(p1: in_place_t, f: *mut HashKey_Hash_11e3) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_2bd7_plain_VoidPtr_usize_73_d244c),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a99c(p1: in_place_t, f: *mut HashKey_Hash_f7d6) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8814_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1639(p1: in_place_t, f: *mut HashKey_Hash_b218) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8060_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7eff(p1: in_place_t, f: *mut HashKey_Hash_77ee) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_fe57_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6938(p1: in_place_t, f: *mut HashKey_Hash_ab4e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2ac3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0ab5(p1: in_place_t, f: *mut HashKey_Hash_789b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3de2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_dd8b(p1: in_place_t, f: *mut HashKey_Hash_9445) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ce83_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_41db(p1: in_place_t, f: *mut HashKey_Hash_6a3e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ead5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_39d8(p1: in_place_t, f: *mut HashKey_Hash_StoreFloat64_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ff99_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e418(p1: in_place_t, f: *mut HashKey_Hash_c6c4) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_11d3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_StoreGlobal_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_StoreGlobal_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5083_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9bab(p1: in_place_t, f: *mut HashKey_Hash_9ab0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_edca_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_StoreInt32_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_StoreInt32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b86f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a429(p1: in_place_t, f: *mut HashKey_Hash_a94a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a0d3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9d71(p1: in_place_t, f: *mut HashKey_Hash_8440) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2b1e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_390a(p1: in_place_t, f: *mut HashKey_Hash_1bc7) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2145_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6a5f(p1: in_place_t, f: *mut HashKey_Hash_1367) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_5881_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_StoreMap_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_StoreMap_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_3e83_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_dabe(p1: in_place_t, f: *mut HashKey_Hash_StoreSmiContextCell_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_406b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_69d2(p1: in_place_t, f: *mut HashKey_Hash_1817) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c61e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_73e5(p1: in_place_t, f: *mut HashKey_Hash_88ad) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e846_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f972(p1: in_place_t, f: *mut HashKey_Hash_e4ff) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a071_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_StringAt_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_StringAt_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a393_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_fb24(p1: in_place_t, f: *mut HashKey_Hash_StringConcat_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7d0e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_StringEqual_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_StringEqual_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f5c3_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6319(p1: in_place_t, f: *mut HashKey_Hash_StringIndexOf_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_67b9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d0b9(p1: in_place_t, f: *mut HashKey_Hash_StringLength_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f169_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_eef1(p1: in_place_t, f: *mut HashKey_Hash_a507) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_eca0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_StringSlice_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_StringSlice_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c029_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d150(p1: in_place_t, f: *mut HashKey_Hash_StringSubstring_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bf7e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Switch_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Switch_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_90f0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3183(p1: in_place_t, f: *mut HashKey_Hash_901d) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8f47_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_TaggedEqual_ptr_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_TaggedEqual_ptr_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_64a4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_67c9(p1: in_place_t, f: *mut HashKey_Hash_TaggedIndexConstant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f5cc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_facb(p1: in_place_t, f: *mut HashKey_Hash_TaggedNotEqual_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_33d5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9969(p1: in_place_t, f: *mut HashKey_Hash_TestInstanceOf_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b2f2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_TestTypeOf_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_TestTypeOf_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dfd6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9a7e(p1: in_place_t, f: *mut HashKey_Hash_TestUndetectable_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4709_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Throw_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Throw_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8e05_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b283(p1: in_place_t, f: *mut HashKey_Hash_ThrowIfNotCallable_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a74f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d66d(p1: in_place_t, f: *mut HashKey_Hash_bfcc) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2278_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4a6a(p1: in_place_t, f: *mut HashKey_Hash_c3d4) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_0f0e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_11c8(p1: in_place_t, f: *mut HashKey_Hash_7a0e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f297_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b056(p1: in_place_t, f: *mut HashKey_Hash_f4e9) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1375_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_ToBoolean_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_ToBoolean_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_4e39_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a85f(p1: in_place_t, f: *mut HashKey_Hash_ToBooleanLogicalNot_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9cbc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_ToName_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_ToName_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_96c7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e355(p1: in_place_t, f: *mut HashKey_Hash_ToNumberOrNumeric_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f938_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_ToObject_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_ToObject_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7ccf_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_ToString_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_ToString_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_47bf_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4aa5(p1: in_place_t, f: *mut HashKey_Hash_e137) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dc13_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f53f(p1: in_place_t, f: *mut HashKey_Hash_0ef8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ff27_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_132a(p1: in_place_t, f: *mut HashKey_Hash_4afa) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_804c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Trap_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_Trap_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_98fc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7ec8(p1: in_place_t, f: *mut HashKey_Hash_6f2c) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c115_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9ca5(p1: in_place_t, f: *mut HashKey_Hash_8377) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8ed2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e816_in_place_t(p1: in_place_t, f: *mut HashKey_Hash_79b9) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d5fc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9d8e(p1: in_place_t, f: *mut HashKey_Hash_3710) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ca1a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_e4d6(p1: in_place_t, f: *mut HashKey_Hash_30c5) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ad0b_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b53f(p1: in_place_t, f: *mut HashKey_Hash_c041) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cd63_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_4672(p1: in_place_t, f: *mut HashKey_Hash_e533) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a004_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_33a5(p1: in_place_t, f: *mut HashKey_Hash_e8bf) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_74c7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0d43(p1: in_place_t, f: *mut HashKey_Hash_ef65) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_632c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_43fb(p1: in_place_t, f: *mut HashKey_Hash_TrustedConstant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ce77_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1844(p1: in_place_t, f: *mut HashKey_Hash_43ad) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_577a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2713(p1: in_place_t, f: *mut HashKey_Hash_Uint32Constant_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d4c9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d551(p1: in_place_t, f: *mut HashKey_Hash_Uint32ToNumber_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7155_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_d689(p1: in_place_t, f: *mut HashKey_Hash_db35) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_7342_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3315(p1: in_place_t, f: *mut HashKey_Hash_8a1e) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a960_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0d7c(p1: in_place_t, f: *mut HashKey_Hash_d6f9) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cba2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1efa(p1: in_place_t, f: *mut HashKey_Hash_1082) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c133_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_17d0(p1: in_place_t, f: *mut HashKey_Hash_455f) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_15ad_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a572(p1: in_place_t, f: *mut HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_80d2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_38a1(p1: in_place_t, f: *mut HashKey_Hash_10c6) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ca7e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8b51(p1: in_place_t, f: *mut HashKey_Hash_6b5d) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f5e2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_09b3(p1: in_place_t, f: *mut HashKey_Hash_413b) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_01f9_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2c19(p1: in_place_t, f: *mut HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a531_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_802a(p1: in_place_t, f: *mut HashKey_Hash_1650) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_38c7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_6de1(p1: in_place_t, f: *mut HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_d6ed_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c015(p1: in_place_t, f: *mut HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_686c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7c00(p1: in_place_t, f: *mut HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cc9e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_387b(p1: in_place_t, f: *mut HashKey_Hash_UnsafeSmiUntag_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b795_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_2f54(p1: in_place_t, f: *mut HashKey_Hash_UnwrapStringWrapper_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e1c0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_0102(p1: in_place_t, f: *mut HashKey_Hash_UpdateJSArrayLength_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_c1e7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_afca(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bfd8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_078c(p1: in_place_t, f: *mut HashKey_Hash_WeakMapPrototypeGet_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ea6a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_HashKey_Hash_Phi_ptr_1_0_in_place_t_HashKey_Hash_Phi_ptr_1_0_ref_99_3532b(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_700d5,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_285e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_HashKey_Hash_Phi_ptr_1_0_in_place_t_HashKey_Hash_Phi_ptr_1_0_ref_99_a86db(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_63fad,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_a2fa_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_ValueNode_ptr_1_0(p1: in_place_t, f: *mut HashKey_Hash_ValueNode_ptr_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cd86_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_a1ec(
        p1: in_place_t,
        f: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_15e0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_26f5(p1: in_place_t, f: *mut HashKey_StringHash_string_view_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_cff6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_i32_i32_1_0(p1: in_place_t, f: *mut HashKey_Hash_i32_i32_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9eb7_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_552a(p1: in_place_t, f: *mut HashKey_d41a) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_f887_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u32_u32_1_0(p1: in_place_t, f: *mut HashKey_Hash_u32_u32_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_8756_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_usize_usize_1_0(p1: in_place_t, f: *mut HashKey_Hash_usize_usize_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_b2de_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_f46b(p1: in_place_t, f: *mut HashKey_96a3) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_e76a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8082(p1: in_place_t, f: *mut HashKey_Hash_BlockIndex_BlockIndex_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_ea68_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_1bce(p1: in_place_t, f: *mut HashKey_d413) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_1f82_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_OpIndex_OpIndex_1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_OpIndex_OpIndex_1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_6b8d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_9c8a(p1: in_place_t, f: *mut HashKey_Hash_V_String__V_String__1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_19cc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_V_None__V_None__1_0(
        p1: in_place_t,
        f: *mut HashKey_Hash_V_None__V_None__1_0,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_dda4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_eab8(p1: in_place_t, f: *mut HashKey_Hash_ObjectField_ObjectField_1_0) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_04b5_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_7f68(p1: in_place_t, f: *mut HashKey_8aa7) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2511_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_dd70(p1: in_place_t, f: *mut HashKey_e0ec) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_9fff_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_8601(p1: in_place_t, f: *mut HashKey_Hasher_c28c) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_950c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_3bf4(p1: in_place_t, f: *mut HashKey_Hasher_93d2) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_2c7a_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_c6d7(p1: in_place_t, f: *mut HashKey_Hasher_Tagged_ExternalString_0_8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_36a0_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_b02e(p1: in_place_t, f: *mut HashKey_Hasher_Tagged_HeapObject_0_8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_00cf_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_379f(p1: in_place_t, f: *mut HashKey_Hasher_Tagged_JSObject_0_8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_bbbb_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_10f7(p1: in_place_t, f: *mut HashKey_Hasher_Tagged_String__0_8) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_70d6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_c4602 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0e761(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_54c6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_afdd6(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_50f6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f057d(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_9c54_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f8fef(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_a19d_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_11044(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_fe2c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ba72c(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_b05c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_609cf(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_262f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c97b5(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_d223_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_aa3c1(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_ba80_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_921f0(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_ac0e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a365d(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_1bfc_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bab4e(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_53ab_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d7515(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_ab7c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b4ac3(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_bd8c_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0aea0(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_cbcf_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0d6b0(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_5a2e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e7250(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_9c30_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5e604(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_f5f4_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0b4ca(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_2c6e_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_47978(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_6680_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ab9a8(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_fac6_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_b749b {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_7a633(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_e675_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bc67d(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_1d60_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_ef926 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_af552(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_5edf_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d46be(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_4e66_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_279b1 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_fb220(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_33b16),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_dad1f(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6f0f0),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_60938(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_51f9b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_10409(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_23950),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_79612(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7ba7e),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4fc1e(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_99eee),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_67a63(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8eae1),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_42ad9(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_eadd5),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_aae94(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4b336),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_21630(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_e371e),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c1677(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_d4f8b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3c7e7(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_66738),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b5a12(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_29415),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_efcec(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ebf51),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_06ae1(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f01be),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_313d9(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_37df4),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f82db(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bc233),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bf725(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_70671),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9fea8(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5c2e7),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a151d(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_794f3),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0b42e(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_06103),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9c081(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8f73f),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d81ac(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1c607),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_2bac1(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c9f39),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_df809(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a4ffb),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4abc3(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_28d08),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_37b0c(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_fe1d9),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c9b6a(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b7bdb),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3d11d(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_aea96),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9bd5c(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1293c),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8719e(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_cec99),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_45efa(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_278ce),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9a4c9(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ea39b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ec819(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c0f66),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e6e50(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c1552),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_6a404(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ccf54),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_01152(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4102a),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_194f5(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b32b1),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f5400(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4ba63),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_59940(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_29f7d),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8f364(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7d015),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ba2dc(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0666e),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bae9f(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_65619),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_54efc(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_df391),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_be302(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1f7a4),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b3699(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f737f),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d6921(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_30cc3),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f7cf9(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_d7ca9),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d51c1(
        p1: in_place_t,
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8150b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_31094(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_VisitSetPrivateField_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_cf511),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3bd6a(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_VisitSetKeyedProperty_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ec72d),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_01ba7(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_22aa8),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_38e1a(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a814b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_77040(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b8a23),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_81a51(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7595e),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a46f3(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0251b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d7b8d(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ccb93),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_86c0d(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c1139),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a05e2(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0d1ea),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e39f8(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_89ee9),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_db192(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_16030),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ef5d9(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_73bd4),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d2c3f(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_93ac5),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0fc04d5c5ab32d9e(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5a8e8),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5800d(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_eb08f),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3255b(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0460e),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ded32(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6c16d),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e58f1(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0920c),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c588a(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0866f),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0a407(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b32e7),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8f02e(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_01ed1),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_abf9f(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_16c1c),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_35217(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5eb58),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_48119(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1afbe),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_543e1(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f53b7),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a8f17(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_dabea),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_21580(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_07998),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_52acc(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_370c5),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4f5ba(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ee165),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bdb2e(
        p1: in_place_t,
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_2ab90),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e62e2(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0dccf),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bd405(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_27da9),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9155a(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_060dc),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_28589(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f1d50),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c3821(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a2d50),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_753d7(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bd574),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_21d6b(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ee45d),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c554f(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_43d98),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a9ee5(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4ebbd),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d2daa(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6aa05),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_60eed(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ca525),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b7800(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_62909),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_62f25(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bd1c3),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_34260(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_2cd3b),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_94612(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_659c7),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_da73c(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6fb0a),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a29b4(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_813de),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d4164(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7b480),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_71c35(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_3b63a),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5cbc2(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c72af),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_07928(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_aead2),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b3f27(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a1e00),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a366f(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_e5082),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_2c274(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_51495),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ec41f(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_546b2),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_7fb57(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_95aca),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f579d(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_fc24a),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_58b55(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f9948),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_662e2d1750432d9e(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ca1d2),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b33c6(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_12dfe),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_50087(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5b429),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_770da(
        p1: in_place_t,
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a4fca),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d12cf(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_Lambda_1172,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7d706),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8f126(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_Lambda_1182,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_719fc),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_eae47 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ce5af(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_44f4e),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c37e4(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_0a212),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_138f0(
        p1: in_place_t,
        f: *const MaglevGraphOptimizer_VisitCall_Lambda_1724,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_a2890),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_97513 {
    #[inline]
    pub unsafe fn new_Lambda_ref(p1: in_place_t, f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_f8ad_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_c8a8f {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3b59d(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_26b8_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_048bc(
        p1: in_place_t,
        f: *const MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_6ca2_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_22b1b {
    #[inline]
    pub unsafe fn new_Lambda(p1: in_place_t, f: *mut HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_753f_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_4df43 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_cde09(
        p1: in_place_t,
        f: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_b9e9f),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4c435(
        p1: in_place_t,
        f: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_d5451),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_835b2(
        p1: in_place_t,
        f: *const StackMemory_IterateWasmFXRoots_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_4d4d0),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a947b(
        p1: in_place_t,
        f: *const GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_0b7ff),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d2640(
        p1: in_place_t,
        f: *const GetBufferSizeAndAlignmentFor_ValueType_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_89aff),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_90148(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterface_ContBind_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_6c223),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0f586(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_b4e35),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_45f03(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterface_Resume_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_f9782),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_07db3(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_ac808),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_65b69(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterface_Switch_Lambda,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_31bc2),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a99a8(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_4e4ae),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_6d032(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
    ) -> Self {
        let mut this = Self {
            ptr_: rt::room!(VoidPtr),
            invoker_: Some(functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_eaa99),
        };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_3f958 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c3f08(
        p1: in_place_t,
        f: *const RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_8f00_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_in_place_t_Lambda_ref_99_71bf3(
        p1: in_place_t,
        f: *const RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756,
    ) -> Self {
        let mut this = Self { ptr_: rt::room!(VoidPtr), invoker_: Some(InvokeObject_Lambda_ref_void_6806_plain) };
        this.ptr_.obj = f as *const rt::c_void;
        this
    }
}

impl absl_FunctionRef_fn_17741 {
    // Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_0b924(f: *const Isolate_RetryCustomAllocate_Lambda) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_fd4fc(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_aeafc(
        f: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_184,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d0bf3(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_3de0b(
        f: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_2cd8a(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_2da20(
        f: *const FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_76e42(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_77d39(
        f: *const FactoryBase_Factory_NewJSDispatchHandle_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5b772(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_aadbf(
        f: *const HeapAllocator_AllocateRawSlowPath_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_03ab2(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_dbf26(f: *const Heap_CollectGarbageWithRetry_Lambda) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4ccfe(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f2d9f(
        f: *const Heap_AllocateExternalBackingStore_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_928ee(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_8a118(
        f: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4333a(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_27b6e(
        f: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ec4d6(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f1ab7(
        f: *const WasmCodeManager_NewNativeModule_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_33b00(in_place, f)
    }
}

impl absl_FunctionRef_fn_b6fa5 {
    #[inline]
    pub unsafe fn new_Lambda_ref_void(
        f: *const MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    ) -> Self {
        Self::new_Lambda_ref(in_place, f)
    }
}

impl absl_FunctionRef_fn_280ac {
    #[inline]
    pub unsafe fn new_8303(f: *mut HashKey_Hash_8f1e) -> Self { Self::new_8a7e(in_place, f) }

    #[inline]
    pub unsafe fn new_76d7(f: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6) -> Self {
        Self::new_012a(in_place, f)
    }

    #[inline]
    pub unsafe fn new_60bd(f: *mut HashKey_Hash_const_AstRawString_ptr_1_0) -> Self { Self::new_cb64(in_place, f) }

    #[inline]
    pub unsafe fn new_f6ef(f: *mut HashKey_Hash_const_Instruction_ptr_1_0) -> Self { Self::new_4564(in_place, f) }

    #[inline]
    pub unsafe fn new_965c(f: *mut HashKey_Hash_const_AllocateOp_ptr_1_0) -> Self { Self::new_035a(in_place, f) }

    #[inline]
    pub unsafe fn new_7e0f(f: *mut HashKey_Hash_const_PackNode_ptr_1_0) -> Self { Self::new_e77a(in_place, f) }

    #[inline]
    pub unsafe fn new_8d7e(f: *mut HashKey_Hash_const_BasicBlock_ptr_1_0) -> Self { Self::new_30fd(in_place, f) }

    #[inline]
    pub unsafe fn new_f5fe(f: *mut HashKey_Hash_const_NodeBase_ptr_1_0) -> Self { Self::new_0925(in_place, f) }

    #[inline]
    pub unsafe fn new_829b(f: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be) -> Self {
        Self::new_6560(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d945(f: *mut HashKey_Hash_Isolate_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Isolate_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_bcf7(f: *mut HashKey_Hash_NormalPage_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_NormalPage_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Block_ptr_1_0_void(f: *mut HashKey_Hash_Block_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Block_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_3359(f: *mut HashKey_Hash_BasicBlock_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_BasicBlock_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_3772(f: *mut HashKey_Hash_DeoptFrame_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_DeoptFrame_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_cd73(f: *mut HashKey_Hash_InlinedAllocation_ptr_1_0) -> Self { Self::new_5544(in_place, f) }

    #[inline]
    pub unsafe fn new_6c14(f: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f) -> Self {
        Self::new_f315(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Abort_ptr_1_0_void(f: *mut HashKey_Hash_Abort_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Abort_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_57c9(f: *mut HashKey_Hash_30d6) -> Self { Self::new_792d(in_place, f) }

    #[inline]
    pub unsafe fn new_4ecf(f: *mut HashKey_Hash_AllocationBlock_ptr_1_0) -> Self { Self::new_02b1(in_place, f) }

    #[inline]
    pub unsafe fn new_2659(f: *mut HashKey_Hash_ArgumentsElements_ptr_1_0) -> Self { Self::new_bef0(in_place, f) }

    #[inline]
    pub unsafe fn new_ee4a(f: *mut HashKey_Hash_ArgumentsLength_ptr_1_0) -> Self { Self::new_74e0(in_place, f) }

    #[inline]
    pub unsafe fn new_97c1(f: *mut HashKey_Hash_AssertInt32_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_AssertInt32_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d31d(f: *mut HashKey_Hash_AssertPeeled_ptr_1_0) -> Self { Self::new_6ba8(in_place, f) }

    #[inline]
    pub unsafe fn new_73f3(f: *mut HashKey_Hash_AssertRangeFloat64_ptr_1_0) -> Self { Self::new_b99e(in_place, f) }

    #[inline]
    pub unsafe fn new_ebb7(f: *mut HashKey_Hash_AssertRangeInt32_ptr_1_0) -> Self { Self::new_c4df(in_place, f) }

    #[inline]
    pub unsafe fn new_49fd(f: *mut HashKey_Hash_AssumeMap_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_AssumeMap_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_cf66(f: *mut HashKey_Hash_AssumeType_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_AssumeType_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_abb9(f: *mut HashKey_Hash_e1b1) -> Self { Self::new_5ed3(in_place, f) }

    #[inline]
    pub unsafe fn new_2346(f: *mut HashKey_Hash_BigIntCompare_ptr_1_0) -> Self { Self::new_12d0(in_place, f) }

    #[inline]
    pub unsafe fn new_a31f(f: *mut HashKey_Hash_BigIntNegate_ptr_1_0) -> Self { Self::new_f731(in_place, f) }

    #[inline]
    pub unsafe fn new_a893(f: *mut HashKey_Hash_0f34) -> Self { Self::new_860f(in_place, f) }

    #[inline]
    pub unsafe fn new_fa41(f: *mut HashKey_Hash_89f8) -> Self { Self::new_4f01(in_place, f) }

    #[inline]
    pub unsafe fn new_6d61(f: *mut HashKey_Hash_cde9) -> Self { Self::new_3468(in_place, f) }

    #[inline]
    pub unsafe fn new_4ed7(f: *mut HashKey_Hash_225d) -> Self { Self::new_137b(in_place, f) }

    #[inline]
    pub unsafe fn new_fc84(f: *mut HashKey_Hash_2a7e) -> Self { Self::new_55bf(in_place, f) }

    #[inline]
    pub unsafe fn new_c0a7(f: *mut HashKey_Hash_30d9) -> Self { Self::new_46fa(in_place, f) }

    #[inline]
    pub unsafe fn new_710e(f: *mut HashKey_Hash_4743) -> Self { Self::new_b044(in_place, f) }

    #[inline]
    pub unsafe fn new_645c(f: *mut HashKey_Hash_2db9) -> Self { Self::new_6889(in_place, f) }

    #[inline]
    pub unsafe fn new_1500(f: *mut HashKey_Hash_9987) -> Self { Self::new_d4b7(in_place, f) }

    #[inline]
    pub unsafe fn new_f245(f: *mut HashKey_Hash_BranchIfJSReceiver_ptr_1_0) -> Self { Self::new_ba8f(in_place, f) }

    #[inline]
    pub unsafe fn new_f56f(f: *mut HashKey_Hash_9160) -> Self { Self::new_5c8d(in_place, f) }

    #[inline]
    pub unsafe fn new_c784(f: *mut HashKey_Hash_6a1f) -> Self { Self::new_97c3(in_place, f) }

    #[inline]
    pub unsafe fn new_c556(f: *mut HashKey_Hash_BranchIfSmi_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_BranchIfSmi_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_74b5(f: *mut HashKey_Hash_5763) -> Self { Self::new_7b6f(in_place, f) }

    #[inline]
    pub unsafe fn new_b9d1(f: *mut HashKey_Hash_eafa) -> Self { Self::new_1bfe(in_place, f) }

    #[inline]
    pub unsafe fn new_4b07(f: *mut HashKey_Hash_6315) -> Self { Self::new_647a(in_place, f) }

    #[inline]
    pub unsafe fn new_900d(f: *mut HashKey_Hash_5784) -> Self { Self::new_02a1(in_place, f) }

    #[inline]
    pub unsafe fn new_d335(f: *mut HashKey_Hash_4d49) -> Self { Self::new_3bfb(in_place, f) }

    #[inline]
    pub unsafe fn new_0e74(f: *mut HashKey_Hash_54dd) -> Self { Self::new_9bb3(in_place, f) }

    #[inline]
    pub unsafe fn new_f56a(f: *mut HashKey_Hash_6a83) -> Self { Self::new_7913(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Call_ptr_1_0_void(f: *mut HashKey_Hash_Call_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Call_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_21fc(f: *mut HashKey_Hash_CallBuiltin_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CallBuiltin_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_91d8(f: *mut HashKey_Hash_CallForwardVarargs_ptr_1_0) -> Self { Self::new_18a0(in_place, f) }

    #[inline]
    pub unsafe fn new_08e6(f: *mut HashKey_Hash_5db1) -> Self { Self::new_c739(in_place, f) }

    #[inline]
    pub unsafe fn new_2fec(f: *mut HashKey_Hash_CallKnownBuiltin_ptr_1_0) -> Self { Self::new_2df2(in_place, f) }

    #[inline]
    pub unsafe fn new_fd5a(f: *mut HashKey_Hash_CallKnownJSFunction_ptr_1_0) -> Self { Self::new_c891(in_place, f) }

    #[inline]
    pub unsafe fn new_d20d(f: *mut HashKey_Hash_CallRuntime_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CallRuntime_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_7bdf(f: *mut HashKey_Hash_CallSelf_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CallSelf_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_6436(f: *mut HashKey_Hash_CallWithArrayLike_ptr_1_0) -> Self { Self::new_2ace(in_place, f) }

    #[inline]
    pub unsafe fn new_c858(f: *mut HashKey_Hash_CallWithSpread_ptr_1_0) -> Self { Self::new_b146(in_place, f) }

    #[inline]
    pub unsafe fn new_ce52(f: *mut HashKey_Hash_a3fd) -> Self { Self::new_417b(in_place, f) }

    #[inline]
    pub unsafe fn new_5382(f: *mut HashKey_Hash_cd65) -> Self { Self::new_8135(in_place, f) }

    #[inline]
    pub unsafe fn new_277e(f: *mut HashKey_Hash_702c) -> Self { Self::new_ce7c(in_place, f) }

    #[inline]
    pub unsafe fn new_8c99(f: *mut HashKey_Hash_74d4) -> Self { Self::new_bc81(in_place, f) }

    #[inline]
    pub unsafe fn new_2c2d(f: *mut HashKey_Hash_fb54) -> Self { Self::new_73db(in_place, f) }

    #[inline]
    pub unsafe fn new_42c2(f: *mut HashKey_Hash_0f0e) -> Self { Self::new_6950(in_place, f) }

    #[inline]
    pub unsafe fn new_36f6(f: *mut HashKey_Hash_659b) -> Self { Self::new_47f8(in_place, f) }

    #[inline]
    pub unsafe fn new_2e08(f: *mut HashKey_Hash_8f0e) -> Self { Self::new_bb4b(in_place, f) }

    #[inline]
    pub unsafe fn new_a927(f: *mut HashKey_Hash_8a9a) -> Self { Self::new_bf48(in_place, f) }

    #[inline]
    pub unsafe fn new_8894(f: *mut HashKey_Hash_3c15) -> Self { Self::new_49bb(in_place, f) }

    #[inline]
    pub unsafe fn new_d4ed(f: *mut HashKey_Hash_CheckDynamicValue_ptr_1_0) -> Self { Self::new_5cd9(in_place, f) }

    #[inline]
    pub unsafe fn new_6b64(f: *mut HashKey_Hash_CheckFloat64IsSmi_ptr_1_0) -> Self { Self::new_c132(in_place, f) }

    #[inline]
    pub unsafe fn new_0744(f: *mut HashKey_Hash_a21e) -> Self { Self::new_96f1(in_place, f) }

    #[inline]
    pub unsafe fn new_9df6(f: *mut HashKey_Hash_CheckHeapObject_ptr_1_0) -> Self { Self::new_3e29(in_place, f) }

    #[inline]
    pub unsafe fn new_ece1(f: *mut HashKey_Hash_1443) -> Self { Self::new_3a7e(in_place, f) }

    #[inline]
    pub unsafe fn new_05f6(f: *mut HashKey_Hash_73c4) -> Self { Self::new_b3f8(in_place, f) }

    #[inline]
    pub unsafe fn new_8b69(f: *mut HashKey_Hash_CheckHomomorphicMap_ptr_1_0) -> Self { Self::new_6e6e(in_place, f) }

    #[inline]
    pub unsafe fn new_b3f6(f: *mut HashKey_Hash_CheckInstanceType_ptr_1_0) -> Self { Self::new_42c3(in_place, f) }

    #[inline]
    pub unsafe fn new_aea9(f: *mut HashKey_Hash_CheckInt32Condition_ptr_1_0) -> Self { Self::new_03b9(in_place, f) }

    #[inline]
    pub unsafe fn new_a663(f: *mut HashKey_Hash_CheckInt32IsSmi_ptr_1_0) -> Self { Self::new_50e3(in_place, f) }

    #[inline]
    pub unsafe fn new_b647(f: *mut HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0) -> Self { Self::new_c6e8(in_place, f) }

    #[inline]
    pub unsafe fn new_d2f2(f: *mut HashKey_Hash_08b6) -> Self { Self::new_6a58(in_place, f) }

    #[inline]
    pub unsafe fn new_479b(f: *mut HashKey_Hash_3269) -> Self { Self::new_61c6(in_place, f) }

    #[inline]
    pub unsafe fn new_4c2a(f: *mut HashKey_Hash_CheckMaglevType_ptr_1_0) -> Self { Self::new_b493(in_place, f) }

    #[inline]
    pub unsafe fn new_4d36(f: *mut HashKey_Hash_CheckMaps_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CheckMaps_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_f175(f: *mut HashKey_Hash_e2a5) -> Self { Self::new_811c(in_place, f) }

    #[inline]
    pub unsafe fn new_9f78(f: *mut HashKey_Hash_ef4b) -> Self { Self::new_7c59(in_place, f) }

    #[inline]
    pub unsafe fn new_a5e1(f: *mut HashKey_Hash_f08b) -> Self { Self::new_1fcc(in_place, f) }

    #[inline]
    pub unsafe fn new_b96a(f: *mut HashKey_Hash_CheckNotHole_ptr_1_0) -> Self { Self::new_dbc1(in_place, f) }

    #[inline]
    pub unsafe fn new_abf5(f: *mut HashKey_Hash_CheckNotUndefined_ptr_1_0) -> Self { Self::new_a7f6(in_place, f) }

    #[inline]
    pub unsafe fn new_206f(f: *mut HashKey_Hash_CheckNumber_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CheckNumber_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_63ae(f: *mut HashKey_Hash_CheckSmi_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CheckSmi_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_72e3(f: *mut HashKey_Hash_CheckString_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CheckString_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_3df6(f: *mut HashKey_Hash_986c) -> Self { Self::new_eb21(in_place, f) }

    #[inline]
    pub unsafe fn new_dd2e(f: *mut HashKey_Hash_023b) -> Self { Self::new_b07e(in_place, f) }

    #[inline]
    pub unsafe fn new_2a2b(f: *mut HashKey_Hash_CheckSymbol_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CheckSymbol_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_3db3(f: *mut HashKey_Hash_c8af) -> Self { Self::new_7d85(in_place, f) }

    #[inline]
    pub unsafe fn new_7447(f: *mut HashKey_Hash_6345) -> Self { Self::new_ab44(in_place, f) }

    #[inline]
    pub unsafe fn new_5e4b(f: *mut HashKey_Hash_CheckUint32IsSmi_ptr_1_0) -> Self { Self::new_a1f0(in_place, f) }

    #[inline]
    pub unsafe fn new_9047(f: *mut HashKey_Hash_CheckValue_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_CheckValue_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d73f(f: *mut HashKey_Hash_4871) -> Self { Self::new_cc8a(in_place, f) }

    #[inline]
    pub unsafe fn new_8408(f: *mut HashKey_Hash_1d54) -> Self { Self::new_819a(in_place, f) }

    #[inline]
    pub unsafe fn new_65ed(f: *mut HashKey_Hash_5678) -> Self { Self::new_8655(in_place, f) }

    #[inline]
    pub unsafe fn new_64f6(f: *mut HashKey_Hash_e132) -> Self { Self::new_7674(in_place, f) }

    #[inline]
    pub unsafe fn new_68b7(f: *mut HashKey_Hash_d3cf) -> Self { Self::new_b9af(in_place, f) }

    #[inline]
    pub unsafe fn new_b0d2(f: *mut HashKey_Hash_085d) -> Self { Self::new_0df4(in_place, f) }

    #[inline]
    pub unsafe fn new_0fee(f: *mut HashKey_Hash_dd82) -> Self { Self::new_605e(in_place, f) }

    #[inline]
    pub unsafe fn new_cd55(f: *mut HashKey_Hash_9909) -> Self { Self::new_db75(in_place, f) }

    #[inline]
    pub unsafe fn new_6ca4(f: *mut HashKey_Hash_d36a) -> Self { Self::new_ba1d(in_place, f) }

    #[inline]
    pub unsafe fn new_f81c(f: *mut HashKey_Hash_4a8f) -> Self { Self::new_fba1(in_place, f) }

    #[inline]
    pub unsafe fn new_9fe6(f: *mut HashKey_Hash_cbeb) -> Self { Self::new_cec4(in_place, f) }

    #[inline]
    pub unsafe fn new_ee59(f: *mut HashKey_Hash_ea4a) -> Self { Self::new_c2d3(in_place, f) }

    #[inline]
    pub unsafe fn new_378c(f: *mut HashKey_Hash_1a35) -> Self { Self::new_cbca(in_place, f) }

    #[inline]
    pub unsafe fn new_1470(f: *mut HashKey_Hash_30fa) -> Self { Self::new_4297(in_place, f) }

    #[inline]
    pub unsafe fn new_2ffa(f: *mut HashKey_Hash_b739) -> Self { Self::new_60c0(in_place, f) }

    #[inline]
    pub unsafe fn new_27ff(f: *mut HashKey_Hash_5624) -> Self { Self::new_a06c(in_place, f) }

    #[inline]
    pub unsafe fn new_2b37(f: *mut HashKey_Hash_0ba6) -> Self { Self::new_9340(in_place, f) }

    #[inline]
    pub unsafe fn new_2bd4(f: *mut HashKey_Hash_ed95) -> Self { Self::new_d869(in_place, f) }

    #[inline]
    pub unsafe fn new_9196(f: *mut HashKey_Hash_a900) -> Self { Self::new_6198(in_place, f) }

    #[inline]
    pub unsafe fn new_3c5e(f: *mut HashKey_Hash_CheckedSmiDecrement_ptr_1_0) -> Self { Self::new_fe1e(in_place, f) }

    #[inline]
    pub unsafe fn new_5a3b(f: *mut HashKey_Hash_CheckedSmiIncrement_ptr_1_0) -> Self { Self::new_283f(in_place, f) }

    #[inline]
    pub unsafe fn new_e3f8(f: *mut HashKey_Hash_2cb1) -> Self { Self::new_40e6(in_place, f) }

    #[inline]
    pub unsafe fn new_84fd(f: *mut HashKey_Hash_fa41) -> Self { Self::new_dc4f(in_place, f) }

    #[inline]
    pub unsafe fn new_7ce7(f: *mut HashKey_Hash_1f99) -> Self { Self::new_93be(in_place, f) }

    #[inline]
    pub unsafe fn new_b083(f: *mut HashKey_Hash_CheckedSmiTagInt32_ptr_1_0) -> Self { Self::new_b4cd(in_place, f) }

    #[inline]
    pub unsafe fn new_77ab(f: *mut HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0) -> Self { Self::new_5cc0(in_place, f) }

    #[inline]
    pub unsafe fn new_3542(f: *mut HashKey_Hash_CheckedSmiTagUint32_ptr_1_0) -> Self { Self::new_0b09(in_place, f) }

    #[inline]
    pub unsafe fn new_cc3a(f: *mut HashKey_Hash_CheckedSmiUntag_ptr_1_0) -> Self { Self::new_6235(in_place, f) }

    #[inline]
    pub unsafe fn new_1af5(f: *mut HashKey_Hash_5519) -> Self { Self::new_4fbd(in_place, f) }

    #[inline]
    pub unsafe fn new_2177(f: *mut HashKey_Hash_CheckpointedJump_ptr_1_0) -> Self { Self::new_eb4e(in_place, f) }

    #[inline]
    pub unsafe fn new_345a(f: *mut HashKey_Hash_ConsStringMap_ptr_1_0) -> Self { Self::new_5d61(in_place, f) }

    #[inline]
    pub unsafe fn new_6948(f: *mut HashKey_Hash_ConstantGapMove_ptr_1_0) -> Self { Self::new_4d32(in_place, f) }

    #[inline]
    pub unsafe fn new_c885(f: *mut HashKey_Hash_Construct_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Construct_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_3c9f(f: *mut HashKey_Hash_760f) -> Self { Self::new_e9b6(in_place, f) }

    #[inline]
    pub unsafe fn new_c112(f: *mut HashKey_Hash_ConstructWithSpread_ptr_1_0) -> Self { Self::new_51b0(in_place, f) }

    #[inline]
    pub unsafe fn new_2898(f: *mut HashKey_Hash_eade) -> Self { Self::new_f3f1(in_place, f) }

    #[inline]
    pub unsafe fn new_1675(f: *mut HashKey_Hash_ConvertReceiver_ptr_1_0) -> Self { Self::new_a561(in_place, f) }

    #[inline]
    pub unsafe fn new_d2e8(f: *mut HashKey_Hash_CreateArrayLiteral_ptr_1_0) -> Self { Self::new_0492(in_place, f) }

    #[inline]
    pub unsafe fn new_aee7(f: *mut HashKey_Hash_CreateClosure_ptr_1_0) -> Self { Self::new_80de(in_place, f) }

    #[inline]
    pub unsafe fn new_c8a7(f: *mut HashKey_Hash_457d) -> Self { Self::new_5ae3(in_place, f) }

    #[inline]
    pub unsafe fn new_0e2f(f: *mut HashKey_Hash_2910) -> Self { Self::new_9f40(in_place, f) }

    #[inline]
    pub unsafe fn new_bf2c(f: *mut HashKey_Hash_CreateObjectLiteral_ptr_1_0) -> Self { Self::new_16c4(in_place, f) }

    #[inline]
    pub unsafe fn new_a142(f: *mut HashKey_Hash_CreateRegExpLiteral_ptr_1_0) -> Self { Self::new_7bf2(in_place, f) }

    #[inline]
    pub unsafe fn new_4c17(f: *mut HashKey_Hash_c614) -> Self { Self::new_6a7a(in_place, f) }

    #[inline]
    pub unsafe fn new_7c3d(f: *mut HashKey_Hash_ecd3) -> Self { Self::new_be73(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Dead_ptr_1_0_void(f: *mut HashKey_Hash_Dead_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Dead_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_7af2(f: *mut HashKey_Hash_DeadValue_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_DeadValue_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_c2f4(f: *mut HashKey_Hash_DebugBreak_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_DebugBreak_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d141(f: *mut HashKey_Hash_8ea2) -> Self { Self::new_db81(in_place, f) }

    #[inline]
    pub unsafe fn new_63a1(f: *mut HashKey_Hash_5b5a) -> Self { Self::new_3963(in_place, f) }

    #[inline]
    pub unsafe fn new_d7f1(f: *mut HashKey_Hash_DeleteProperty_ptr_1_0) -> Self { Self::new_522e(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Deopt_ptr_1_0_void(f: *mut HashKey_Hash_Deopt_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Deopt_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_ec4c(f: *mut HashKey_Hash_b365) -> Self { Self::new_38c2(in_place, f) }

    #[inline]
    pub unsafe fn new_cee5(f: *mut HashKey_Hash_c7bb) -> Self { Self::new_1f0f(in_place, f) }

    #[inline]
    pub unsafe fn new_a8f9(f: *mut HashKey_Hash_FastCreateClosure_ptr_1_0) -> Self { Self::new_66be(in_place, f) }

    #[inline]
    pub unsafe fn new_b2de(f: *mut HashKey_Hash_Float64Abs_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Float64Abs_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_f9c0(f: *mut HashKey_Hash_Float64Add_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Float64Add_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_0f27(f: *mut HashKey_Hash_Float64Compare_ptr_1_0) -> Self { Self::new_4796(in_place, f) }

    #[inline]
    pub unsafe fn new_185a(f: *mut HashKey_Hash_Float64Constant_ptr_1_0) -> Self { Self::new_3c53(in_place, f) }

    #[inline]
    pub unsafe fn new_3be4(f: *mut HashKey_Hash_3e90) -> Self { Self::new_34aa(in_place, f) }

    #[inline]
    pub unsafe fn new_bac0(f: *mut HashKey_Hash_Float64Divide_ptr_1_0) -> Self { Self::new_b435(in_place, f) }

    #[inline]
    pub unsafe fn new_2d49(f: *mut HashKey_Hash_Float64Exponentiate_ptr_1_0) -> Self { Self::new_9b87(in_place, f) }

    #[inline]
    pub unsafe fn new_a214(f: *mut HashKey_Hash_2c09) -> Self { Self::new_e725(in_place, f) }

    #[inline]
    pub unsafe fn new_e29d(f: *mut HashKey_Hash_Float64Ieee754Unary_ptr_1_0) -> Self { Self::new_c264(in_place, f) }

    #[inline]
    pub unsafe fn new_3366(f: *mut HashKey_Hash_Float64Max_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Float64Max_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_28b1(f: *mut HashKey_Hash_Float64Min_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Float64Min_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_8b9b(f: *mut HashKey_Hash_Float64Modulus_ptr_1_0) -> Self { Self::new_3e26(in_place, f) }

    #[inline]
    pub unsafe fn new_4d87(f: *mut HashKey_Hash_Float64Multiply_ptr_1_0) -> Self { Self::new_9d01(in_place, f) }

    #[inline]
    pub unsafe fn new_7a4b(f: *mut HashKey_Hash_Float64Negate_ptr_1_0) -> Self { Self::new_096f(in_place, f) }

    #[inline]
    pub unsafe fn new_b1bb(f: *mut HashKey_Hash_Float64Round_ptr_1_0) -> Self { Self::new_fbbd(in_place, f) }

    #[inline]
    pub unsafe fn new_74e9(f: *mut HashKey_Hash_5cd2) -> Self { Self::new_f6fd(in_place, f) }

    #[inline]
    pub unsafe fn new_75aa(f: *mut HashKey_Hash_Float64SameValue_ptr_1_0) -> Self { Self::new_1c43(in_place, f) }

    #[inline]
    pub unsafe fn new_73f1(f: *mut HashKey_Hash_4d9e) -> Self { Self::new_eee0(in_place, f) }

    #[inline]
    pub unsafe fn new_12b3(f: *mut HashKey_Hash_Float64Sqrt_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Float64Sqrt_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d0ad(f: *mut HashKey_Hash_Float64Subtract_ptr_1_0) -> Self { Self::new_fb76(in_place, f) }

    #[inline]
    pub unsafe fn new_9728(f: *mut HashKey_Hash_Float64ToBoolean_ptr_1_0) -> Self { Self::new_3a26(in_place, f) }

    #[inline]
    pub unsafe fn new_426b(f: *mut HashKey_Hash_ae49) -> Self { Self::new_b2c4(in_place, f) }

    #[inline]
    pub unsafe fn new_65a5(f: *mut HashKey_Hash_Float64ToString_ptr_1_0) -> Self { Self::new_fa2e(in_place, f) }

    #[inline]
    pub unsafe fn new_4ed7_HashKey_Hash_Float64ToTagged_ptr_1_0_ref(
        f: *mut HashKey_Hash_Float64ToTagged_ptr_1_0,
    ) -> Self {
        Self::new_e09b(in_place, f)
    }

    #[inline]
    pub unsafe fn new_ef02(f: *mut HashKey_Hash_240e) -> Self { Self::new_ce37(in_place, f) }

    #[inline]
    pub unsafe fn new_5657(f: *mut HashKey_Hash_ForInNext_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_ForInNext_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_e215(f: *mut HashKey_Hash_ForInPrepare_ptr_1_0) -> Self { Self::new_ac8f(in_place, f) }

    #[inline]
    pub unsafe fn new_3ac9(f: *mut HashKey_Hash_FulfillPromise_ptr_1_0) -> Self { Self::new_d345(in_place, f) }

    #[inline]
    pub unsafe fn new_e68a(f: *mut HashKey_Hash_df4c) -> Self { Self::new_0735(in_place, f) }

    #[inline]
    pub unsafe fn new_ca63(f: *mut HashKey_Hash_GapMove_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_GapMove_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_a274(f: *mut HashKey_Hash_15de) -> Self { Self::new_62f1(in_place, f) }

    #[inline]
    pub unsafe fn new_0bb1(f: *mut HashKey_Hash_GeneratorStore_ptr_1_0) -> Self { Self::new_f1f7(in_place, f) }

    #[inline]
    pub unsafe fn new_bbe4(f: *mut HashKey_Hash_GenericAdd_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_GenericAdd_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_ced9(f: *mut HashKey_Hash_GenericBitwiseAnd_ptr_1_0) -> Self { Self::new_bca5(in_place, f) }

    #[inline]
    pub unsafe fn new_89f1(f: *mut HashKey_Hash_GenericBitwiseNot_ptr_1_0) -> Self { Self::new_f8ed(in_place, f) }

    #[inline]
    pub unsafe fn new_a829(f: *mut HashKey_Hash_GenericBitwiseOr_ptr_1_0) -> Self { Self::new_cf4d(in_place, f) }

    #[inline]
    pub unsafe fn new_b777(f: *mut HashKey_Hash_GenericBitwiseXor_ptr_1_0) -> Self { Self::new_b12f(in_place, f) }

    #[inline]
    pub unsafe fn new_c06b(f: *mut HashKey_Hash_GenericDecrement_ptr_1_0) -> Self { Self::new_f1c1(in_place, f) }

    #[inline]
    pub unsafe fn new_8a13(f: *mut HashKey_Hash_GenericDivide_ptr_1_0) -> Self { Self::new_21e1(in_place, f) }

    #[inline]
    pub unsafe fn new_b2e3(f: *mut HashKey_Hash_GenericEqual_ptr_1_0) -> Self { Self::new_783c(in_place, f) }

    #[inline]
    pub unsafe fn new_d7be(f: *mut HashKey_Hash_GenericExponentiate_ptr_1_0) -> Self { Self::new_25f0(in_place, f) }

    #[inline]
    pub unsafe fn new_70ed(f: *mut HashKey_Hash_GenericGreaterThan_ptr_1_0) -> Self { Self::new_44e5(in_place, f) }

    #[inline]
    pub unsafe fn new_2820(f: *mut HashKey_Hash_6dd0) -> Self { Self::new_6d3b(in_place, f) }

    #[inline]
    pub unsafe fn new_2700(f: *mut HashKey_Hash_GenericIncrement_ptr_1_0) -> Self { Self::new_a7b6(in_place, f) }

    #[inline]
    pub unsafe fn new_2c14(f: *mut HashKey_Hash_GenericLessThan_ptr_1_0) -> Self { Self::new_e5ce(in_place, f) }

    #[inline]
    pub unsafe fn new_15be(f: *mut HashKey_Hash_680a) -> Self { Self::new_afb7(in_place, f) }

    #[inline]
    pub unsafe fn new_b7fd(f: *mut HashKey_Hash_GenericModulus_ptr_1_0) -> Self { Self::new_1d1f(in_place, f) }

    #[inline]
    pub unsafe fn new_27c2(f: *mut HashKey_Hash_GenericMultiply_ptr_1_0) -> Self { Self::new_aa5d(in_place, f) }

    #[inline]
    pub unsafe fn new_fd3f(f: *mut HashKey_Hash_GenericNegate_ptr_1_0) -> Self { Self::new_59b3(in_place, f) }

    #[inline]
    pub unsafe fn new_14c8(f: *mut HashKey_Hash_GenericShiftLeft_ptr_1_0) -> Self { Self::new_7be6(in_place, f) }

    #[inline]
    pub unsafe fn new_a535(f: *mut HashKey_Hash_GenericShiftRight_ptr_1_0) -> Self { Self::new_8470(in_place, f) }

    #[inline]
    pub unsafe fn new_5460(f: *mut HashKey_Hash_6f70) -> Self { Self::new_a043(in_place, f) }

    #[inline]
    pub unsafe fn new_a9e9(f: *mut HashKey_Hash_GenericStrictEqual_ptr_1_0) -> Self { Self::new_c33a(in_place, f) }

    #[inline]
    pub unsafe fn new_5f89(f: *mut HashKey_Hash_GenericSubtract_ptr_1_0) -> Self { Self::new_c94d(in_place, f) }

    #[inline]
    pub unsafe fn new_84d3(f: *mut HashKey_Hash_2a64) -> Self { Self::new_9c78(in_place, f) }

    #[inline]
    pub unsafe fn new_0a76(f: *mut HashKey_Hash_GetIterator_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_GetIterator_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_b01e(f: *mut HashKey_Hash_GetKeyedGeneric_ptr_1_0) -> Self { Self::new_8ebd(in_place, f) }

    #[inline]
    pub unsafe fn new_8554(f: *mut HashKey_Hash_ff0f) -> Self { Self::new_77c5(in_place, f) }

    #[inline]
    pub unsafe fn new_805a(f: *mut HashKey_Hash_GetTemplateObject_ptr_1_0) -> Self { Self::new_9b39(in_place, f) }

    #[inline]
    pub unsafe fn new_839b(f: *mut HashKey_Hash_9f32) -> Self { Self::new_cefa(in_place, f) }

    #[inline]
    pub unsafe fn new_4ec1(f: *mut HashKey_Hash_HasInPrototypeChain_ptr_1_0) -> Self { Self::new_7a8b(in_place, f) }

    #[inline]
    pub unsafe fn new_1479(f: *mut HashKey_Hash_HeapConstant_ptr_1_0) -> Self { Self::new_d190(in_place, f) }

    #[inline]
    pub unsafe fn new_fb1b(f: *mut HashKey_Hash_8bee) -> Self { Self::new_51aa(in_place, f) }

    #[inline]
    pub unsafe fn new_a6b6(f: *mut HashKey_Hash_31ea) -> Self { Self::new_e189(in_place, f) }

    #[inline]
    pub unsafe fn new_e77c(f: *mut HashKey_Hash_e9e4) -> Self { Self::new_da03(in_place, f) }

    #[inline]
    pub unsafe fn new_a43d(f: *mut HashKey_Hash_Identity_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Identity_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_e822(f: *mut HashKey_Hash_InitialValue_ptr_1_0) -> Self { Self::new_11bb(in_place, f) }

    #[inline]
    pub unsafe fn new_8c73(f: *mut HashKey_Hash_8271) -> Self { Self::new_a054(in_place, f) }

    #[inline]
    pub unsafe fn new_d885(f: *mut HashKey_Hash_Int32Add_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Int32Add_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_9bf3(f: *mut HashKey_Hash_c6f9) -> Self { Self::new_939e(in_place, f) }

    #[inline]
    pub unsafe fn new_17df(f: *mut HashKey_Hash_Int32BitwiseAnd_ptr_1_0) -> Self { Self::new_6865(in_place, f) }

    #[inline]
    pub unsafe fn new_a09f(f: *mut HashKey_Hash_Int32BitwiseNot_ptr_1_0) -> Self { Self::new_995a(in_place, f) }

    #[inline]
    pub unsafe fn new_0a04(f: *mut HashKey_Hash_Int32BitwiseOr_ptr_1_0) -> Self { Self::new_7a92(in_place, f) }

    #[inline]
    pub unsafe fn new_6e28(f: *mut HashKey_Hash_Int32BitwiseXor_ptr_1_0) -> Self { Self::new_c26a(in_place, f) }

    #[inline]
    pub unsafe fn new_2157(f: *mut HashKey_Hash_Int32Compare_ptr_1_0) -> Self { Self::new_84f6(in_place, f) }

    #[inline]
    pub unsafe fn new_2c7c(f: *mut HashKey_Hash_Int32Constant_ptr_1_0) -> Self { Self::new_08df(in_place, f) }

    #[inline]
    pub unsafe fn new_424e(f: *mut HashKey_Hash_b3e4) -> Self { Self::new_8d0d(in_place, f) }

    #[inline]
    pub unsafe fn new_c92b(f: *mut HashKey_Hash_Int32Decrement_ptr_1_0) -> Self { Self::new_d7d3(in_place, f) }

    #[inline]
    pub unsafe fn new_bb7d(f: *mut HashKey_Hash_84d8) -> Self { Self::new_fdfb(in_place, f) }

    #[inline]
    pub unsafe fn new_0df6(f: *mut HashKey_Hash_Int32Divide_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Int32Divide_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_11f1(f: *mut HashKey_Hash_0358) -> Self { Self::new_f458(in_place, f) }

    #[inline]
    pub unsafe fn new_80cf(f: *mut HashKey_Hash_Int32Increment_ptr_1_0) -> Self { Self::new_1c96(in_place, f) }

    #[inline]
    pub unsafe fn new_7c30(f: *mut HashKey_Hash_dd00) -> Self { Self::new_f583(in_place, f) }

    #[inline]
    pub unsafe fn new_bd64(f: *mut HashKey_Hash_77aa) -> Self { Self::new_a58c(in_place, f) }

    #[inline]
    pub unsafe fn new_381b(f: *mut HashKey_Hash_Int32Multiply_ptr_1_0) -> Self { Self::new_4268(in_place, f) }

    #[inline]
    pub unsafe fn new_7cc0(f: *mut HashKey_Hash_1abf) -> Self { Self::new_b330(in_place, f) }

    #[inline]
    pub unsafe fn new_1a5e(f: *mut HashKey_Hash_f7a3) -> Self { Self::new_f199(in_place, f) }

    #[inline]
    pub unsafe fn new_9ef6(f: *mut HashKey_Hash_1f32) -> Self { Self::new_62f9(in_place, f) }

    #[inline]
    pub unsafe fn new_aa95(f: *mut HashKey_Hash_Int32ShiftLeft_ptr_1_0) -> Self { Self::new_5e8b(in_place, f) }

    #[inline]
    pub unsafe fn new_19b4(f: *mut HashKey_Hash_Int32ShiftRight_ptr_1_0) -> Self { Self::new_3312(in_place, f) }

    #[inline]
    pub unsafe fn new_af63(f: *mut HashKey_Hash_5958) -> Self { Self::new_78ed(in_place, f) }

    #[inline]
    pub unsafe fn new_17cd(f: *mut HashKey_Hash_Int32Subtract_ptr_1_0) -> Self { Self::new_0b3d(in_place, f) }

    #[inline]
    pub unsafe fn new_4ad2(f: *mut HashKey_Hash_7145) -> Self { Self::new_aeba(in_place, f) }

    #[inline]
    pub unsafe fn new_cea7(f: *mut HashKey_Hash_Int32ToBoolean_ptr_1_0) -> Self { Self::new_ffc4(in_place, f) }

    #[inline]
    pub unsafe fn new_2fc8(f: *mut HashKey_Hash_Int32ToNumber_ptr_1_0) -> Self { Self::new_ab24(in_place, f) }

    #[inline]
    pub unsafe fn new_3d68(f: *mut HashKey_Hash_Int32ToString_ptr_1_0) -> Self { Self::new_0c4b(in_place, f) }

    #[inline]
    pub unsafe fn new_dc19(f: *mut HashKey_Hash_Int32ToUint8Clamped_ptr_1_0) -> Self { Self::new_f637(in_place, f) }

    #[inline]
    pub unsafe fn new_8058(f: *mut HashKey_Hash_IntPtrConstant_ptr_1_0) -> Self { Self::new_cd14(in_place, f) }

    #[inline]
    pub unsafe fn new_7e3c(f: *mut HashKey_Hash_IntPtrToBoolean_ptr_1_0) -> Self { Self::new_9f5b(in_place, f) }

    #[inline]
    pub unsafe fn new_8767(f: *mut HashKey_Hash_IntPtrToNumber_ptr_1_0) -> Self { Self::new_3684(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Jump_ptr_1_0_void(f: *mut HashKey_Hash_Jump_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Jump_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_5f17(f: *mut HashKey_Hash_JumpLoop_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_JumpLoop_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d975(f: *mut HashKey_Hash_LoadContextSlot_ptr_1_0) -> Self { Self::new_6757(in_place, f) }

    #[inline]
    pub unsafe fn new_a7de(f: *mut HashKey_Hash_3d57) -> Self { Self::new_c16f(in_place, f) }

    #[inline]
    pub unsafe fn new_9a87(f: *mut HashKey_Hash_743b) -> Self { Self::new_a1df(in_place, f) }

    #[inline]
    pub unsafe fn new_fe02(f: *mut HashKey_Hash_75ee) -> Self { Self::new_5006(in_place, f) }

    #[inline]
    pub unsafe fn new_1d46(f: *mut HashKey_Hash_LoadDictionaryField_ptr_1_0) -> Self { Self::new_d71d(in_place, f) }

    #[inline]
    pub unsafe fn new_c301(f: *mut HashKey_Hash_9963) -> Self { Self::new_2e43(in_place, f) }

    #[inline]
    pub unsafe fn new_da0b(f: *mut HashKey_Hash_2283) -> Self { Self::new_b1c5(in_place, f) }

    #[inline]
    pub unsafe fn new_a35d(f: *mut HashKey_Hash_5746) -> Self { Self::new_06b9(in_place, f) }

    #[inline]
    pub unsafe fn new_0966(f: *mut HashKey_Hash_LoadEnumCacheLength_ptr_1_0) -> Self { Self::new_7dd4(in_place, f) }

    #[inline]
    pub unsafe fn new_913c(f: *mut HashKey_Hash_0e9a) -> Self { Self::new_6efb(in_place, f) }

    #[inline]
    pub unsafe fn new_e301(f: *mut HashKey_Hash_cf4b) -> Self { Self::new_3468_HashKey_Hash_cf4b_ref(in_place, f) }

    #[inline]
    pub unsafe fn new_f201(f: *mut HashKey_Hash_LoadFloat64_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_LoadFloat64_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_9ff7(f: *mut HashKey_Hash_LoadGlobal_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_LoadGlobal_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_e138(f: *mut HashKey_Hash_d3ea) -> Self { Self::new_2df7(in_place, f) }

    #[inline]
    pub unsafe fn new_dfef(f: *mut HashKey_Hash_LoadInt32_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_LoadInt32_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_3033(f: *mut HashKey_Hash_58f8) -> Self { Self::new_8391(in_place, f) }

    #[inline]
    pub unsafe fn new_323d(f: *mut HashKey_Hash_496f) -> Self { Self::new_fd8b(in_place, f) }

    #[inline]
    pub unsafe fn new_9728_HashKey_Hash_LoadNamedGeneric_ptr_1_0_ref(
        f: *mut HashKey_Hash_LoadNamedGeneric_ptr_1_0,
    ) -> Self {
        Self::new_7699(in_place, f)
    }

    #[inline]
    pub unsafe fn new_2775(f: *mut HashKey_Hash_05a1) -> Self { Self::new_9ce2(in_place, f) }

    #[inline]
    pub unsafe fn new_6e70(f: *mut HashKey_Hash_f6d3) -> Self { Self::new_ce0f(in_place, f) }

    #[inline]
    pub unsafe fn new_3830(f: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4) -> Self {
        Self::new_be68(in_place, f)
    }

    #[inline]
    pub unsafe fn new_2a78(f: *mut HashKey_Hash_ff29) -> Self { Self::new_39f0(in_place, f) }

    #[inline]
    pub unsafe fn new_0fb3(f: *mut HashKey_Hash_f44b) -> Self { Self::new_e5c9(in_place, f) }

    #[inline]
    pub unsafe fn new_0a3b(f: *mut HashKey_Hash_09ae) -> Self { Self::new_6de9(in_place, f) }

    #[inline]
    pub unsafe fn new_3b88(f: *mut HashKey_Hash_75d3) -> Self { Self::new_2831(in_place, f) }

    #[inline]
    pub unsafe fn new_9f53(f: *mut HashKey_Hash_9b15) -> Self { Self::new_770c(in_place, f) }

    #[inline]
    pub unsafe fn new_7252(f: *mut HashKey_Hash_LogicalNot_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_LogicalNot_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_4303(f: *mut HashKey_Hash_7e5d) -> Self { Self::new_85fd(in_place, f) }

    #[inline]
    pub unsafe fn new_2586(f: *mut HashKey_Hash_MapPrototypeGet_ptr_1_0) -> Self { Self::new_ebd2(in_place, f) }

    #[inline]
    pub unsafe fn new_418f(f: *mut HashKey_Hash_d7d3) -> Self { Self::new_fd79(in_place, f) }

    #[inline]
    pub unsafe fn new_6460(f: *mut HashKey_Hash_8f59) -> Self { Self::new_1456(in_place, f) }

    #[inline]
    pub unsafe fn new_ebe0(f: *mut HashKey_Hash_MigrateMapIfNeeded_ptr_1_0) -> Self { Self::new_0243(in_place, f) }

    #[inline]
    pub unsafe fn new_2db1(f: *mut HashKey_Hash_NewConsString_ptr_1_0) -> Self { Self::new_9a62(in_place, f) }

    #[inline]
    pub unsafe fn new_8dd5(f: *mut HashKey_Hash_NumberToString_ptr_1_0) -> Self { Self::new_aea6(in_place, f) }

    #[inline]
    pub unsafe fn new_5905(f: *mut HashKey_Hash_ObjectIsArray_ptr_1_0) -> Self { Self::new_a352(in_place, f) }

    #[inline]
    pub unsafe fn new_61d4(f: *mut HashKey_Hash_ProcessWasmArgument_ptr_1_0) -> Self { Self::new_9804(in_place, f) }

    #[inline]
    pub unsafe fn new_7a46(f: *mut HashKey_Hash_876d) -> Self { Self::new_80e9(in_place, f) }

    #[inline]
    pub unsafe fn new_fc0a(f: *mut HashKey_Hash_75e8) -> Self { Self::new_6df0(in_place, f) }

    #[inline]
    pub unsafe fn new_0272(f: *mut HashKey_Hash_RegisterInput_ptr_1_0) -> Self { Self::new_6522(in_place, f) }

    #[inline]
    pub unsafe fn new_633c(f: *mut HashKey_Hash_RestLength_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_RestLength_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Retain_ptr_1_0_void(f: *mut HashKey_Hash_Retain_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Retain_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Return_ptr_1_0_void(f: *mut HashKey_Hash_Return_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Return_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d191(f: *mut HashKey_Hash_ReturnedValue_ptr_1_0) -> Self { Self::new_bfcd(in_place, f) }

    #[inline]
    pub unsafe fn new_14a0(f: *mut HashKey_Hash_RootConstant_ptr_1_0) -> Self { Self::new_cc4d(in_place, f) }

    #[inline]
    pub unsafe fn new_8ac8(f: *mut HashKey_Hash_65c4) -> Self { Self::new_0dea(in_place, f) }

    #[inline]
    pub unsafe fn new_53e6(f: *mut HashKey_Hash_SetKeyedGeneric_ptr_1_0) -> Self { Self::new_21f3(in_place, f) }

    #[inline]
    pub unsafe fn new_a53c(f: *mut HashKey_Hash_SetNamedGeneric_ptr_1_0) -> Self { Self::new_fd48(in_place, f) }

    #[inline]
    pub unsafe fn new_f550(f: *mut HashKey_Hash_SetPendingMessage_ptr_1_0) -> Self { Self::new_0d1f(in_place, f) }

    #[inline]
    pub unsafe fn new_a58e(f: *mut HashKey_Hash_SetPrototypeHas_ptr_1_0) -> Self { Self::new_de24(in_place, f) }

    #[inline]
    pub unsafe fn new_3c75(f: *mut HashKey_Hash_SmiConstant_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_SmiConstant_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_2bd5(f: *mut HashKey_Hash_SmiToString_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_SmiToString_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_ff56(f: *mut HashKey_Hash_a9dc) -> Self { Self::new_9491(in_place, f) }

    #[inline]
    pub unsafe fn new_9201(f: *mut HashKey_Hash_11e3) -> Self { Self::new_f044(in_place, f) }

    #[inline]
    pub unsafe fn new_5e89(f: *mut HashKey_Hash_f7d6) -> Self { Self::new_a99c(in_place, f) }

    #[inline]
    pub unsafe fn new_f028(f: *mut HashKey_Hash_b218) -> Self { Self::new_1639(in_place, f) }

    #[inline]
    pub unsafe fn new_7691(f: *mut HashKey_Hash_77ee) -> Self { Self::new_7eff(in_place, f) }

    #[inline]
    pub unsafe fn new_8d1e(f: *mut HashKey_Hash_ab4e) -> Self { Self::new_6938(in_place, f) }

    #[inline]
    pub unsafe fn new_1854(f: *mut HashKey_Hash_789b) -> Self { Self::new_0ab5(in_place, f) }

    #[inline]
    pub unsafe fn new_f47f(f: *mut HashKey_Hash_9445) -> Self { Self::new_dd8b(in_place, f) }

    #[inline]
    pub unsafe fn new_ce0c(f: *mut HashKey_Hash_6a3e) -> Self { Self::new_41db(in_place, f) }

    #[inline]
    pub unsafe fn new_439c(f: *mut HashKey_Hash_StoreFloat64_ptr_1_0) -> Self { Self::new_39d8(in_place, f) }

    #[inline]
    pub unsafe fn new_4661(f: *mut HashKey_Hash_c6c4) -> Self { Self::new_e418(in_place, f) }

    #[inline]
    pub unsafe fn new_81f2(f: *mut HashKey_Hash_StoreGlobal_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_StoreGlobal_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_179c(f: *mut HashKey_Hash_9ab0) -> Self { Self::new_9bab(in_place, f) }

    #[inline]
    pub unsafe fn new_11ec(f: *mut HashKey_Hash_StoreInt32_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_StoreInt32_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_db37(f: *mut HashKey_Hash_a94a) -> Self { Self::new_a429(in_place, f) }

    #[inline]
    pub unsafe fn new_aa5c(f: *mut HashKey_Hash_8440) -> Self { Self::new_9d71(in_place, f) }

    #[inline]
    pub unsafe fn new_c46e(f: *mut HashKey_Hash_1bc7) -> Self { Self::new_390a(in_place, f) }

    #[inline]
    pub unsafe fn new_5ab2(f: *mut HashKey_Hash_1367) -> Self { Self::new_6a5f(in_place, f) }

    #[inline]
    pub unsafe fn new_820b(f: *mut HashKey_Hash_StoreMap_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_StoreMap_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_59ff(f: *mut HashKey_Hash_StoreSmiContextCell_ptr_1_0) -> Self { Self::new_dabe(in_place, f) }

    #[inline]
    pub unsafe fn new_6650(f: *mut HashKey_Hash_1817) -> Self { Self::new_69d2(in_place, f) }

    #[inline]
    pub unsafe fn new_f68c(f: *mut HashKey_Hash_88ad) -> Self { Self::new_73e5(in_place, f) }

    #[inline]
    pub unsafe fn new_f541(f: *mut HashKey_Hash_e4ff) -> Self { Self::new_f972(in_place, f) }

    #[inline]
    pub unsafe fn new_cd0f(f: *mut HashKey_Hash_StringAt_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_StringAt_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_a8c9(f: *mut HashKey_Hash_StringConcat_ptr_1_0) -> Self { Self::new_fb24(in_place, f) }

    #[inline]
    pub unsafe fn new_e816(f: *mut HashKey_Hash_StringEqual_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_StringEqual_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_93fc(f: *mut HashKey_Hash_StringIndexOf_ptr_1_0) -> Self { Self::new_6319(in_place, f) }

    #[inline]
    pub unsafe fn new_6244(f: *mut HashKey_Hash_StringLength_ptr_1_0) -> Self { Self::new_d0b9(in_place, f) }

    #[inline]
    pub unsafe fn new_4e4c(f: *mut HashKey_Hash_a507) -> Self { Self::new_eef1(in_place, f) }

    #[inline]
    pub unsafe fn new_f3cc(f: *mut HashKey_Hash_StringSlice_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_StringSlice_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_f7cc(f: *mut HashKey_Hash_StringSubstring_ptr_1_0) -> Self { Self::new_d150(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Switch_ptr_1_0_void(f: *mut HashKey_Hash_Switch_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Switch_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_b6d5(f: *mut HashKey_Hash_901d) -> Self { Self::new_3183(in_place, f) }

    #[inline]
    pub unsafe fn new_d716(f: *mut HashKey_Hash_TaggedEqual_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_TaggedEqual_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_7153(f: *mut HashKey_Hash_TaggedIndexConstant_ptr_1_0) -> Self { Self::new_67c9(in_place, f) }

    #[inline]
    pub unsafe fn new_c753(f: *mut HashKey_Hash_TaggedNotEqual_ptr_1_0) -> Self { Self::new_facb(in_place, f) }

    #[inline]
    pub unsafe fn new_3e56(f: *mut HashKey_Hash_TestInstanceOf_ptr_1_0) -> Self { Self::new_9969(in_place, f) }

    #[inline]
    pub unsafe fn new_17bf(f: *mut HashKey_Hash_TestTypeOf_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_TestTypeOf_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_7dbc(f: *mut HashKey_Hash_TestUndetectable_ptr_1_0) -> Self { Self::new_9a7e(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Throw_ptr_1_0_void(f: *mut HashKey_Hash_Throw_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Throw_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_eae6(f: *mut HashKey_Hash_ThrowIfNotCallable_ptr_1_0) -> Self { Self::new_b283(in_place, f) }

    #[inline]
    pub unsafe fn new_3914(f: *mut HashKey_Hash_bfcc) -> Self { Self::new_d66d(in_place, f) }

    #[inline]
    pub unsafe fn new_a379(f: *mut HashKey_Hash_c3d4) -> Self { Self::new_4a6a(in_place, f) }

    #[inline]
    pub unsafe fn new_b65e(f: *mut HashKey_Hash_7a0e) -> Self { Self::new_11c8(in_place, f) }

    #[inline]
    pub unsafe fn new_9546(f: *mut HashKey_Hash_f4e9) -> Self { Self::new_b056(in_place, f) }

    #[inline]
    pub unsafe fn new_efc0(f: *mut HashKey_Hash_ToBoolean_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_ToBoolean_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_b137(f: *mut HashKey_Hash_ToBooleanLogicalNot_ptr_1_0) -> Self { Self::new_a85f(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_ToName_ptr_1_0_void(f: *mut HashKey_Hash_ToName_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_ToName_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_a69c(f: *mut HashKey_Hash_ToNumberOrNumeric_ptr_1_0) -> Self { Self::new_e355(in_place, f) }

    #[inline]
    pub unsafe fn new_dde6(f: *mut HashKey_Hash_ToObject_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_ToObject_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_c439(f: *mut HashKey_Hash_ToString_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_ToString_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_b16d(f: *mut HashKey_Hash_e137) -> Self { Self::new_4aa5(in_place, f) }

    #[inline]
    pub unsafe fn new_84ac(f: *mut HashKey_Hash_0ef8) -> Self { Self::new_f53f(in_place, f) }

    #[inline]
    pub unsafe fn new_c834(f: *mut HashKey_Hash_4afa) -> Self { Self::new_132a(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_Trap_ptr_1_0_void(f: *mut HashKey_Hash_Trap_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_Trap_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_7a79(f: *mut HashKey_Hash_6f2c) -> Self { Self::new_7ec8(in_place, f) }

    #[inline]
    pub unsafe fn new_770e(f: *mut HashKey_Hash_8377) -> Self { Self::new_9ca5(in_place, f) }

    #[inline]
    pub unsafe fn new_cd8f(f: *mut HashKey_Hash_79b9) -> Self { Self::new_e816_in_place_t(in_place, f) }

    #[inline]
    pub unsafe fn new_ab1b(f: *mut HashKey_Hash_3710) -> Self { Self::new_9d8e(in_place, f) }

    #[inline]
    pub unsafe fn new_8718(f: *mut HashKey_Hash_30c5) -> Self { Self::new_e4d6(in_place, f) }

    #[inline]
    pub unsafe fn new_5e51(f: *mut HashKey_Hash_c041) -> Self { Self::new_b53f(in_place, f) }

    #[inline]
    pub unsafe fn new_dac8(f: *mut HashKey_Hash_e533) -> Self { Self::new_4672(in_place, f) }

    #[inline]
    pub unsafe fn new_a4cd(f: *mut HashKey_Hash_e8bf) -> Self { Self::new_33a5(in_place, f) }

    #[inline]
    pub unsafe fn new_61f8(f: *mut HashKey_Hash_ef65) -> Self { Self::new_0d43(in_place, f) }

    #[inline]
    pub unsafe fn new_0495(f: *mut HashKey_Hash_TrustedConstant_ptr_1_0) -> Self { Self::new_43fb(in_place, f) }

    #[inline]
    pub unsafe fn new_179a(f: *mut HashKey_Hash_43ad) -> Self { Self::new_1844(in_place, f) }

    #[inline]
    pub unsafe fn new_6cbf(f: *mut HashKey_Hash_Uint32Constant_ptr_1_0) -> Self { Self::new_2713(in_place, f) }

    #[inline]
    pub unsafe fn new_95a7(f: *mut HashKey_Hash_Uint32ToNumber_ptr_1_0) -> Self { Self::new_d551(in_place, f) }

    #[inline]
    pub unsafe fn new_b2b1(f: *mut HashKey_Hash_db35) -> Self { Self::new_d689(in_place, f) }

    #[inline]
    pub unsafe fn new_cf96(f: *mut HashKey_Hash_8a1e) -> Self { Self::new_3315(in_place, f) }

    #[inline]
    pub unsafe fn new_058d(f: *mut HashKey_Hash_d6f9) -> Self { Self::new_0d7c(in_place, f) }

    #[inline]
    pub unsafe fn new_9a0b(f: *mut HashKey_Hash_1082) -> Self { Self::new_1efa(in_place, f) }

    #[inline]
    pub unsafe fn new_a672(f: *mut HashKey_Hash_455f) -> Self { Self::new_17d0(in_place, f) }

    #[inline]
    pub unsafe fn new_880a(f: *mut HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0) -> Self { Self::new_a572(in_place, f) }

    #[inline]
    pub unsafe fn new_1199(f: *mut HashKey_Hash_10c6) -> Self { Self::new_38a1(in_place, f) }

    #[inline]
    pub unsafe fn new_116b(f: *mut HashKey_Hash_6b5d) -> Self { Self::new_8b51(in_place, f) }

    #[inline]
    pub unsafe fn new_9254(f: *mut HashKey_Hash_413b) -> Self { Self::new_09b3(in_place, f) }

    #[inline]
    pub unsafe fn new_4c9e(f: *mut HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0) -> Self { Self::new_2c19(in_place, f) }

    #[inline]
    pub unsafe fn new_2e4b(f: *mut HashKey_Hash_1650) -> Self { Self::new_802a(in_place, f) }

    #[inline]
    pub unsafe fn new_d71f(f: *mut HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0) -> Self { Self::new_6de1(in_place, f) }

    #[inline]
    pub unsafe fn new_8ec7(f: *mut HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0) -> Self { Self::new_c015(in_place, f) }

    #[inline]
    pub unsafe fn new_85ec(f: *mut HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0) -> Self { Self::new_7c00(in_place, f) }

    #[inline]
    pub unsafe fn new_33a4(f: *mut HashKey_Hash_UnsafeSmiUntag_ptr_1_0) -> Self { Self::new_387b(in_place, f) }

    #[inline]
    pub unsafe fn new_0f3c(f: *mut HashKey_Hash_UnwrapStringWrapper_ptr_1_0) -> Self { Self::new_2f54(in_place, f) }

    #[inline]
    pub unsafe fn new_5848(f: *mut HashKey_Hash_UpdateJSArrayLength_ptr_1_0) -> Self { Self::new_0102(in_place, f) }

    #[inline]
    pub unsafe fn new_c3ec(f: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d) -> Self {
        Self::new_afca(in_place, f)
    }

    #[inline]
    pub unsafe fn new_a786(f: *mut HashKey_Hash_WeakMapPrototypeGet_ptr_1_0) -> Self { Self::new_078c(in_place, f) }

    #[inline]
    pub unsafe fn absl_new_HashKey_Hash_Phi_ptr_1_0_void_HashKey_Hash_Phi_ptr_1_0_ref_111_807cf(
        f: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_700d5,
    ) -> Self {
        Self::absl_new_HashKey_Hash_Phi_ptr_1_0_in_place_t_HashKey_Hash_Phi_ptr_1_0_ref_99_3532b(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_HashKey_Hash_Phi_ptr_1_0_void_HashKey_Hash_Phi_ptr_1_0_ref_111_c791c(
        f: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_63fad,
    ) -> Self {
        Self::absl_new_HashKey_Hash_Phi_ptr_1_0_in_place_t_HashKey_Hash_Phi_ptr_1_0_ref_99_a86db(in_place, f)
    }

    #[inline]
    pub unsafe fn new_8d5b(f: *mut HashKey_Hash_ValueNode_ptr_1_0) -> Self {
        Self::new_HashKey_Hash_ValueNode_ptr_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_d2ce(f: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328) -> Self {
        Self::new_a1ec(in_place, f)
    }

    #[inline]
    pub unsafe fn new_434d(f: *mut HashKey_StringHash_string_view_1_0) -> Self { Self::new_26f5(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_i32_i32_1_0_void(f: *mut HashKey_Hash_i32_i32_1_0) -> Self {
        Self::new_HashKey_Hash_i32_i32_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_189d(f: *mut HashKey_d41a) -> Self { Self::new_552a(in_place, f) }

    #[inline]
    pub unsafe fn new_HashKey_Hash_u32_u32_1_0_void(f: *mut HashKey_Hash_u32_u32_1_0) -> Self {
        Self::new_HashKey_Hash_u32_u32_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_5c92(f: *mut HashKey_Hash_usize_usize_1_0) -> Self {
        Self::new_HashKey_Hash_usize_usize_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_6675(f: *mut HashKey_96a3) -> Self { Self::new_f46b(in_place, f) }

    #[inline]
    pub unsafe fn new_d3c9(f: *mut HashKey_Hash_BlockIndex_BlockIndex_1_0) -> Self { Self::new_8082(in_place, f) }

    #[inline]
    pub unsafe fn new_29d5(f: *mut HashKey_d413) -> Self { Self::new_1bce(in_place, f) }

    #[inline]
    pub unsafe fn new_c381(f: *mut HashKey_Hash_OpIndex_OpIndex_1_0) -> Self {
        Self::new_HashKey_Hash_OpIndex_OpIndex_1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_6b9d(f: *mut HashKey_Hash_V_String__V_String__1_0) -> Self { Self::new_9c8a(in_place, f) }

    #[inline]
    pub unsafe fn new_b3c8(f: *mut HashKey_Hash_V_None__V_None__1_0) -> Self {
        Self::new_HashKey_Hash_V_None__V_None__1_0(in_place, f)
    }

    #[inline]
    pub unsafe fn new_bb93(f: *mut HashKey_Hash_ObjectField_ObjectField_1_0) -> Self { Self::new_eab8(in_place, f) }

    #[inline]
    pub unsafe fn new_8f3f(f: *mut HashKey_8aa7) -> Self { Self::new_7f68(in_place, f) }

    #[inline]
    pub unsafe fn new_9c06(f: *mut HashKey_e0ec) -> Self { Self::new_dd70(in_place, f) }

    #[inline]
    pub unsafe fn new_9a3b(f: *mut HashKey_Hasher_c28c) -> Self { Self::new_8601(in_place, f) }

    #[inline]
    pub unsafe fn new_8f42(f: *mut HashKey_Hasher_93d2) -> Self { Self::new_3bf4(in_place, f) }

    #[inline]
    pub unsafe fn new_873b(f: *mut HashKey_Hasher_Tagged_ExternalString_0_8) -> Self { Self::new_c6d7(in_place, f) }

    #[inline]
    pub unsafe fn new_37b6(f: *mut HashKey_Hasher_Tagged_HeapObject_0_8) -> Self { Self::new_b02e(in_place, f) }

    #[inline]
    pub unsafe fn new_4f03(f: *mut HashKey_Hasher_Tagged_JSObject_0_8) -> Self { Self::new_379f(in_place, f) }

    #[inline]
    pub unsafe fn new_a123(f: *mut HashKey_Hasher_Tagged_String__0_8) -> Self { Self::new_10f7(in_place, f) }
}

impl absl_FunctionRef_fn_c4602 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_7d686(
        f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0e761(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_72bbc(
        f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_afdd6(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_3d487(
        f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f057d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_0b54d(
        f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f8fef(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_196dc(
        f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_11044(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_40485(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ba72c(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_19e0b(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_609cf(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_9d23b(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c97b5(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6a707(
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_aa3c1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1c9f4(
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_921f0(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1bab3(
        f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a365d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_822b1(
        f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bab4e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_63ccf(
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d7515(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_050f3(
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b4ac3(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_15f45(
        f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0aea0(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_657f4(
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0d6b0(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6c6e7(
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e7250(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a2be9(
        f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5e604(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a196f(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0b4ca(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_989d2(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_47978(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_078ca(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ab9a8(in_place, f)
    }
}

impl absl_FunctionRef_fn_b749b {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_c2dab(
        f: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_7a633(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d4fa8(
        f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bc67d(in_place, f)
    }
}

impl absl_FunctionRef_fn_ef926 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_e5564(
        f: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_af552(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_03c7c(
        f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d46be(in_place, f)
    }
}

impl absl_FunctionRef_fn_279b1 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_98ba1(
        f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_fb220(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6e8e0(
        f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_dad1f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_fe7cc(
        f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_60938(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1b9c9(
        f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_10409(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_34316(
        f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_79612(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1986f(
        f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4fc1e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1abf5(
        f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_67a63(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d0f71(
        f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_42ad9(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6d012(
        f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_aae94(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_9052d(
        f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_21630(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_588ad(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c1677(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_222ca(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3c7e7(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_b378b(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b5a12(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_255f4(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_efcec(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_7c1fa(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_06ae1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_32039(
        f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_313d9(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_86f16(
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f82db(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_54f98(
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bf725(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_da078(
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9fea8(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_3286b(
        f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a151d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_c8aa8(
        f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0b42e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_ee152(
        f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9c081(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_b931d(
        f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d81ac(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_ab4c5(
        f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_2bac1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_2cb0e(
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_df809(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f9f76(
        f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4abc3(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_7001e(
        f: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_37b0c(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_00ea9(
        f: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c9b6a(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1dc66(
        f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3d11d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_b8b6e(
        f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9bd5c(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a730c(
        f: *const MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8719e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_c6867(
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_45efa(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_351a6(
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9a4c9(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f2862(
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ec819(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_fbbf1(
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e6e50(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6e225(
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_6a404(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_5943b(
        f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_01152(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_2cc17(
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_194f5(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a8ff9(
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f5400(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_edfd9(
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_59940(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a2df4(
        f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8f364(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_ff04a(
        f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ba2dc(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6b298(
        f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bae9f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f473d(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_54efc(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_13578(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_be302(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d3f83(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b3699(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a0227(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d6921(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f675b(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f7cf9(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_84c32(
        f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d51c1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_c5ce7(
        f: *const MaglevGraphBuilder_VisitSetPrivateField_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_31094(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_3b7da(
        f: *const MaglevGraphBuilder_VisitSetKeyedProperty_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3bd6a(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_04155(
        f: *const MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_01ba7(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_4962f(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_38e1a(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_4c419(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_77040(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_9a7b1(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_81a51(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_58d42(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a46f3(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_91ff6(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d7b8d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_44bba(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_86c0d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d3716(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a05e2(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f6a2c(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e39f8(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_df3ab(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_db192(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d990d(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ef5d9(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a7d63(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d2c3f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_38144(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0fc04d5c5ab32d9e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_79caa(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5800d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_11cd8(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3255b(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6cac4(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ded32(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d5130(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e58f1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_09e61(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c588a(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_79d9e(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0a407(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d29dd(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8f02e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_8f58b(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_abf9f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d8718(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_35217(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1fa7b(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_48119(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a6ff1(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_543e1(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_56b47(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a8f17(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_4efc3(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_21580(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a0658(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_52acc(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_928fe(
        f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4f5ba(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6d6d5(
        f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bdb2e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6cb36(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_e62e2(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_817dd(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_bd405(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_5327a(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_9155a(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_dac5f(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_28589(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_fb114(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c3821(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_7736a(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_753d7(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_8bdff(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_21d6b(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_892da(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c554f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_4e6f0(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a9ee5(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_e391c(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d2daa(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a3a51(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_60eed(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_14c66(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b7800(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_2ebc0(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_62f25(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a7f60(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_34260(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_cb503(
        f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_94612(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_c6c79(
        f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_da73c(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_a9449(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a29b4(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_b5fc8(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d4164(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_c6617(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_71c35(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d2bc1(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_5cbc2(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_07a6e(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_07928(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_ce560(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b3f27(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_cfa08(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a366f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_428e3(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_2c274(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_fc42d(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ec41f(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_0fa21(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_7fb57(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_9363a(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_f579d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_e1afa(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_58b55(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_ec8df(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_662e2d1750432d9e(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_e6802(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_b33c6(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_ac2cf(
        f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_50087(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_c187d(
        f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_770da(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d8b97(f: *const MaglevGraphBuilder_Lambda_1172) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d12cf(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_f106d(f: *const MaglevGraphBuilder_Lambda_1182) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_8f126(in_place, f)
    }
}

impl absl_FunctionRef_fn_eae47 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_28f0c(
        f: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_ce5af(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_af6ab(
        f: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c37e4(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_01fd4(
        f: *const MaglevGraphOptimizer_VisitCall_Lambda_1724,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_138f0(in_place, f)
    }
}

impl absl_FunctionRef_fn_97513 {
    #[inline]
    pub unsafe fn new_Lambda_ref_void(f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908) -> Self {
        Self::new_Lambda_ref(in_place, f)
    }
}

impl absl_FunctionRef_fn_c8a8f {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_0bfd0(
        f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_3b59d(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_e643d(
        f: *const MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_048bc(in_place, f)
    }
}

impl absl_FunctionRef_fn_22b1b {
    #[inline]
    pub unsafe fn new_Lambda_void(f: *mut HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda) -> Self {
        Self::new_Lambda(in_place, f)
    }
}

impl absl_FunctionRef_fn_4df43 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_5544e(
        f: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_cde09(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_77d63(
        f: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_4c435(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_3ea93(
        f: *const StackMemory_IterateWasmFXRoots_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_835b2(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_adc33(
        f: *const GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a947b(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_59caf(
        f: *const GetBufferSizeAndAlignmentFor_ValueType_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_d2640(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_276bc(
        f: *const TurboshaftGraphBuildingInterface_ContBind_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_90148(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_6662f(
        f: *const TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_0f586(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_bdcd3(
        f: *const TurboshaftGraphBuildingInterface_Resume_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_45f03(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_ffd55(
        f: *const TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_07db3(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d39dd(
        f: *const TurboshaftGraphBuildingInterface_Switch_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_65b69(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_d0aa1(
        f: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_a99a8(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_48e7d(
        f: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_6d032(in_place, f)
    }
}

impl absl_FunctionRef_fn_3f958 {
    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_418a3(
        f: *const RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_c3f08(in_place, f)
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_ref_void_Lambda_ref_111_1a8a7(
        f: *const RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756,
    ) -> Self {
        Self::absl_new_Lambda_ref_in_place_t_Lambda_ref_99_71bf3(in_place, f)
    }
}

impl absl_FunctionRef_fn_17741 {
    // Call the underlying object.
    #[inline]
    pub unsafe fn call(self) -> bool { rt::known(self.invoker_)(rt::same_bytes(self.ptr_)) }
}

impl absl_FunctionRef_fn_b6fa5 {
    #[inline]
    pub unsafe fn call(self, args: *mut ValueNode) -> bool { rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args) }
}

impl absl_FunctionRef_fn_c4602 {
    #[inline]
    pub unsafe fn call(self, args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder) -> BranchResult {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args)
    }
}

impl absl_FunctionRef_fn_b749b {
    #[inline]
    pub unsafe fn call(
        ret: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
        this: Self,
        args: JSFunctionRef,
        args_2: *mut ValueNode,
        args_3: *mut ValueNode,
        args_4: *mut ValueNode,
        args_5: *mut ValueNode,
        args_6: *mut ValueNode,
        args_7: *mut ValueNode,
    ) {
        rt::known(this.invoker_)(
            ret,
            rt::same_bytes(this.ptr_),
            rt::same_bytes(args),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }
}

impl absl_FunctionRef_fn_ef926 {
    #[inline]
    pub unsafe fn call(
        ret: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
        this: Self,
        args: JSFunctionRef,
        args_2: *mut ValueNode,
        args_3: *mut ValueNode,
        args_4: *mut ValueNode,
        args_5: *mut ValueNode,
        args_6: *mut ValueNode,
        args_7: *mut ValueNode,
    ) {
        rt::known(this.invoker_)(
            ret,
            rt::same_bytes(this.ptr_),
            rt::same_bytes(args),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }
}

impl absl_FunctionRef_fn_279b1 {
    #[inline]
    pub unsafe fn call(self) -> ReduceResult { rt::known(self.invoker_)(rt::same_bytes(self.ptr_)) }
}

impl absl_FunctionRef_fn_eae47 {
    #[inline]
    pub unsafe fn call(self, args: i32) -> ReduceResult { rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args) }
}

impl absl_FunctionRef_fn_97513 {
    #[inline]
    pub unsafe fn call(self, args: *mut ValueNode) -> ReduceResult {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args)
    }
}

impl absl_FunctionRef_fn_c8a8f {
    #[inline]
    pub unsafe fn call(self, args: *mut ValueNode, args_2: *mut ValueNode) -> ReduceResult {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args, args_2)
    }
}

impl absl_FunctionRef_fn_ebb7a {
    #[inline]
    pub unsafe fn call(self, args: u32) { rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args); }
}

impl absl_FunctionRef_fn_4df43 {
    #[inline]
    pub unsafe fn call(self, args: usize, args_2: i32) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), args, args_2);
    }
}

impl absl_FunctionRef_fn_3f958 {
    #[inline]
    pub unsafe fn call(self, args: Register, args_2: Register) {
        rt::known(self.invoker_)(rt::same_bytes(self.ptr_), rt::same_bytes(args), rt::same_bytes(args_2));
    }
}
