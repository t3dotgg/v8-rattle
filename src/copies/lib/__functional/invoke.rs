// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/invoke.h

use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::less;
use crate::src::api::api::Isolate_RetryCustomAllocate_Lambda;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::heap_refs::JSFunctionRef;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_0d50f,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_11e10,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_16e41,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_29a1a,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_32343,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_36464,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_3e652,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_48b9f,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_5d039,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_6301a,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_67e21,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_784f8,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_81426,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_81e4a,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_88ae4,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_89ea3,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_bcbf5,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_d864d,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_d9cd4,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_e0a9c,
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_f8556,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_00945, __Cr___invoke_Lambda_ref_Lambda_ref_88_03979,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_09f26, __Cr___invoke_Lambda_ref_Lambda_ref_88_0bd44,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_0e7b3, __Cr___invoke_Lambda_ref_Lambda_ref_88_1218f,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_19481, __Cr___invoke_Lambda_ref_Lambda_ref_88_1d815,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_1d89c, __Cr___invoke_Lambda_ref_Lambda_ref_88_1f54f,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_1fbe2, __Cr___invoke_Lambda_ref_Lambda_ref_88_22cb0,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2609d, __Cr___invoke_Lambda_ref_Lambda_ref_88_297d0,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2aaee, __Cr___invoke_Lambda_ref_Lambda_ref_88_2ce25,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2ced7, __Cr___invoke_Lambda_ref_Lambda_ref_88_2f391,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_32083, __Cr___invoke_Lambda_ref_Lambda_ref_88_370e2,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_3837d, __Cr___invoke_Lambda_ref_Lambda_ref_88_3aacf,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_3f290, __Cr___invoke_Lambda_ref_Lambda_ref_88_4114b,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_41ef9, __Cr___invoke_Lambda_ref_Lambda_ref_88_433fa,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_44c03, __Cr___invoke_Lambda_ref_Lambda_ref_88_48e5a,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_49dd0, __Cr___invoke_Lambda_ref_Lambda_ref_88_4ab47,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_4bea7, __Cr___invoke_Lambda_ref_Lambda_ref_88_4c99e,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_52ba8, __Cr___invoke_Lambda_ref_Lambda_ref_88_546ab,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_55087, __Cr___invoke_Lambda_ref_Lambda_ref_88_55945,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_55b6a, __Cr___invoke_Lambda_ref_Lambda_ref_88_59a60,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_59ceb, __Cr___invoke_Lambda_ref_Lambda_ref_88_5b3d1,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d00e, __Cr___invoke_Lambda_ref_Lambda_ref_88_5d534,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d782, __Cr___invoke_Lambda_ref_Lambda_ref_88_5d829,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d85e, __Cr___invoke_Lambda_ref_Lambda_ref_88_5d8cc,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_61ee1, __Cr___invoke_Lambda_ref_Lambda_ref_88_638fc,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_63c33, __Cr___invoke_Lambda_ref_Lambda_ref_88_64c17,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_65534, __Cr___invoke_Lambda_ref_Lambda_ref_88_65a77,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_6a815, __Cr___invoke_Lambda_ref_Lambda_ref_88_6d030,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_6ecbd, __Cr___invoke_Lambda_ref_Lambda_ref_88_6fa00,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_70e26, __Cr___invoke_Lambda_ref_Lambda_ref_88_72ee0,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_76336, __Cr___invoke_Lambda_ref_Lambda_ref_88_77b1f,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_7a240, __Cr___invoke_Lambda_ref_Lambda_ref_88_7e8e2,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_7ef63, __Cr___invoke_Lambda_ref_Lambda_ref_88_807f8,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_81849, __Cr___invoke_Lambda_ref_Lambda_ref_88_81b13,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_82b2e, __Cr___invoke_Lambda_ref_Lambda_ref_88_86590,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_88ff0, __Cr___invoke_Lambda_ref_Lambda_ref_88_8a0e4,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8af0e, __Cr___invoke_Lambda_ref_Lambda_ref_88_8cdc3,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8dd63, __Cr___invoke_Lambda_ref_Lambda_ref_88_8e84d,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8fe58, __Cr___invoke_Lambda_ref_Lambda_ref_88_90718,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_9267a, __Cr___invoke_Lambda_ref_Lambda_ref_88_92ed7,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_975db, __Cr___invoke_Lambda_ref_Lambda_ref_88_a131f,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a478a, __Cr___invoke_Lambda_ref_Lambda_ref_88_a5267,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a5d9c, __Cr___invoke_Lambda_ref_Lambda_ref_88_a671a,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a7c96, __Cr___invoke_Lambda_ref_Lambda_ref_88_a8197,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a85ac, __Cr___invoke_Lambda_ref_Lambda_ref_88_aa1d9,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_ac206, __Cr___invoke_Lambda_ref_Lambda_ref_88_b040a,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_b12b7, __Cr___invoke_Lambda_ref_Lambda_ref_88_b3774,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_b8fe7, __Cr___invoke_Lambda_ref_Lambda_ref_88_b9524,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_bf8eb, __Cr___invoke_Lambda_ref_Lambda_ref_88_c02e9,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c25e9, __Cr___invoke_Lambda_ref_Lambda_ref_88_c45a3,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c46fb, __Cr___invoke_Lambda_ref_Lambda_ref_88_c7ff6,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c887c, __Cr___invoke_Lambda_ref_Lambda_ref_88_cbd4b,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_cf6d2, __Cr___invoke_Lambda_ref_Lambda_ref_88_d5aa2,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_dbe46, __Cr___invoke_Lambda_ref_Lambda_ref_88_dcdb9,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_dd8ee, __Cr___invoke_Lambda_ref_Lambda_ref_88_de6bd,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_df250, __Cr___invoke_Lambda_ref_Lambda_ref_88_df3d0,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e2818, __Cr___invoke_Lambda_ref_Lambda_ref_88_e28b8,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e728a, __Cr___invoke_Lambda_ref_Lambda_ref_88_e8564,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e9415, __Cr___invoke_Lambda_ref_Lambda_ref_88_eac62,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_eae3a, __Cr___invoke_Lambda_ref_Lambda_ref_88_ecf97,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_effa4, __Cr___invoke_Lambda_ref_Lambda_ref_88_f05bc,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_f0eb3, __Cr___invoke_Lambda_ref_Lambda_ref_88_f6b6d,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_f763a, __Cr___invoke_Lambda_ref_Lambda_ref_88_f9d78,
    __Cr___invoke_Lambda_ref_Lambda_ref_88_fbc5d,
    __Cr___invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_88_5ba92,
    __Cr___invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_88_ca993,
    __Cr___invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_88_1f4ca,
    __Cr___invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_88_e72d3,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_2cebf, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_32d09,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_33f5a, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_39963,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_3bdb6, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_41706,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_452b2, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_6efcf,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_81a9d, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_8d691,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a8254, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a9d83,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_ba86f, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_c473e,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_d8625, __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_d8e60,
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_febb8,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_0e198,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_2691c,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_353db,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_44f82,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_59a14,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_61f92,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_86b73,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_a1542,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_ca5ec,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_d09a7,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_d8b72,
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_eaf9b, __invoke_01f2, __invoke_04a1,
    __invoke_04db, __invoke_0505, __invoke_0628, __invoke_06c5, __invoke_06d0, __invoke_0781, __invoke_08de,
    __invoke_0956, __invoke_0980, __invoke_0a53, __invoke_0af7, __invoke_0b52, __invoke_0e1d, __invoke_0e36,
    __invoke_0f3e, __invoke_0f88, __invoke_10b0, __invoke_119b, __invoke_11b5, __invoke_12bf, __invoke_1370,
    __invoke_13ad, __invoke_14f7, __invoke_168b, __invoke_16b8, __invoke_1703, __invoke_174c, __invoke_1754,
    __invoke_1829, __invoke_184c, __invoke_18d7, __invoke_1961, __invoke_19d5, __invoke_1a4d, __invoke_1b69,
    __invoke_1bfd, __invoke_1c1a, __invoke_1cd4, __invoke_1dd2, __invoke_1ee8, __invoke_1f0c, __invoke_1fc1,
    __invoke_1fd9, __invoke_20e2, __invoke_20fe, __invoke_22fe, __invoke_2477, __invoke_26c2, __invoke_26f1,
    __invoke_2926, __invoke_2950, __invoke_2953, __invoke_2a12, __invoke_2a5e, __invoke_2d0e, __invoke_2d14,
    __invoke_2d30, __invoke_2e47, __invoke_2f15, __invoke_2f26, __invoke_2f8a, __invoke_2fa3, __invoke_2fda,
    __invoke_3019, __invoke_3073, __invoke_30a6, __invoke_3111, __invoke_319d, __invoke_31b4, __invoke_31c4,
    __invoke_33c8, __invoke_33fc, __invoke_34d2, __invoke_3531, __invoke_3702, __invoke_3723, __invoke_374d,
    __invoke_37b0, __invoke_3805, __invoke_3866, __invoke_3894, __invoke_389f, __invoke_38c1, __invoke_39cd,
    __invoke_3aa8, __invoke_3b78, __invoke_3c1d, __invoke_3c43, __invoke_3ca0, __invoke_3de2, __invoke_3dff,
    __invoke_3e1e, __invoke_3e3b, __invoke_3e87, __invoke_3f4a, __invoke_3f77, __invoke_407e, __invoke_40b7,
    __invoke_439c, __invoke_4423, __invoke_445b, __invoke_445d, __invoke_44a0, __invoke_4601, __invoke_465d,
    __invoke_4667, __invoke_47a0, __invoke_47dc, __invoke_47eb, __invoke_482c, __invoke_48b1, __invoke_4953,
    __invoke_49f8, __invoke_4afe, __invoke_4b00, __invoke_4b6c, __invoke_4c13, __invoke_4c4c, __invoke_4c96,
    __invoke_4d99, __invoke_4dd7, __invoke_4df2, __invoke_4eda, __invoke_4eec, __invoke_4f11, __invoke_4f17,
    __invoke_4f5e, __invoke_4f69, __invoke_511a, __invoke_525e, __invoke_52a3, __invoke_5311, __invoke_5355,
    __invoke_5365, __invoke_5413, __invoke_564e, __invoke_59e3, __invoke_5a20, __invoke_5a67, __invoke_5b05,
    __invoke_5b11, __invoke_5b4b, __invoke_5bfc, __invoke_5c04, __invoke_5ca9, __invoke_5e96, __invoke_5ec6,
    __invoke_5f9e, __invoke_602f, __invoke_6101, __invoke_6139, __invoke_61e6, __invoke_623d, __invoke_6277,
    __invoke_62bf, __invoke_630b, __invoke_6336, __invoke_6377, __invoke_63f4, __invoke_6463, __invoke_64b3,
    __invoke_6516, __invoke_65af, __invoke_6647, __invoke_6968, __invoke_6983, __invoke_6a2d, __invoke_6a86,
    __invoke_6c0d, __invoke_6c21, __invoke_6c3b, __invoke_6c51, __invoke_6d3d, __invoke_6e5a, __invoke_6f97,
    __invoke_7010, __invoke_7126, __invoke_7148, __invoke_714a, __invoke_7210, __invoke_7216, __invoke_728e,
    __invoke_7299, __invoke_7303, __invoke_7315, __invoke_735d, __invoke_739e, __invoke_73ae, __invoke_73bc,
    __invoke_73cd, __invoke_73f7, __invoke_750b, __invoke_7568, __invoke_759d, __invoke_75c0, __invoke_7703,
    __invoke_77f4, __invoke_7966, __invoke_7b04, __invoke_7bf5, __invoke_7c8b, __invoke_7cda, __invoke_7d61,
    __invoke_7db7, __invoke_7e26, __invoke_7f80, __invoke_7f85, __invoke_7f9d, __invoke_802e, __invoke_808e,
    __invoke_80ef, __invoke_80f9, __invoke_81ce, __invoke_821d, __invoke_844a, __invoke_84b8, __invoke_8525,
    __invoke_8587, __invoke_85fc, __invoke_8696, __invoke_87be, __invoke_882d, __invoke_8862, __invoke_8911,
    __invoke_89a6, __invoke_8aa2, __invoke_8af5, __invoke_8ba1, __invoke_8bde, __invoke_8be5, __invoke_8d46,
    __invoke_8dbe, __invoke_8ec4, __invoke_8ed7, __invoke_8f36, __invoke_901a, __invoke_9040, __invoke_90df,
    __invoke_917a, __invoke_9347, __invoke_9448, __invoke_958b, __invoke_959c, __invoke_95c1, __invoke_967a,
    __invoke_96bb, __invoke_98d0, __invoke_98f8, __invoke_990d, __invoke_9a55, __invoke_9a74, __invoke_9a77,
    __invoke_9b45, __invoke_9b69, __invoke_9b8d, __invoke_9bcb, __invoke_9d23, __invoke_9d78, __invoke_9de0,
    __invoke_9f47, __invoke_9fb4, __invoke_9fe7, __invoke_Lambda_ref_1dc0, __invoke_Lambda_ref_359e,
    __invoke_Lambda_ref_9736, __invoke_Lambda_ref_ExitEdge_ref, __invoke_Lambda_ref_c839, __invoke_Lambda_ref_d06a,
    __invoke_Lambda_ref_d3d3, __invoke_Lambda_ref_f496, __invoke_a22e, __invoke_a2ce, __invoke_a36f, __invoke_a41e,
    __invoke_a44a, __invoke_a5dc, __invoke_a5e2, __invoke_a689, __invoke_a7b6, __invoke_aa20, __invoke_aa81,
    __invoke_ab37, __invoke_abe7, __invoke_abf5, __invoke_acb3, __invoke_ad23, __invoke_adf8, __invoke_ae69,
    __invoke_ae6d, __invoke_ae9a, __invoke_aec0, __invoke_af48, __invoke_af8b, __invoke_aff3, __invoke_b025,
    __invoke_b20e, __invoke_b2cd, __invoke_b338, __invoke_b400, __invoke_b494, __invoke_b4a7, __invoke_b4e0,
    __invoke_b51c, __invoke_b524, __invoke_b561, __invoke_b594, __invoke_b6c2, __invoke_b74e, __invoke_b78a,
    __invoke_b7c7, __invoke_b7e7, __invoke_b80d, __invoke_b920, __invoke_ba61, __invoke_bab7, __invoke_bb4f,
    __invoke_bb88, __invoke_bbe0, __invoke_bd3a, __invoke_bd50, __invoke_bdd6, __invoke_be4b, __invoke_bf8e,
    __invoke_bfb7, __invoke_bfd1, __invoke_c050, __invoke_c067, __invoke_c122, __invoke_c148, __invoke_c182,
    __invoke_c1ab, __invoke_c1b4, __invoke_c245, __invoke_c25f, __invoke_c35d, __invoke_c385, __invoke_c3c8,
    __invoke_c3f3, __invoke_c408, __invoke_c413, __invoke_c49c, __invoke_c834, __invoke_c85a, __invoke_c939,
    __invoke_c989, __invoke_cbd5, __invoke_cbdd, __invoke_cc5e, __invoke_cc60, __invoke_ccd5, __invoke_ce38,
    __invoke_ce46, __invoke_cf12, __invoke_d031, __invoke_d08f, __invoke_d20e, __invoke_d231, __invoke_d39a,
    __invoke_d4de, __invoke_d562, __invoke_d57f, __invoke_d678, __invoke_d6da, __invoke_d71e, __invoke_d7ca,
    __invoke_d7d2, __invoke_d8d5, __invoke_d8fe, __invoke_d90f, __invoke_d94f, __invoke_db23, __invoke_db3b,
    __invoke_dba8, __invoke_dc99, __invoke_ddbe, __invoke_de02, __invoke_de93, __invoke_e070, __invoke_e120,
    __invoke_e171, __invoke_e174, __invoke_e1fd, __invoke_e202, __invoke_e299, __invoke_e29c, __invoke_e2a0,
    __invoke_e3c8, __invoke_e43b, __invoke_e4dc, __invoke_e6ad, __invoke_e719, __invoke_e833, __invoke_e83c,
    __invoke_e901, __invoke_e909, __invoke_e9bc, __invoke_ec73, __invoke_ecb8, __invoke_ecdd, __invoke_ed24,
    __invoke_eed3, __invoke_efd3, __invoke_f082, __invoke_f0e5, __invoke_f21e, __invoke_f224, __invoke_f2a2,
    __invoke_f2fd, __invoke_f414, __invoke_f5a6, __invoke_f642, __invoke_f845, __invoke_f88a, __invoke_f8cb,
    __invoke_f8d1, __invoke_f924, __invoke_f981, __invoke_f9fc, __invoke_fa01, __invoke_fae8, __invoke_fafa,
    __invoke_fb27, __invoke_fc3f, __invoke_fdae, __invoke_feec, __invoke_identity_ref_ExitEdge_ref,
    __invoke_less_ref_i32_ref_i32_ref, __invoke_less_ref_isize_ref_isize_ref, __invoke_member_ref_3664,
    __invoke_member_ref_4b5d,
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
use crate::src::maglev::maglev_ir::{
    CallBuiltin_stack_args_Lambda, CallWithSpread_args_no_spread_Lambda, ConstInput,
    ConstructWithSpread_args_no_spread_Lambda, Input, NodeBase_inputs_Lambda_2206, NodeBase_inputs_Lambda_2212,
    RootConstant, SmiConstant, ValueNode, VarargsNodeTMixin_1_260e_args_from_to_Lambda,
    VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
    VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    VarargsNodeTMixin_2_dc14_args_from_to_Lambda, VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
    VarargsNodeTMixin_3_5bfd_args_from_to_Lambda, VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
    VarargsNodeTMixin_4_a083_args_from_to_Lambda, VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
};
use crate::src::maglev::maglev_loop_peeler::{
    MaglevLoopPeeler_ExitEdge, MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    MaglevLoopPeeler_RewireLoopConnections_Lambda,
};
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
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalEquality, TypeCanonicalizer_CanonicalType};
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
use crate::src::wasm::value_type::CanonicalValueType;
use crate::src::wasm::wasm_code_manager::WasmCodeManager_NewNativeModule_Lambda;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_98fe0(
    __f: *mut CallBuiltin_stack_args_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_39963(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_b93e1(
    __f: *mut CallWithSpread_args_no_spread_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_452b2(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_1ca6a(
    __f: *mut ConstructWithSpread_args_no_spread_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_6efcf(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_cab9e(
    __f: *mut NodeBase_inputs_Lambda_2206,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_8d691(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ba51c(
    __f: *mut NodeBase_inputs_Lambda_2212,
    __args: i32,
) -> ConstInput {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_d8625(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_8c633(
    __f: *mut VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_3bdb6(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_edaaa(
    __f: *mut VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_81a9d(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_acd52(
    __f: *mut VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_febb8(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_fd934(
    __f: *mut VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_ba86f(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_5f798(
    __f: *mut VarargsNodeTMixin_1_260e_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a9d83(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_93ac3(
    __f: *mut VarargsNodeTMixin_3_5bfd_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_33f5a(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_3a7cc(
    __f: *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_41706(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_adb78(
    __f: *mut VarargsNodeTMixin_4_a083_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_c473e(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_99edc(
    __f: *mut VarargsNodeTMixin_2_dc14_args_from_to_Lambda,
    __args: i32,
) -> Input {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_2cebf(__f, __args)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_ExitEdge_ref(
    __f: *mut MaglevLoopPeeler_RewireLoopConnections_Lambda,
    __args: *const MaglevLoopPeeler_ExitEdge,
) -> i32 {
    __invoke_Lambda_ref_ExitEdge_ref(__f, __args)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_d316(
    __f: *mut HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda,
    __args: *const ctrl_t,
    __args_3: *mut rt::c_void,
) {
    __invoke_Lambda_ref_f496(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_6171(__f: *mut HashKey_Hash_8f1e, __args: usize) -> usize { __invoke_4423(__f, __args) }

#[inline]
pub unsafe fn invoke_9614(
    __f: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6,
    __args: usize,
) -> usize {
    __invoke_8862(__f, __args)
}

#[inline]
pub unsafe fn invoke_8ce2(__f: *mut HashKey_Hash_const_AstRawString_ptr_1_0, __args: usize) -> usize {
    __invoke_6c0d(__f, __args)
}

#[inline]
pub unsafe fn invoke_2caf(__f: *mut HashKey_Hash_const_Instruction_ptr_1_0, __args: usize) -> usize {
    __invoke_49f8(__f, __args)
}

#[inline]
pub unsafe fn invoke_fd8f(__f: *mut HashKey_Hash_const_AllocateOp_ptr_1_0, __args: usize) -> usize {
    __invoke_7299(__f, __args)
}

#[inline]
pub unsafe fn invoke_1d8d(__f: *mut HashKey_Hash_const_PackNode_ptr_1_0, __args: usize) -> usize {
    __invoke_2926(__f, __args)
}

#[inline]
pub unsafe fn invoke_6e56(__f: *mut HashKey_Hash_const_BasicBlock_ptr_1_0, __args: usize) -> usize {
    __invoke_4c96(__f, __args)
}

#[inline]
pub unsafe fn invoke_5d8a(__f: *mut HashKey_Hash_const_NodeBase_ptr_1_0, __args: usize) -> usize {
    __invoke_e4dc(__f, __args)
}

#[inline]
pub unsafe fn invoke_5393(
    __f: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be,
    __args: usize,
) -> usize {
    __invoke_96bb(__f, __args)
}

#[inline]
pub unsafe fn invoke_50f9(__f: *mut HashKey_Hash_Isolate_ptr_1_0, __args: usize) -> usize { __invoke_e3c8(__f, __args) }

#[inline]
pub unsafe fn invoke_fb44(__f: *mut HashKey_Hash_NormalPage_ptr_1_0, __args: usize) -> usize {
    __invoke_5355(__f, __args)
}

#[inline]
pub unsafe fn invoke_c809(__f: *mut HashKey_Hash_Block_ptr_1_0, __args: usize) -> usize { __invoke_dc99(__f, __args) }

#[inline]
pub unsafe fn invoke_c55a(__f: *mut HashKey_Hash_BasicBlock_ptr_1_0, __args: usize) -> usize {
    __invoke_b80d(__f, __args)
}

#[inline]
pub unsafe fn invoke_eae1(__f: *mut HashKey_Hash_DeoptFrame_ptr_1_0, __args: usize) -> usize {
    __invoke_a7b6(__f, __args)
}

#[inline]
pub unsafe fn invoke_3a0b(__f: *mut HashKey_Hash_InlinedAllocation_ptr_1_0, __args: usize) -> usize {
    __invoke_728e(__f, __args)
}

#[inline]
pub unsafe fn invoke_ada0(
    __f: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f,
    __args: usize,
) -> usize {
    __invoke_3dff(__f, __args)
}

#[inline]
pub unsafe fn invoke_eac5(__f: *mut HashKey_Hash_Abort_ptr_1_0, __args: usize) -> usize { __invoke_1829(__f, __args) }

#[inline]
pub unsafe fn invoke_5be6(__f: *mut HashKey_Hash_30d6, __args: usize) -> usize { __invoke_eed3(__f, __args) }

#[inline]
pub unsafe fn invoke_a16c(__f: *mut HashKey_Hash_AllocationBlock_ptr_1_0, __args: usize) -> usize {
    __invoke_5bfc(__f, __args)
}

#[inline]
pub unsafe fn invoke_c6a1(__f: *mut HashKey_Hash_ArgumentsElements_ptr_1_0, __args: usize) -> usize {
    __invoke_30a6(__f, __args)
}

#[inline]
pub unsafe fn invoke_0a56(__f: *mut HashKey_Hash_ArgumentsLength_ptr_1_0, __args: usize) -> usize {
    __invoke_1370(__f, __args)
}

#[inline]
pub unsafe fn invoke_c0f7(__f: *mut HashKey_Hash_AssertInt32_ptr_1_0, __args: usize) -> usize {
    __invoke_dba8(__f, __args)
}

#[inline]
pub unsafe fn invoke_cced(__f: *mut HashKey_Hash_AssertPeeled_ptr_1_0, __args: usize) -> usize {
    __invoke_c148(__f, __args)
}

#[inline]
pub unsafe fn invoke_063a(__f: *mut HashKey_Hash_AssertRangeFloat64_ptr_1_0, __args: usize) -> usize {
    __invoke_c245(__f, __args)
}

#[inline]
pub unsafe fn invoke_0e4a(__f: *mut HashKey_Hash_AssertRangeInt32_ptr_1_0, __args: usize) -> usize {
    __invoke_5365(__f, __args)
}

#[inline]
pub unsafe fn invoke_ba04(__f: *mut HashKey_Hash_AssumeMap_ptr_1_0, __args: usize) -> usize {
    __invoke_11b5(__f, __args)
}

#[inline]
pub unsafe fn invoke_b999(__f: *mut HashKey_Hash_AssumeType_ptr_1_0, __args: usize) -> usize {
    __invoke_6c3b(__f, __args)
}

#[inline]
pub unsafe fn invoke_6a12(__f: *mut HashKey_Hash_e1b1, __args: usize) -> usize { __invoke_a689(__f, __args) }

#[inline]
pub unsafe fn invoke_9747(__f: *mut HashKey_Hash_BigIntCompare_ptr_1_0, __args: usize) -> usize {
    __invoke_d7d2(__f, __args)
}

#[inline]
pub unsafe fn invoke_7908(__f: *mut HashKey_Hash_BigIntNegate_ptr_1_0, __args: usize) -> usize {
    __invoke_3e3b(__f, __args)
}

#[inline]
pub unsafe fn invoke_6431(__f: *mut HashKey_Hash_0f34, __args: usize) -> usize { __invoke_4b00(__f, __args) }

#[inline]
pub unsafe fn invoke_c425(__f: *mut HashKey_Hash_89f8, __args: usize) -> usize { __invoke_d7ca(__f, __args) }

#[inline]
pub unsafe fn invoke_d85f(__f: *mut HashKey_Hash_cde9, __args: usize) -> usize { __invoke_9448(__f, __args) }

#[inline]
pub unsafe fn invoke_bc04(__f: *mut HashKey_Hash_225d, __args: usize) -> usize { __invoke_f9fc(__f, __args) }

#[inline]
pub unsafe fn invoke_ab86(__f: *mut HashKey_Hash_2a7e, __args: usize) -> usize { __invoke_77f4(__f, __args) }

#[inline]
pub unsafe fn invoke_be2c(__f: *mut HashKey_Hash_30d9, __args: usize) -> usize { __invoke_98f8(__f, __args) }

#[inline]
pub unsafe fn invoke_cd51(__f: *mut HashKey_Hash_4743, __args: usize) -> usize { __invoke_2a5e(__f, __args) }

#[inline]
pub unsafe fn invoke_3183(__f: *mut HashKey_Hash_2db9, __args: usize) -> usize { __invoke_8ec4(__f, __args) }

#[inline]
pub unsafe fn invoke_2f26(__f: *mut HashKey_Hash_9987, __args: usize) -> usize { __invoke_13ad(__f, __args) }

#[inline]
pub unsafe fn invoke_7436(__f: *mut HashKey_Hash_BranchIfJSReceiver_ptr_1_0, __args: usize) -> usize {
    __invoke_b2cd(__f, __args)
}

#[inline]
pub unsafe fn invoke_9749(__f: *mut HashKey_Hash_9160, __args: usize) -> usize { __invoke_f224(__f, __args) }

#[inline]
pub unsafe fn invoke_a2be(__f: *mut HashKey_Hash_6a1f, __args: usize) -> usize { __invoke_e174(__f, __args) }

#[inline]
pub unsafe fn invoke_49c2(__f: *mut HashKey_Hash_BranchIfSmi_ptr_1_0, __args: usize) -> usize {
    __invoke_d90f(__f, __args)
}

#[inline]
pub unsafe fn invoke_bab7(__f: *mut HashKey_Hash_5763, __args: usize) -> usize { __invoke_1a4d(__f, __args) }

#[inline]
pub unsafe fn invoke_fe37(__f: *mut HashKey_Hash_eafa, __args: usize) -> usize { __invoke_b920(__f, __args) }

#[inline]
pub unsafe fn invoke_25e3(__f: *mut HashKey_Hash_6315, __args: usize) -> usize { __invoke_89a6(__f, __args) }

#[inline]
pub unsafe fn invoke_bbe1(__f: *mut HashKey_Hash_5784, __args: usize) -> usize { __invoke_0a53(__f, __args) }

#[inline]
pub unsafe fn invoke_1d3f(__f: *mut HashKey_Hash_4d49, __args: usize) -> usize { __invoke_8af5(__f, __args) }

#[inline]
pub unsafe fn invoke_9a38(__f: *mut HashKey_Hash_54dd, __args: usize) -> usize { __invoke_7703(__f, __args) }

#[inline]
pub unsafe fn invoke_d2f9(__f: *mut HashKey_Hash_6a83, __args: usize) -> usize { __invoke_3f77(__f, __args) }

#[inline]
pub unsafe fn invoke_590d(__f: *mut HashKey_Hash_Call_ptr_1_0, __args: usize) -> usize { __invoke_8d46(__f, __args) }

#[inline]
pub unsafe fn invoke_8bdf(__f: *mut HashKey_Hash_CallBuiltin_ptr_1_0, __args: usize) -> usize {
    __invoke_b74e(__f, __args)
}

#[inline]
pub unsafe fn invoke_fd8c(__f: *mut HashKey_Hash_CallForwardVarargs_ptr_1_0, __args: usize) -> usize {
    __invoke_b7c7(__f, __args)
}

#[inline]
pub unsafe fn invoke_16cd(__f: *mut HashKey_Hash_5db1, __args: usize) -> usize { __invoke_a5e2(__f, __args) }

#[inline]
pub unsafe fn invoke_70b8(__f: *mut HashKey_Hash_CallKnownBuiltin_ptr_1_0, __args: usize) -> usize {
    __invoke_3b78(__f, __args)
}

#[inline]
pub unsafe fn invoke_2452(__f: *mut HashKey_Hash_CallKnownJSFunction_ptr_1_0, __args: usize) -> usize {
    __invoke_2477(__f, __args)
}

#[inline]
pub unsafe fn invoke_226d(__f: *mut HashKey_Hash_CallRuntime_ptr_1_0, __args: usize) -> usize {
    __invoke_7216(__f, __args)
}

#[inline]
pub unsafe fn invoke_cd22(__f: *mut HashKey_Hash_CallSelf_ptr_1_0, __args: usize) -> usize {
    __invoke_31b4(__f, __args)
}

#[inline]
pub unsafe fn invoke_0f84(__f: *mut HashKey_Hash_CallWithArrayLike_ptr_1_0, __args: usize) -> usize {
    __invoke_1ee8(__f, __args)
}

#[inline]
pub unsafe fn invoke_4eb1(__f: *mut HashKey_Hash_CallWithSpread_ptr_1_0, __args: usize) -> usize {
    __invoke_3702(__f, __args)
}

#[inline]
pub unsafe fn invoke_7ddd(__f: *mut HashKey_Hash_a3fd, __args: usize) -> usize { __invoke_9fb4(__f, __args) }

#[inline]
pub unsafe fn invoke_c930(__f: *mut HashKey_Hash_cd65, __args: usize) -> usize { __invoke_d8d5(__f, __args) }

#[inline]
pub unsafe fn invoke_9dd7(__f: *mut HashKey_Hash_702c, __args: usize) -> usize { __invoke_b594(__f, __args) }

#[inline]
pub unsafe fn invoke_73d4(__f: *mut HashKey_Hash_74d4, __args: usize) -> usize { __invoke_bb88(__f, __args) }

#[inline]
pub unsafe fn invoke_71d9(__f: *mut HashKey_Hash_fb54, __args: usize) -> usize { __invoke_f21e(__f, __args) }

#[inline]
pub unsafe fn invoke_e40d(__f: *mut HashKey_Hash_0f0e, __args: usize) -> usize { __invoke_a41e(__f, __args) }

#[inline]
pub unsafe fn invoke_b72f(__f: *mut HashKey_Hash_659b, __args: usize) -> usize { __invoke_f642(__f, __args) }

#[inline]
pub unsafe fn invoke_e5dc(__f: *mut HashKey_Hash_8f0e, __args: usize) -> usize { __invoke_12bf(__f, __args) }

#[inline]
pub unsafe fn invoke_6b6d(__f: *mut HashKey_Hash_8a9a, __args: usize) -> usize { __invoke_63f4(__f, __args) }

#[inline]
pub unsafe fn invoke_4dd0(__f: *mut HashKey_Hash_3c15, __args: usize) -> usize { __invoke_7b04(__f, __args) }

#[inline]
pub unsafe fn invoke_68c1(__f: *mut HashKey_Hash_CheckDynamicValue_ptr_1_0, __args: usize) -> usize {
    __invoke_0505(__f, __args)
}

#[inline]
pub unsafe fn invoke_f3b0_HashKey_Hash_CheckFloat64IsSmi_ptr_1_0_ref(
    __f: *mut HashKey_Hash_CheckFloat64IsSmi_ptr_1_0,
    __args: usize,
) -> usize {
    __invoke_7d61(__f, __args)
}

#[inline]
pub unsafe fn invoke_b1bb(__f: *mut HashKey_Hash_a21e, __args: usize) -> usize { __invoke_f845(__f, __args) }

#[inline]
pub unsafe fn invoke_20fa(__f: *mut HashKey_Hash_CheckHeapObject_ptr_1_0, __args: usize) -> usize {
    __invoke_6c21(__f, __args)
}

#[inline]
pub unsafe fn invoke_6559(__f: *mut HashKey_Hash_1443, __args: usize) -> usize { __invoke_f981(__f, __args) }

#[inline]
pub unsafe fn invoke_75a3(__f: *mut HashKey_Hash_73c4, __args: usize) -> usize { __invoke_0980(__f, __args) }

#[inline]
pub unsafe fn invoke_1adb(__f: *mut HashKey_Hash_CheckHomomorphicMap_ptr_1_0, __args: usize) -> usize {
    __invoke_6463(__f, __args)
}

#[inline]
pub unsafe fn invoke_e8ae(__f: *mut HashKey_Hash_CheckInstanceType_ptr_1_0, __args: usize) -> usize {
    __invoke_b025(__f, __args)
}

#[inline]
pub unsafe fn invoke_1fed(__f: *mut HashKey_Hash_CheckInt32Condition_ptr_1_0, __args: usize) -> usize {
    __invoke_739e(__f, __args)
}

#[inline]
pub unsafe fn invoke_2b78(__f: *mut HashKey_Hash_CheckInt32IsSmi_ptr_1_0, __args: usize) -> usize {
    __invoke_38c1(__f, __args)
}

#[inline]
pub unsafe fn invoke_d98f(__f: *mut HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0, __args: usize) -> usize {
    __invoke_db23(__f, __args)
}

#[inline]
pub unsafe fn invoke_c107(__f: *mut HashKey_Hash_08b6, __args: usize) -> usize { __invoke_20fe(__f, __args) }

#[inline]
pub unsafe fn invoke_961c(__f: *mut HashKey_Hash_3269, __args: usize) -> usize { __invoke_bb4f(__f, __args) }

#[inline]
pub unsafe fn invoke_da50(__f: *mut HashKey_Hash_CheckMaglevType_ptr_1_0, __args: usize) -> usize {
    __invoke_1961(__f, __args)
}

#[inline]
pub unsafe fn invoke_f7d4(__f: *mut HashKey_Hash_CheckMaps_ptr_1_0, __args: usize) -> usize {
    __invoke_6101(__f, __args)
}

#[inline]
pub unsafe fn invoke_afb4(__f: *mut HashKey_Hash_e2a5, __args: usize) -> usize { __invoke_d8fe(__f, __args) }

#[inline]
pub unsafe fn invoke_d827(__f: *mut HashKey_Hash_ef4b, __args: usize) -> usize { __invoke_26f1(__f, __args) }

#[inline]
pub unsafe fn invoke_6e91(__f: *mut HashKey_Hash_f08b, __args: usize) -> usize { __invoke_4f69(__f, __args) }

#[inline]
pub unsafe fn invoke_8c33(__f: *mut HashKey_Hash_CheckNotHole_ptr_1_0, __args: usize) -> usize {
    __invoke_2a12(__f, __args)
}

#[inline]
pub unsafe fn invoke_770b(__f: *mut HashKey_Hash_CheckNotUndefined_ptr_1_0, __args: usize) -> usize {
    __invoke_bfd1(__f, __args)
}

#[inline]
pub unsafe fn invoke_a51c(__f: *mut HashKey_Hash_CheckNumber_ptr_1_0, __args: usize) -> usize {
    __invoke_d4de(__f, __args)
}

#[inline]
pub unsafe fn invoke_9dbf(__f: *mut HashKey_Hash_CheckSmi_ptr_1_0, __args: usize) -> usize {
    __invoke_c834(__f, __args)
}

#[inline]
pub unsafe fn invoke_4322(__f: *mut HashKey_Hash_CheckString_ptr_1_0, __args: usize) -> usize {
    __invoke_5f9e(__f, __args)
}

#[inline]
pub unsafe fn invoke_dbc0(__f: *mut HashKey_Hash_986c, __args: usize) -> usize { __invoke_fdae(__f, __args) }

#[inline]
pub unsafe fn invoke_027e(__f: *mut HashKey_Hash_023b, __args: usize) -> usize { __invoke_2fda(__f, __args) }

#[inline]
pub unsafe fn invoke_5142(__f: *mut HashKey_Hash_CheckSymbol_ptr_1_0, __args: usize) -> usize {
    __invoke_f414(__f, __args)
}

#[inline]
pub unsafe fn invoke_dd93(__f: *mut HashKey_Hash_c8af, __args: usize) -> usize { __invoke_c3c8(__f, __args) }

#[inline]
pub unsafe fn invoke_5c96(__f: *mut HashKey_Hash_6345, __args: usize) -> usize { __invoke_d71e(__f, __args) }

#[inline]
pub unsafe fn invoke_b44e(__f: *mut HashKey_Hash_CheckUint32IsSmi_ptr_1_0, __args: usize) -> usize {
    __invoke_ce38(__f, __args)
}

#[inline]
pub unsafe fn invoke_7a92(__f: *mut HashKey_Hash_CheckValue_ptr_1_0, __args: usize) -> usize {
    __invoke_47a0(__f, __args)
}

#[inline]
pub unsafe fn invoke_61b8(__f: *mut HashKey_Hash_4871, __args: usize) -> usize { __invoke_c989(__f, __args) }

#[inline]
pub unsafe fn invoke_8e02(__f: *mut HashKey_Hash_1d54, __args: usize) -> usize { __invoke_7cda(__f, __args) }

#[inline]
pub unsafe fn invoke_55f9(__f: *mut HashKey_Hash_5678, __args: usize) -> usize { __invoke_ec73(__f, __args) }

#[inline]
pub unsafe fn invoke_4489(__f: *mut HashKey_Hash_e132, __args: usize) -> usize { __invoke_fc3f(__f, __args) }

#[inline]
pub unsafe fn invoke_708f(__f: *mut HashKey_Hash_d3cf, __args: usize) -> usize { __invoke_1dd2(__f, __args) }

#[inline]
pub unsafe fn invoke_ce6c(__f: *mut HashKey_Hash_085d, __args: usize) -> usize { __invoke_c385(__f, __args) }

#[inline]
pub unsafe fn invoke_da67(__f: *mut HashKey_Hash_dd82, __args: usize) -> usize { __invoke_abe7(__f, __args) }

#[inline]
pub unsafe fn invoke_a9b5(__f: *mut HashKey_Hash_9909, __args: usize) -> usize { __invoke_3805(__f, __args) }

#[inline]
pub unsafe fn invoke_b957(__f: *mut HashKey_Hash_d36a, __args: usize) -> usize { __invoke_7148(__f, __args) }

#[inline]
pub unsafe fn invoke_0ee4(__f: *mut HashKey_Hash_4a8f, __args: usize) -> usize { __invoke_3aa8(__f, __args) }

#[inline]
pub unsafe fn invoke_22f3(__f: *mut HashKey_Hash_cbeb, __args: usize) -> usize { __invoke_d39a(__f, __args) }

#[inline]
pub unsafe fn invoke_a5e4(__f: *mut HashKey_Hash_ea4a, __args: usize) -> usize { __invoke_2f26(__f, __args) }

#[inline]
pub unsafe fn invoke_521f(__f: *mut HashKey_Hash_1a35, __args: usize) -> usize { __invoke_374d(__f, __args) }

#[inline]
pub unsafe fn invoke_1070(__f: *mut HashKey_Hash_30fa, __args: usize) -> usize { __invoke_aa81(__f, __args) }

#[inline]
pub unsafe fn invoke_9171(__f: *mut HashKey_Hash_b739, __args: usize) -> usize { __invoke_184c(__f, __args) }

#[inline]
pub unsafe fn invoke_4122(__f: *mut HashKey_Hash_5624, __args: usize) -> usize { __invoke_b561(__f, __args) }

#[inline]
pub unsafe fn invoke_df44(__f: *mut HashKey_Hash_0ba6, __args: usize) -> usize { __invoke_f8d1(__f, __args) }

#[inline]
pub unsafe fn invoke_5e0f(__f: *mut HashKey_Hash_ed95, __args: usize) -> usize { __invoke_7db7(__f, __args) }

#[inline]
pub unsafe fn invoke_a06e(__f: *mut HashKey_Hash_a900, __args: usize) -> usize { __invoke_80ef(__f, __args) }

#[inline]
pub unsafe fn invoke_9c0a(__f: *mut HashKey_Hash_CheckedSmiDecrement_ptr_1_0, __args: usize) -> usize {
    __invoke_52a3(__f, __args)
}

#[inline]
pub unsafe fn invoke_8e58(__f: *mut HashKey_Hash_CheckedSmiIncrement_ptr_1_0, __args: usize) -> usize {
    __invoke_af48(__f, __args)
}

#[inline]
pub unsafe fn invoke_ef48(__f: *mut HashKey_Hash_2cb1, __args: usize) -> usize { __invoke_6647(__f, __args) }

#[inline]
pub unsafe fn invoke_34e8(__f: *mut HashKey_Hash_fa41, __args: usize) -> usize { __invoke_c413(__f, __args) }

#[inline]
pub unsafe fn invoke_298d(__f: *mut HashKey_Hash_1f99, __args: usize) -> usize { __invoke_aa20(__f, __args) }

#[inline]
pub unsafe fn invoke_c31d(__f: *mut HashKey_Hash_CheckedSmiTagInt32_ptr_1_0, __args: usize) -> usize {
    __invoke_9f47(__f, __args)
}

#[inline]
pub unsafe fn invoke_851f(__f: *mut HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0, __args: usize) -> usize {
    __invoke_623d(__f, __args)
}

#[inline]
pub unsafe fn invoke_aef7(__f: *mut HashKey_Hash_CheckedSmiTagUint32_ptr_1_0, __args: usize) -> usize {
    __invoke_4b6c(__f, __args)
}

#[inline]
pub unsafe fn invoke_fc54(__f: *mut HashKey_Hash_CheckedSmiUntag_ptr_1_0, __args: usize) -> usize {
    __invoke_0e1d(__f, __args)
}

#[inline]
pub unsafe fn invoke_ad87(__f: *mut HashKey_Hash_5519, __args: usize) -> usize { __invoke_3019(__f, __args) }

#[inline]
pub unsafe fn invoke_eb23(__f: *mut HashKey_Hash_CheckpointedJump_ptr_1_0, __args: usize) -> usize {
    __invoke_ab37(__f, __args)
}

#[inline]
pub unsafe fn invoke_a603(__f: *mut HashKey_Hash_ConsStringMap_ptr_1_0, __args: usize) -> usize {
    __invoke_511a(__f, __args)
}

#[inline]
pub unsafe fn invoke_76a9(__f: *mut HashKey_Hash_ConstantGapMove_ptr_1_0, __args: usize) -> usize {
    __invoke_cc5e(__f, __args)
}

#[inline]
pub unsafe fn invoke_6111(__f: *mut HashKey_Hash_Construct_ptr_1_0, __args: usize) -> usize {
    __invoke_abf5(__f, __args)
}

#[inline]
pub unsafe fn invoke_7207(__f: *mut HashKey_Hash_760f, __args: usize) -> usize { __invoke_5b4b(__f, __args) }

#[inline]
pub unsafe fn invoke_c135(__f: *mut HashKey_Hash_ConstructWithSpread_ptr_1_0, __args: usize) -> usize {
    __invoke_2950(__f, __args)
}

#[inline]
pub unsafe fn invoke_1951(__f: *mut HashKey_Hash_eade, __args: usize) -> usize { __invoke_4667(__f, __args) }

#[inline]
pub unsafe fn invoke_4590(__f: *mut HashKey_Hash_ConvertReceiver_ptr_1_0, __args: usize) -> usize {
    __invoke_3e1e(__f, __args)
}

#[inline]
pub unsafe fn invoke_0e6f(__f: *mut HashKey_Hash_CreateArrayLiteral_ptr_1_0, __args: usize) -> usize {
    __invoke_cc60(__f, __args)
}

#[inline]
pub unsafe fn invoke_d400(__f: *mut HashKey_Hash_CreateClosure_ptr_1_0, __args: usize) -> usize {
    __invoke_8525(__f, __args)
}

#[inline]
pub unsafe fn invoke_9e3c(__f: *mut HashKey_Hash_457d, __args: usize) -> usize { __invoke_9de0(__f, __args) }

#[inline]
pub unsafe fn invoke_6c65(__f: *mut HashKey_Hash_2910, __args: usize) -> usize { __invoke_b494(__f, __args) }

#[inline]
pub unsafe fn invoke_abf7(__f: *mut HashKey_Hash_CreateObjectLiteral_ptr_1_0, __args: usize) -> usize {
    __invoke_61e6(__f, __args)
}

#[inline]
pub unsafe fn invoke_cab7(__f: *mut HashKey_Hash_CreateRegExpLiteral_ptr_1_0, __args: usize) -> usize {
    __invoke_44a0(__f, __args)
}

#[inline]
pub unsafe fn invoke_134c(__f: *mut HashKey_Hash_c614, __args: usize) -> usize { __invoke_acb3(__f, __args) }

#[inline]
pub unsafe fn invoke_8a6d(__f: *mut HashKey_Hash_ecd3, __args: usize) -> usize { __invoke_bd50(__f, __args) }

#[inline]
pub unsafe fn invoke_7a81(__f: *mut HashKey_Hash_Dead_ptr_1_0, __args: usize) -> usize { __invoke_bf8e(__f, __args) }

#[inline]
pub unsafe fn invoke_616d(__f: *mut HashKey_Hash_DeadValue_ptr_1_0, __args: usize) -> usize {
    __invoke_1754(__f, __args)
}

#[inline]
pub unsafe fn invoke_3f92(__f: *mut HashKey_Hash_DebugBreak_ptr_1_0, __args: usize) -> usize {
    __invoke_9b69(__f, __args)
}

#[inline]
pub unsafe fn invoke_ee19(__f: *mut HashKey_Hash_8ea2, __args: usize) -> usize { __invoke_8911(__f, __args) }

#[inline]
pub unsafe fn invoke_7e7b(__f: *mut HashKey_Hash_5b5a, __args: usize) -> usize { __invoke_ae6d(__f, __args) }

#[inline]
pub unsafe fn invoke_5072(__f: *mut HashKey_Hash_DeleteProperty_ptr_1_0, __args: usize) -> usize {
    __invoke_62bf(__f, __args)
}

#[inline]
pub unsafe fn invoke_b924(__f: *mut HashKey_Hash_Deopt_ptr_1_0, __args: usize) -> usize { __invoke_06d0(__f, __args) }

#[inline]
pub unsafe fn invoke_92c7(__f: *mut HashKey_Hash_b365, __args: usize) -> usize { __invoke_5311(__f, __args) }

#[inline]
pub unsafe fn invoke_c8cd(__f: *mut HashKey_Hash_c7bb, __args: usize) -> usize { __invoke_06c5(__f, __args) }

#[inline]
pub unsafe fn invoke_ed51(__f: *mut HashKey_Hash_FastCreateClosure_ptr_1_0, __args: usize) -> usize {
    __invoke_fafa(__f, __args)
}

#[inline]
pub unsafe fn invoke_1751(__f: *mut HashKey_Hash_Float64Abs_ptr_1_0, __args: usize) -> usize {
    __invoke_9b45(__f, __args)
}

#[inline]
pub unsafe fn invoke_d052(__f: *mut HashKey_Hash_Float64Add_ptr_1_0, __args: usize) -> usize {
    __invoke_e909(__f, __args)
}

#[inline]
pub unsafe fn invoke_f3fb(__f: *mut HashKey_Hash_Float64Compare_ptr_1_0, __args: usize) -> usize {
    __invoke_6f97(__f, __args)
}

#[inline]
pub unsafe fn invoke_3231(__f: *mut HashKey_Hash_Float64Constant_ptr_1_0, __args: usize) -> usize {
    __invoke_e83c(__f, __args)
}

#[inline]
pub unsafe fn invoke_f98a(__f: *mut HashKey_Hash_3e90, __args: usize) -> usize { __invoke_87be(__f, __args) }

#[inline]
pub unsafe fn invoke_9a20(__f: *mut HashKey_Hash_Float64Divide_ptr_1_0, __args: usize) -> usize {
    __invoke_f88a(__f, __args)
}

#[inline]
pub unsafe fn invoke_4d84(__f: *mut HashKey_Hash_Float64Exponentiate_ptr_1_0, __args: usize) -> usize {
    __invoke_3894(__f, __args)
}

#[inline]
pub unsafe fn invoke_d2ae(__f: *mut HashKey_Hash_2c09, __args: usize) -> usize { __invoke_c3f3(__f, __args) }

#[inline]
pub unsafe fn invoke_8d4e(__f: *mut HashKey_Hash_Float64Ieee754Unary_ptr_1_0, __args: usize) -> usize {
    __invoke_5c04(__f, __args)
}

#[inline]
pub unsafe fn invoke_9881(__f: *mut HashKey_Hash_Float64Max_ptr_1_0, __args: usize) -> usize {
    __invoke_ddbe(__f, __args)
}

#[inline]
pub unsafe fn invoke_8bcb(__f: *mut HashKey_Hash_Float64Min_ptr_1_0, __args: usize) -> usize {
    __invoke_445d(__f, __args)
}

#[inline]
pub unsafe fn invoke_44d8(__f: *mut HashKey_Hash_Float64Modulus_ptr_1_0, __args: usize) -> usize {
    __invoke_b6c2(__f, __args)
}

#[inline]
pub unsafe fn invoke_a2b8(__f: *mut HashKey_Hash_Float64Multiply_ptr_1_0, __args: usize) -> usize {
    __invoke_26c2(__f, __args)
}

#[inline]
pub unsafe fn invoke_7fc1(__f: *mut HashKey_Hash_Float64Negate_ptr_1_0, __args: usize) -> usize {
    __invoke_d562(__f, __args)
}

#[inline]
pub unsafe fn invoke_5522(__f: *mut HashKey_Hash_Float64Round_ptr_1_0, __args: usize) -> usize {
    __invoke_1cd4(__f, __args)
}

#[inline]
pub unsafe fn invoke_853f(__f: *mut HashKey_Hash_5cd2, __args: usize) -> usize { __invoke_3073(__f, __args) }

#[inline]
pub unsafe fn invoke_fccc(__f: *mut HashKey_Hash_Float64SameValue_ptr_1_0, __args: usize) -> usize {
    __invoke_e901(__f, __args)
}

#[inline]
pub unsafe fn invoke_331c(__f: *mut HashKey_Hash_4d9e, __args: usize) -> usize { __invoke_8ba1(__f, __args) }

#[inline]
pub unsafe fn invoke_2c82(__f: *mut HashKey_Hash_Float64Sqrt_ptr_1_0, __args: usize) -> usize {
    __invoke_1f0c(__f, __args)
}

#[inline]
pub unsafe fn invoke_1f6a(__f: *mut HashKey_Hash_Float64Subtract_ptr_1_0, __args: usize) -> usize {
    __invoke_7303(__f, __args)
}

#[inline]
pub unsafe fn invoke_47d3(__f: *mut HashKey_Hash_Float64ToBoolean_ptr_1_0, __args: usize) -> usize {
    __invoke_f924(__f, __args)
}

#[inline]
pub unsafe fn invoke_79bc(__f: *mut HashKey_Hash_ae49, __args: usize) -> usize { __invoke_80f9(__f, __args) }

#[inline]
pub unsafe fn invoke_d2ee(__f: *mut HashKey_Hash_Float64ToString_ptr_1_0, __args: usize) -> usize {
    __invoke_3c1d(__f, __args)
}

#[inline]
pub unsafe fn invoke_1481(__f: *mut HashKey_Hash_Float64ToTagged_ptr_1_0, __args: usize) -> usize {
    __invoke_e1fd(__f, __args)
}

#[inline]
pub unsafe fn invoke_95b7(__f: *mut HashKey_Hash_240e, __args: usize) -> usize { __invoke_e43b(__f, __args) }

#[inline]
pub unsafe fn invoke_ea3e(__f: *mut HashKey_Hash_ForInNext_ptr_1_0, __args: usize) -> usize {
    __invoke_d678(__f, __args)
}

#[inline]
pub unsafe fn invoke_90c3(__f: *mut HashKey_Hash_ForInPrepare_ptr_1_0, __args: usize) -> usize {
    __invoke_e070(__f, __args)
}

#[inline]
pub unsafe fn invoke_740c(__f: *mut HashKey_Hash_FulfillPromise_ptr_1_0, __args: usize) -> usize {
    __invoke_3ca0(__f, __args)
}

#[inline]
pub unsafe fn invoke_74f2(__f: *mut HashKey_Hash_df4c, __args: usize) -> usize { __invoke_33c8(__f, __args) }

#[inline]
pub unsafe fn invoke_c115(__f: *mut HashKey_Hash_GapMove_ptr_1_0, __args: usize) -> usize { __invoke_64b3(__f, __args) }

#[inline]
pub unsafe fn invoke_0756(__f: *mut HashKey_Hash_15de, __args: usize) -> usize { __invoke_5413(__f, __args) }

#[inline]
pub unsafe fn invoke_07a4(__f: *mut HashKey_Hash_GeneratorStore_ptr_1_0, __args: usize) -> usize {
    __invoke_3e87(__f, __args)
}

#[inline]
pub unsafe fn invoke_e6f4(__f: *mut HashKey_Hash_GenericAdd_ptr_1_0, __args: usize) -> usize {
    __invoke_a5dc(__f, __args)
}

#[inline]
pub unsafe fn invoke_6d16(__f: *mut HashKey_Hash_GenericBitwiseAnd_ptr_1_0, __args: usize) -> usize {
    __invoke_bab7(__f, __args)
}

#[inline]
pub unsafe fn invoke_b502(__f: *mut HashKey_Hash_GenericBitwiseNot_ptr_1_0, __args: usize) -> usize {
    __invoke_a22e(__f, __args)
}

#[inline]
pub unsafe fn invoke_894e(__f: *mut HashKey_Hash_GenericBitwiseOr_ptr_1_0, __args: usize) -> usize {
    __invoke_8587(__f, __args)
}

#[inline]
pub unsafe fn invoke_a78e(__f: *mut HashKey_Hash_GenericBitwiseXor_ptr_1_0, __args: usize) -> usize {
    __invoke_b338(__f, __args)
}

#[inline]
pub unsafe fn invoke_3abd(__f: *mut HashKey_Hash_GenericDecrement_ptr_1_0, __args: usize) -> usize {
    __invoke_959c(__f, __args)
}

#[inline]
pub unsafe fn invoke_5a7e(__f: *mut HashKey_Hash_GenericDivide_ptr_1_0, __args: usize) -> usize {
    __invoke_59e3(__f, __args)
}

#[inline]
pub unsafe fn invoke_6cad(__f: *mut HashKey_Hash_GenericEqual_ptr_1_0, __args: usize) -> usize {
    __invoke_4601(__f, __args)
}

#[inline]
pub unsafe fn invoke_c07a(__f: *mut HashKey_Hash_GenericExponentiate_ptr_1_0, __args: usize) -> usize {
    __invoke_f0e5(__f, __args)
}

#[inline]
pub unsafe fn invoke_858d(__f: *mut HashKey_Hash_GenericGreaterThan_ptr_1_0, __args: usize) -> usize {
    __invoke_e9bc(__f, __args)
}

#[inline]
pub unsafe fn invoke_40a4(__f: *mut HashKey_Hash_6dd0, __args: usize) -> usize { __invoke_735d(__f, __args) }

#[inline]
pub unsafe fn invoke_83ac(__f: *mut HashKey_Hash_GenericIncrement_ptr_1_0, __args: usize) -> usize {
    __invoke_c067(__f, __args)
}

#[inline]
pub unsafe fn invoke_0cd8(__f: *mut HashKey_Hash_GenericLessThan_ptr_1_0, __args: usize) -> usize {
    __invoke_7c8b(__f, __args)
}

#[inline]
pub unsafe fn invoke_e322(__f: *mut HashKey_Hash_680a, __args: usize) -> usize { __invoke_de02(__f, __args) }

#[inline]
pub unsafe fn invoke_215a(__f: *mut HashKey_Hash_GenericModulus_ptr_1_0, __args: usize) -> usize {
    __invoke_48b1(__f, __args)
}

#[inline]
pub unsafe fn invoke_bd0f(__f: *mut HashKey_Hash_GenericMultiply_ptr_1_0, __args: usize) -> usize {
    __invoke_d031(__f, __args)
}

#[inline]
pub unsafe fn invoke_1d61(__f: *mut HashKey_Hash_GenericNegate_ptr_1_0, __args: usize) -> usize {
    __invoke_de93(__f, __args)
}

#[inline]
pub unsafe fn invoke_0118(__f: *mut HashKey_Hash_GenericShiftLeft_ptr_1_0, __args: usize) -> usize {
    __invoke_8f36(__f, __args)
}

#[inline]
pub unsafe fn invoke_ab25(__f: *mut HashKey_Hash_GenericShiftRight_ptr_1_0, __args: usize) -> usize {
    __invoke_844a(__f, __args)
}

#[inline]
pub unsafe fn invoke_826a(__f: *mut HashKey_Hash_6f70, __args: usize) -> usize { __invoke_802e(__f, __args) }

#[inline]
pub unsafe fn invoke_7327(__f: *mut HashKey_Hash_GenericStrictEqual_ptr_1_0, __args: usize) -> usize {
    __invoke_5a20(__f, __args)
}

#[inline]
pub unsafe fn invoke_7793(__f: *mut HashKey_Hash_GenericSubtract_ptr_1_0, __args: usize) -> usize {
    __invoke_9bcb(__f, __args)
}

#[inline]
pub unsafe fn invoke_cb30(__f: *mut HashKey_Hash_2a64, __args: usize) -> usize { __invoke_bd3a(__f, __args) }

#[inline]
pub unsafe fn invoke_6e35(__f: *mut HashKey_Hash_GetIterator_ptr_1_0, __args: usize) -> usize {
    __invoke_cbd5(__f, __args)
}

#[inline]
pub unsafe fn invoke_bdfc(__f: *mut HashKey_Hash_GetKeyedGeneric_ptr_1_0, __args: usize) -> usize {
    __invoke_e171(__f, __args)
}

#[inline]
pub unsafe fn invoke_6120(__f: *mut HashKey_Hash_ff0f, __args: usize) -> usize { __invoke_ecb8(__f, __args) }

#[inline]
pub unsafe fn invoke_90d7(__f: *mut HashKey_Hash_GetTemplateObject_ptr_1_0, __args: usize) -> usize {
    __invoke_c939(__f, __args)
}

#[inline]
pub unsafe fn invoke_2eb0(__f: *mut HashKey_Hash_9f32, __args: usize) -> usize { __invoke_14f7(__f, __args) }

#[inline]
pub unsafe fn invoke_ce09(__f: *mut HashKey_Hash_HasInPrototypeChain_ptr_1_0, __args: usize) -> usize {
    __invoke_20e2(__f, __args)
}

#[inline]
pub unsafe fn invoke_b264(__f: *mut HashKey_Hash_HeapConstant_ptr_1_0, __args: usize) -> usize {
    __invoke_6377(__f, __args)
}

#[inline]
pub unsafe fn invoke_0ef4(__f: *mut HashKey_Hash_8bee, __args: usize) -> usize { __invoke_ae69(__f, __args) }

#[inline]
pub unsafe fn invoke_02ee(__f: *mut HashKey_Hash_31ea, __args: usize) -> usize { __invoke_b20e(__f, __args) }

#[inline]
pub unsafe fn invoke_1190(__f: *mut HashKey_Hash_e9e4, __args: usize) -> usize { __invoke_0956(__f, __args) }

#[inline]
pub unsafe fn invoke_1bbb(__f: *mut HashKey_Hash_Identity_ptr_1_0, __args: usize) -> usize {
    __invoke_4afe(__f, __args)
}

#[inline]
pub unsafe fn invoke_7910(__f: *mut HashKey_Hash_InitialValue_ptr_1_0, __args: usize) -> usize {
    __invoke_9b8d(__f, __args)
}

#[inline]
pub unsafe fn invoke_e2c0(__f: *mut HashKey_Hash_8271, __args: usize) -> usize { __invoke_f2fd(__f, __args) }

#[inline]
pub unsafe fn invoke_c423(__f: *mut HashKey_Hash_Int32Add_ptr_1_0, __args: usize) -> usize {
    __invoke_73ae(__f, __args)
}

#[inline]
pub unsafe fn invoke_ce75(__f: *mut HashKey_Hash_c6f9, __args: usize) -> usize { __invoke_4f5e(__f, __args) }

#[inline]
pub unsafe fn invoke_3ece(__f: *mut HashKey_Hash_Int32BitwiseAnd_ptr_1_0, __args: usize) -> usize {
    __invoke_34d2(__f, __args)
}

#[inline]
pub unsafe fn invoke_bffa(__f: *mut HashKey_Hash_Int32BitwiseNot_ptr_1_0, __args: usize) -> usize {
    __invoke_525e(__f, __args)
}

#[inline]
pub unsafe fn invoke_a93d(__f: *mut HashKey_Hash_Int32BitwiseOr_ptr_1_0, __args: usize) -> usize {
    __invoke_fb27(__f, __args)
}

#[inline]
pub unsafe fn invoke_4c82(__f: *mut HashKey_Hash_Int32BitwiseXor_ptr_1_0, __args: usize) -> usize {
    __invoke_1703(__f, __args)
}

#[inline]
pub unsafe fn invoke_72cd(__f: *mut HashKey_Hash_Int32Compare_ptr_1_0, __args: usize) -> usize {
    __invoke_6336(__f, __args)
}

#[inline]
pub unsafe fn invoke_9014(__f: *mut HashKey_Hash_Int32Constant_ptr_1_0, __args: usize) -> usize {
    __invoke_445b(__f, __args)
}

#[inline]
pub unsafe fn invoke_3758(__f: *mut HashKey_Hash_b3e4, __args: usize) -> usize { __invoke_90df(__f, __args) }

#[inline]
pub unsafe fn invoke_f842(__f: *mut HashKey_Hash_Int32Decrement_ptr_1_0, __args: usize) -> usize {
    __invoke_7568(__f, __args)
}

#[inline]
pub unsafe fn invoke_01f3(__f: *mut HashKey_Hash_84d8, __args: usize) -> usize { __invoke_d57f(__f, __args) }

#[inline]
pub unsafe fn invoke_7196(__f: *mut HashKey_Hash_Int32Divide_ptr_1_0, __args: usize) -> usize {
    __invoke_b4e0(__f, __args)
}

#[inline]
pub unsafe fn invoke_6cdc(__f: *mut HashKey_Hash_0358, __args: usize) -> usize { __invoke_750b(__f, __args) }

#[inline]
pub unsafe fn invoke_dbd5(__f: *mut HashKey_Hash_Int32Increment_ptr_1_0, __args: usize) -> usize {
    __invoke_6a86(__f, __args)
}

#[inline]
pub unsafe fn invoke_5bbe(__f: *mut HashKey_Hash_dd00, __args: usize) -> usize { __invoke_407e(__f, __args) }

#[inline]
pub unsafe fn invoke_1476(__f: *mut HashKey_Hash_77aa, __args: usize) -> usize { __invoke_e202(__f, __args) }

#[inline]
pub unsafe fn invoke_b182(__f: *mut HashKey_Hash_Int32Multiply_ptr_1_0, __args: usize) -> usize {
    __invoke_0e36(__f, __args)
}

#[inline]
pub unsafe fn invoke_1ea7(__f: *mut HashKey_Hash_1abf, __args: usize) -> usize { __invoke_5ca9(__f, __args) }

#[inline]
pub unsafe fn invoke_2e3a(__f: *mut HashKey_Hash_f7a3, __args: usize) -> usize { __invoke_01f2(__f, __args) }

#[inline]
pub unsafe fn invoke_cae7(__f: *mut HashKey_Hash_1f32, __args: usize) -> usize { __invoke_e29c(__f, __args) }

#[inline]
pub unsafe fn invoke_e569(__f: *mut HashKey_Hash_Int32ShiftLeft_ptr_1_0, __args: usize) -> usize {
    __invoke_319d(__f, __args)
}

#[inline]
pub unsafe fn invoke_fe97(__f: *mut HashKey_Hash_Int32ShiftRight_ptr_1_0, __args: usize) -> usize {
    __invoke_98d0(__f, __args)
}

#[inline]
pub unsafe fn invoke_a58b(__f: *mut HashKey_Hash_5958, __args: usize) -> usize { __invoke_1fd9(__f, __args) }

#[inline]
pub unsafe fn invoke_e4f3(__f: *mut HashKey_Hash_Int32Subtract_ptr_1_0, __args: usize) -> usize {
    __invoke_08de(__f, __args)
}

#[inline]
pub unsafe fn invoke_f683(__f: *mut HashKey_Hash_7145, __args: usize) -> usize { __invoke_901a(__f, __args) }

#[inline]
pub unsafe fn invoke_d1ba(__f: *mut HashKey_Hash_Int32ToBoolean_ptr_1_0, __args: usize) -> usize {
    __invoke_d94f(__f, __args)
}

#[inline]
pub unsafe fn invoke_ba2f(__f: *mut HashKey_Hash_Int32ToNumber_ptr_1_0, __args: usize) -> usize {
    __invoke_a44a(__f, __args)
}

#[inline]
pub unsafe fn invoke_a1f1(__f: *mut HashKey_Hash_Int32ToString_ptr_1_0, __args: usize) -> usize {
    __invoke_47dc(__f, __args)
}

#[inline]
pub unsafe fn invoke_f93a(__f: *mut HashKey_Hash_Int32ToUint8Clamped_ptr_1_0, __args: usize) -> usize {
    __invoke_c1b4(__f, __args)
}

#[inline]
pub unsafe fn invoke_3d99(__f: *mut HashKey_Hash_IntPtrConstant_ptr_1_0, __args: usize) -> usize {
    __invoke_2f8a(__f, __args)
}

#[inline]
pub unsafe fn invoke_7fce(__f: *mut HashKey_Hash_IntPtrToBoolean_ptr_1_0, __args: usize) -> usize {
    __invoke_4eec(__f, __args)
}

#[inline]
pub unsafe fn invoke_88d5(__f: *mut HashKey_Hash_IntPtrToNumber_ptr_1_0, __args: usize) -> usize {
    __invoke_4df2(__f, __args)
}

#[inline]
pub unsafe fn invoke_a8ba(__f: *mut HashKey_Hash_Jump_ptr_1_0, __args: usize) -> usize { __invoke_7126(__f, __args) }

#[inline]
pub unsafe fn invoke_61ad(__f: *mut HashKey_Hash_JumpLoop_ptr_1_0, __args: usize) -> usize {
    __invoke_d231(__f, __args)
}

#[inline]
pub unsafe fn invoke_142d(__f: *mut HashKey_Hash_LoadContextSlot_ptr_1_0, __args: usize) -> usize {
    __invoke_2e47(__f, __args)
}

#[inline]
pub unsafe fn invoke_3f5b(__f: *mut HashKey_Hash_3d57, __args: usize) -> usize { __invoke_0628(__f, __args) }

#[inline]
pub unsafe fn invoke_7ef4(__f: *mut HashKey_Hash_743b, __args: usize) -> usize { __invoke_9a77(__f, __args) }

#[inline]
pub unsafe fn invoke_8cde(__f: *mut HashKey_Hash_75ee, __args: usize) -> usize { __invoke_958b(__f, __args) }

#[inline]
pub unsafe fn invoke_0050(__f: *mut HashKey_Hash_LoadDictionaryField_ptr_1_0, __args: usize) -> usize {
    __invoke_cf12(__f, __args)
}

#[inline]
pub unsafe fn invoke_4500(__f: *mut HashKey_Hash_9963, __args: usize) -> usize { __invoke_22fe(__f, __args) }

#[inline]
pub unsafe fn invoke_10cc(__f: *mut HashKey_Hash_2283, __args: usize) -> usize { __invoke_bdd6(__f, __args) }

#[inline]
pub unsafe fn invoke_2002(__f: *mut HashKey_Hash_5746, __args: usize) -> usize { __invoke_e120(__f, __args) }

#[inline]
pub unsafe fn invoke_beaa(__f: *mut HashKey_Hash_LoadEnumCacheLength_ptr_1_0, __args: usize) -> usize {
    __invoke_84b8(__f, __args)
}

#[inline]
pub unsafe fn invoke_6051(__f: *mut HashKey_Hash_0e9a, __args: usize) -> usize { __invoke_40b7(__f, __args) }

#[inline]
pub unsafe fn invoke_04ee(__f: *mut HashKey_Hash_cf4b, __args: usize) -> usize { __invoke_3de2(__f, __args) }

#[inline]
pub unsafe fn invoke_15b8(__f: *mut HashKey_Hash_LoadFloat64_ptr_1_0, __args: usize) -> usize {
    __invoke_efd3(__f, __args)
}

#[inline]
pub unsafe fn invoke_1223(__f: *mut HashKey_Hash_LoadGlobal_ptr_1_0, __args: usize) -> usize {
    __invoke_81ce(__f, __args)
}

#[inline]
pub unsafe fn invoke_eb50(__f: *mut HashKey_Hash_d3ea, __args: usize) -> usize { __invoke_aec0(__f, __args) }

#[inline]
pub unsafe fn invoke_8f2c(__f: *mut HashKey_Hash_LoadInt32_ptr_1_0, __args: usize) -> usize {
    __invoke_602f(__f, __args)
}

#[inline]
pub unsafe fn invoke_f604(__f: *mut HashKey_Hash_58f8, __args: usize) -> usize { __invoke_9d23(__f, __args) }

#[inline]
pub unsafe fn invoke_453c(__f: *mut HashKey_Hash_496f, __args: usize) -> usize { __invoke_b524(__f, __args) }

#[inline]
pub unsafe fn invoke_1b91(__f: *mut HashKey_Hash_LoadNamedGeneric_ptr_1_0, __args: usize) -> usize {
    __invoke_ad23(__f, __args)
}

#[inline]
pub unsafe fn invoke_5053(__f: *mut HashKey_Hash_05a1, __args: usize) -> usize { __invoke_1fc1(__f, __args) }

#[inline]
pub unsafe fn invoke_d129(__f: *mut HashKey_Hash_f6d3, __args: usize) -> usize { __invoke_6968(__f, __args) }

#[inline]
pub unsafe fn invoke_7572(
    __f: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4,
    __args: usize,
) -> usize {
    __invoke_fae8(__f, __args)
}

#[inline]
pub unsafe fn invoke_60c3(__f: *mut HashKey_Hash_ff29, __args: usize) -> usize { __invoke_0f3e(__f, __args) }

#[inline]
pub unsafe fn invoke_86dd(__f: *mut HashKey_Hash_f44b, __args: usize) -> usize { __invoke_8696(__f, __args) }

#[inline]
pub unsafe fn invoke_0327(__f: *mut HashKey_Hash_09ae, __args: usize) -> usize { __invoke_2953(__f, __args) }

#[inline]
pub unsafe fn invoke_af9d(__f: *mut HashKey_Hash_75d3, __args: usize) -> usize { __invoke_5b05(__f, __args) }

#[inline]
pub unsafe fn invoke_bff8(__f: *mut HashKey_Hash_9b15, __args: usize) -> usize { __invoke_2f15(__f, __args) }

#[inline]
pub unsafe fn invoke_d8d2(__f: *mut HashKey_Hash_LogicalNot_ptr_1_0, __args: usize) -> usize {
    __invoke_f5a6(__f, __args)
}

#[inline]
pub unsafe fn invoke_283c(__f: *mut HashKey_Hash_7e5d, __args: usize) -> usize { __invoke_9a74(__f, __args) }

#[inline]
pub unsafe fn invoke_153a(__f: *mut HashKey_Hash_MapPrototypeGet_ptr_1_0, __args: usize) -> usize {
    __invoke_feec(__f, __args)
}

#[inline]
pub unsafe fn invoke_936c(__f: *mut HashKey_Hash_d7d3, __args: usize) -> usize { __invoke_a36f(__f, __args) }

#[inline]
pub unsafe fn invoke_bca1(__f: *mut HashKey_Hash_8f59, __args: usize) -> usize { __invoke_bbe0(__f, __args) }

#[inline]
pub unsafe fn invoke_9451(__f: *mut HashKey_Hash_MigrateMapIfNeeded_ptr_1_0, __args: usize) -> usize {
    __invoke_85fc(__f, __args)
}

#[inline]
pub unsafe fn invoke_a503(__f: *mut HashKey_Hash_NewConsString_ptr_1_0, __args: usize) -> usize {
    __invoke_808e(__f, __args)
}

#[inline]
pub unsafe fn invoke_f3b0(__f: *mut HashKey_Hash_NumberToString_ptr_1_0, __args: usize) -> usize {
    __invoke_e299(__f, __args)
}

#[inline]
pub unsafe fn invoke_e283(__f: *mut HashKey_Hash_ObjectIsArray_ptr_1_0, __args: usize) -> usize {
    __invoke_7f9d(__f, __args)
}

#[inline]
pub unsafe fn invoke_8559(__f: *mut HashKey_Hash_ProcessWasmArgument_ptr_1_0, __args: usize) -> usize {
    __invoke_7bf5(__f, __args)
}

#[inline]
pub unsafe fn invoke_8f32(__f: *mut HashKey_Hash_876d, __args: usize) -> usize { __invoke_465d(__f, __args) }

#[inline]
pub unsafe fn invoke_b8f3(__f: *mut HashKey_Hash_75e8, __args: usize) -> usize { __invoke_7f80(__f, __args) }

#[inline]
pub unsafe fn invoke_9ec3(__f: *mut HashKey_Hash_RegisterInput_ptr_1_0, __args: usize) -> usize {
    __invoke_04a1(__f, __args)
}

#[inline]
pub unsafe fn invoke_9805(__f: *mut HashKey_Hash_RestLength_ptr_1_0, __args: usize) -> usize {
    __invoke_8ed7(__f, __args)
}

#[inline]
pub unsafe fn invoke_d7b3(__f: *mut HashKey_Hash_Retain_ptr_1_0, __args: usize) -> usize { __invoke_ba61(__f, __args) }

#[inline]
pub unsafe fn invoke_e573(__f: *mut HashKey_Hash_Return_ptr_1_0, __args: usize) -> usize { __invoke_75c0(__f, __args) }

#[inline]
pub unsafe fn invoke_41cd(__f: *mut HashKey_Hash_ReturnedValue_ptr_1_0, __args: usize) -> usize {
    __invoke_1c1a(__f, __args)
}

#[inline]
pub unsafe fn invoke_65f3(__f: *mut HashKey_Hash_RootConstant_ptr_1_0, __args: usize) -> usize {
    __invoke_d6da(__f, __args)
}

#[inline]
pub unsafe fn invoke_e7fb(__f: *mut HashKey_Hash_65c4, __args: usize) -> usize { __invoke_4eda(__f, __args) }

#[inline]
pub unsafe fn invoke_cdf9(__f: *mut HashKey_Hash_SetKeyedGeneric_ptr_1_0, __args: usize) -> usize {
    __invoke_7315(__f, __args)
}

#[inline]
pub unsafe fn invoke_7bf1(__f: *mut HashKey_Hash_SetNamedGeneric_ptr_1_0, __args: usize) -> usize {
    __invoke_c050(__f, __args)
}

#[inline]
pub unsafe fn invoke_f552(__f: *mut HashKey_Hash_SetPendingMessage_ptr_1_0, __args: usize) -> usize {
    __invoke_759d(__f, __args)
}

#[inline]
pub unsafe fn invoke_757b(__f: *mut HashKey_Hash_SetPrototypeHas_ptr_1_0, __args: usize) -> usize {
    __invoke_2d30(__f, __args)
}

#[inline]
pub unsafe fn invoke_5278(__f: *mut HashKey_Hash_SmiConstant_ptr_1_0, __args: usize) -> usize {
    __invoke_389f(__f, __args)
}

#[inline]
pub unsafe fn invoke_c8b1(__f: *mut HashKey_Hash_SmiToString_ptr_1_0, __args: usize) -> usize {
    __invoke_0b52(__f, __args)
}

#[inline]
pub unsafe fn invoke_2451(__f: *mut HashKey_Hash_a9dc, __args: usize) -> usize { __invoke_0f88(__f, __args) }

#[inline]
pub unsafe fn invoke_1251(__f: *mut HashKey_Hash_11e3, __args: usize) -> usize { __invoke_7966(__f, __args) }

#[inline]
pub unsafe fn invoke_0258(__f: *mut HashKey_Hash_f7d6, __args: usize) -> usize { __invoke_5ec6(__f, __args) }

#[inline]
pub unsafe fn invoke_059e(__f: *mut HashKey_Hash_b218, __args: usize) -> usize { __invoke_482c(__f, __args) }

#[inline]
pub unsafe fn invoke_4463(__f: *mut HashKey_Hash_77ee, __args: usize) -> usize { __invoke_3c43(__f, __args) }

#[inline]
pub unsafe fn invoke_38ba(__f: *mut HashKey_Hash_ab4e, __args: usize) -> usize { __invoke_33fc(__f, __args) }

#[inline]
pub unsafe fn invoke_1419(__f: *mut HashKey_Hash_789b, __args: usize) -> usize { __invoke_04db(__f, __args) }

#[inline]
pub unsafe fn invoke_df9e(__f: *mut HashKey_Hash_9445, __args: usize) -> usize { __invoke_19d5(__f, __args) }

#[inline]
pub unsafe fn invoke_03ff(__f: *mut HashKey_Hash_6a3e, __args: usize) -> usize { __invoke_821d(__f, __args) }

#[inline]
pub unsafe fn invoke_430e(__f: *mut HashKey_Hash_StoreFloat64_ptr_1_0, __args: usize) -> usize {
    __invoke_95c1(__f, __args)
}

#[inline]
pub unsafe fn invoke_0b35(__f: *mut HashKey_Hash_c6c4, __args: usize) -> usize { __invoke_6516(__f, __args) }

#[inline]
pub unsafe fn invoke_2315(__f: *mut HashKey_Hash_StoreGlobal_ptr_1_0, __args: usize) -> usize {
    __invoke_fa01(__f, __args)
}

#[inline]
pub unsafe fn invoke_044e(__f: *mut HashKey_Hash_9ab0, __args: usize) -> usize { __invoke_8dbe(__f, __args) }

#[inline]
pub unsafe fn invoke_4d1a(__f: *mut HashKey_Hash_StoreInt32_ptr_1_0, __args: usize) -> usize {
    __invoke_73f7(__f, __args)
}

#[inline]
pub unsafe fn invoke_566c(__f: *mut HashKey_Hash_a94a, __args: usize) -> usize { __invoke_714a(__f, __args) }

#[inline]
pub unsafe fn invoke_2618(__f: *mut HashKey_Hash_8440, __args: usize) -> usize { __invoke_b4a7(__f, __args) }

#[inline]
pub unsafe fn invoke_8ddc(__f: *mut HashKey_Hash_1bc7, __args: usize) -> usize { __invoke_a2ce(__f, __args) }

#[inline]
pub unsafe fn invoke_2472(__f: *mut HashKey_Hash_1367, __args: usize) -> usize { __invoke_3531(__f, __args) }

#[inline]
pub unsafe fn invoke_5462(__f: *mut HashKey_Hash_StoreMap_ptr_1_0, __args: usize) -> usize {
    __invoke_4f17(__f, __args)
}

#[inline]
pub unsafe fn invoke_e531(__f: *mut HashKey_Hash_StoreSmiContextCell_ptr_1_0, __args: usize) -> usize {
    __invoke_d20e(__f, __args)
}

#[inline]
pub unsafe fn invoke_da61(__f: *mut HashKey_Hash_1817, __args: usize) -> usize { __invoke_9347(__f, __args) }

#[inline]
pub unsafe fn invoke_a969(__f: *mut HashKey_Hash_88ad, __args: usize) -> usize { __invoke_6d3d(__f, __args) }

#[inline]
pub unsafe fn invoke_706a(__f: *mut HashKey_Hash_e4ff, __args: usize) -> usize { __invoke_7210(__f, __args) }

#[inline]
pub unsafe fn invoke_8e09(__f: *mut HashKey_Hash_StringAt_ptr_1_0, __args: usize) -> usize {
    __invoke_6139(__f, __args)
}

#[inline]
pub unsafe fn invoke_5f4b(__f: *mut HashKey_Hash_StringConcat_ptr_1_0, __args: usize) -> usize {
    __invoke_47eb(__f, __args)
}

#[inline]
pub unsafe fn invoke_701d(__f: *mut HashKey_Hash_StringEqual_ptr_1_0, __args: usize) -> usize {
    __invoke_9d78(__f, __args)
}

#[inline]
pub unsafe fn invoke_94a6(__f: *mut HashKey_Hash_StringIndexOf_ptr_1_0, __args: usize) -> usize {
    __invoke_b400(__f, __args)
}

#[inline]
pub unsafe fn invoke_96de(__f: *mut HashKey_Hash_StringLength_ptr_1_0, __args: usize) -> usize {
    __invoke_cbdd(__f, __args)
}

#[inline]
pub unsafe fn invoke_8605(__f: *mut HashKey_Hash_a507, __args: usize) -> usize { __invoke_882d(__f, __args) }

#[inline]
pub unsafe fn invoke_25b5(__f: *mut HashKey_Hash_StringSlice_ptr_1_0, __args: usize) -> usize {
    __invoke_2fa3(__f, __args)
}

#[inline]
pub unsafe fn invoke_8e25(__f: *mut HashKey_Hash_StringSubstring_ptr_1_0, __args: usize) -> usize {
    __invoke_65af(__f, __args)
}

#[inline]
pub unsafe fn invoke_41ee(__f: *mut HashKey_Hash_Switch_ptr_1_0, __args: usize) -> usize { __invoke_168b(__f, __args) }

#[inline]
pub unsafe fn invoke_bd3e(__f: *mut HashKey_Hash_901d, __args: usize) -> usize { __invoke_ecdd(__f, __args) }

#[inline]
pub unsafe fn invoke_82c3(__f: *mut HashKey_Hash_TaggedEqual_ptr_1_0, __args: usize) -> usize {
    __invoke_0af7(__f, __args)
}

#[inline]
pub unsafe fn invoke_f6de(__f: *mut HashKey_Hash_TaggedIndexConstant_ptr_1_0, __args: usize) -> usize {
    __invoke_10b0(__f, __args)
}

#[inline]
pub unsafe fn invoke_5cdc(__f: *mut HashKey_Hash_TaggedNotEqual_ptr_1_0, __args: usize) -> usize {
    __invoke_18d7(__f, __args)
}

#[inline]
pub unsafe fn invoke_4aba(__f: *mut HashKey_Hash_TestInstanceOf_ptr_1_0, __args: usize) -> usize {
    __invoke_3723(__f, __args)
}

#[inline]
pub unsafe fn invoke_6693(__f: *mut HashKey_Hash_TestTypeOf_ptr_1_0, __args: usize) -> usize {
    __invoke_b51c(__f, __args)
}

#[inline]
pub unsafe fn invoke_e1a3(__f: *mut HashKey_Hash_TestUndetectable_ptr_1_0, __args: usize) -> usize {
    __invoke_e833(__f, __args)
}

#[inline]
pub unsafe fn invoke_a9e6(__f: *mut HashKey_Hash_Throw_ptr_1_0, __args: usize) -> usize { __invoke_5e96(__f, __args) }

#[inline]
pub unsafe fn invoke_2f4c(__f: *mut HashKey_Hash_ThrowIfNotCallable_ptr_1_0, __args: usize) -> usize {
    __invoke_37b0(__f, __args)
}

#[inline]
pub unsafe fn invoke_39f7(__f: *mut HashKey_Hash_bfcc, __args: usize) -> usize { __invoke_990d(__f, __args) }

#[inline]
pub unsafe fn invoke_2581(__f: *mut HashKey_Hash_c3d4, __args: usize) -> usize { __invoke_3111(__f, __args) }

#[inline]
pub unsafe fn invoke_97b1(__f: *mut HashKey_Hash_7a0e, __args: usize) -> usize { __invoke_2d0e(__f, __args) }

#[inline]
pub unsafe fn invoke_dded(__f: *mut HashKey_Hash_f4e9, __args: usize) -> usize { __invoke_3866(__f, __args) }

#[inline]
pub unsafe fn invoke_8461(__f: *mut HashKey_Hash_ToBoolean_ptr_1_0, __args: usize) -> usize {
    __invoke_4d99(__f, __args)
}

#[inline]
pub unsafe fn invoke_9154(__f: *mut HashKey_Hash_ToBooleanLogicalNot_ptr_1_0, __args: usize) -> usize {
    __invoke_6983(__f, __args)
}

#[inline]
pub unsafe fn invoke_2b0b(__f: *mut HashKey_Hash_ToName_ptr_1_0, __args: usize) -> usize { __invoke_73bc(__f, __args) }

#[inline]
pub unsafe fn invoke_a102(__f: *mut HashKey_Hash_ToNumberOrNumeric_ptr_1_0, __args: usize) -> usize {
    __invoke_3f4a(__f, __args)
}

#[inline]
pub unsafe fn invoke_9beb(__f: *mut HashKey_Hash_ToObject_ptr_1_0, __args: usize) -> usize {
    __invoke_73cd(__f, __args)
}

#[inline]
pub unsafe fn invoke_9a95(__f: *mut HashKey_Hash_ToString_ptr_1_0, __args: usize) -> usize {
    __invoke_0781(__f, __args)
}

#[inline]
pub unsafe fn invoke_4793(__f: *mut HashKey_Hash_e137, __args: usize) -> usize { __invoke_6c51(__f, __args) }

#[inline]
pub unsafe fn invoke_b1d8(__f: *mut HashKey_Hash_0ef8, __args: usize) -> usize { __invoke_4dd7(__f, __args) }

#[inline]
pub unsafe fn invoke_2b37(__f: *mut HashKey_Hash_4afa, __args: usize) -> usize { __invoke_8aa2(__f, __args) }

#[inline]
pub unsafe fn invoke_eee4(__f: *mut HashKey_Hash_Trap_ptr_1_0, __args: usize) -> usize { __invoke_4c4c(__f, __args) }

#[inline]
pub unsafe fn invoke_ed46(__f: *mut HashKey_Hash_6f2c, __args: usize) -> usize { __invoke_2d14(__f, __args) }

#[inline]
pub unsafe fn invoke_4b23(__f: *mut HashKey_Hash_8377, __args: usize) -> usize { __invoke_c1ab(__f, __args) }

#[inline]
pub unsafe fn invoke_b49a(__f: *mut HashKey_Hash_79b9, __args: usize) -> usize { __invoke_e719(__f, __args) }

#[inline]
pub unsafe fn invoke_e359(__f: *mut HashKey_Hash_3710, __args: usize) -> usize { __invoke_39cd(__f, __args) }

#[inline]
pub unsafe fn invoke_81f6(__f: *mut HashKey_Hash_30c5, __args: usize) -> usize { __invoke_439c(__f, __args) }

#[inline]
pub unsafe fn invoke_1549(__f: *mut HashKey_Hash_c041, __args: usize) -> usize { __invoke_f8cb(__f, __args) }

#[inline]
pub unsafe fn invoke_9a71(__f: *mut HashKey_Hash_e533, __args: usize) -> usize { __invoke_917a(__f, __args) }

#[inline]
pub unsafe fn invoke_bb37(__f: *mut HashKey_Hash_e8bf, __args: usize) -> usize { __invoke_c25f(__f, __args) }

#[inline]
pub unsafe fn invoke_726d(__f: *mut HashKey_Hash_ef65, __args: usize) -> usize { __invoke_630b(__f, __args) }

#[inline]
pub unsafe fn invoke_0c66(__f: *mut HashKey_Hash_TrustedConstant_ptr_1_0, __args: usize) -> usize {
    __invoke_4c13(__f, __args)
}

#[inline]
pub unsafe fn invoke_9287(__f: *mut HashKey_Hash_43ad, __args: usize) -> usize { __invoke_6a2d(__f, __args) }

#[inline]
pub unsafe fn invoke_f2b6(__f: *mut HashKey_Hash_Uint32Constant_ptr_1_0, __args: usize) -> usize {
    __invoke_af8b(__f, __args)
}

#[inline]
pub unsafe fn invoke_0fe3(__f: *mut HashKey_Hash_Uint32ToNumber_ptr_1_0, __args: usize) -> usize {
    __invoke_c122(__f, __args)
}

#[inline]
pub unsafe fn invoke_389f(__f: *mut HashKey_Hash_db35, __args: usize) -> usize { __invoke_8bde(__f, __args) }

#[inline]
pub unsafe fn invoke_b80b(__f: *mut HashKey_Hash_8a1e, __args: usize) -> usize { __invoke_4953(__f, __args) }

#[inline]
pub unsafe fn invoke_3d05(__f: *mut HashKey_Hash_d6f9, __args: usize) -> usize { __invoke_c35d(__f, __args) }

#[inline]
pub unsafe fn invoke_b5ce(__f: *mut HashKey_Hash_1082, __args: usize) -> usize { __invoke_8be5(__f, __args) }

#[inline]
pub unsafe fn invoke_baf3(__f: *mut HashKey_Hash_455f, __args: usize) -> usize { __invoke_7010(__f, __args) }

#[inline]
pub unsafe fn invoke_6204(__f: *mut HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0, __args: usize) -> usize {
    __invoke_9a55(__f, __args)
}

#[inline]
pub unsafe fn invoke_af7c(__f: *mut HashKey_Hash_10c6, __args: usize) -> usize { __invoke_ae9a(__f, __args) }

#[inline]
pub unsafe fn invoke_cbe7(__f: *mut HashKey_Hash_6b5d, __args: usize) -> usize { __invoke_5a67(__f, __args) }

#[inline]
pub unsafe fn invoke_968e(__f: *mut HashKey_Hash_413b, __args: usize) -> usize { __invoke_e6ad(__f, __args) }

#[inline]
pub unsafe fn invoke_aee0(__f: *mut HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0, __args: usize) -> usize {
    __invoke_7e26(__f, __args)
}

#[inline]
pub unsafe fn invoke_fe5c(__f: *mut HashKey_Hash_1650, __args: usize) -> usize { __invoke_f2a2(__f, __args) }

#[inline]
pub unsafe fn invoke_c0b4(__f: *mut HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0, __args: usize) -> usize {
    __invoke_6277(__f, __args)
}

#[inline]
pub unsafe fn invoke_59fe(__f: *mut HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0, __args: usize) -> usize {
    __invoke_bfb7(__f, __args)
}

#[inline]
pub unsafe fn invoke_f90d(__f: *mut HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0, __args: usize) -> usize {
    __invoke_564e(__f, __args)
}

#[inline]
pub unsafe fn invoke_3db6(__f: *mut HashKey_Hash_UnsafeSmiUntag_ptr_1_0, __args: usize) -> usize {
    __invoke_c182(__f, __args)
}

#[inline]
pub unsafe fn invoke_046b(__f: *mut HashKey_Hash_UnwrapStringWrapper_ptr_1_0, __args: usize) -> usize {
    __invoke_ccd5(__f, __args)
}

#[inline]
pub unsafe fn invoke_0b60(__f: *mut HashKey_Hash_UpdateJSArrayLength_ptr_1_0, __args: usize) -> usize {
    __invoke_174c(__f, __args)
}

#[inline]
pub unsafe fn invoke_2228(
    __f: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d,
    __args: usize,
) -> usize {
    __invoke_4f11(__f, __args)
}

#[inline]
pub unsafe fn invoke_1a03(__f: *mut HashKey_Hash_WeakMapPrototypeGet_ptr_1_0, __args: usize) -> usize {
    __invoke_db3b(__f, __args)
}

#[inline]
pub unsafe fn invoke_efa2(__f: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_700d5, __args: usize) -> usize {
    __invoke_b7e7(__f, __args)
}

#[inline]
pub unsafe fn invoke_8cba(__f: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_63fad, __args: usize) -> usize {
    __invoke_1b69(__f, __args)
}

#[inline]
pub unsafe fn invoke_3b2b(__f: *mut HashKey_Hash_ValueNode_ptr_1_0, __args: usize) -> usize {
    __invoke_967a(__f, __args)
}

#[inline]
pub unsafe fn invoke_0664(
    __f: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328,
    __args: usize,
) -> usize {
    __invoke_119b(__f, __args)
}

#[inline]
pub unsafe fn invoke_0384(__f: *mut HashKey_StringHash_string_view_1_0, __args: usize) -> usize {
    __invoke_9fe7(__f, __args)
}

#[inline]
pub unsafe fn invoke_0ca9(__f: *mut HashKey_Hash_i32_i32_1_0, __args: usize) -> usize { __invoke_b78a(__f, __args) }

#[inline]
pub unsafe fn invoke_8b12(__f: *mut HashKey_d41a, __args: usize) -> usize { __invoke_d08f(__f, __args) }

#[inline]
pub unsafe fn invoke_4d71(__f: *mut HashKey_Hash_u32_u32_1_0, __args: usize) -> usize { __invoke_16b8(__f, __args) }

#[inline]
pub unsafe fn invoke_7f74(__f: *mut HashKey_Hash_usize_usize_1_0, __args: usize) -> usize { __invoke_ed24(__f, __args) }

#[inline]
pub unsafe fn invoke_c73c(__f: *mut HashKey_96a3, __args: usize) -> usize { __invoke_7f85(__f, __args) }

#[inline]
pub unsafe fn invoke_280b(__f: *mut HashKey_Hash_BlockIndex_BlockIndex_1_0, __args: usize) -> usize {
    __invoke_aff3(__f, __args)
}

#[inline]
pub unsafe fn invoke_89a6(__f: *mut HashKey_d413, __args: usize) -> usize { __invoke_adf8(__f, __args) }

#[inline]
pub unsafe fn invoke_e759(__f: *mut HashKey_Hash_OpIndex_OpIndex_1_0, __args: usize) -> usize {
    __invoke_f082(__f, __args)
}

#[inline]
pub unsafe fn invoke_2afc(__f: *mut HashKey_Hash_V_String__V_String__1_0, __args: usize) -> usize {
    __invoke_9040(__f, __args)
}

#[inline]
pub unsafe fn invoke_3048(__f: *mut HashKey_Hash_V_None__V_None__1_0, __args: usize) -> usize {
    __invoke_31c4(__f, __args)
}

#[inline]
pub unsafe fn invoke_0412(__f: *mut HashKey_Hash_ObjectField_ObjectField_1_0, __args: usize) -> usize {
    __invoke_be4b(__f, __args)
}

#[inline]
pub unsafe fn invoke_363a(__f: *mut HashKey_8aa7, __args: usize) -> usize { __invoke_c408(__f, __args) }

#[inline]
pub unsafe fn invoke_8054(__f: *mut HashKey_e0ec, __args: usize) -> usize { __invoke_ce46(__f, __args) }

#[inline]
pub unsafe fn invoke_c09a(__f: *mut HashKey_Hasher_c28c, __args: usize) -> usize { __invoke_1bfd(__f, __args) }

#[inline]
pub unsafe fn invoke_eec0(__f: *mut HashKey_Hasher_93d2, __args: usize) -> usize { __invoke_e2a0(__f, __args) }

#[inline]
pub unsafe fn invoke_1033(__f: *mut HashKey_Hasher_Tagged_ExternalString_0_8, __args: usize) -> usize {
    __invoke_c49c(__f, __args)
}

#[inline]
pub unsafe fn invoke_7483(__f: *mut HashKey_Hasher_Tagged_HeapObject_0_8, __args: usize) -> usize {
    __invoke_5b11(__f, __args)
}

#[inline]
pub unsafe fn invoke_b758(__f: *mut HashKey_Hasher_Tagged_JSObject_0_8, __args: usize) -> usize {
    __invoke_c85a(__f, __args)
}

#[inline]
pub unsafe fn invoke_eb47(__f: *mut HashKey_Hasher_Tagged_String__0_8, __args: usize) -> usize {
    __invoke_6e5a(__f, __args)
}

#[inline]
pub unsafe fn invoke_member_ref_f65a(
    __f: *mut rt::MemberFn,
    __args: *const TypeCanonicalizer_CanonicalEquality,
    __args_3: *const TypeCanonicalizer_CanonicalType,
    __args_4: *const TypeCanonicalizer_CanonicalType,
) -> bool {
    __invoke_member_ref_3664(__f, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn invoke_member_ref_535d(
    __f: *mut rt::MemberFn,
    __args: *const TypeCanonicalizer_CanonicalEquality,
    __args_3: CanonicalValueType,
    __args_4: CanonicalValueType,
) -> bool {
    __invoke_member_ref_4b5d(__f, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_333fe(__f: *const Isolate_RetryCustomAllocate_Lambda) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_1218f(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_42951(
    __f: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_0e198(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_3cab8(
    __f: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_a1542(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_94139(
    __f: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_184,
) -> *mut rt::c_void {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_effa4(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_2c687(
    __f: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_4bea7(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_d78be(
    __f: *const FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda,
) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_86590(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_418e9(
    __f: *const FactoryBase_Factory_NewJSDispatchHandle_Lambda,
) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_4c99e(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_c8c74(__f: *const HeapAllocator_AllocateRawSlowPath_Lambda) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_81849(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f39e3(__f: *const Heap_CollectGarbageWithRetry_Lambda) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_70e26(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_d4ebc(
    __f: *const Heap_AllocateExternalBackingStore_Lambda,
) -> *mut rt::c_void {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8cdc3(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_c1e6b(
    __f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_16e41(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_432ab(
    __f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a5267(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_db356(
    __f: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_3f290(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_e0853(
    __f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_81426(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_6b56d(
    __f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a671a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_34c4a(
    __f: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_52ba8(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_39a7f(
    __f: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115,
    __args: i32,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_32d09(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ff4de(
    __f: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    __args: i32,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a8254(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_9bf41(
    __f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_89ea3(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_06a87(
    __f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c45a3(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_07c51(
    __f: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_1d89c(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_14b8c(
    __f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a5d9c(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_5275a(
    __f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_f6b6d(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_9fbe8(
    __f: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_67e21(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_4906a(
    __f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_32343(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_3094c(
    __f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8e84d(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_699f9(
    __f: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d00e(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_adc7e(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_3e652(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_1fa9b(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_81e4a(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_70db8(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_29a1a(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b7f4f(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134,
) -> *mut SmiConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_df250(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b6328(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134,
) -> *mut SmiConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2aaee(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_ba6b7(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134,
) -> *mut SmiConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_fbc5d(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_3d1d4(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135,
) -> *mut ValueNode {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_77b1f(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_5e296(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135,
) -> *mut ValueNode {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_b9524(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bdd74(
    __f: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135,
) -> *mut ValueNode {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_82b2e(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_e8272(
    __f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_f763a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_eb7cf(
    __f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_eac62(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b8c6b(
    __f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_d5aa2(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_7d6df(
    __f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_11e10(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f9306(
    __f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_55b6a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_ec92e(
    __f: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_e0a9c(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_60a92(
    __f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_d9cd4(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_2c473(
    __f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8dd63(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_6e5e6(
    __f: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_90718(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_af4fb(
    __f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_d864d(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_949dd(
    __f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2609d(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_d0090(
    __f: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_22cb0(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_3f852(
    __f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_bcbf5(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_a49b9(
    __f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
) -> *mut ValueNode {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_44c03(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f37ec(
    __f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_7e8e2(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_56f85(
    __f: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_f8556(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f0a54(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
) -> *mut ValueNode {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_cbd4b(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bd3c2(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c02e9(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_b821c(
    __f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_48b9f(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_07cbc(
    __f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
) -> *mut ValueNode {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_cf6d2(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_ee580(
    __f: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176,
) -> *mut ValueNode {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_638fc(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_dbdba(
    __f: *const MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_72ee0(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_55242(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_4ab47(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_cb9cc(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_1f54f(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f2ede(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_dd8ee(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_afaa9(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a131f(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_16d5a(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_65a77(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_ce640(
    __f: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_0e7b3(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_37e8d(
    __f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c25e9(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_3ec4a(
    __f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_5d039(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_0b69e(
    __f: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
) -> *mut RootConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_88ff0(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_800ba(
    __f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_9267a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_72a03(
    __f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_88ae4(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_2672b(
    __f: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
) -> *mut RootConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_b3774(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_1e4e9(
    __f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_975db(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_cb888(
    __f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_36464(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_96e59(
    __f: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
) -> *mut RootConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e9415(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_d6188(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_0d50f(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_e0891(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_784f8(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_8eb70(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c,
    __args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_6301a(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_c9d65(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_ecf97(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_e33f0(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_dbe46(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_d09df(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_ac206(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_c4bfe(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a7c96(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_64651(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_370e2(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_9c428(
    __f: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_61ee1(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_d7e3a(
    __f: *const MaglevGraphBuilder_VisitSetPrivateField_Lambda,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_f9d78(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_96520(
    __f: *const MaglevGraphBuilder_VisitSetKeyedProperty_Lambda,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_df3d0(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_83b6c(
    __f: *const MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_32083(__f)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_f26f(
    ret: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    __f: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844,
    __args: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    __invoke_Lambda_ref_1dc0(ret, __f, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_f24c(
    ret: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
    __f: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
    __args: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    __invoke_Lambda_ref_c839(ret, __f, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_28_ce57e(
    __f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    __args: *mut ValueNode,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_88_1f4ca(__f, __args)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_26ce(
    __f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    __args: *mut ValueNode,
    __args_3: *mut ValueNode,
) -> ReduceResult {
    __invoke_Lambda_ref_d3d3(__f, __args, __args_3)
}

#[inline]
pub unsafe fn invoke_Lambda_ref_da3c(
    ret: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    __f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929,
    __args: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    __invoke_Lambda_ref_359e(ret, __f, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_af54(
    ret: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
    __f: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    __args: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    __invoke_Lambda_ref_d06a(ret, __f, __args, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8);
}

#[inline]
pub unsafe fn invoke_Lambda_ref_faae(
    __f: *const MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    __args: *mut ValueNode,
    __args_3: *mut ValueNode,
) -> ReduceResult {
    __invoke_Lambda_ref_9736(__f, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_16817(
    __f: *const MaglevGraphOptimizer_VisitCall_Lambda_1724,
    __args: i32,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_d8e60(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_28_1b7c4(
    __f: *const MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    __args: *mut ValueNode,
) -> bool {
    __Cr___invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_88_e72d3(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_60d14(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8a0e4(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b52ad(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_64c17(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_314e3(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5b3d1(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_4b36c(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_41ef9(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_d6b05(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_807f8(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b0957(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_de6bd(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_9567a(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_76336(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bd7c6(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_dcdb9(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bb89d(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d782(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_3e0db(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_6d030(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_26d49(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d829(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_40d5c(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_297d0(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_50605(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_59a60(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_93bfa(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_f05bc(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_94396(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e2818(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f58b5(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_49dd0(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_81228(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c7ff6(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f0345(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2ced7(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_7f4b4(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_b12b7(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f2588(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_eae3a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_0a346(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_433fa(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_71b02(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_3837d(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bab44(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_f0eb3(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bde8e(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d85e(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_79c39(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_03979(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b6fd9(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e728a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_16350(
    __f: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_6fa00(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b00a3(
    __f: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_6ecbd(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_a947a(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8af0e(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_a2423(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_59ceb(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_66cb7(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_6a815(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_9328c(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_09f26(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_4cdb8(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2f391(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_fe788(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_bf8eb(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_470b9(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_55945(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_0a2f3(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_2ce25(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_5306d(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_00945(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_20ec2(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_0bd44(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_94eef(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d534(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b9f9f(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_63c33(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_2fde0(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_81b13(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_4bd76(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_48e5a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b98c2(
    __f: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_19481(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_5ee94(
    __f: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_1fbe2(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_eae8b(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_b8fe7(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_e3475(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_1d815(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bef54(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_b040a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_9e29f(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_546ab(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_da459(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c46fb(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_01ea9(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a85ac(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_3153e(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_7a240(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_59b3e(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_3aacf(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_6d2c2(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_65534(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_f5695(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_4114b(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_e453f(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_55087(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_c0127(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_c887c(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_09ee7(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907,
) -> *mut RootConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_8fe58(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_38fd3(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907,
) -> *mut RootConstant {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_7ef63(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_b52c9(
    __f: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e8564(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_c4dac(
    __f: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908,
) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a478a(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_d79e0(
    __f: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_92ed7(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_6ac79(
    __f: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_e28b8(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_28_18f6b(
    __f: *const RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
    __args: Register,
    __args_3: Register,
) {
    __Cr___invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_88_ca993(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_28_63634(
    __f: *const RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756,
    __args: Register,
    __args_3: Register,
) {
    __Cr___invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_88_5ba92(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_177f1(
    __f: *const StackMemory_IterateWasmFXRoots_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_d8b72(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_c3ba1(
    __f: *const GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_353db(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_2654a(
    __f: *const GetBufferSizeAndAlignmentFor_ValueType_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_eaf9b(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_ece50(
    __f: *const TurboshaftGraphBuildingInterface_ContBind_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_44f82(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_64da9(
    __f: *const TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_ca5ec(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_060ed(
    __f: *const TurboshaftGraphBuildingInterface_Resume_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_d09a7(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_16dc1(
    __f: *const TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_86b73(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_b7381(
    __f: *const TurboshaftGraphBuildingInterface_Switch_Lambda,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_2691c(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_6bf8d(
    __f: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_59a14(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_0fb90(
    __f: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
    __args: usize,
    __args_3: i32,
) {
    __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_61f92(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_bb338(__f: *const WasmCodeManager_NewNativeModule_Lambda) -> bool {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_a8197(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_8fd9f(__f: *const MaglevGraphBuilder_Lambda_1172) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_5d8cc(__f)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_Lambda_ref_28_74c6b(__f: *const MaglevGraphBuilder_Lambda_1182) -> ReduceResult {
    __Cr___invoke_Lambda_ref_Lambda_ref_88_aa1d9(__f)
}

#[inline]
pub unsafe fn invoke_identity_ref_ExitEdge_ref(
    __f: identity,
    __args: *const MaglevLoopPeeler_ExitEdge,
) -> *const MaglevLoopPeeler_ExitEdge {
    __invoke_identity_ref_ExitEdge_ref(__f, __args)
}

#[inline]
pub unsafe fn invoke_less_ref_i32_ref_i32_ref(__f: less, __args: i32, __args_3: i32) -> bool {
    __invoke_less_ref_i32_ref_i32_ref(__f, __args, __args_3)
}

#[inline]
pub unsafe fn invoke_less_ref_isize_ref_isize_ref(__f: less, __args: isize, __args_3: isize) -> bool {
    __invoke_less_ref_isize_ref_isize_ref(__f, __args, __args_3)
}
