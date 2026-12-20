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
// From third_party/abseil-cpp/absl/functional/internal/function_ref.h

use crate::lib::third_party::abseil_cpp::absl::functional::internal::function_ref::VoidPtr;
use crate::src::api::api::Isolate_RetryCustomAllocate_Lambda;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::heap_refs::JSFunctionRef;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
};
use crate::src::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_1fa9b,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_3ec4a,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_3f852,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_4906a,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_56f85,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_60a92,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_70db8,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_72a03,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_7d6df,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_8eb70,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_9bf41,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_9fbe8,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_adc7e,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_af4fb,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_b821c,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_c1e6b,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_cb888,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_d6188,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_e0853,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_e0891,
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_ec92e,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_01ea9, __Cr_invoke_Lambda_ref_Lambda_ref_28_06a87,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_07c51, __Cr_invoke_Lambda_ref_Lambda_ref_28_07cbc,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_09ee7, __Cr_invoke_Lambda_ref_Lambda_ref_28_0a2f3,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_0a346, __Cr_invoke_Lambda_ref_Lambda_ref_28_0b69e,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_14b8c, __Cr_invoke_Lambda_ref_Lambda_ref_28_16350,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_16d5a, __Cr_invoke_Lambda_ref_Lambda_ref_28_1e4e9,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_20ec2, __Cr_invoke_Lambda_ref_Lambda_ref_28_2672b,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_26d49, __Cr_invoke_Lambda_ref_Lambda_ref_28_2c473,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_2c687, __Cr_invoke_Lambda_ref_Lambda_ref_28_2fde0,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_3094c, __Cr_invoke_Lambda_ref_Lambda_ref_28_314e3,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_3153e, __Cr_invoke_Lambda_ref_Lambda_ref_28_333fe,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_34c4a, __Cr_invoke_Lambda_ref_Lambda_ref_28_37e8d,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_38fd3, __Cr_invoke_Lambda_ref_Lambda_ref_28_3d1d4,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_3e0db, __Cr_invoke_Lambda_ref_Lambda_ref_28_40d5c,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_418e9, __Cr_invoke_Lambda_ref_Lambda_ref_28_432ab,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_470b9, __Cr_invoke_Lambda_ref_Lambda_ref_28_4b36c,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_4bd76, __Cr_invoke_Lambda_ref_Lambda_ref_28_4cdb8,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_50605, __Cr_invoke_Lambda_ref_Lambda_ref_28_5275a,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_5306d, __Cr_invoke_Lambda_ref_Lambda_ref_28_55242,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_59b3e, __Cr_invoke_Lambda_ref_Lambda_ref_28_5e296,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_5ee94, __Cr_invoke_Lambda_ref_Lambda_ref_28_60d14,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_64651, __Cr_invoke_Lambda_ref_Lambda_ref_28_66cb7,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_699f9, __Cr_invoke_Lambda_ref_Lambda_ref_28_6ac79,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_6b56d, __Cr_invoke_Lambda_ref_Lambda_ref_28_6d2c2,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_6e5e6, __Cr_invoke_Lambda_ref_Lambda_ref_28_71b02,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_74c6b, __Cr_invoke_Lambda_ref_Lambda_ref_28_79c39,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_7f4b4, __Cr_invoke_Lambda_ref_Lambda_ref_28_800ba,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_81228, __Cr_invoke_Lambda_ref_Lambda_ref_28_83b6c,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_8fd9f, __Cr_invoke_Lambda_ref_Lambda_ref_28_9328c,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_93bfa, __Cr_invoke_Lambda_ref_Lambda_ref_28_94139,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_94396, __Cr_invoke_Lambda_ref_Lambda_ref_28_949dd,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_94eef, __Cr_invoke_Lambda_ref_Lambda_ref_28_9567a,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_96520, __Cr_invoke_Lambda_ref_Lambda_ref_28_96e59,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_9c428, __Cr_invoke_Lambda_ref_Lambda_ref_28_9e29f,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_a2423, __Cr_invoke_Lambda_ref_Lambda_ref_28_a49b9,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_a947a, __Cr_invoke_Lambda_ref_Lambda_ref_28_afaa9,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b00a3, __Cr_invoke_Lambda_ref_Lambda_ref_28_b0957,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b52ad, __Cr_invoke_Lambda_ref_Lambda_ref_28_b52c9,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b6328, __Cr_invoke_Lambda_ref_Lambda_ref_28_b6fd9,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b7f4f, __Cr_invoke_Lambda_ref_Lambda_ref_28_b8c6b,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b98c2, __Cr_invoke_Lambda_ref_Lambda_ref_28_b9f9f,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_ba6b7, __Cr_invoke_Lambda_ref_Lambda_ref_28_bab44,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bb338, __Cr_invoke_Lambda_ref_Lambda_ref_28_bb89d,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bd3c2, __Cr_invoke_Lambda_ref_Lambda_ref_28_bd7c6,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bdd74, __Cr_invoke_Lambda_ref_Lambda_ref_28_bde8e,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bef54, __Cr_invoke_Lambda_ref_Lambda_ref_28_c0127,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_c4bfe, __Cr_invoke_Lambda_ref_Lambda_ref_28_c4dac,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_c8c74, __Cr_invoke_Lambda_ref_Lambda_ref_28_c9d65,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_cb9cc, __Cr_invoke_Lambda_ref_Lambda_ref_28_ce640,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d0090, __Cr_invoke_Lambda_ref_Lambda_ref_28_d09df,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d4ebc, __Cr_invoke_Lambda_ref_Lambda_ref_28_d6b05,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d78be, __Cr_invoke_Lambda_ref_Lambda_ref_28_d79e0,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d7e3a, __Cr_invoke_Lambda_ref_Lambda_ref_28_da459,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_db356, __Cr_invoke_Lambda_ref_Lambda_ref_28_dbdba,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_e33f0, __Cr_invoke_Lambda_ref_Lambda_ref_28_e3475,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_e453f, __Cr_invoke_Lambda_ref_Lambda_ref_28_e8272,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_eae8b, __Cr_invoke_Lambda_ref_Lambda_ref_28_eb7cf,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_ee580, __Cr_invoke_Lambda_ref_Lambda_ref_28_f0345,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f0a54, __Cr_invoke_Lambda_ref_Lambda_ref_28_f2588,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f2ede, __Cr_invoke_Lambda_ref_Lambda_ref_28_f37ec,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f39e3, __Cr_invoke_Lambda_ref_Lambda_ref_28_f5695,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f58b5, __Cr_invoke_Lambda_ref_Lambda_ref_28_f9306,
    __Cr_invoke_Lambda_ref_Lambda_ref_28_fe788,
    __Cr_invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_28_18f6b,
    __Cr_invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_28_63634,
    __Cr_invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_28_1b7c4,
    __Cr_invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_28_ce57e,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_16817, __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_39a7f,
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ff4de,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_060ed,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_0fb90,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_16dc1,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_177f1,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_2654a,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_3cab8,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_42951,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_64da9,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_6bf8d,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_b7381,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_c3ba1,
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_ece50, invoke_0050, invoke_0118, invoke_01f3,
    invoke_0258, invoke_027e, invoke_02ee, invoke_0327, invoke_0384, invoke_03ff, invoke_0412, invoke_044e,
    invoke_046b, invoke_04ee, invoke_059e, invoke_063a, invoke_0664, invoke_0756, invoke_07a4, invoke_0a56,
    invoke_0b35, invoke_0b60, invoke_0c66, invoke_0ca9, invoke_0cd8, invoke_0e4a, invoke_0e6f, invoke_0ee4,
    invoke_0ef4, invoke_0f84, invoke_0fe3, invoke_1033, invoke_1070, invoke_10cc, invoke_1190, invoke_1223,
    invoke_1251, invoke_134c, invoke_1419, invoke_142d, invoke_1476, invoke_1481, invoke_153a, invoke_1549,
    invoke_15b8, invoke_16cd, invoke_1751, invoke_1951, invoke_1a03, invoke_1adb, invoke_1b91, invoke_1bbb,
    invoke_1d3f, invoke_1d61, invoke_1d8d, invoke_1ea7, invoke_1f6a, invoke_1fed, invoke_2002, invoke_20fa,
    invoke_215a, invoke_2228, invoke_226d, invoke_22f3, invoke_2315, invoke_2451, invoke_2452, invoke_2472,
    invoke_2581, invoke_25b5, invoke_25e3, invoke_2618, invoke_280b, invoke_283c, invoke_298d, invoke_2afc,
    invoke_2b0b, invoke_2b37, invoke_2b78, invoke_2c82, invoke_2caf, invoke_2e3a, invoke_2eb0, invoke_2f26,
    invoke_2f4c, invoke_3048, invoke_3183, invoke_3231, invoke_331c, invoke_34e8, invoke_363a, invoke_3758,
    invoke_389f, invoke_38ba, invoke_39f7, invoke_3a0b, invoke_3abd, invoke_3b2b, invoke_3d05, invoke_3d99,
    invoke_3db6, invoke_3ece, invoke_3f5b, invoke_3f92, invoke_40a4, invoke_4122, invoke_41cd, invoke_41ee,
    invoke_430e, invoke_4322, invoke_4463, invoke_4489, invoke_44d8, invoke_4500, invoke_453c, invoke_4590,
    invoke_4793, invoke_47d3, invoke_49c2, invoke_4aba, invoke_4b23, invoke_4c82, invoke_4d1a, invoke_4d71,
    invoke_4d84, invoke_4dd0, invoke_4eb1, invoke_5053, invoke_5072, invoke_50f9, invoke_5142, invoke_521f,
    invoke_5278, invoke_5393, invoke_5462, invoke_5522, invoke_55f9, invoke_566c, invoke_590d, invoke_59fe,
    invoke_5a7e, invoke_5bbe, invoke_5be6, invoke_5c96, invoke_5cdc, invoke_5d8a, invoke_5e0f, invoke_5f4b,
    invoke_6051, invoke_60c3, invoke_6111, invoke_6120, invoke_616d, invoke_6171, invoke_61ad, invoke_61b8,
    invoke_6204, invoke_6431, invoke_6559, invoke_65f3, invoke_6693, invoke_68c1, invoke_6a12, invoke_6b6d,
    invoke_6c65, invoke_6cad, invoke_6cdc, invoke_6d16, invoke_6e35, invoke_6e56, invoke_6e91, invoke_701d,
    invoke_706a, invoke_708f, invoke_70b8, invoke_7196, invoke_71d9, invoke_7207, invoke_726d, invoke_72cd,
    invoke_7327, invoke_73d4, invoke_740c, invoke_7436, invoke_7483, invoke_74f2, invoke_7572, invoke_757b,
    invoke_75a3, invoke_76a9, invoke_770b, invoke_7793, invoke_7908, invoke_7910, invoke_79bc, invoke_7a81,
    invoke_7a92, invoke_7bf1, invoke_7ddd, invoke_7e7b, invoke_7ef4, invoke_7f74, invoke_7fc1, invoke_7fce,
    invoke_8054, invoke_81f6, invoke_826a, invoke_82c3, invoke_83ac, invoke_8461, invoke_851f, invoke_853f,
    invoke_8559, invoke_858d, invoke_8605, invoke_86dd, invoke_88d5, invoke_894e, invoke_89a6, invoke_8a6d,
    invoke_8b12, invoke_8bcb, invoke_8bdf, invoke_8c33, invoke_8cba, invoke_8cde, invoke_8ce2, invoke_8d4e,
    invoke_8ddc, invoke_8e02, invoke_8e09, invoke_8e25, invoke_8e58, invoke_8f2c, invoke_8f32, invoke_9014,
    invoke_90c3, invoke_90d7, invoke_9154, invoke_9171, invoke_9287, invoke_92c7, invoke_936c, invoke_9451,
    invoke_94a6, invoke_95b7, invoke_9614, invoke_961c, invoke_968e, invoke_96de, invoke_9747, invoke_9749,
    invoke_97b1, invoke_9805, invoke_9881, invoke_9a20, invoke_9a38, invoke_9a71, invoke_9a95, invoke_9beb,
    invoke_9c0a, invoke_9dbf, invoke_9dd7, invoke_9e3c, invoke_9ec3, invoke_Lambda_ref_26ce, invoke_Lambda_ref_af54,
    invoke_Lambda_ref_d316, invoke_Lambda_ref_da3c, invoke_Lambda_ref_f24c, invoke_Lambda_ref_f26f,
    invoke_Lambda_ref_faae, invoke_a06e, invoke_a102, invoke_a16c, invoke_a1f1, invoke_a2b8, invoke_a2be, invoke_a503,
    invoke_a51c, invoke_a58b, invoke_a5e4, invoke_a603, invoke_a78e, invoke_a8ba, invoke_a93d, invoke_a969,
    invoke_a9b5, invoke_a9e6, invoke_ab25, invoke_ab86, invoke_abf7, invoke_ad87, invoke_ada0, invoke_aee0,
    invoke_aef7, invoke_af7c, invoke_af9d, invoke_afb4, invoke_b182, invoke_b1bb, invoke_b1d8, invoke_b264,
    invoke_b44e, invoke_b49a, invoke_b502, invoke_b5ce, invoke_b72f, invoke_b758, invoke_b80b, invoke_b8f3,
    invoke_b924, invoke_b957, invoke_b999, invoke_ba04, invoke_ba2f, invoke_bab7, invoke_baf3, invoke_bb37,
    invoke_bbe1, invoke_bc04, invoke_bca1, invoke_bd0f, invoke_bd3e, invoke_bdfc, invoke_be2c, invoke_beaa,
    invoke_bff8, invoke_bffa, invoke_c07a, invoke_c09a, invoke_c0b4, invoke_c0f7, invoke_c107, invoke_c115,
    invoke_c135, invoke_c31d, invoke_c423, invoke_c425, invoke_c55a, invoke_c6a1, invoke_c73c, invoke_c809,
    invoke_c8b1, invoke_c8cd, invoke_c930, invoke_cab7, invoke_cae7, invoke_cb30, invoke_cbe7, invoke_cced,
    invoke_cd22, invoke_cd51, invoke_cdf9, invoke_ce09, invoke_ce6c, invoke_ce75, invoke_d052, invoke_d129,
    invoke_d1ba, invoke_d2ae, invoke_d2ee, invoke_d2f9, invoke_d400, invoke_d7b3, invoke_d827, invoke_d85f,
    invoke_d8d2, invoke_d98f, invoke_da50, invoke_da61, invoke_da67, invoke_dbc0, invoke_dbd5, invoke_dd93,
    invoke_dded, invoke_df44, invoke_df9e, invoke_e1a3, invoke_e283, invoke_e2c0, invoke_e322, invoke_e359,
    invoke_e40d, invoke_e4f3, invoke_e531, invoke_e569, invoke_e573, invoke_e5dc, invoke_e6f4, invoke_e759,
    invoke_e7fb, invoke_e8ae, invoke_ea3e, invoke_eac5, invoke_eae1, invoke_eb23, invoke_eb47, invoke_eb50,
    invoke_ed46, invoke_ed51, invoke_ee19, invoke_eec0, invoke_eee4, invoke_ef48, invoke_efa2, invoke_f2b6,
    invoke_f3b0, invoke_f3b0_HashKey_Hash_CheckFloat64IsSmi_ptr_1_0_ref, invoke_f3fb, invoke_f552, invoke_f604,
    invoke_f683, invoke_f6de, invoke_f7d4, invoke_f842, invoke_f90d, invoke_f93a, invoke_f98a, invoke_fb44,
    invoke_fc54, invoke_fccc, invoke_fd8c, invoke_fd8f, invoke_fe37, invoke_fe5c, invoke_fe97,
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
use crate::src::maglev::maglev_ir::{Node, ValueNode};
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
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;

pub unsafe fn InvokeObject_Lambda_ref_void_753f_plain(p0: usize, p1: *const ctrl_t, p2: *mut rt::c_void) {
    InvokeObject_Lambda_ref_void_753f(rt::same_bytes(p0), p1, p2)
}

//
// InvokeObject and InvokeFunction provide static "Invoke" functions that can be
// used as Invokers for objects or functions respectively.
//
// static_cast<R> handles the case the return type is void.
pub unsafe fn InvokeObject_Lambda_ref_void_753f(ptr: VoidPtr, args: *const ctrl_t, args_3: *mut rt::c_void) {
    invoke_Lambda_ref_d316(ptr.obj as *mut HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda, args, args_3);
}

pub unsafe fn InvokeObject_b41f_plain(p0: usize, p1: usize) -> usize { InvokeObject_b41f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b41f(ptr: VoidPtr, args: usize) -> usize {
    invoke_6171(ptr.obj as *mut HashKey_Hash_8f1e, args)
}

pub unsafe fn InvokeObject_d252_plain(p0: usize, p1: usize) -> usize { InvokeObject_d252(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d252(ptr: VoidPtr, args: usize) -> usize {
    invoke_9614(ptr.obj as *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6, args)
}

pub unsafe fn InvokeObject_e36a_plain(p0: usize, p1: usize) -> usize { InvokeObject_e36a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e36a(ptr: VoidPtr, args: usize) -> usize {
    invoke_8ce2(ptr.obj as *mut HashKey_Hash_const_AstRawString_ptr_1_0, args)
}

pub unsafe fn InvokeObject_edb8_plain(p0: usize, p1: usize) -> usize { InvokeObject_edb8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_edb8(ptr: VoidPtr, args: usize) -> usize {
    invoke_2caf(ptr.obj as *mut HashKey_Hash_const_Instruction_ptr_1_0, args)
}

pub unsafe fn InvokeObject_dd04_plain(p0: usize, p1: usize) -> usize { InvokeObject_dd04(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dd04(ptr: VoidPtr, args: usize) -> usize {
    invoke_fd8f(ptr.obj as *mut HashKey_Hash_const_AllocateOp_ptr_1_0, args)
}

pub unsafe fn InvokeObject_ff84_plain(p0: usize, p1: usize) -> usize { InvokeObject_ff84(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ff84(ptr: VoidPtr, args: usize) -> usize {
    invoke_1d8d(ptr.obj as *mut HashKey_Hash_const_PackNode_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4bfd_plain(p0: usize, p1: usize) -> usize { InvokeObject_4bfd(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4bfd(ptr: VoidPtr, args: usize) -> usize {
    invoke_6e56(ptr.obj as *mut HashKey_Hash_const_BasicBlock_ptr_1_0, args)
}

pub unsafe fn InvokeObject_c335_plain(p0: usize, p1: usize) -> usize { InvokeObject_c335(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c335(ptr: VoidPtr, args: usize) -> usize {
    invoke_5d8a(ptr.obj as *mut HashKey_Hash_const_NodeBase_ptr_1_0, args)
}

pub unsafe fn InvokeObject_1b77_plain(p0: usize, p1: usize) -> usize { InvokeObject_1b77(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1b77(ptr: VoidPtr, args: usize) -> usize {
    invoke_5393(ptr.obj as *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be, args)
}

pub unsafe fn InvokeObject_7409_plain(p0: usize, p1: usize) -> usize { InvokeObject_7409(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7409(ptr: VoidPtr, args: usize) -> usize {
    invoke_50f9(ptr.obj as *mut HashKey_Hash_Isolate_ptr_1_0, args)
}

pub unsafe fn InvokeObject_03b5_plain(p0: usize, p1: usize) -> usize { InvokeObject_03b5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_03b5(ptr: VoidPtr, args: usize) -> usize {
    invoke_fb44(ptr.obj as *mut HashKey_Hash_NormalPage_ptr_1_0, args)
}

pub unsafe fn InvokeObject_60d8_plain(p0: usize, p1: usize) -> usize { InvokeObject_60d8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_60d8(ptr: VoidPtr, args: usize) -> usize {
    invoke_c809(ptr.obj as *mut HashKey_Hash_Block_ptr_1_0, args)
}

pub unsafe fn InvokeObject_0902_plain(p0: usize, p1: usize) -> usize { InvokeObject_0902(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0902(ptr: VoidPtr, args: usize) -> usize {
    invoke_c55a(ptr.obj as *mut HashKey_Hash_BasicBlock_ptr_1_0, args)
}

pub unsafe fn InvokeObject_47a2_plain(p0: usize, p1: usize) -> usize { InvokeObject_47a2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_47a2(ptr: VoidPtr, args: usize) -> usize {
    invoke_eae1(ptr.obj as *mut HashKey_Hash_DeoptFrame_ptr_1_0, args)
}

pub unsafe fn InvokeObject_23bc_plain(p0: usize, p1: usize) -> usize { InvokeObject_23bc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_23bc(ptr: VoidPtr, args: usize) -> usize {
    invoke_3a0b(ptr.obj as *mut HashKey_Hash_InlinedAllocation_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d851_plain(p0: usize, p1: usize) -> usize { InvokeObject_d851(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d851(ptr: VoidPtr, args: usize) -> usize {
    invoke_ada0(ptr.obj as *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f, args)
}

pub unsafe fn InvokeObject_0228_plain(p0: usize, p1: usize) -> usize { InvokeObject_0228(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0228(ptr: VoidPtr, args: usize) -> usize {
    invoke_eac5(ptr.obj as *mut HashKey_Hash_Abort_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d2b0_plain(p0: usize, p1: usize) -> usize { InvokeObject_d2b0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d2b0(ptr: VoidPtr, args: usize) -> usize {
    invoke_5be6(ptr.obj as *mut HashKey_Hash_30d6, args)
}

pub unsafe fn InvokeObject_497b_plain(p0: usize, p1: usize) -> usize { InvokeObject_497b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_497b(ptr: VoidPtr, args: usize) -> usize {
    invoke_a16c(ptr.obj as *mut HashKey_Hash_AllocationBlock_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d1a2_plain(p0: usize, p1: usize) -> usize { InvokeObject_d1a2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d1a2(ptr: VoidPtr, args: usize) -> usize {
    invoke_c6a1(ptr.obj as *mut HashKey_Hash_ArgumentsElements_ptr_1_0, args)
}

pub unsafe fn InvokeObject_1753_plain(p0: usize, p1: usize) -> usize { InvokeObject_1753(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1753(ptr: VoidPtr, args: usize) -> usize {
    invoke_0a56(ptr.obj as *mut HashKey_Hash_ArgumentsLength_ptr_1_0, args)
}

pub unsafe fn InvokeObject_bd8e_plain(p0: usize, p1: usize) -> usize { InvokeObject_bd8e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bd8e(ptr: VoidPtr, args: usize) -> usize {
    invoke_c0f7(ptr.obj as *mut HashKey_Hash_AssertInt32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_550e_plain(p0: usize, p1: usize) -> usize { InvokeObject_550e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_550e(ptr: VoidPtr, args: usize) -> usize {
    invoke_cced(ptr.obj as *mut HashKey_Hash_AssertPeeled_ptr_1_0, args)
}

pub unsafe fn InvokeObject_eff6_plain(p0: usize, p1: usize) -> usize { InvokeObject_eff6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_eff6(ptr: VoidPtr, args: usize) -> usize {
    invoke_063a(ptr.obj as *mut HashKey_Hash_AssertRangeFloat64_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a714_plain(p0: usize, p1: usize) -> usize { InvokeObject_a714(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a714(ptr: VoidPtr, args: usize) -> usize {
    invoke_0e4a(ptr.obj as *mut HashKey_Hash_AssertRangeInt32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d144_plain(p0: usize, p1: usize) -> usize { InvokeObject_d144(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d144(ptr: VoidPtr, args: usize) -> usize {
    invoke_ba04(ptr.obj as *mut HashKey_Hash_AssumeMap_ptr_1_0, args)
}

pub unsafe fn InvokeObject_1db4_plain(p0: usize, p1: usize) -> usize { InvokeObject_1db4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1db4(ptr: VoidPtr, args: usize) -> usize {
    invoke_b999(ptr.obj as *mut HashKey_Hash_AssumeType_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8016_plain(p0: usize, p1: usize) -> usize { InvokeObject_8016(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8016(ptr: VoidPtr, args: usize) -> usize {
    invoke_6a12(ptr.obj as *mut HashKey_Hash_e1b1, args)
}

pub unsafe fn InvokeObject_11ad_plain(p0: usize, p1: usize) -> usize { InvokeObject_11ad(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_11ad(ptr: VoidPtr, args: usize) -> usize {
    invoke_9747(ptr.obj as *mut HashKey_Hash_BigIntCompare_ptr_1_0, args)
}

pub unsafe fn InvokeObject_dbc3_plain(p0: usize, p1: usize) -> usize { InvokeObject_dbc3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dbc3(ptr: VoidPtr, args: usize) -> usize {
    invoke_7908(ptr.obj as *mut HashKey_Hash_BigIntNegate_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4a82_plain(p0: usize, p1: usize) -> usize { InvokeObject_4a82(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4a82(ptr: VoidPtr, args: usize) -> usize {
    invoke_6431(ptr.obj as *mut HashKey_Hash_0f34, args)
}

pub unsafe fn InvokeObject_05cc_plain(p0: usize, p1: usize) -> usize { InvokeObject_05cc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_05cc(ptr: VoidPtr, args: usize) -> usize {
    invoke_c425(ptr.obj as *mut HashKey_Hash_89f8, args)
}

pub unsafe fn InvokeObject_82e0_plain(p0: usize, p1: usize) -> usize { InvokeObject_82e0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_82e0(ptr: VoidPtr, args: usize) -> usize {
    invoke_d85f(ptr.obj as *mut HashKey_Hash_cde9, args)
}

pub unsafe fn InvokeObject_8a7d_plain(p0: usize, p1: usize) -> usize { InvokeObject_8a7d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8a7d(ptr: VoidPtr, args: usize) -> usize {
    invoke_bc04(ptr.obj as *mut HashKey_Hash_225d, args)
}

pub unsafe fn InvokeObject_1cde_plain(p0: usize, p1: usize) -> usize { InvokeObject_1cde(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1cde(ptr: VoidPtr, args: usize) -> usize {
    invoke_ab86(ptr.obj as *mut HashKey_Hash_2a7e, args)
}

pub unsafe fn InvokeObject_7a03_plain(p0: usize, p1: usize) -> usize { InvokeObject_7a03(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7a03(ptr: VoidPtr, args: usize) -> usize {
    invoke_be2c(ptr.obj as *mut HashKey_Hash_30d9, args)
}

pub unsafe fn InvokeObject_e470_plain(p0: usize, p1: usize) -> usize { InvokeObject_e470(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e470(ptr: VoidPtr, args: usize) -> usize {
    invoke_cd51(ptr.obj as *mut HashKey_Hash_4743, args)
}

pub unsafe fn InvokeObject_5640_plain(p0: usize, p1: usize) -> usize { InvokeObject_5640(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5640(ptr: VoidPtr, args: usize) -> usize {
    invoke_3183(ptr.obj as *mut HashKey_Hash_2db9, args)
}

pub unsafe fn InvokeObject_9573_plain(p0: usize, p1: usize) -> usize { InvokeObject_9573(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9573(ptr: VoidPtr, args: usize) -> usize {
    invoke_2f26(ptr.obj as *mut HashKey_Hash_9987, args)
}

pub unsafe fn InvokeObject_6936_plain(p0: usize, p1: usize) -> usize { InvokeObject_6936(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6936(ptr: VoidPtr, args: usize) -> usize {
    invoke_7436(ptr.obj as *mut HashKey_Hash_BranchIfJSReceiver_ptr_1_0, args)
}

pub unsafe fn InvokeObject_857c_plain(p0: usize, p1: usize) -> usize { InvokeObject_857c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_857c(ptr: VoidPtr, args: usize) -> usize {
    invoke_9749(ptr.obj as *mut HashKey_Hash_9160, args)
}

pub unsafe fn InvokeObject_3899_plain(p0: usize, p1: usize) -> usize { InvokeObject_3899(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3899(ptr: VoidPtr, args: usize) -> usize {
    invoke_a2be(ptr.obj as *mut HashKey_Hash_6a1f, args)
}

pub unsafe fn InvokeObject_2bd8_plain(p0: usize, p1: usize) -> usize { InvokeObject_2bd8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2bd8(ptr: VoidPtr, args: usize) -> usize {
    invoke_49c2(ptr.obj as *mut HashKey_Hash_BranchIfSmi_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a1d9_plain(p0: usize, p1: usize) -> usize { InvokeObject_a1d9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a1d9(ptr: VoidPtr, args: usize) -> usize {
    invoke_bab7(ptr.obj as *mut HashKey_Hash_5763, args)
}

pub unsafe fn InvokeObject_23fb_plain(p0: usize, p1: usize) -> usize { InvokeObject_23fb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_23fb(ptr: VoidPtr, args: usize) -> usize {
    invoke_fe37(ptr.obj as *mut HashKey_Hash_eafa, args)
}

pub unsafe fn InvokeObject_21af_plain(p0: usize, p1: usize) -> usize { InvokeObject_21af(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_21af(ptr: VoidPtr, args: usize) -> usize {
    invoke_25e3(ptr.obj as *mut HashKey_Hash_6315, args)
}

pub unsafe fn InvokeObject_2413_plain(p0: usize, p1: usize) -> usize { InvokeObject_2413(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2413(ptr: VoidPtr, args: usize) -> usize {
    invoke_bbe1(ptr.obj as *mut HashKey_Hash_5784, args)
}

pub unsafe fn InvokeObject_a0a8_plain(p0: usize, p1: usize) -> usize { InvokeObject_a0a8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a0a8(ptr: VoidPtr, args: usize) -> usize {
    invoke_1d3f(ptr.obj as *mut HashKey_Hash_4d49, args)
}

pub unsafe fn InvokeObject_790a_plain(p0: usize, p1: usize) -> usize { InvokeObject_790a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_790a(ptr: VoidPtr, args: usize) -> usize {
    invoke_9a38(ptr.obj as *mut HashKey_Hash_54dd, args)
}

pub unsafe fn InvokeObject_02ae_plain(p0: usize, p1: usize) -> usize { InvokeObject_02ae(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_02ae(ptr: VoidPtr, args: usize) -> usize {
    invoke_d2f9(ptr.obj as *mut HashKey_Hash_6a83, args)
}

pub unsafe fn InvokeObject_bb58_plain(p0: usize, p1: usize) -> usize { InvokeObject_bb58(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bb58(ptr: VoidPtr, args: usize) -> usize {
    invoke_590d(ptr.obj as *mut HashKey_Hash_Call_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9378_plain(p0: usize, p1: usize) -> usize { InvokeObject_9378(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9378(ptr: VoidPtr, args: usize) -> usize {
    invoke_8bdf(ptr.obj as *mut HashKey_Hash_CallBuiltin_ptr_1_0, args)
}

pub unsafe fn InvokeObject_eb38_plain(p0: usize, p1: usize) -> usize { InvokeObject_eb38(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_eb38(ptr: VoidPtr, args: usize) -> usize {
    invoke_fd8c(ptr.obj as *mut HashKey_Hash_CallForwardVarargs_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8d93_plain(p0: usize, p1: usize) -> usize { InvokeObject_8d93(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8d93(ptr: VoidPtr, args: usize) -> usize {
    invoke_16cd(ptr.obj as *mut HashKey_Hash_5db1, args)
}

pub unsafe fn InvokeObject_8278_plain(p0: usize, p1: usize) -> usize { InvokeObject_8278(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8278(ptr: VoidPtr, args: usize) -> usize {
    invoke_70b8(ptr.obj as *mut HashKey_Hash_CallKnownBuiltin_ptr_1_0, args)
}

pub unsafe fn InvokeObject_dee3_plain(p0: usize, p1: usize) -> usize { InvokeObject_dee3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dee3(ptr: VoidPtr, args: usize) -> usize {
    invoke_2452(ptr.obj as *mut HashKey_Hash_CallKnownJSFunction_ptr_1_0, args)
}

pub unsafe fn InvokeObject_1e45_plain(p0: usize, p1: usize) -> usize { InvokeObject_1e45(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1e45(ptr: VoidPtr, args: usize) -> usize {
    invoke_226d(ptr.obj as *mut HashKey_Hash_CallRuntime_ptr_1_0, args)
}

pub unsafe fn functional_internal_InvokeObject_250d_plain_VoidPtr_usize_73_6966f(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_250d_VoidPtr_usize_73_a250d(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_250d_VoidPtr_usize_73_a250d(ptr: VoidPtr, args: usize) -> usize {
    invoke_cd22(ptr.obj as *mut HashKey_Hash_CallSelf_ptr_1_0, args)
}

pub unsafe fn InvokeObject_74dd_plain(p0: usize, p1: usize) -> usize { InvokeObject_74dd(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_74dd(ptr: VoidPtr, args: usize) -> usize {
    invoke_0f84(ptr.obj as *mut HashKey_Hash_CallWithArrayLike_ptr_1_0, args)
}

pub unsafe fn InvokeObject_3c6a_plain(p0: usize, p1: usize) -> usize { InvokeObject_3c6a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3c6a(ptr: VoidPtr, args: usize) -> usize {
    invoke_4eb1(ptr.obj as *mut HashKey_Hash_CallWithSpread_ptr_1_0, args)
}

pub unsafe fn InvokeObject_3afb_plain(p0: usize, p1: usize) -> usize { InvokeObject_3afb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3afb(ptr: VoidPtr, args: usize) -> usize {
    invoke_7ddd(ptr.obj as *mut HashKey_Hash_a3fd, args)
}

pub unsafe fn InvokeObject_ddeb_plain(p0: usize, p1: usize) -> usize { InvokeObject_ddeb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ddeb(ptr: VoidPtr, args: usize) -> usize {
    invoke_c930(ptr.obj as *mut HashKey_Hash_cd65, args)
}

pub unsafe fn InvokeObject_11ea_plain(p0: usize, p1: usize) -> usize { InvokeObject_11ea(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_11ea(ptr: VoidPtr, args: usize) -> usize {
    invoke_9dd7(ptr.obj as *mut HashKey_Hash_702c, args)
}

pub unsafe fn InvokeObject_94f7_plain(p0: usize, p1: usize) -> usize { InvokeObject_94f7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_94f7(ptr: VoidPtr, args: usize) -> usize {
    invoke_73d4(ptr.obj as *mut HashKey_Hash_74d4, args)
}

pub unsafe fn InvokeObject_fcec_plain(p0: usize, p1: usize) -> usize { InvokeObject_fcec(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fcec(ptr: VoidPtr, args: usize) -> usize {
    invoke_71d9(ptr.obj as *mut HashKey_Hash_fb54, args)
}

pub unsafe fn InvokeObject_e871_plain(p0: usize, p1: usize) -> usize { InvokeObject_e871(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e871(ptr: VoidPtr, args: usize) -> usize {
    invoke_e40d(ptr.obj as *mut HashKey_Hash_0f0e, args)
}

pub unsafe fn InvokeObject_41fd_plain(p0: usize, p1: usize) -> usize { InvokeObject_41fd(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_41fd(ptr: VoidPtr, args: usize) -> usize {
    invoke_b72f(ptr.obj as *mut HashKey_Hash_659b, args)
}

pub unsafe fn InvokeObject_df5d_plain(p0: usize, p1: usize) -> usize { InvokeObject_df5d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_df5d(ptr: VoidPtr, args: usize) -> usize {
    invoke_e5dc(ptr.obj as *mut HashKey_Hash_8f0e, args)
}

pub unsafe fn InvokeObject_6d9a_plain(p0: usize, p1: usize) -> usize { InvokeObject_6d9a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6d9a(ptr: VoidPtr, args: usize) -> usize {
    invoke_6b6d(ptr.obj as *mut HashKey_Hash_8a9a, args)
}

pub unsafe fn InvokeObject_a12e_plain(p0: usize, p1: usize) -> usize { InvokeObject_a12e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a12e(ptr: VoidPtr, args: usize) -> usize {
    invoke_4dd0(ptr.obj as *mut HashKey_Hash_3c15, args)
}

pub unsafe fn InvokeObject_c76d_plain(p0: usize, p1: usize) -> usize { InvokeObject_c76d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c76d(ptr: VoidPtr, args: usize) -> usize {
    invoke_68c1(ptr.obj as *mut HashKey_Hash_CheckDynamicValue_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7f01_plain(p0: usize, p1: usize) -> usize { InvokeObject_7f01(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7f01(ptr: VoidPtr, args: usize) -> usize {
    invoke_f3b0_HashKey_Hash_CheckFloat64IsSmi_ptr_1_0_ref(ptr.obj as *mut HashKey_Hash_CheckFloat64IsSmi_ptr_1_0, args)
}

pub unsafe fn InvokeObject_401b_plain(p0: usize, p1: usize) -> usize { InvokeObject_401b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_401b(ptr: VoidPtr, args: usize) -> usize {
    invoke_b1bb(ptr.obj as *mut HashKey_Hash_a21e, args)
}

pub unsafe fn InvokeObject_1953_plain(p0: usize, p1: usize) -> usize { InvokeObject_1953(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1953(ptr: VoidPtr, args: usize) -> usize {
    invoke_20fa(ptr.obj as *mut HashKey_Hash_CheckHeapObject_ptr_1_0, args)
}

pub unsafe fn InvokeObject_af51_plain(p0: usize, p1: usize) -> usize { InvokeObject_af51(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_af51(ptr: VoidPtr, args: usize) -> usize {
    invoke_6559(ptr.obj as *mut HashKey_Hash_1443, args)
}

pub unsafe fn InvokeObject_c2e0_plain(p0: usize, p1: usize) -> usize { InvokeObject_c2e0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c2e0(ptr: VoidPtr, args: usize) -> usize {
    invoke_75a3(ptr.obj as *mut HashKey_Hash_73c4, args)
}

pub unsafe fn InvokeObject_9b26_plain(p0: usize, p1: usize) -> usize { InvokeObject_9b26(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9b26(ptr: VoidPtr, args: usize) -> usize {
    invoke_1adb(ptr.obj as *mut HashKey_Hash_CheckHomomorphicMap_ptr_1_0, args)
}

pub unsafe fn InvokeObject_e252_plain(p0: usize, p1: usize) -> usize { InvokeObject_e252(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e252(ptr: VoidPtr, args: usize) -> usize {
    invoke_e8ae(ptr.obj as *mut HashKey_Hash_CheckInstanceType_ptr_1_0, args)
}

pub unsafe fn InvokeObject_5b24_plain(p0: usize, p1: usize) -> usize { InvokeObject_5b24(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5b24(ptr: VoidPtr, args: usize) -> usize {
    invoke_1fed(ptr.obj as *mut HashKey_Hash_CheckInt32Condition_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f6fc_plain(p0: usize, p1: usize) -> usize { InvokeObject_f6fc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f6fc(ptr: VoidPtr, args: usize) -> usize {
    invoke_2b78(ptr.obj as *mut HashKey_Hash_CheckInt32IsSmi_ptr_1_0, args)
}

pub unsafe fn InvokeObject_20a6_plain(p0: usize, p1: usize) -> usize { InvokeObject_20a6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_20a6(ptr: VoidPtr, args: usize) -> usize {
    invoke_d98f(ptr.obj as *mut HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b799_plain(p0: usize, p1: usize) -> usize { InvokeObject_b799(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b799(ptr: VoidPtr, args: usize) -> usize {
    invoke_c107(ptr.obj as *mut HashKey_Hash_08b6, args)
}

pub unsafe fn InvokeObject_0aea_plain(p0: usize, p1: usize) -> usize { InvokeObject_0aea(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0aea(ptr: VoidPtr, args: usize) -> usize {
    invoke_961c(ptr.obj as *mut HashKey_Hash_3269, args)
}

pub unsafe fn InvokeObject_4f29_plain(p0: usize, p1: usize) -> usize { InvokeObject_4f29(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4f29(ptr: VoidPtr, args: usize) -> usize {
    invoke_da50(ptr.obj as *mut HashKey_Hash_CheckMaglevType_ptr_1_0, args)
}

pub unsafe fn InvokeObject_1e8f_plain(p0: usize, p1: usize) -> usize { InvokeObject_1e8f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1e8f(ptr: VoidPtr, args: usize) -> usize {
    invoke_f7d4(ptr.obj as *mut HashKey_Hash_CheckMaps_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6d54_plain(p0: usize, p1: usize) -> usize { InvokeObject_6d54(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6d54(ptr: VoidPtr, args: usize) -> usize {
    invoke_afb4(ptr.obj as *mut HashKey_Hash_e2a5, args)
}

pub unsafe fn InvokeObject_8c46_plain(p0: usize, p1: usize) -> usize { InvokeObject_8c46(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8c46(ptr: VoidPtr, args: usize) -> usize {
    invoke_d827(ptr.obj as *mut HashKey_Hash_ef4b, args)
}

pub unsafe fn InvokeObject_868a_plain(p0: usize, p1: usize) -> usize { InvokeObject_868a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_868a(ptr: VoidPtr, args: usize) -> usize {
    invoke_6e91(ptr.obj as *mut HashKey_Hash_f08b, args)
}

pub unsafe fn InvokeObject_cbff_plain(p0: usize, p1: usize) -> usize { InvokeObject_cbff(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cbff(ptr: VoidPtr, args: usize) -> usize {
    invoke_8c33(ptr.obj as *mut HashKey_Hash_CheckNotHole_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b632_plain(p0: usize, p1: usize) -> usize { InvokeObject_b632(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b632(ptr: VoidPtr, args: usize) -> usize {
    invoke_770b(ptr.obj as *mut HashKey_Hash_CheckNotUndefined_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7239_plain(p0: usize, p1: usize) -> usize { InvokeObject_7239(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7239(ptr: VoidPtr, args: usize) -> usize {
    invoke_a51c(ptr.obj as *mut HashKey_Hash_CheckNumber_ptr_1_0, args)
}

pub unsafe fn InvokeObject_aee7_plain(p0: usize, p1: usize) -> usize { InvokeObject_aee7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_aee7(ptr: VoidPtr, args: usize) -> usize {
    invoke_9dbf(ptr.obj as *mut HashKey_Hash_CheckSmi_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8560_plain(p0: usize, p1: usize) -> usize { InvokeObject_8560(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8560(ptr: VoidPtr, args: usize) -> usize {
    invoke_4322(ptr.obj as *mut HashKey_Hash_CheckString_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b5a4_plain(p0: usize, p1: usize) -> usize { InvokeObject_b5a4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b5a4(ptr: VoidPtr, args: usize) -> usize {
    invoke_dbc0(ptr.obj as *mut HashKey_Hash_986c, args)
}

pub unsafe fn InvokeObject_165a_plain(p0: usize, p1: usize) -> usize { InvokeObject_165a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_165a(ptr: VoidPtr, args: usize) -> usize {
    invoke_027e(ptr.obj as *mut HashKey_Hash_023b, args)
}

pub unsafe fn InvokeObject_2166_plain(p0: usize, p1: usize) -> usize { InvokeObject_2166(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2166(ptr: VoidPtr, args: usize) -> usize {
    invoke_5142(ptr.obj as *mut HashKey_Hash_CheckSymbol_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6b0f_plain(p0: usize, p1: usize) -> usize { InvokeObject_6b0f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6b0f(ptr: VoidPtr, args: usize) -> usize {
    invoke_dd93(ptr.obj as *mut HashKey_Hash_c8af, args)
}

pub unsafe fn InvokeObject_cabd_plain(p0: usize, p1: usize) -> usize { InvokeObject_cabd(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cabd(ptr: VoidPtr, args: usize) -> usize {
    invoke_5c96(ptr.obj as *mut HashKey_Hash_6345, args)
}

pub unsafe fn InvokeObject_7fdc_plain(p0: usize, p1: usize) -> usize { InvokeObject_7fdc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7fdc(ptr: VoidPtr, args: usize) -> usize {
    invoke_b44e(ptr.obj as *mut HashKey_Hash_CheckUint32IsSmi_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4478_plain(p0: usize, p1: usize) -> usize { InvokeObject_4478(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4478(ptr: VoidPtr, args: usize) -> usize {
    invoke_7a92(ptr.obj as *mut HashKey_Hash_CheckValue_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d95d_plain(p0: usize, p1: usize) -> usize { InvokeObject_d95d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d95d(ptr: VoidPtr, args: usize) -> usize {
    invoke_61b8(ptr.obj as *mut HashKey_Hash_4871, args)
}

pub unsafe fn InvokeObject_0f06_plain(p0: usize, p1: usize) -> usize { InvokeObject_0f06(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0f06(ptr: VoidPtr, args: usize) -> usize {
    invoke_8e02(ptr.obj as *mut HashKey_Hash_1d54, args)
}

pub unsafe fn InvokeObject_9953_plain(p0: usize, p1: usize) -> usize { InvokeObject_9953(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9953(ptr: VoidPtr, args: usize) -> usize {
    invoke_55f9(ptr.obj as *mut HashKey_Hash_5678, args)
}

pub unsafe fn InvokeObject_a5d3_plain(p0: usize, p1: usize) -> usize { InvokeObject_a5d3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a5d3(ptr: VoidPtr, args: usize) -> usize {
    invoke_4489(ptr.obj as *mut HashKey_Hash_e132, args)
}

pub unsafe fn InvokeObject_c993_plain(p0: usize, p1: usize) -> usize { InvokeObject_c993(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c993(ptr: VoidPtr, args: usize) -> usize {
    invoke_708f(ptr.obj as *mut HashKey_Hash_d3cf, args)
}

pub unsafe fn InvokeObject_3b18_plain(p0: usize, p1: usize) -> usize { InvokeObject_3b18(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3b18(ptr: VoidPtr, args: usize) -> usize {
    invoke_ce6c(ptr.obj as *mut HashKey_Hash_085d, args)
}

pub unsafe fn InvokeObject_9959_plain(p0: usize, p1: usize) -> usize { InvokeObject_9959(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9959(ptr: VoidPtr, args: usize) -> usize {
    invoke_da67(ptr.obj as *mut HashKey_Hash_dd82, args)
}

pub unsafe fn InvokeObject_0eb5_plain(p0: usize, p1: usize) -> usize { InvokeObject_0eb5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0eb5(ptr: VoidPtr, args: usize) -> usize {
    invoke_a9b5(ptr.obj as *mut HashKey_Hash_9909, args)
}

pub unsafe fn InvokeObject_dd7b_plain(p0: usize, p1: usize) -> usize { InvokeObject_dd7b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dd7b(ptr: VoidPtr, args: usize) -> usize {
    invoke_b957(ptr.obj as *mut HashKey_Hash_d36a, args)
}

pub unsafe fn InvokeObject_098b_plain(p0: usize, p1: usize) -> usize { InvokeObject_098b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_098b(ptr: VoidPtr, args: usize) -> usize {
    invoke_0ee4(ptr.obj as *mut HashKey_Hash_4a8f, args)
}

pub unsafe fn InvokeObject_7526_plain(p0: usize, p1: usize) -> usize { InvokeObject_7526(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7526(ptr: VoidPtr, args: usize) -> usize {
    invoke_22f3(ptr.obj as *mut HashKey_Hash_cbeb, args)
}

pub unsafe fn InvokeObject_c63d_plain(p0: usize, p1: usize) -> usize { InvokeObject_c63d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c63d(ptr: VoidPtr, args: usize) -> usize {
    invoke_a5e4(ptr.obj as *mut HashKey_Hash_ea4a, args)
}

pub unsafe fn InvokeObject_a493_plain(p0: usize, p1: usize) -> usize { InvokeObject_a493(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a493(ptr: VoidPtr, args: usize) -> usize {
    invoke_521f(ptr.obj as *mut HashKey_Hash_1a35, args)
}

pub unsafe fn InvokeObject_a0e4_plain(p0: usize, p1: usize) -> usize { InvokeObject_a0e4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a0e4(ptr: VoidPtr, args: usize) -> usize {
    invoke_1070(ptr.obj as *mut HashKey_Hash_30fa, args)
}

pub unsafe fn InvokeObject_eccd_plain(p0: usize, p1: usize) -> usize { InvokeObject_eccd(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_eccd(ptr: VoidPtr, args: usize) -> usize {
    invoke_9171(ptr.obj as *mut HashKey_Hash_b739, args)
}

pub unsafe fn InvokeObject_59cb_plain(p0: usize, p1: usize) -> usize { InvokeObject_59cb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_59cb(ptr: VoidPtr, args: usize) -> usize {
    invoke_4122(ptr.obj as *mut HashKey_Hash_5624, args)
}

pub unsafe fn InvokeObject_ea90_plain(p0: usize, p1: usize) -> usize { InvokeObject_ea90(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ea90(ptr: VoidPtr, args: usize) -> usize {
    invoke_df44(ptr.obj as *mut HashKey_Hash_0ba6, args)
}

pub unsafe fn InvokeObject_ca7d_plain(p0: usize, p1: usize) -> usize { InvokeObject_ca7d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ca7d(ptr: VoidPtr, args: usize) -> usize {
    invoke_5e0f(ptr.obj as *mut HashKey_Hash_ed95, args)
}

pub unsafe fn InvokeObject_8ee3_plain(p0: usize, p1: usize) -> usize { InvokeObject_8ee3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8ee3(ptr: VoidPtr, args: usize) -> usize {
    invoke_a06e(ptr.obj as *mut HashKey_Hash_a900, args)
}

pub unsafe fn InvokeObject_fb03_plain(p0: usize, p1: usize) -> usize { InvokeObject_fb03(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fb03(ptr: VoidPtr, args: usize) -> usize {
    invoke_9c0a(ptr.obj as *mut HashKey_Hash_CheckedSmiDecrement_ptr_1_0, args)
}

pub unsafe fn InvokeObject_fea2_plain(p0: usize, p1: usize) -> usize { InvokeObject_fea2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fea2(ptr: VoidPtr, args: usize) -> usize {
    invoke_8e58(ptr.obj as *mut HashKey_Hash_CheckedSmiIncrement_ptr_1_0, args)
}

pub unsafe fn InvokeObject_14c4_plain(p0: usize, p1: usize) -> usize { InvokeObject_14c4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_14c4(ptr: VoidPtr, args: usize) -> usize {
    invoke_ef48(ptr.obj as *mut HashKey_Hash_2cb1, args)
}

pub unsafe fn InvokeObject_31e6_plain(p0: usize, p1: usize) -> usize { InvokeObject_31e6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_31e6(ptr: VoidPtr, args: usize) -> usize {
    invoke_34e8(ptr.obj as *mut HashKey_Hash_fa41, args)
}

pub unsafe fn InvokeObject_eaa7_plain(p0: usize, p1: usize) -> usize { InvokeObject_eaa7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_eaa7(ptr: VoidPtr, args: usize) -> usize {
    invoke_298d(ptr.obj as *mut HashKey_Hash_1f99, args)
}

pub unsafe fn InvokeObject_b017_plain(p0: usize, p1: usize) -> usize { InvokeObject_b017(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b017(ptr: VoidPtr, args: usize) -> usize {
    invoke_c31d(ptr.obj as *mut HashKey_Hash_CheckedSmiTagInt32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6e30_plain(p0: usize, p1: usize) -> usize { InvokeObject_6e30(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6e30(ptr: VoidPtr, args: usize) -> usize {
    invoke_851f(ptr.obj as *mut HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0, args)
}

pub unsafe fn InvokeObject_69af_plain(p0: usize, p1: usize) -> usize { InvokeObject_69af(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_69af(ptr: VoidPtr, args: usize) -> usize {
    invoke_aef7(ptr.obj as *mut HashKey_Hash_CheckedSmiTagUint32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f8bb_plain(p0: usize, p1: usize) -> usize { InvokeObject_f8bb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f8bb(ptr: VoidPtr, args: usize) -> usize {
    invoke_fc54(ptr.obj as *mut HashKey_Hash_CheckedSmiUntag_ptr_1_0, args)
}

pub unsafe fn InvokeObject_749c_plain(p0: usize, p1: usize) -> usize { InvokeObject_749c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_749c(ptr: VoidPtr, args: usize) -> usize {
    invoke_ad87(ptr.obj as *mut HashKey_Hash_5519, args)
}

pub unsafe fn InvokeObject_815d_plain(p0: usize, p1: usize) -> usize { InvokeObject_815d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_815d(ptr: VoidPtr, args: usize) -> usize {
    invoke_eb23(ptr.obj as *mut HashKey_Hash_CheckpointedJump_ptr_1_0, args)
}

pub unsafe fn InvokeObject_dbf9_plain(p0: usize, p1: usize) -> usize { InvokeObject_dbf9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dbf9(ptr: VoidPtr, args: usize) -> usize {
    invoke_a603(ptr.obj as *mut HashKey_Hash_ConsStringMap_ptr_1_0, args)
}

pub unsafe fn InvokeObject_2147_plain(p0: usize, p1: usize) -> usize { InvokeObject_2147(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2147(ptr: VoidPtr, args: usize) -> usize {
    invoke_76a9(ptr.obj as *mut HashKey_Hash_ConstantGapMove_ptr_1_0, args)
}

pub unsafe fn InvokeObject_2afb_plain(p0: usize, p1: usize) -> usize { InvokeObject_2afb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2afb(ptr: VoidPtr, args: usize) -> usize {
    invoke_6111(ptr.obj as *mut HashKey_Hash_Construct_ptr_1_0, args)
}

pub unsafe fn InvokeObject_eb5b_plain(p0: usize, p1: usize) -> usize { InvokeObject_eb5b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_eb5b(ptr: VoidPtr, args: usize) -> usize {
    invoke_7207(ptr.obj as *mut HashKey_Hash_760f, args)
}

pub unsafe fn InvokeObject_81e5_plain(p0: usize, p1: usize) -> usize { InvokeObject_81e5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_81e5(ptr: VoidPtr, args: usize) -> usize {
    invoke_c135(ptr.obj as *mut HashKey_Hash_ConstructWithSpread_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d109_plain(p0: usize, p1: usize) -> usize { InvokeObject_d109(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d109(ptr: VoidPtr, args: usize) -> usize {
    invoke_1951(ptr.obj as *mut HashKey_Hash_eade, args)
}

pub unsafe fn InvokeObject_c2e1_plain(p0: usize, p1: usize) -> usize { InvokeObject_c2e1(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c2e1(ptr: VoidPtr, args: usize) -> usize {
    invoke_4590(ptr.obj as *mut HashKey_Hash_ConvertReceiver_ptr_1_0, args)
}

pub unsafe fn InvokeObject_c48b_plain(p0: usize, p1: usize) -> usize { InvokeObject_c48b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c48b(ptr: VoidPtr, args: usize) -> usize {
    invoke_0e6f(ptr.obj as *mut HashKey_Hash_CreateArrayLiteral_ptr_1_0, args)
}

pub unsafe fn InvokeObject_0d1a_plain(p0: usize, p1: usize) -> usize { InvokeObject_0d1a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0d1a(ptr: VoidPtr, args: usize) -> usize {
    invoke_d400(ptr.obj as *mut HashKey_Hash_CreateClosure_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4872_plain(p0: usize, p1: usize) -> usize { InvokeObject_4872(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4872(ptr: VoidPtr, args: usize) -> usize {
    invoke_9e3c(ptr.obj as *mut HashKey_Hash_457d, args)
}

pub unsafe fn InvokeObject_cba6_plain(p0: usize, p1: usize) -> usize { InvokeObject_cba6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cba6(ptr: VoidPtr, args: usize) -> usize {
    invoke_6c65(ptr.obj as *mut HashKey_Hash_2910, args)
}

pub unsafe fn InvokeObject_cb9d_plain(p0: usize, p1: usize) -> usize { InvokeObject_cb9d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cb9d(ptr: VoidPtr, args: usize) -> usize {
    invoke_abf7(ptr.obj as *mut HashKey_Hash_CreateObjectLiteral_ptr_1_0, args)
}

pub unsafe fn InvokeObject_cafc_plain(p0: usize, p1: usize) -> usize { InvokeObject_cafc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cafc(ptr: VoidPtr, args: usize) -> usize {
    invoke_cab7(ptr.obj as *mut HashKey_Hash_CreateRegExpLiteral_ptr_1_0, args)
}

pub unsafe fn InvokeObject_92b5_plain(p0: usize, p1: usize) -> usize { InvokeObject_92b5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_92b5(ptr: VoidPtr, args: usize) -> usize {
    invoke_134c(ptr.obj as *mut HashKey_Hash_c614, args)
}

pub unsafe fn InvokeObject_89e4_plain(p0: usize, p1: usize) -> usize { InvokeObject_89e4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_89e4(ptr: VoidPtr, args: usize) -> usize {
    invoke_8a6d(ptr.obj as *mut HashKey_Hash_ecd3, args)
}

pub unsafe fn InvokeObject_7049_plain(p0: usize, p1: usize) -> usize { InvokeObject_7049(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7049(ptr: VoidPtr, args: usize) -> usize {
    invoke_7a81(ptr.obj as *mut HashKey_Hash_Dead_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f2ae_plain(p0: usize, p1: usize) -> usize { InvokeObject_f2ae(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f2ae(ptr: VoidPtr, args: usize) -> usize {
    invoke_616d(ptr.obj as *mut HashKey_Hash_DeadValue_ptr_1_0, args)
}

pub unsafe fn InvokeObject_eeb0_plain(p0: usize, p1: usize) -> usize { InvokeObject_eeb0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_eeb0(ptr: VoidPtr, args: usize) -> usize {
    invoke_3f92(ptr.obj as *mut HashKey_Hash_DebugBreak_ptr_1_0, args)
}

pub unsafe fn InvokeObject_3f27_plain(p0: usize, p1: usize) -> usize { InvokeObject_3f27(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3f27(ptr: VoidPtr, args: usize) -> usize {
    invoke_ee19(ptr.obj as *mut HashKey_Hash_8ea2, args)
}

pub unsafe fn InvokeObject_0592_plain(p0: usize, p1: usize) -> usize { InvokeObject_0592(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0592(ptr: VoidPtr, args: usize) -> usize {
    invoke_7e7b(ptr.obj as *mut HashKey_Hash_5b5a, args)
}

pub unsafe fn InvokeObject_5a6e_plain(p0: usize, p1: usize) -> usize { InvokeObject_5a6e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5a6e(ptr: VoidPtr, args: usize) -> usize {
    invoke_5072(ptr.obj as *mut HashKey_Hash_DeleteProperty_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6fc3_plain(p0: usize, p1: usize) -> usize { InvokeObject_6fc3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6fc3(ptr: VoidPtr, args: usize) -> usize {
    invoke_b924(ptr.obj as *mut HashKey_Hash_Deopt_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8191_plain(p0: usize, p1: usize) -> usize { InvokeObject_8191(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8191(ptr: VoidPtr, args: usize) -> usize {
    invoke_92c7(ptr.obj as *mut HashKey_Hash_b365, args)
}

pub unsafe fn InvokeObject_b9fb_plain(p0: usize, p1: usize) -> usize { InvokeObject_b9fb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b9fb(ptr: VoidPtr, args: usize) -> usize {
    invoke_c8cd(ptr.obj as *mut HashKey_Hash_c7bb, args)
}

pub unsafe fn InvokeObject_bbd7_plain(p0: usize, p1: usize) -> usize { InvokeObject_bbd7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bbd7(ptr: VoidPtr, args: usize) -> usize {
    invoke_ed51(ptr.obj as *mut HashKey_Hash_FastCreateClosure_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6dd7_plain(p0: usize, p1: usize) -> usize { InvokeObject_6dd7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6dd7(ptr: VoidPtr, args: usize) -> usize {
    invoke_1751(ptr.obj as *mut HashKey_Hash_Float64Abs_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8f49_plain(p0: usize, p1: usize) -> usize { InvokeObject_8f49(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8f49(ptr: VoidPtr, args: usize) -> usize {
    invoke_d052(ptr.obj as *mut HashKey_Hash_Float64Add_ptr_1_0, args)
}

pub unsafe fn InvokeObject_edeb_plain(p0: usize, p1: usize) -> usize { InvokeObject_edeb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_edeb(ptr: VoidPtr, args: usize) -> usize {
    invoke_f3fb(ptr.obj as *mut HashKey_Hash_Float64Compare_ptr_1_0, args)
}

pub unsafe fn InvokeObject_70a8_plain(p0: usize, p1: usize) -> usize { InvokeObject_70a8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_70a8(ptr: VoidPtr, args: usize) -> usize {
    invoke_3231(ptr.obj as *mut HashKey_Hash_Float64Constant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8254_plain(p0: usize, p1: usize) -> usize { InvokeObject_8254(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8254(ptr: VoidPtr, args: usize) -> usize {
    invoke_f98a(ptr.obj as *mut HashKey_Hash_3e90, args)
}

pub unsafe fn InvokeObject_95a2_plain(p0: usize, p1: usize) -> usize { InvokeObject_95a2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_95a2(ptr: VoidPtr, args: usize) -> usize {
    invoke_9a20(ptr.obj as *mut HashKey_Hash_Float64Divide_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d50d_plain(p0: usize, p1: usize) -> usize { InvokeObject_d50d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d50d(ptr: VoidPtr, args: usize) -> usize {
    invoke_4d84(ptr.obj as *mut HashKey_Hash_Float64Exponentiate_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b931_plain(p0: usize, p1: usize) -> usize { InvokeObject_b931(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b931(ptr: VoidPtr, args: usize) -> usize {
    invoke_d2ae(ptr.obj as *mut HashKey_Hash_2c09, args)
}

pub unsafe fn InvokeObject_d842_plain(p0: usize, p1: usize) -> usize { InvokeObject_d842(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d842(ptr: VoidPtr, args: usize) -> usize {
    invoke_8d4e(ptr.obj as *mut HashKey_Hash_Float64Ieee754Unary_ptr_1_0, args)
}

pub unsafe fn InvokeObject_00c1_plain(p0: usize, p1: usize) -> usize { InvokeObject_00c1(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_00c1(ptr: VoidPtr, args: usize) -> usize {
    invoke_9881(ptr.obj as *mut HashKey_Hash_Float64Max_ptr_1_0, args)
}

pub unsafe fn InvokeObject_55ae_plain(p0: usize, p1: usize) -> usize { InvokeObject_55ae(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_55ae(ptr: VoidPtr, args: usize) -> usize {
    invoke_8bcb(ptr.obj as *mut HashKey_Hash_Float64Min_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4499_plain(p0: usize, p1: usize) -> usize { InvokeObject_4499(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4499(ptr: VoidPtr, args: usize) -> usize {
    invoke_44d8(ptr.obj as *mut HashKey_Hash_Float64Modulus_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f074_plain(p0: usize, p1: usize) -> usize { InvokeObject_f074(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f074(ptr: VoidPtr, args: usize) -> usize {
    invoke_a2b8(ptr.obj as *mut HashKey_Hash_Float64Multiply_ptr_1_0, args)
}

pub unsafe fn InvokeObject_bdb8_plain(p0: usize, p1: usize) -> usize { InvokeObject_bdb8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bdb8(ptr: VoidPtr, args: usize) -> usize {
    invoke_7fc1(ptr.obj as *mut HashKey_Hash_Float64Negate_ptr_1_0, args)
}

pub unsafe fn InvokeObject_fb55_plain(p0: usize, p1: usize) -> usize { InvokeObject_fb55(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fb55(ptr: VoidPtr, args: usize) -> usize {
    invoke_5522(ptr.obj as *mut HashKey_Hash_Float64Round_ptr_1_0, args)
}

pub unsafe fn InvokeObject_13d9_plain(p0: usize, p1: usize) -> usize { InvokeObject_13d9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_13d9(ptr: VoidPtr, args: usize) -> usize {
    invoke_853f(ptr.obj as *mut HashKey_Hash_5cd2, args)
}

pub unsafe fn InvokeObject_9981_plain(p0: usize, p1: usize) -> usize { InvokeObject_9981(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9981(ptr: VoidPtr, args: usize) -> usize {
    invoke_fccc(ptr.obj as *mut HashKey_Hash_Float64SameValue_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a212_plain(p0: usize, p1: usize) -> usize { InvokeObject_a212(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a212(ptr: VoidPtr, args: usize) -> usize {
    invoke_331c(ptr.obj as *mut HashKey_Hash_4d9e, args)
}

pub unsafe fn InvokeObject_2ccc_plain(p0: usize, p1: usize) -> usize { InvokeObject_2ccc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2ccc(ptr: VoidPtr, args: usize) -> usize {
    invoke_2c82(ptr.obj as *mut HashKey_Hash_Float64Sqrt_ptr_1_0, args)
}

pub unsafe fn InvokeObject_fb81_plain(p0: usize, p1: usize) -> usize { InvokeObject_fb81(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fb81(ptr: VoidPtr, args: usize) -> usize {
    invoke_1f6a(ptr.obj as *mut HashKey_Hash_Float64Subtract_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d32b_plain(p0: usize, p1: usize) -> usize { InvokeObject_d32b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d32b(ptr: VoidPtr, args: usize) -> usize {
    invoke_47d3(ptr.obj as *mut HashKey_Hash_Float64ToBoolean_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d0bb_plain(p0: usize, p1: usize) -> usize { InvokeObject_d0bb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d0bb(ptr: VoidPtr, args: usize) -> usize {
    invoke_79bc(ptr.obj as *mut HashKey_Hash_ae49, args)
}

pub unsafe fn InvokeObject_a24c_plain(p0: usize, p1: usize) -> usize { InvokeObject_a24c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a24c(ptr: VoidPtr, args: usize) -> usize {
    invoke_d2ee(ptr.obj as *mut HashKey_Hash_Float64ToString_ptr_1_0, args)
}

pub unsafe fn InvokeObject_3bcc_plain(p0: usize, p1: usize) -> usize { InvokeObject_3bcc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3bcc(ptr: VoidPtr, args: usize) -> usize {
    invoke_1481(ptr.obj as *mut HashKey_Hash_Float64ToTagged_ptr_1_0, args)
}

pub unsafe fn InvokeObject_fdf2_plain(p0: usize, p1: usize) -> usize { InvokeObject_fdf2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fdf2(ptr: VoidPtr, args: usize) -> usize {
    invoke_95b7(ptr.obj as *mut HashKey_Hash_240e, args)
}

pub unsafe fn InvokeObject_e9a9_plain(p0: usize, p1: usize) -> usize { InvokeObject_e9a9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e9a9(ptr: VoidPtr, args: usize) -> usize {
    invoke_ea3e(ptr.obj as *mut HashKey_Hash_ForInNext_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7236_plain(p0: usize, p1: usize) -> usize { InvokeObject_7236(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7236(ptr: VoidPtr, args: usize) -> usize {
    invoke_90c3(ptr.obj as *mut HashKey_Hash_ForInPrepare_ptr_1_0, args)
}

pub unsafe fn InvokeObject_edc6_plain(p0: usize, p1: usize) -> usize { InvokeObject_edc6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_edc6(ptr: VoidPtr, args: usize) -> usize {
    invoke_740c(ptr.obj as *mut HashKey_Hash_FulfillPromise_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4823_plain(p0: usize, p1: usize) -> usize { InvokeObject_4823(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4823(ptr: VoidPtr, args: usize) -> usize {
    invoke_74f2(ptr.obj as *mut HashKey_Hash_df4c, args)
}

pub unsafe fn InvokeObject_79ee_plain(p0: usize, p1: usize) -> usize { InvokeObject_79ee(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_79ee(ptr: VoidPtr, args: usize) -> usize {
    invoke_c115(ptr.obj as *mut HashKey_Hash_GapMove_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f1f8_plain(p0: usize, p1: usize) -> usize { InvokeObject_f1f8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f1f8(ptr: VoidPtr, args: usize) -> usize {
    invoke_0756(ptr.obj as *mut HashKey_Hash_15de, args)
}

pub unsafe fn InvokeObject_9858_plain(p0: usize, p1: usize) -> usize { InvokeObject_9858(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9858(ptr: VoidPtr, args: usize) -> usize {
    invoke_07a4(ptr.obj as *mut HashKey_Hash_GeneratorStore_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6599_plain(p0: usize, p1: usize) -> usize { InvokeObject_6599(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6599(ptr: VoidPtr, args: usize) -> usize {
    invoke_e6f4(ptr.obj as *mut HashKey_Hash_GenericAdd_ptr_1_0, args)
}

pub unsafe fn InvokeObject_961b_plain(p0: usize, p1: usize) -> usize { InvokeObject_961b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_961b(ptr: VoidPtr, args: usize) -> usize {
    invoke_6d16(ptr.obj as *mut HashKey_Hash_GenericBitwiseAnd_ptr_1_0, args)
}

pub unsafe fn InvokeObject_c6f8_plain(p0: usize, p1: usize) -> usize { InvokeObject_c6f8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c6f8(ptr: VoidPtr, args: usize) -> usize {
    invoke_b502(ptr.obj as *mut HashKey_Hash_GenericBitwiseNot_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9eb1_plain(p0: usize, p1: usize) -> usize { InvokeObject_9eb1(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9eb1(ptr: VoidPtr, args: usize) -> usize {
    invoke_894e(ptr.obj as *mut HashKey_Hash_GenericBitwiseOr_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7e76_plain(p0: usize, p1: usize) -> usize { InvokeObject_7e76(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7e76(ptr: VoidPtr, args: usize) -> usize {
    invoke_a78e(ptr.obj as *mut HashKey_Hash_GenericBitwiseXor_ptr_1_0, args)
}

pub unsafe fn InvokeObject_5f89_plain(p0: usize, p1: usize) -> usize { InvokeObject_5f89(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5f89(ptr: VoidPtr, args: usize) -> usize {
    invoke_3abd(ptr.obj as *mut HashKey_Hash_GenericDecrement_ptr_1_0, args)
}

pub unsafe fn InvokeObject_63e5_plain(p0: usize, p1: usize) -> usize { InvokeObject_63e5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_63e5(ptr: VoidPtr, args: usize) -> usize {
    invoke_5a7e(ptr.obj as *mut HashKey_Hash_GenericDivide_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d8b3_plain(p0: usize, p1: usize) -> usize { InvokeObject_d8b3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d8b3(ptr: VoidPtr, args: usize) -> usize {
    invoke_6cad(ptr.obj as *mut HashKey_Hash_GenericEqual_ptr_1_0, args)
}

pub unsafe fn InvokeObject_61d6_plain(p0: usize, p1: usize) -> usize { InvokeObject_61d6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_61d6(ptr: VoidPtr, args: usize) -> usize {
    invoke_c07a(ptr.obj as *mut HashKey_Hash_GenericExponentiate_ptr_1_0, args)
}

pub unsafe fn InvokeObject_47f8_plain(p0: usize, p1: usize) -> usize { InvokeObject_47f8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_47f8(ptr: VoidPtr, args: usize) -> usize {
    invoke_858d(ptr.obj as *mut HashKey_Hash_GenericGreaterThan_ptr_1_0, args)
}

pub unsafe fn InvokeObject_195a_plain(p0: usize, p1: usize) -> usize { InvokeObject_195a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_195a(ptr: VoidPtr, args: usize) -> usize {
    invoke_40a4(ptr.obj as *mut HashKey_Hash_6dd0, args)
}

pub unsafe fn InvokeObject_0a44_plain(p0: usize, p1: usize) -> usize { InvokeObject_0a44(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0a44(ptr: VoidPtr, args: usize) -> usize {
    invoke_83ac(ptr.obj as *mut HashKey_Hash_GenericIncrement_ptr_1_0, args)
}

pub unsafe fn InvokeObject_de66_plain(p0: usize, p1: usize) -> usize { InvokeObject_de66(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_de66(ptr: VoidPtr, args: usize) -> usize {
    invoke_0cd8(ptr.obj as *mut HashKey_Hash_GenericLessThan_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a220_plain(p0: usize, p1: usize) -> usize { InvokeObject_a220(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a220(ptr: VoidPtr, args: usize) -> usize {
    invoke_e322(ptr.obj as *mut HashKey_Hash_680a, args)
}

pub unsafe fn InvokeObject_98a2_plain(p0: usize, p1: usize) -> usize { InvokeObject_98a2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_98a2(ptr: VoidPtr, args: usize) -> usize {
    invoke_215a(ptr.obj as *mut HashKey_Hash_GenericModulus_ptr_1_0, args)
}

pub unsafe fn InvokeObject_183f_plain(p0: usize, p1: usize) -> usize { InvokeObject_183f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_183f(ptr: VoidPtr, args: usize) -> usize {
    invoke_bd0f(ptr.obj as *mut HashKey_Hash_GenericMultiply_ptr_1_0, args)
}

pub unsafe fn InvokeObject_ef40_plain(p0: usize, p1: usize) -> usize { InvokeObject_ef40(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ef40(ptr: VoidPtr, args: usize) -> usize {
    invoke_1d61(ptr.obj as *mut HashKey_Hash_GenericNegate_ptr_1_0, args)
}

pub unsafe fn InvokeObject_e563_plain(p0: usize, p1: usize) -> usize { InvokeObject_e563(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e563(ptr: VoidPtr, args: usize) -> usize {
    invoke_0118(ptr.obj as *mut HashKey_Hash_GenericShiftLeft_ptr_1_0, args)
}

pub unsafe fn InvokeObject_fd2d_plain(p0: usize, p1: usize) -> usize { InvokeObject_fd2d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fd2d(ptr: VoidPtr, args: usize) -> usize {
    invoke_ab25(ptr.obj as *mut HashKey_Hash_GenericShiftRight_ptr_1_0, args)
}

pub unsafe fn InvokeObject_1069_plain(p0: usize, p1: usize) -> usize { InvokeObject_1069(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1069(ptr: VoidPtr, args: usize) -> usize {
    invoke_826a(ptr.obj as *mut HashKey_Hash_6f70, args)
}

pub unsafe fn InvokeObject_d51e_plain(p0: usize, p1: usize) -> usize { InvokeObject_d51e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d51e(ptr: VoidPtr, args: usize) -> usize {
    invoke_7327(ptr.obj as *mut HashKey_Hash_GenericStrictEqual_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d1bb_plain(p0: usize, p1: usize) -> usize { InvokeObject_d1bb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d1bb(ptr: VoidPtr, args: usize) -> usize {
    invoke_7793(ptr.obj as *mut HashKey_Hash_GenericSubtract_ptr_1_0, args)
}

pub unsafe fn InvokeObject_2fc9_plain(p0: usize, p1: usize) -> usize { InvokeObject_2fc9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2fc9(ptr: VoidPtr, args: usize) -> usize {
    invoke_cb30(ptr.obj as *mut HashKey_Hash_2a64, args)
}

pub unsafe fn InvokeObject_deef_plain(p0: usize, p1: usize) -> usize { InvokeObject_deef(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_deef(ptr: VoidPtr, args: usize) -> usize {
    invoke_6e35(ptr.obj as *mut HashKey_Hash_GetIterator_ptr_1_0, args)
}

pub unsafe fn InvokeObject_819a_plain(p0: usize, p1: usize) -> usize { InvokeObject_819a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_819a(ptr: VoidPtr, args: usize) -> usize {
    invoke_bdfc(ptr.obj as *mut HashKey_Hash_GetKeyedGeneric_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9e91_plain(p0: usize, p1: usize) -> usize { InvokeObject_9e91(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9e91(ptr: VoidPtr, args: usize) -> usize {
    invoke_6120(ptr.obj as *mut HashKey_Hash_ff0f, args)
}

pub unsafe fn InvokeObject_6b34_plain(p0: usize, p1: usize) -> usize { InvokeObject_6b34(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6b34(ptr: VoidPtr, args: usize) -> usize {
    invoke_90d7(ptr.obj as *mut HashKey_Hash_GetTemplateObject_ptr_1_0, args)
}

pub unsafe fn InvokeObject_389b_plain(p0: usize, p1: usize) -> usize { InvokeObject_389b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_389b(ptr: VoidPtr, args: usize) -> usize {
    invoke_2eb0(ptr.obj as *mut HashKey_Hash_9f32, args)
}

pub unsafe fn InvokeObject_ebed_plain(p0: usize, p1: usize) -> usize { InvokeObject_ebed(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ebed(ptr: VoidPtr, args: usize) -> usize {
    invoke_ce09(ptr.obj as *mut HashKey_Hash_HasInPrototypeChain_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a2ee_plain(p0: usize, p1: usize) -> usize { InvokeObject_a2ee(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a2ee(ptr: VoidPtr, args: usize) -> usize {
    invoke_b264(ptr.obj as *mut HashKey_Hash_HeapConstant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_026f_plain(p0: usize, p1: usize) -> usize { InvokeObject_026f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_026f(ptr: VoidPtr, args: usize) -> usize {
    invoke_0ef4(ptr.obj as *mut HashKey_Hash_8bee, args)
}

pub unsafe fn InvokeObject_c459_plain(p0: usize, p1: usize) -> usize { InvokeObject_c459(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c459(ptr: VoidPtr, args: usize) -> usize {
    invoke_02ee(ptr.obj as *mut HashKey_Hash_31ea, args)
}

pub unsafe fn InvokeObject_0600_plain(p0: usize, p1: usize) -> usize { InvokeObject_0600(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0600(ptr: VoidPtr, args: usize) -> usize {
    invoke_1190(ptr.obj as *mut HashKey_Hash_e9e4, args)
}

pub unsafe fn InvokeObject_23bf_plain(p0: usize, p1: usize) -> usize { InvokeObject_23bf(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_23bf(ptr: VoidPtr, args: usize) -> usize {
    invoke_1bbb(ptr.obj as *mut HashKey_Hash_Identity_ptr_1_0, args)
}

pub unsafe fn InvokeObject_038b_plain(p0: usize, p1: usize) -> usize { InvokeObject_038b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_038b(ptr: VoidPtr, args: usize) -> usize {
    invoke_7910(ptr.obj as *mut HashKey_Hash_InitialValue_ptr_1_0, args)
}

pub unsafe fn InvokeObject_39a7_plain(p0: usize, p1: usize) -> usize { InvokeObject_39a7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_39a7(ptr: VoidPtr, args: usize) -> usize {
    invoke_e2c0(ptr.obj as *mut HashKey_Hash_8271, args)
}

pub unsafe fn InvokeObject_f8c1_plain(p0: usize, p1: usize) -> usize { InvokeObject_f8c1(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f8c1(ptr: VoidPtr, args: usize) -> usize {
    invoke_c423(ptr.obj as *mut HashKey_Hash_Int32Add_ptr_1_0, args)
}

pub unsafe fn InvokeObject_384a_plain(p0: usize, p1: usize) -> usize { InvokeObject_384a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_384a(ptr: VoidPtr, args: usize) -> usize {
    invoke_ce75(ptr.obj as *mut HashKey_Hash_c6f9, args)
}

pub unsafe fn InvokeObject_8a23_plain(p0: usize, p1: usize) -> usize { InvokeObject_8a23(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8a23(ptr: VoidPtr, args: usize) -> usize {
    invoke_3ece(ptr.obj as *mut HashKey_Hash_Int32BitwiseAnd_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b3d2_plain(p0: usize, p1: usize) -> usize { InvokeObject_b3d2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b3d2(ptr: VoidPtr, args: usize) -> usize {
    invoke_bffa(ptr.obj as *mut HashKey_Hash_Int32BitwiseNot_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9bc4_plain(p0: usize, p1: usize) -> usize { InvokeObject_9bc4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9bc4(ptr: VoidPtr, args: usize) -> usize {
    invoke_a93d(ptr.obj as *mut HashKey_Hash_Int32BitwiseOr_ptr_1_0, args)
}

pub unsafe fn InvokeObject_bbd5_plain(p0: usize, p1: usize) -> usize { InvokeObject_bbd5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bbd5(ptr: VoidPtr, args: usize) -> usize {
    invoke_4c82(ptr.obj as *mut HashKey_Hash_Int32BitwiseXor_ptr_1_0, args)
}

pub unsafe fn InvokeObject_2db4_plain(p0: usize, p1: usize) -> usize { InvokeObject_2db4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2db4(ptr: VoidPtr, args: usize) -> usize {
    invoke_72cd(ptr.obj as *mut HashKey_Hash_Int32Compare_ptr_1_0, args)
}

pub unsafe fn InvokeObject_97d7_plain(p0: usize, p1: usize) -> usize { InvokeObject_97d7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_97d7(ptr: VoidPtr, args: usize) -> usize {
    invoke_9014(ptr.obj as *mut HashKey_Hash_Int32Constant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6cc9_plain(p0: usize, p1: usize) -> usize { InvokeObject_6cc9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6cc9(ptr: VoidPtr, args: usize) -> usize {
    invoke_3758(ptr.obj as *mut HashKey_Hash_b3e4, args)
}

pub unsafe fn InvokeObject_5082_plain(p0: usize, p1: usize) -> usize { InvokeObject_5082(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5082(ptr: VoidPtr, args: usize) -> usize {
    invoke_f842(ptr.obj as *mut HashKey_Hash_Int32Decrement_ptr_1_0, args)
}

pub unsafe fn InvokeObject_313f_plain(p0: usize, p1: usize) -> usize { InvokeObject_313f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_313f(ptr: VoidPtr, args: usize) -> usize {
    invoke_01f3(ptr.obj as *mut HashKey_Hash_84d8, args)
}

pub unsafe fn InvokeObject_9672_plain(p0: usize, p1: usize) -> usize { InvokeObject_9672(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9672(ptr: VoidPtr, args: usize) -> usize {
    invoke_7196(ptr.obj as *mut HashKey_Hash_Int32Divide_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a65b_plain(p0: usize, p1: usize) -> usize { InvokeObject_a65b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a65b(ptr: VoidPtr, args: usize) -> usize {
    invoke_6cdc(ptr.obj as *mut HashKey_Hash_0358, args)
}

pub unsafe fn InvokeObject_8fdc_plain(p0: usize, p1: usize) -> usize { InvokeObject_8fdc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8fdc(ptr: VoidPtr, args: usize) -> usize {
    invoke_dbd5(ptr.obj as *mut HashKey_Hash_Int32Increment_ptr_1_0, args)
}

pub unsafe fn InvokeObject_3f38_plain(p0: usize, p1: usize) -> usize { InvokeObject_3f38(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3f38(ptr: VoidPtr, args: usize) -> usize {
    invoke_5bbe(ptr.obj as *mut HashKey_Hash_dd00, args)
}

pub unsafe fn InvokeObject_8f11_plain(p0: usize, p1: usize) -> usize { InvokeObject_8f11(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8f11(ptr: VoidPtr, args: usize) -> usize {
    invoke_1476(ptr.obj as *mut HashKey_Hash_77aa, args)
}

pub unsafe fn InvokeObject_fed9_plain(p0: usize, p1: usize) -> usize { InvokeObject_fed9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fed9(ptr: VoidPtr, args: usize) -> usize {
    invoke_b182(ptr.obj as *mut HashKey_Hash_Int32Multiply_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f3ca_plain(p0: usize, p1: usize) -> usize { InvokeObject_f3ca(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f3ca(ptr: VoidPtr, args: usize) -> usize {
    invoke_1ea7(ptr.obj as *mut HashKey_Hash_1abf, args)
}

pub unsafe fn InvokeObject_e063_plain(p0: usize, p1: usize) -> usize { InvokeObject_e063(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e063(ptr: VoidPtr, args: usize) -> usize {
    invoke_2e3a(ptr.obj as *mut HashKey_Hash_f7a3, args)
}

pub unsafe fn InvokeObject_e7ed_plain(p0: usize, p1: usize) -> usize { InvokeObject_e7ed(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e7ed(ptr: VoidPtr, args: usize) -> usize {
    invoke_cae7(ptr.obj as *mut HashKey_Hash_1f32, args)
}

pub unsafe fn InvokeObject_17c4_plain(p0: usize, p1: usize) -> usize { InvokeObject_17c4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_17c4(ptr: VoidPtr, args: usize) -> usize {
    invoke_e569(ptr.obj as *mut HashKey_Hash_Int32ShiftLeft_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b2fa_plain(p0: usize, p1: usize) -> usize { InvokeObject_b2fa(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b2fa(ptr: VoidPtr, args: usize) -> usize {
    invoke_fe97(ptr.obj as *mut HashKey_Hash_Int32ShiftRight_ptr_1_0, args)
}

pub unsafe fn InvokeObject_07df_plain(p0: usize, p1: usize) -> usize { InvokeObject_07df(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_07df(ptr: VoidPtr, args: usize) -> usize {
    invoke_a58b(ptr.obj as *mut HashKey_Hash_5958, args)
}

pub unsafe fn InvokeObject_7c9d_plain(p0: usize, p1: usize) -> usize { InvokeObject_7c9d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7c9d(ptr: VoidPtr, args: usize) -> usize {
    invoke_e4f3(ptr.obj as *mut HashKey_Hash_Int32Subtract_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b471_plain(p0: usize, p1: usize) -> usize { InvokeObject_b471(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b471(ptr: VoidPtr, args: usize) -> usize {
    invoke_f683(ptr.obj as *mut HashKey_Hash_7145, args)
}

pub unsafe fn InvokeObject_4e47_plain(p0: usize, p1: usize) -> usize { InvokeObject_4e47(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4e47(ptr: VoidPtr, args: usize) -> usize {
    invoke_d1ba(ptr.obj as *mut HashKey_Hash_Int32ToBoolean_ptr_1_0, args)
}

pub unsafe fn InvokeObject_06ca_plain(p0: usize, p1: usize) -> usize { InvokeObject_06ca(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_06ca(ptr: VoidPtr, args: usize) -> usize {
    invoke_ba2f(ptr.obj as *mut HashKey_Hash_Int32ToNumber_ptr_1_0, args)
}

pub unsafe fn InvokeObject_cdb2_plain(p0: usize, p1: usize) -> usize { InvokeObject_cdb2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cdb2(ptr: VoidPtr, args: usize) -> usize {
    invoke_a1f1(ptr.obj as *mut HashKey_Hash_Int32ToString_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6063_plain(p0: usize, p1: usize) -> usize { InvokeObject_6063(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6063(ptr: VoidPtr, args: usize) -> usize {
    invoke_f93a(ptr.obj as *mut HashKey_Hash_Int32ToUint8Clamped_ptr_1_0, args)
}

pub unsafe fn InvokeObject_c451_plain(p0: usize, p1: usize) -> usize { InvokeObject_c451(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c451(ptr: VoidPtr, args: usize) -> usize {
    invoke_3d99(ptr.obj as *mut HashKey_Hash_IntPtrConstant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_5680_plain(p0: usize, p1: usize) -> usize { InvokeObject_5680(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5680(ptr: VoidPtr, args: usize) -> usize {
    invoke_7fce(ptr.obj as *mut HashKey_Hash_IntPtrToBoolean_ptr_1_0, args)
}

pub unsafe fn InvokeObject_2bab_plain(p0: usize, p1: usize) -> usize { InvokeObject_2bab(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2bab(ptr: VoidPtr, args: usize) -> usize {
    invoke_88d5(ptr.obj as *mut HashKey_Hash_IntPtrToNumber_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d215_plain(p0: usize, p1: usize) -> usize { InvokeObject_d215(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d215(ptr: VoidPtr, args: usize) -> usize {
    invoke_a8ba(ptr.obj as *mut HashKey_Hash_Jump_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8836_plain(p0: usize, p1: usize) -> usize { InvokeObject_8836(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8836(ptr: VoidPtr, args: usize) -> usize {
    invoke_61ad(ptr.obj as *mut HashKey_Hash_JumpLoop_ptr_1_0, args)
}

pub unsafe fn InvokeObject_580e_plain(p0: usize, p1: usize) -> usize { InvokeObject_580e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_580e(ptr: VoidPtr, args: usize) -> usize {
    invoke_142d(ptr.obj as *mut HashKey_Hash_LoadContextSlot_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4e03_plain(p0: usize, p1: usize) -> usize { InvokeObject_4e03(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4e03(ptr: VoidPtr, args: usize) -> usize {
    invoke_3f5b(ptr.obj as *mut HashKey_Hash_3d57, args)
}

pub unsafe fn InvokeObject_9f16_plain(p0: usize, p1: usize) -> usize { InvokeObject_9f16(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9f16(ptr: VoidPtr, args: usize) -> usize {
    invoke_7ef4(ptr.obj as *mut HashKey_Hash_743b, args)
}

pub unsafe fn InvokeObject_7d89_plain(p0: usize, p1: usize) -> usize { InvokeObject_7d89(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7d89(ptr: VoidPtr, args: usize) -> usize {
    invoke_8cde(ptr.obj as *mut HashKey_Hash_75ee, args)
}

pub unsafe fn InvokeObject_3dae_plain(p0: usize, p1: usize) -> usize { InvokeObject_3dae(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3dae(ptr: VoidPtr, args: usize) -> usize {
    invoke_0050(ptr.obj as *mut HashKey_Hash_LoadDictionaryField_ptr_1_0, args)
}

pub unsafe fn InvokeObject_19a1_plain(p0: usize, p1: usize) -> usize { InvokeObject_19a1(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_19a1(ptr: VoidPtr, args: usize) -> usize {
    invoke_4500(ptr.obj as *mut HashKey_Hash_9963, args)
}

pub unsafe fn InvokeObject_fa39_plain(p0: usize, p1: usize) -> usize { InvokeObject_fa39(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fa39(ptr: VoidPtr, args: usize) -> usize {
    invoke_10cc(ptr.obj as *mut HashKey_Hash_2283, args)
}

pub unsafe fn InvokeObject_0367_plain(p0: usize, p1: usize) -> usize { InvokeObject_0367(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0367(ptr: VoidPtr, args: usize) -> usize {
    invoke_2002(ptr.obj as *mut HashKey_Hash_5746, args)
}

pub unsafe fn InvokeObject_2a67_plain(p0: usize, p1: usize) -> usize { InvokeObject_2a67(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2a67(ptr: VoidPtr, args: usize) -> usize {
    invoke_beaa(ptr.obj as *mut HashKey_Hash_LoadEnumCacheLength_ptr_1_0, args)
}

pub unsafe fn InvokeObject_d504_plain(p0: usize, p1: usize) -> usize { InvokeObject_d504(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d504(ptr: VoidPtr, args: usize) -> usize {
    invoke_6051(ptr.obj as *mut HashKey_Hash_0e9a, args)
}

pub unsafe fn InvokeObject_aab7_plain(p0: usize, p1: usize) -> usize { InvokeObject_aab7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_aab7(ptr: VoidPtr, args: usize) -> usize {
    invoke_04ee(ptr.obj as *mut HashKey_Hash_cf4b, args)
}

pub unsafe fn InvokeObject_0588_plain(p0: usize, p1: usize) -> usize { InvokeObject_0588(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0588(ptr: VoidPtr, args: usize) -> usize {
    invoke_15b8(ptr.obj as *mut HashKey_Hash_LoadFloat64_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b307_plain(p0: usize, p1: usize) -> usize { InvokeObject_b307(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b307(ptr: VoidPtr, args: usize) -> usize {
    invoke_1223(ptr.obj as *mut HashKey_Hash_LoadGlobal_ptr_1_0, args)
}

pub unsafe fn InvokeObject_ceb5_plain(p0: usize, p1: usize) -> usize { InvokeObject_ceb5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ceb5(ptr: VoidPtr, args: usize) -> usize {
    invoke_eb50(ptr.obj as *mut HashKey_Hash_d3ea, args)
}

pub unsafe fn InvokeObject_59d8_plain(p0: usize, p1: usize) -> usize { InvokeObject_59d8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_59d8(ptr: VoidPtr, args: usize) -> usize {
    invoke_8f2c(ptr.obj as *mut HashKey_Hash_LoadInt32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_209b_plain(p0: usize, p1: usize) -> usize { InvokeObject_209b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_209b(ptr: VoidPtr, args: usize) -> usize {
    invoke_f604(ptr.obj as *mut HashKey_Hash_58f8, args)
}

pub unsafe fn InvokeObject_78f8_plain(p0: usize, p1: usize) -> usize { InvokeObject_78f8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_78f8(ptr: VoidPtr, args: usize) -> usize {
    invoke_453c(ptr.obj as *mut HashKey_Hash_496f, args)
}

pub unsafe fn InvokeObject_4b8f_plain(p0: usize, p1: usize) -> usize { InvokeObject_4b8f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4b8f(ptr: VoidPtr, args: usize) -> usize {
    invoke_1b91(ptr.obj as *mut HashKey_Hash_LoadNamedGeneric_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b20d_plain(p0: usize, p1: usize) -> usize { InvokeObject_b20d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b20d(ptr: VoidPtr, args: usize) -> usize {
    invoke_5053(ptr.obj as *mut HashKey_Hash_05a1, args)
}

pub unsafe fn InvokeObject_d5e3_plain(p0: usize, p1: usize) -> usize { InvokeObject_d5e3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d5e3(ptr: VoidPtr, args: usize) -> usize {
    invoke_d129(ptr.obj as *mut HashKey_Hash_f6d3, args)
}

pub unsafe fn InvokeObject_f4f2_plain(p0: usize, p1: usize) -> usize { InvokeObject_f4f2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f4f2(ptr: VoidPtr, args: usize) -> usize {
    invoke_7572(ptr.obj as *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4, args)
}

pub unsafe fn InvokeObject_7329_plain(p0: usize, p1: usize) -> usize { InvokeObject_7329(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7329(ptr: VoidPtr, args: usize) -> usize {
    invoke_60c3(ptr.obj as *mut HashKey_Hash_ff29, args)
}

pub unsafe fn InvokeObject_c0af_plain(p0: usize, p1: usize) -> usize { InvokeObject_c0af(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c0af(ptr: VoidPtr, args: usize) -> usize {
    invoke_86dd(ptr.obj as *mut HashKey_Hash_f44b, args)
}

pub unsafe fn InvokeObject_a73e_plain(p0: usize, p1: usize) -> usize { InvokeObject_a73e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a73e(ptr: VoidPtr, args: usize) -> usize {
    invoke_0327(ptr.obj as *mut HashKey_Hash_09ae, args)
}

pub unsafe fn InvokeObject_809e_plain(p0: usize, p1: usize) -> usize { InvokeObject_809e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_809e(ptr: VoidPtr, args: usize) -> usize {
    invoke_af9d(ptr.obj as *mut HashKey_Hash_75d3, args)
}

pub unsafe fn InvokeObject_4c2c_plain(p0: usize, p1: usize) -> usize { InvokeObject_4c2c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4c2c(ptr: VoidPtr, args: usize) -> usize {
    invoke_bff8(ptr.obj as *mut HashKey_Hash_9b15, args)
}

pub unsafe fn InvokeObject_6b6d_plain(p0: usize, p1: usize) -> usize { InvokeObject_6b6d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6b6d(ptr: VoidPtr, args: usize) -> usize {
    invoke_d8d2(ptr.obj as *mut HashKey_Hash_LogicalNot_ptr_1_0, args)
}

pub unsafe fn InvokeObject_980a_plain(p0: usize, p1: usize) -> usize { InvokeObject_980a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_980a(ptr: VoidPtr, args: usize) -> usize {
    invoke_283c(ptr.obj as *mut HashKey_Hash_7e5d, args)
}

pub unsafe fn InvokeObject_4b96_plain(p0: usize, p1: usize) -> usize { InvokeObject_4b96(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4b96(ptr: VoidPtr, args: usize) -> usize {
    invoke_153a(ptr.obj as *mut HashKey_Hash_MapPrototypeGet_ptr_1_0, args)
}

pub unsafe fn InvokeObject_5333_plain(p0: usize, p1: usize) -> usize { InvokeObject_5333(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5333(ptr: VoidPtr, args: usize) -> usize {
    invoke_936c(ptr.obj as *mut HashKey_Hash_d7d3, args)
}

pub unsafe fn InvokeObject_ab3d_plain(p0: usize, p1: usize) -> usize { InvokeObject_ab3d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ab3d(ptr: VoidPtr, args: usize) -> usize {
    invoke_bca1(ptr.obj as *mut HashKey_Hash_8f59, args)
}

pub unsafe fn InvokeObject_83e7_plain(p0: usize, p1: usize) -> usize { InvokeObject_83e7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_83e7(ptr: VoidPtr, args: usize) -> usize {
    invoke_9451(ptr.obj as *mut HashKey_Hash_MigrateMapIfNeeded_ptr_1_0, args)
}

pub unsafe fn InvokeObject_311a_plain(p0: usize, p1: usize) -> usize { InvokeObject_311a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_311a(ptr: VoidPtr, args: usize) -> usize {
    invoke_a503(ptr.obj as *mut HashKey_Hash_NewConsString_ptr_1_0, args)
}

pub unsafe fn functional_internal_InvokeObject_250d_plain_VoidPtr_usize_73_0d095(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_250d_VoidPtr_usize_73_e250d(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_250d_VoidPtr_usize_73_e250d(ptr: VoidPtr, args: usize) -> usize {
    invoke_f3b0(ptr.obj as *mut HashKey_Hash_NumberToString_ptr_1_0, args)
}

pub unsafe fn functional_internal_InvokeObject_2bd7_plain_VoidPtr_usize_73_4b4a1(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_2bd7_VoidPtr_usize_73_92bd7(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_2bd7_VoidPtr_usize_73_92bd7(ptr: VoidPtr, args: usize) -> usize {
    invoke_e283(ptr.obj as *mut HashKey_Hash_ObjectIsArray_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9eb4_plain(p0: usize, p1: usize) -> usize { InvokeObject_9eb4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9eb4(ptr: VoidPtr, args: usize) -> usize {
    invoke_8559(ptr.obj as *mut HashKey_Hash_ProcessWasmArgument_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7b2b_plain(p0: usize, p1: usize) -> usize { InvokeObject_7b2b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7b2b(ptr: VoidPtr, args: usize) -> usize {
    invoke_8f32(ptr.obj as *mut HashKey_Hash_876d, args)
}

pub unsafe fn InvokeObject_a7db_plain(p0: usize, p1: usize) -> usize { InvokeObject_a7db(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a7db(ptr: VoidPtr, args: usize) -> usize {
    invoke_b8f3(ptr.obj as *mut HashKey_Hash_75e8, args)
}

pub unsafe fn InvokeObject_5081_plain(p0: usize, p1: usize) -> usize { InvokeObject_5081(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5081(ptr: VoidPtr, args: usize) -> usize {
    invoke_9ec3(ptr.obj as *mut HashKey_Hash_RegisterInput_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4815_plain(p0: usize, p1: usize) -> usize { InvokeObject_4815(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4815(ptr: VoidPtr, args: usize) -> usize {
    invoke_9805(ptr.obj as *mut HashKey_Hash_RestLength_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9d39_plain(p0: usize, p1: usize) -> usize { InvokeObject_9d39(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9d39(ptr: VoidPtr, args: usize) -> usize {
    invoke_d7b3(ptr.obj as *mut HashKey_Hash_Retain_ptr_1_0, args)
}

pub unsafe fn InvokeObject_948b_plain(p0: usize, p1: usize) -> usize { InvokeObject_948b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_948b(ptr: VoidPtr, args: usize) -> usize {
    invoke_e573(ptr.obj as *mut HashKey_Hash_Return_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4978_plain(p0: usize, p1: usize) -> usize { InvokeObject_4978(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4978(ptr: VoidPtr, args: usize) -> usize {
    invoke_41cd(ptr.obj as *mut HashKey_Hash_ReturnedValue_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7459_plain(p0: usize, p1: usize) -> usize { InvokeObject_7459(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7459(ptr: VoidPtr, args: usize) -> usize {
    invoke_65f3(ptr.obj as *mut HashKey_Hash_RootConstant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_6cff_plain(p0: usize, p1: usize) -> usize { InvokeObject_6cff(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6cff(ptr: VoidPtr, args: usize) -> usize {
    invoke_e7fb(ptr.obj as *mut HashKey_Hash_65c4, args)
}

pub unsafe fn InvokeObject_fdce_plain(p0: usize, p1: usize) -> usize { InvokeObject_fdce(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fdce(ptr: VoidPtr, args: usize) -> usize {
    invoke_cdf9(ptr.obj as *mut HashKey_Hash_SetKeyedGeneric_ptr_1_0, args)
}

pub unsafe fn InvokeObject_85e6_plain(p0: usize, p1: usize) -> usize { InvokeObject_85e6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_85e6(ptr: VoidPtr, args: usize) -> usize {
    invoke_7bf1(ptr.obj as *mut HashKey_Hash_SetNamedGeneric_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9951_plain(p0: usize, p1: usize) -> usize { InvokeObject_9951(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9951(ptr: VoidPtr, args: usize) -> usize {
    invoke_f552(ptr.obj as *mut HashKey_Hash_SetPendingMessage_ptr_1_0, args)
}

pub unsafe fn InvokeObject_897d_plain(p0: usize, p1: usize) -> usize { InvokeObject_897d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_897d(ptr: VoidPtr, args: usize) -> usize {
    invoke_757b(ptr.obj as *mut HashKey_Hash_SetPrototypeHas_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f48e_plain(p0: usize, p1: usize) -> usize { InvokeObject_f48e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f48e(ptr: VoidPtr, args: usize) -> usize {
    invoke_5278(ptr.obj as *mut HashKey_Hash_SmiConstant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_391e_plain(p0: usize, p1: usize) -> usize { InvokeObject_391e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_391e(ptr: VoidPtr, args: usize) -> usize {
    invoke_c8b1(ptr.obj as *mut HashKey_Hash_SmiToString_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4ae9_plain(p0: usize, p1: usize) -> usize { InvokeObject_4ae9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4ae9(ptr: VoidPtr, args: usize) -> usize {
    invoke_2451(ptr.obj as *mut HashKey_Hash_a9dc, args)
}

pub unsafe fn functional_internal_InvokeObject_2bd7_plain_VoidPtr_usize_73_d244c(p0: usize, p1: usize) -> usize {
    functional_internal_InvokeObject_2bd7_VoidPtr_usize_73_72bd7(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_2bd7_VoidPtr_usize_73_72bd7(ptr: VoidPtr, args: usize) -> usize {
    invoke_1251(ptr.obj as *mut HashKey_Hash_11e3, args)
}

pub unsafe fn InvokeObject_8814_plain(p0: usize, p1: usize) -> usize { InvokeObject_8814(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8814(ptr: VoidPtr, args: usize) -> usize {
    invoke_0258(ptr.obj as *mut HashKey_Hash_f7d6, args)
}

pub unsafe fn InvokeObject_8060_plain(p0: usize, p1: usize) -> usize { InvokeObject_8060(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8060(ptr: VoidPtr, args: usize) -> usize {
    invoke_059e(ptr.obj as *mut HashKey_Hash_b218, args)
}

pub unsafe fn InvokeObject_fe57_plain(p0: usize, p1: usize) -> usize { InvokeObject_fe57(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_fe57(ptr: VoidPtr, args: usize) -> usize {
    invoke_4463(ptr.obj as *mut HashKey_Hash_77ee, args)
}

pub unsafe fn InvokeObject_2ac3_plain(p0: usize, p1: usize) -> usize { InvokeObject_2ac3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2ac3(ptr: VoidPtr, args: usize) -> usize {
    invoke_38ba(ptr.obj as *mut HashKey_Hash_ab4e, args)
}

pub unsafe fn InvokeObject_3de2_plain(p0: usize, p1: usize) -> usize { InvokeObject_3de2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3de2(ptr: VoidPtr, args: usize) -> usize {
    invoke_1419(ptr.obj as *mut HashKey_Hash_789b, args)
}

pub unsafe fn InvokeObject_ce83_plain(p0: usize, p1: usize) -> usize { InvokeObject_ce83(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ce83(ptr: VoidPtr, args: usize) -> usize {
    invoke_df9e(ptr.obj as *mut HashKey_Hash_9445, args)
}

pub unsafe fn InvokeObject_ead5_plain(p0: usize, p1: usize) -> usize { InvokeObject_ead5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ead5(ptr: VoidPtr, args: usize) -> usize {
    invoke_03ff(ptr.obj as *mut HashKey_Hash_6a3e, args)
}

pub unsafe fn InvokeObject_ff99_plain(p0: usize, p1: usize) -> usize { InvokeObject_ff99(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ff99(ptr: VoidPtr, args: usize) -> usize {
    invoke_430e(ptr.obj as *mut HashKey_Hash_StoreFloat64_ptr_1_0, args)
}

pub unsafe fn InvokeObject_11d3_plain(p0: usize, p1: usize) -> usize { InvokeObject_11d3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_11d3(ptr: VoidPtr, args: usize) -> usize {
    invoke_0b35(ptr.obj as *mut HashKey_Hash_c6c4, args)
}

pub unsafe fn InvokeObject_5083_plain(p0: usize, p1: usize) -> usize { InvokeObject_5083(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5083(ptr: VoidPtr, args: usize) -> usize {
    invoke_2315(ptr.obj as *mut HashKey_Hash_StoreGlobal_ptr_1_0, args)
}

pub unsafe fn InvokeObject_edca_plain(p0: usize, p1: usize) -> usize { InvokeObject_edca(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_edca(ptr: VoidPtr, args: usize) -> usize {
    invoke_044e(ptr.obj as *mut HashKey_Hash_9ab0, args)
}

pub unsafe fn InvokeObject_b86f_plain(p0: usize, p1: usize) -> usize { InvokeObject_b86f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b86f(ptr: VoidPtr, args: usize) -> usize {
    invoke_4d1a(ptr.obj as *mut HashKey_Hash_StoreInt32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a0d3_plain(p0: usize, p1: usize) -> usize { InvokeObject_a0d3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a0d3(ptr: VoidPtr, args: usize) -> usize {
    invoke_566c(ptr.obj as *mut HashKey_Hash_a94a, args)
}

pub unsafe fn InvokeObject_2b1e_plain(p0: usize, p1: usize) -> usize { InvokeObject_2b1e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2b1e(ptr: VoidPtr, args: usize) -> usize {
    invoke_2618(ptr.obj as *mut HashKey_Hash_8440, args)
}

pub unsafe fn InvokeObject_2145_plain(p0: usize, p1: usize) -> usize { InvokeObject_2145(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2145(ptr: VoidPtr, args: usize) -> usize {
    invoke_8ddc(ptr.obj as *mut HashKey_Hash_1bc7, args)
}

pub unsafe fn InvokeObject_5881_plain(p0: usize, p1: usize) -> usize { InvokeObject_5881(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_5881(ptr: VoidPtr, args: usize) -> usize {
    invoke_2472(ptr.obj as *mut HashKey_Hash_1367, args)
}

pub unsafe fn InvokeObject_3e83_plain(p0: usize, p1: usize) -> usize { InvokeObject_3e83(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_3e83(ptr: VoidPtr, args: usize) -> usize {
    invoke_5462(ptr.obj as *mut HashKey_Hash_StoreMap_ptr_1_0, args)
}

pub unsafe fn InvokeObject_406b_plain(p0: usize, p1: usize) -> usize { InvokeObject_406b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_406b(ptr: VoidPtr, args: usize) -> usize {
    invoke_e531(ptr.obj as *mut HashKey_Hash_StoreSmiContextCell_ptr_1_0, args)
}

pub unsafe fn InvokeObject_c61e_plain(p0: usize, p1: usize) -> usize { InvokeObject_c61e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c61e(ptr: VoidPtr, args: usize) -> usize {
    invoke_da61(ptr.obj as *mut HashKey_Hash_1817, args)
}

pub unsafe fn InvokeObject_e846_plain(p0: usize, p1: usize) -> usize { InvokeObject_e846(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e846(ptr: VoidPtr, args: usize) -> usize {
    invoke_a969(ptr.obj as *mut HashKey_Hash_88ad, args)
}

pub unsafe fn InvokeObject_a071_plain(p0: usize, p1: usize) -> usize { InvokeObject_a071(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a071(ptr: VoidPtr, args: usize) -> usize {
    invoke_706a(ptr.obj as *mut HashKey_Hash_e4ff, args)
}

pub unsafe fn InvokeObject_a393_plain(p0: usize, p1: usize) -> usize { InvokeObject_a393(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a393(ptr: VoidPtr, args: usize) -> usize {
    invoke_8e09(ptr.obj as *mut HashKey_Hash_StringAt_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7d0e_plain(p0: usize, p1: usize) -> usize { InvokeObject_7d0e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7d0e(ptr: VoidPtr, args: usize) -> usize {
    invoke_5f4b(ptr.obj as *mut HashKey_Hash_StringConcat_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f5c3_plain(p0: usize, p1: usize) -> usize { InvokeObject_f5c3(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f5c3(ptr: VoidPtr, args: usize) -> usize {
    invoke_701d(ptr.obj as *mut HashKey_Hash_StringEqual_ptr_1_0, args)
}

pub unsafe fn InvokeObject_67b9_plain(p0: usize, p1: usize) -> usize { InvokeObject_67b9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_67b9(ptr: VoidPtr, args: usize) -> usize {
    invoke_94a6(ptr.obj as *mut HashKey_Hash_StringIndexOf_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f169_plain(p0: usize, p1: usize) -> usize { InvokeObject_f169(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f169(ptr: VoidPtr, args: usize) -> usize {
    invoke_96de(ptr.obj as *mut HashKey_Hash_StringLength_ptr_1_0, args)
}

pub unsafe fn InvokeObject_eca0_plain(p0: usize, p1: usize) -> usize { InvokeObject_eca0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_eca0(ptr: VoidPtr, args: usize) -> usize {
    invoke_8605(ptr.obj as *mut HashKey_Hash_a507, args)
}

pub unsafe fn InvokeObject_c029_plain(p0: usize, p1: usize) -> usize { InvokeObject_c029(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c029(ptr: VoidPtr, args: usize) -> usize {
    invoke_25b5(ptr.obj as *mut HashKey_Hash_StringSlice_ptr_1_0, args)
}

pub unsafe fn InvokeObject_bf7e_plain(p0: usize, p1: usize) -> usize { InvokeObject_bf7e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bf7e(ptr: VoidPtr, args: usize) -> usize {
    invoke_8e25(ptr.obj as *mut HashKey_Hash_StringSubstring_ptr_1_0, args)
}

pub unsafe fn InvokeObject_90f0_plain(p0: usize, p1: usize) -> usize { InvokeObject_90f0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_90f0(ptr: VoidPtr, args: usize) -> usize {
    invoke_41ee(ptr.obj as *mut HashKey_Hash_Switch_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8f47_plain(p0: usize, p1: usize) -> usize { InvokeObject_8f47(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8f47(ptr: VoidPtr, args: usize) -> usize {
    invoke_bd3e(ptr.obj as *mut HashKey_Hash_901d, args)
}

pub unsafe fn InvokeObject_64a4_plain(p0: usize, p1: usize) -> usize { InvokeObject_64a4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_64a4(ptr: VoidPtr, args: usize) -> usize {
    invoke_82c3(ptr.obj as *mut HashKey_Hash_TaggedEqual_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f5cc_plain(p0: usize, p1: usize) -> usize { InvokeObject_f5cc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f5cc(ptr: VoidPtr, args: usize) -> usize {
    invoke_f6de(ptr.obj as *mut HashKey_Hash_TaggedIndexConstant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_33d5_plain(p0: usize, p1: usize) -> usize { InvokeObject_33d5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_33d5(ptr: VoidPtr, args: usize) -> usize {
    invoke_5cdc(ptr.obj as *mut HashKey_Hash_TaggedNotEqual_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b2f2_plain(p0: usize, p1: usize) -> usize { InvokeObject_b2f2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b2f2(ptr: VoidPtr, args: usize) -> usize {
    invoke_4aba(ptr.obj as *mut HashKey_Hash_TestInstanceOf_ptr_1_0, args)
}

pub unsafe fn InvokeObject_dfd6_plain(p0: usize, p1: usize) -> usize { InvokeObject_dfd6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dfd6(ptr: VoidPtr, args: usize) -> usize {
    invoke_6693(ptr.obj as *mut HashKey_Hash_TestTypeOf_ptr_1_0, args)
}

pub unsafe fn InvokeObject_4709_plain(p0: usize, p1: usize) -> usize { InvokeObject_4709(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4709(ptr: VoidPtr, args: usize) -> usize {
    invoke_e1a3(ptr.obj as *mut HashKey_Hash_TestUndetectable_ptr_1_0, args)
}

pub unsafe fn InvokeObject_8e05_plain(p0: usize, p1: usize) -> usize { InvokeObject_8e05(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8e05(ptr: VoidPtr, args: usize) -> usize {
    invoke_a9e6(ptr.obj as *mut HashKey_Hash_Throw_ptr_1_0, args)
}

pub unsafe fn InvokeObject_a74f_plain(p0: usize, p1: usize) -> usize { InvokeObject_a74f(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a74f(ptr: VoidPtr, args: usize) -> usize {
    invoke_2f4c(ptr.obj as *mut HashKey_Hash_ThrowIfNotCallable_ptr_1_0, args)
}

pub unsafe fn InvokeObject_2278_plain(p0: usize, p1: usize) -> usize { InvokeObject_2278(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2278(ptr: VoidPtr, args: usize) -> usize {
    invoke_39f7(ptr.obj as *mut HashKey_Hash_bfcc, args)
}

pub unsafe fn InvokeObject_0f0e_plain(p0: usize, p1: usize) -> usize { InvokeObject_0f0e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_0f0e(ptr: VoidPtr, args: usize) -> usize {
    invoke_2581(ptr.obj as *mut HashKey_Hash_c3d4, args)
}

pub unsafe fn InvokeObject_f297_plain(p0: usize, p1: usize) -> usize { InvokeObject_f297(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f297(ptr: VoidPtr, args: usize) -> usize {
    invoke_97b1(ptr.obj as *mut HashKey_Hash_7a0e, args)
}

pub unsafe fn InvokeObject_1375_plain(p0: usize, p1: usize) -> usize { InvokeObject_1375(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1375(ptr: VoidPtr, args: usize) -> usize {
    invoke_dded(ptr.obj as *mut HashKey_Hash_f4e9, args)
}

pub unsafe fn InvokeObject_4e39_plain(p0: usize, p1: usize) -> usize { InvokeObject_4e39(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_4e39(ptr: VoidPtr, args: usize) -> usize {
    invoke_8461(ptr.obj as *mut HashKey_Hash_ToBoolean_ptr_1_0, args)
}

pub unsafe fn InvokeObject_9cbc_plain(p0: usize, p1: usize) -> usize { InvokeObject_9cbc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9cbc(ptr: VoidPtr, args: usize) -> usize {
    invoke_9154(ptr.obj as *mut HashKey_Hash_ToBooleanLogicalNot_ptr_1_0, args)
}

pub unsafe fn InvokeObject_96c7_plain(p0: usize, p1: usize) -> usize { InvokeObject_96c7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_96c7(ptr: VoidPtr, args: usize) -> usize {
    invoke_2b0b(ptr.obj as *mut HashKey_Hash_ToName_ptr_1_0, args)
}

pub unsafe fn InvokeObject_f938_plain(p0: usize, p1: usize) -> usize { InvokeObject_f938(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f938(ptr: VoidPtr, args: usize) -> usize {
    invoke_a102(ptr.obj as *mut HashKey_Hash_ToNumberOrNumeric_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7ccf_plain(p0: usize, p1: usize) -> usize { InvokeObject_7ccf(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7ccf(ptr: VoidPtr, args: usize) -> usize {
    invoke_9beb(ptr.obj as *mut HashKey_Hash_ToObject_ptr_1_0, args)
}

pub unsafe fn InvokeObject_47bf_plain(p0: usize, p1: usize) -> usize { InvokeObject_47bf(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_47bf(ptr: VoidPtr, args: usize) -> usize {
    invoke_9a95(ptr.obj as *mut HashKey_Hash_ToString_ptr_1_0, args)
}

pub unsafe fn InvokeObject_dc13_plain(p0: usize, p1: usize) -> usize { InvokeObject_dc13(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dc13(ptr: VoidPtr, args: usize) -> usize {
    invoke_4793(ptr.obj as *mut HashKey_Hash_e137, args)
}

pub unsafe fn InvokeObject_ff27_plain(p0: usize, p1: usize) -> usize { InvokeObject_ff27(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ff27(ptr: VoidPtr, args: usize) -> usize {
    invoke_b1d8(ptr.obj as *mut HashKey_Hash_0ef8, args)
}

pub unsafe fn InvokeObject_804c_plain(p0: usize, p1: usize) -> usize { InvokeObject_804c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_804c(ptr: VoidPtr, args: usize) -> usize {
    invoke_2b37(ptr.obj as *mut HashKey_Hash_4afa, args)
}

pub unsafe fn InvokeObject_98fc_plain(p0: usize, p1: usize) -> usize { InvokeObject_98fc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_98fc(ptr: VoidPtr, args: usize) -> usize {
    invoke_eee4(ptr.obj as *mut HashKey_Hash_Trap_ptr_1_0, args)
}

pub unsafe fn InvokeObject_c115_plain(p0: usize, p1: usize) -> usize { InvokeObject_c115(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c115(ptr: VoidPtr, args: usize) -> usize {
    invoke_ed46(ptr.obj as *mut HashKey_Hash_6f2c, args)
}

pub unsafe fn InvokeObject_8ed2_plain(p0: usize, p1: usize) -> usize { InvokeObject_8ed2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8ed2(ptr: VoidPtr, args: usize) -> usize {
    invoke_4b23(ptr.obj as *mut HashKey_Hash_8377, args)
}

pub unsafe fn InvokeObject_d5fc_plain(p0: usize, p1: usize) -> usize { InvokeObject_d5fc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d5fc(ptr: VoidPtr, args: usize) -> usize {
    invoke_b49a(ptr.obj as *mut HashKey_Hash_79b9, args)
}

pub unsafe fn InvokeObject_ca1a_plain(p0: usize, p1: usize) -> usize { InvokeObject_ca1a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ca1a(ptr: VoidPtr, args: usize) -> usize {
    invoke_e359(ptr.obj as *mut HashKey_Hash_3710, args)
}

pub unsafe fn InvokeObject_ad0b_plain(p0: usize, p1: usize) -> usize { InvokeObject_ad0b(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ad0b(ptr: VoidPtr, args: usize) -> usize {
    invoke_81f6(ptr.obj as *mut HashKey_Hash_30c5, args)
}

pub unsafe fn InvokeObject_cd63_plain(p0: usize, p1: usize) -> usize { InvokeObject_cd63(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cd63(ptr: VoidPtr, args: usize) -> usize {
    invoke_1549(ptr.obj as *mut HashKey_Hash_c041, args)
}

pub unsafe fn InvokeObject_a004_plain(p0: usize, p1: usize) -> usize { InvokeObject_a004(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a004(ptr: VoidPtr, args: usize) -> usize {
    invoke_9a71(ptr.obj as *mut HashKey_Hash_e533, args)
}

pub unsafe fn InvokeObject_74c7_plain(p0: usize, p1: usize) -> usize { InvokeObject_74c7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_74c7(ptr: VoidPtr, args: usize) -> usize {
    invoke_bb37(ptr.obj as *mut HashKey_Hash_e8bf, args)
}

pub unsafe fn InvokeObject_632c_plain(p0: usize, p1: usize) -> usize { InvokeObject_632c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_632c(ptr: VoidPtr, args: usize) -> usize {
    invoke_726d(ptr.obj as *mut HashKey_Hash_ef65, args)
}

pub unsafe fn InvokeObject_ce77_plain(p0: usize, p1: usize) -> usize { InvokeObject_ce77(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ce77(ptr: VoidPtr, args: usize) -> usize {
    invoke_0c66(ptr.obj as *mut HashKey_Hash_TrustedConstant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_577a_plain(p0: usize, p1: usize) -> usize { InvokeObject_577a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_577a(ptr: VoidPtr, args: usize) -> usize {
    invoke_9287(ptr.obj as *mut HashKey_Hash_43ad, args)
}

pub unsafe fn InvokeObject_d4c9_plain(p0: usize, p1: usize) -> usize { InvokeObject_d4c9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d4c9(ptr: VoidPtr, args: usize) -> usize {
    invoke_f2b6(ptr.obj as *mut HashKey_Hash_Uint32Constant_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7155_plain(p0: usize, p1: usize) -> usize { InvokeObject_7155(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7155(ptr: VoidPtr, args: usize) -> usize {
    invoke_0fe3(ptr.obj as *mut HashKey_Hash_Uint32ToNumber_ptr_1_0, args)
}

pub unsafe fn InvokeObject_7342_plain(p0: usize, p1: usize) -> usize { InvokeObject_7342(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_7342(ptr: VoidPtr, args: usize) -> usize {
    invoke_389f(ptr.obj as *mut HashKey_Hash_db35, args)
}

pub unsafe fn InvokeObject_a960_plain(p0: usize, p1: usize) -> usize { InvokeObject_a960(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a960(ptr: VoidPtr, args: usize) -> usize {
    invoke_b80b(ptr.obj as *mut HashKey_Hash_8a1e, args)
}

pub unsafe fn InvokeObject_cba2_plain(p0: usize, p1: usize) -> usize { InvokeObject_cba2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cba2(ptr: VoidPtr, args: usize) -> usize {
    invoke_3d05(ptr.obj as *mut HashKey_Hash_d6f9, args)
}

pub unsafe fn InvokeObject_c133_plain(p0: usize, p1: usize) -> usize { InvokeObject_c133(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c133(ptr: VoidPtr, args: usize) -> usize {
    invoke_b5ce(ptr.obj as *mut HashKey_Hash_1082, args)
}

pub unsafe fn InvokeObject_15ad_plain(p0: usize, p1: usize) -> usize { InvokeObject_15ad(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_15ad(ptr: VoidPtr, args: usize) -> usize {
    invoke_baf3(ptr.obj as *mut HashKey_Hash_455f, args)
}

pub unsafe fn InvokeObject_80d2_plain(p0: usize, p1: usize) -> usize { InvokeObject_80d2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_80d2(ptr: VoidPtr, args: usize) -> usize {
    invoke_6204(ptr.obj as *mut HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_ca7e_plain(p0: usize, p1: usize) -> usize { InvokeObject_ca7e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ca7e(ptr: VoidPtr, args: usize) -> usize {
    invoke_af7c(ptr.obj as *mut HashKey_Hash_10c6, args)
}

pub unsafe fn InvokeObject_f5e2_plain(p0: usize, p1: usize) -> usize { InvokeObject_f5e2(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f5e2(ptr: VoidPtr, args: usize) -> usize {
    invoke_cbe7(ptr.obj as *mut HashKey_Hash_6b5d, args)
}

pub unsafe fn InvokeObject_01f9_plain(p0: usize, p1: usize) -> usize { InvokeObject_01f9(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_01f9(ptr: VoidPtr, args: usize) -> usize {
    invoke_968e(ptr.obj as *mut HashKey_Hash_413b, args)
}

pub unsafe fn InvokeObject_a531_plain(p0: usize, p1: usize) -> usize { InvokeObject_a531(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a531(ptr: VoidPtr, args: usize) -> usize {
    invoke_aee0(ptr.obj as *mut HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0, args)
}

pub unsafe fn InvokeObject_38c7_plain(p0: usize, p1: usize) -> usize { InvokeObject_38c7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_38c7(ptr: VoidPtr, args: usize) -> usize {
    invoke_fe5c(ptr.obj as *mut HashKey_Hash_1650, args)
}

pub unsafe fn InvokeObject_d6ed_plain(p0: usize, p1: usize) -> usize { InvokeObject_d6ed(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_d6ed(ptr: VoidPtr, args: usize) -> usize {
    invoke_c0b4(ptr.obj as *mut HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_686c_plain(p0: usize, p1: usize) -> usize { InvokeObject_686c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_686c(ptr: VoidPtr, args: usize) -> usize {
    invoke_59fe(ptr.obj as *mut HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0, args)
}

pub unsafe fn InvokeObject_cc9e_plain(p0: usize, p1: usize) -> usize { InvokeObject_cc9e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cc9e(ptr: VoidPtr, args: usize) -> usize {
    invoke_f90d(ptr.obj as *mut HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0, args)
}

pub unsafe fn InvokeObject_b795_plain(p0: usize, p1: usize) -> usize { InvokeObject_b795(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b795(ptr: VoidPtr, args: usize) -> usize {
    invoke_3db6(ptr.obj as *mut HashKey_Hash_UnsafeSmiUntag_ptr_1_0, args)
}

pub unsafe fn InvokeObject_e1c0_plain(p0: usize, p1: usize) -> usize { InvokeObject_e1c0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e1c0(ptr: VoidPtr, args: usize) -> usize {
    invoke_046b(ptr.obj as *mut HashKey_Hash_UnwrapStringWrapper_ptr_1_0, args)
}

pub unsafe fn InvokeObject_c1e7_plain(p0: usize, p1: usize) -> usize { InvokeObject_c1e7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_c1e7(ptr: VoidPtr, args: usize) -> usize {
    invoke_0b60(ptr.obj as *mut HashKey_Hash_UpdateJSArrayLength_ptr_1_0, args)
}

pub unsafe fn InvokeObject_bfd8_plain(p0: usize, p1: usize) -> usize { InvokeObject_bfd8(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bfd8(ptr: VoidPtr, args: usize) -> usize {
    invoke_2228(ptr.obj as *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d, args)
}

pub unsafe fn InvokeObject_ea6a_plain(p0: usize, p1: usize) -> usize { InvokeObject_ea6a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ea6a(ptr: VoidPtr, args: usize) -> usize {
    invoke_1a03(ptr.obj as *mut HashKey_Hash_WeakMapPrototypeGet_ptr_1_0, args)
}

pub unsafe fn InvokeObject_285e_plain(p0: usize, p1: usize) -> usize { InvokeObject_285e(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_285e(ptr: VoidPtr, args: usize) -> usize {
    invoke_efa2(ptr.obj as *mut container_internal_HashKey_Hash_Phi_ptr_1_0_700d5, args)
}

pub unsafe fn InvokeObject_a2fa_plain(p0: usize, p1: usize) -> usize { InvokeObject_a2fa(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_a2fa(ptr: VoidPtr, args: usize) -> usize {
    invoke_8cba(ptr.obj as *mut container_internal_HashKey_Hash_Phi_ptr_1_0_63fad, args)
}

pub unsafe fn InvokeObject_cd86_plain(p0: usize, p1: usize) -> usize { InvokeObject_cd86(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cd86(ptr: VoidPtr, args: usize) -> usize {
    invoke_3b2b(ptr.obj as *mut HashKey_Hash_ValueNode_ptr_1_0, args)
}

pub unsafe fn InvokeObject_15e0_plain(p0: usize, p1: usize) -> usize { InvokeObject_15e0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_15e0(ptr: VoidPtr, args: usize) -> usize {
    invoke_0664(ptr.obj as *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328, args)
}

pub unsafe fn InvokeObject_cff6_plain(p0: usize, p1: usize) -> usize { InvokeObject_cff6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_cff6(ptr: VoidPtr, args: usize) -> usize {
    invoke_0384(ptr.obj as *mut HashKey_StringHash_string_view_1_0, args)
}

pub unsafe fn InvokeObject_9eb7_plain(p0: usize, p1: usize) -> usize { InvokeObject_9eb7(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9eb7(ptr: VoidPtr, args: usize) -> usize {
    invoke_0ca9(ptr.obj as *mut HashKey_Hash_i32_i32_1_0, args)
}

pub unsafe fn InvokeObject_f887_plain(p0: usize, p1: usize) -> usize { InvokeObject_f887(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_f887(ptr: VoidPtr, args: usize) -> usize { invoke_8b12(ptr.obj as *mut HashKey_d41a, args) }

pub unsafe fn InvokeObject_8756_plain(p0: usize, p1: usize) -> usize { InvokeObject_8756(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_8756(ptr: VoidPtr, args: usize) -> usize {
    invoke_4d71(ptr.obj as *mut HashKey_Hash_u32_u32_1_0, args)
}

pub unsafe fn InvokeObject_b2de_plain(p0: usize, p1: usize) -> usize { InvokeObject_b2de(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_b2de(ptr: VoidPtr, args: usize) -> usize {
    invoke_7f74(ptr.obj as *mut HashKey_Hash_usize_usize_1_0, args)
}

pub unsafe fn InvokeObject_e76a_plain(p0: usize, p1: usize) -> usize { InvokeObject_e76a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_e76a(ptr: VoidPtr, args: usize) -> usize { invoke_c73c(ptr.obj as *mut HashKey_96a3, args) }

pub unsafe fn InvokeObject_ea68_plain(p0: usize, p1: usize) -> usize { InvokeObject_ea68(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_ea68(ptr: VoidPtr, args: usize) -> usize {
    invoke_280b(ptr.obj as *mut HashKey_Hash_BlockIndex_BlockIndex_1_0, args)
}

pub unsafe fn InvokeObject_1f82_plain(p0: usize, p1: usize) -> usize { InvokeObject_1f82(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_1f82(ptr: VoidPtr, args: usize) -> usize { invoke_89a6(ptr.obj as *mut HashKey_d413, args) }

pub unsafe fn InvokeObject_6b8d_plain(p0: usize, p1: usize) -> usize { InvokeObject_6b8d(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_6b8d(ptr: VoidPtr, args: usize) -> usize {
    invoke_e759(ptr.obj as *mut HashKey_Hash_OpIndex_OpIndex_1_0, args)
}

pub unsafe fn InvokeObject_19cc_plain(p0: usize, p1: usize) -> usize { InvokeObject_19cc(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_19cc(ptr: VoidPtr, args: usize) -> usize {
    invoke_2afc(ptr.obj as *mut HashKey_Hash_V_String__V_String__1_0, args)
}

pub unsafe fn InvokeObject_dda4_plain(p0: usize, p1: usize) -> usize { InvokeObject_dda4(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_dda4(ptr: VoidPtr, args: usize) -> usize {
    invoke_3048(ptr.obj as *mut HashKey_Hash_V_None__V_None__1_0, args)
}

pub unsafe fn InvokeObject_04b5_plain(p0: usize, p1: usize) -> usize { InvokeObject_04b5(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_04b5(ptr: VoidPtr, args: usize) -> usize {
    invoke_0412(ptr.obj as *mut HashKey_Hash_ObjectField_ObjectField_1_0, args)
}

pub unsafe fn InvokeObject_2511_plain(p0: usize, p1: usize) -> usize { InvokeObject_2511(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2511(ptr: VoidPtr, args: usize) -> usize { invoke_363a(ptr.obj as *mut HashKey_8aa7, args) }

pub unsafe fn InvokeObject_9fff_plain(p0: usize, p1: usize) -> usize { InvokeObject_9fff(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_9fff(ptr: VoidPtr, args: usize) -> usize { invoke_8054(ptr.obj as *mut HashKey_e0ec, args) }

pub unsafe fn InvokeObject_950c_plain(p0: usize, p1: usize) -> usize { InvokeObject_950c(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_950c(ptr: VoidPtr, args: usize) -> usize {
    invoke_c09a(ptr.obj as *mut HashKey_Hasher_c28c, args)
}

pub unsafe fn InvokeObject_2c7a_plain(p0: usize, p1: usize) -> usize { InvokeObject_2c7a(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_2c7a(ptr: VoidPtr, args: usize) -> usize {
    invoke_eec0(ptr.obj as *mut HashKey_Hasher_93d2, args)
}

pub unsafe fn InvokeObject_36a0_plain(p0: usize, p1: usize) -> usize { InvokeObject_36a0(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_36a0(ptr: VoidPtr, args: usize) -> usize {
    invoke_1033(ptr.obj as *mut HashKey_Hasher_Tagged_ExternalString_0_8, args)
}

pub unsafe fn InvokeObject_00cf_plain(p0: usize, p1: usize) -> usize { InvokeObject_00cf(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_00cf(ptr: VoidPtr, args: usize) -> usize {
    invoke_7483(ptr.obj as *mut HashKey_Hasher_Tagged_HeapObject_0_8, args)
}

pub unsafe fn InvokeObject_bbbb_plain(p0: usize, p1: usize) -> usize { InvokeObject_bbbb(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_bbbb(ptr: VoidPtr, args: usize) -> usize {
    invoke_b758(ptr.obj as *mut HashKey_Hasher_Tagged_JSObject_0_8, args)
}

pub unsafe fn InvokeObject_70d6_plain(p0: usize, p1: usize) -> usize { InvokeObject_70d6(rt::same_bytes(p0), p1) }

pub unsafe fn InvokeObject_70d6(ptr: VoidPtr, args: usize) -> usize {
    invoke_eb47(ptr.obj as *mut HashKey_Hasher_Tagged_String__0_8, args)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_ec14b(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_b4151(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_b4151(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_333fe(ptr.obj as *const Isolate_RetryCustomAllocate_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_b9e9f(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_e4f01(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_e4f01(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_42951(
        ptr.obj as *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_d5451(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_0d84d(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_0d84d(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_3cab8(
        ptr.obj as *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_0e7c2(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_8f68e(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_8f68e(ptr: VoidPtr) -> bool {
    !__Cr_invoke_Lambda_ref_Lambda_ref_28_94139(ptr.obj as *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_184)
        .is_null()
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_1373b(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_2f5c0(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_2f5c0(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_2c687(ptr.obj as *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_221)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_9276f(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_a52cf(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_f8cd2(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_fd7e9(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_a52cf(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d78be(ptr.obj as *const FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_fd7e9(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_418e9(ptr.obj as *const FactoryBase_Factory_NewJSDispatchHandle_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_36ece(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_3c7f9(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_3c7f9(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_c8c74(ptr.obj as *const HeapAllocator_AllocateRawSlowPath_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_73d0b(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_2a5b3(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_2a5b3(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f39e3(ptr.obj as *const Heap_CollectGarbageWithRetry_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_99921(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_fe3a9(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_fe3a9(ptr: VoidPtr) -> bool {
    !__Cr_invoke_Lambda_ref_Lambda_ref_28_d4ebc(ptr.obj as *const Heap_AllocateExternalBackingStore_Lambda).is_null()
}

pub unsafe fn InvokeObject_Lambda_ref_54c6_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_54c6(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_54c6(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_c1e6b(
        ptr.obj as *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_33b16(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_04198(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_04198(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_432ab(ptr.obj as *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6f0f0(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_de76c(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_de76c(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_db356(ptr.obj as *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611)
}

pub unsafe fn InvokeObject_Lambda_ref_50f6_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_50f6(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_50f6(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_e0853(
        ptr.obj as *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_51f9b(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_8ca4e(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_8ca4e(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_6b56d(ptr.obj as *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_23950(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_9e180(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_9e180(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_34c4a(ptr.obj as *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_44f4e(
    p0: usize,
    p1: i32,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_VoidPtr_i32_73_86a31(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_VoidPtr_i32_73_86a31(
    ptr: VoidPtr,
    args: i32,
) -> ReduceResult {
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_39a7f(
        ptr.obj as *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_0a212(
    p0: usize,
    p1: i32,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_VoidPtr_i32_73_36da4(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_VoidPtr_i32_73_36da4(
    ptr: VoidPtr,
    args: i32,
) -> ReduceResult {
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_ff4de(
        ptr.obj as *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_9c54_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_9c54(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_9c54(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_9bf41(
        ptr.obj as *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7ba7e(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_4f3ba(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_4f3ba(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_06a87(
        ptr.obj as *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_99eee(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_e32f5(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_e32f5(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_07c51(
        ptr.obj as *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8eae1(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d478e(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d478e(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_14b8c(
        ptr.obj as *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_eadd5(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_0defc(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_0defc(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_5275a(
        ptr.obj as *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_a19d_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_a19d(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_a19d(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_9fbe8(
        ptr.obj as *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_fe2c_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_fe2c(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_fe2c(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_4906a(
        ptr.obj as *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4b336(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_abed6(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_abed6(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_3094c(
        ptr.obj as *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_e371e(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_deffb(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_deffb(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_699f9(
        ptr.obj as *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_d223_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_d223(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_262f_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_262f(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_b05c_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_b05c(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_d223(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_70db8(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_b05c(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_adc7e(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_262f(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_1fa9b(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_66738(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c9a6b(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_29415(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ef130(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_d4f8b(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_03b25(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_03b25(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(
        &raw mut (*__Cr_invoke_Lambda_ref_Lambda_ref_28_b7f4f(
            ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134,
        ))
        .base
        .base
        .base
        .base
        .base,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ef130(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(
        &raw mut (*__Cr_invoke_Lambda_ref_Lambda_ref_28_ba6b7(
            ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134,
        ))
        .base
        .base
        .base
        .base
        .base,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c9a6b(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(
        &raw mut (*__Cr_invoke_Lambda_ref_Lambda_ref_28_b6328(
            ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134,
        ))
        .base
        .base
        .base
        .base
        .base,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f01be(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d11cc(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_37df4(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_6565f(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ebf51(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3b15d(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_6565f(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_bdd74(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d11cc(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_5e296(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3b15d(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_3d1d4(
        ptr.obj as *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bc233(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_aaea7(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_aaea7(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_e8272(ptr.obj as *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_70671(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_0eedc(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_0eedc(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_eb7cf(ptr.obj as *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5c2e7(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_428d8(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_428d8(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b8c6b(ptr.obj as *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929)
}

pub unsafe fn InvokeObject_Lambda_ref_ba80_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_ba80(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_ba80(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_7d6df(
        ptr.obj as *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_794f3(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_85c8f(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_85c8f(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f9306(
        ptr.obj as *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_ac0e_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_ac0e(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_ac0e(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_ec92e(
        ptr.obj as *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_1bfc_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_1bfc(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_1bfc(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_60a92(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8f73f(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_93625(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_06103(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2eb21(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_93625(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_6e5e6(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2eb21(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_2c473(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_53ab_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_53ab(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_53ab(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_af4fb(
        ptr.obj as *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1c607(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ff317(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c9f39(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_396d5(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ff317(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_949dd(
        ptr.obj as *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_396d5(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d0090(
        ptr.obj as *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_ab7c_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_ab7c(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_ab7c(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_3f852(
        ptr.obj as *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a4ffb(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_91725(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_91725(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_a49b9(
        ptr.obj as *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_28d08(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_808b8(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_808b8(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f37ec(ptr.obj as *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956)
}

pub unsafe fn InvokeObject_Lambda_ref_bd8c_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_bd8c(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_bd8c(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_56f85(
        ptr.obj as *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_fe1d9(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_10664(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_10664(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_f0a54(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b7bdb(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f9e89(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f9e89(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bd3c2(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_cbcf_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_cbcf(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_cbcf(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_b821c(
        ptr.obj as *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_aea96(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_052bb(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_052bb(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_07cbc(
        ptr.obj as *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1293c(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_00e20(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_00e20(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_ee580(
        ptr.obj as *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_278ce(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d205b(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_cec99(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_57abe(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ea39b(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_01d66(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ccf54(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_6ad97(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c0f66(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a24a0(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4102a(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2e8dd(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c1552(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_25e0b(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d205b(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_55242(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_6ad97(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_16d5a(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2e8dd(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_ce640(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_01d66(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_cb9cc(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_25e0b(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_afaa9(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a24a0(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f2ede(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_57abe(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_dbdba(
        ptr.obj as *const MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b32b1(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_572b1(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_572b1(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_37e8d(
        ptr.obj as *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_5a2e_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_5a2e(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_5a2e(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_3ec4a(
        ptr.obj as *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4ba63(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_8c45d(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_8c45d(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_0b69e(
        ptr.obj as *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_29f7d(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f01c5(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f01c5(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_800ba(
        ptr.obj as *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_9c30_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_9c30(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_9c30(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_72a03(
        ptr.obj as *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7d015(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ac6b0(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ac6b0(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_2672b(
        ptr.obj as *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0666e(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_1d5ec(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_1d5ec(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_1e4e9(
        ptr.obj as *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_f5f4_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_f5f4(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_f5f4(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_cb888(
        ptr.obj as *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_65619(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_225a9(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_225a9(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_96e59(
        ptr.obj as *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
    ) as *mut Node)
}

pub unsafe fn InvokeObject_Lambda_ref_6680_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_6680(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_2c6e_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_2c6e(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_fac6_plain(
    p0: usize,
    p1: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    InvokeObject_Lambda_ref_fac6(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_fac6(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_8eb70(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_2c6e(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_d6188(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_6680(
    ptr: VoidPtr,
    args: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    __Cr_invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_28_e0891(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f737f(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_47741(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1f7a4(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_cf0fb(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_df391(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_55443(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_cf0fb(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_e33f0(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_55443(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_c9d65(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_47741(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d09df(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_d7ca9(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_42ae4(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_30cc3(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_95846(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_8150b(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_024fa(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_024fa(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_9c428(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_95846(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_c4bfe(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_42ae4(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_64651(
        ptr.obj as *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_cf511(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_db3f8(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_db3f8(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d7e3a(ptr.obj as *const MaglevGraphBuilder_VisitSetPrivateField_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ec72d(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_b7f11(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_b7f11(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_96520(ptr.obj as *const MaglevGraphBuilder_VisitSetKeyedProperty_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_22aa8(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_dfd6f(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_dfd6f(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_83b6c(ptr.obj as *const MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda)
}

pub unsafe fn InvokeObject_Lambda_ref_5edf_plain(
    p0: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    InvokeObject_Lambda_ref_5edf(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn InvokeObject_Lambda_ref_5edf(
    ret: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    ptr: VoidPtr,
    args: JSFunctionRef,
    args_3: *mut ValueNode,
    args_4: *mut ValueNode,
    args_5: *mut ValueNode,
    args_6: *mut ValueNode,
    args_7: *mut ValueNode,
    args_8: *mut ValueNode,
) {
    invoke_Lambda_ref_f26f(
        ret,
        ptr.obj as *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844,
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_e675_plain(
    p0: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    InvokeObject_Lambda_ref_e675(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn InvokeObject_Lambda_ref_e675(
    ret: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
    ptr: VoidPtr,
    args: JSFunctionRef,
    args_3: *mut ValueNode,
    args_4: *mut ValueNode,
    args_5: *mut ValueNode,
    args_6: *mut ValueNode,
    args_7: *mut ValueNode,
    args_8: *mut ValueNode,
) {
    invoke_Lambda_ref_f24c(
        ret,
        ptr.obj as *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_f8ad_plain(p0: usize, p1: *mut ValueNode) -> ReduceResult {
    InvokeObject_Lambda_ref_f8ad(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_f8ad(ptr: VoidPtr, args: *mut ValueNode) -> ReduceResult {
    __Cr_invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_28_ce57e(
        ptr.obj as *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_26b8_plain(p0: usize, p1: *mut ValueNode, p2: *mut ValueNode) -> ReduceResult {
    InvokeObject_Lambda_ref_26b8(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_26b8(ptr: VoidPtr, args: *mut ValueNode, args_3: *mut ValueNode) -> ReduceResult {
    invoke_Lambda_ref_26ce(ptr.obj as *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922, args, args_3)
}

pub unsafe fn InvokeObject_Lambda_ref_4e66_plain(
    p0: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    InvokeObject_Lambda_ref_4e66(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn InvokeObject_Lambda_ref_4e66(
    ret: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    ptr: VoidPtr,
    args: JSFunctionRef,
    args_3: *mut ValueNode,
    args_4: *mut ValueNode,
    args_5: *mut ValueNode,
    args_6: *mut ValueNode,
    args_7: *mut ValueNode,
    args_8: *mut ValueNode,
) {
    invoke_Lambda_ref_da3c(
        ret,
        ptr.obj as *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929,
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_1d60_plain(
    p0: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
    p1: usize,
    p2: usize,
    p3: *mut ValueNode,
    p4: *mut ValueNode,
    p5: *mut ValueNode,
    p6: *mut ValueNode,
    p7: *mut ValueNode,
    p8: *mut ValueNode,
) {
    InvokeObject_Lambda_ref_1d60(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4, p5, p6, p7, p8)
}

pub unsafe fn InvokeObject_Lambda_ref_1d60(
    ret: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
    ptr: VoidPtr,
    args: JSFunctionRef,
    args_3: *mut ValueNode,
    args_4: *mut ValueNode,
    args_5: *mut ValueNode,
    args_6: *mut ValueNode,
    args_7: *mut ValueNode,
    args_8: *mut ValueNode,
) {
    invoke_Lambda_ref_af54(
        ret,
        ptr.obj as *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
        args,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_6ca2_plain(p0: usize, p1: *mut ValueNode, p2: *mut ValueNode) -> ReduceResult {
    InvokeObject_Lambda_ref_6ca2(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn InvokeObject_Lambda_ref_6ca2(ptr: VoidPtr, args: *mut ValueNode, args_3: *mut ValueNode) -> ReduceResult {
    invoke_Lambda_ref_faae(
        ptr.obj as *const MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
        args,
        args_3,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_plain_VoidPtr_i32_73_a2890(
    p0: usize,
    p1: i32,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_VoidPtr_i32_73_9f02a(rt::same_bytes(p0), p1)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_i32_VoidPtr_i32_73_9f02a(
    ptr: VoidPtr,
    args: i32,
) -> ReduceResult {
    __Cr_invoke_Lambda_ref_i32_Lambda_ref_i32_ref_28_16817(
        ptr.obj as *const MaglevGraphOptimizer_VisitCall_Lambda_1724,
        args,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_bool_ValueNode_ptr_plain(p0: usize, p1: *mut ValueNode) -> bool {
    InvokeObject_Lambda_ref_bool_ValueNode_ptr(rt::same_bytes(p0), p1)
}

pub unsafe fn InvokeObject_Lambda_ref_bool_ValueNode_ptr(ptr: VoidPtr, args: *mut ValueNode) -> bool {
    __Cr_invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_28_1b7c4(
        ptr.obj as *const MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
        args,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ccb93(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d8fd5(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c1139(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_388a8(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a814b(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2d6c4(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0d1ea(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ff6b9(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0251b(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_7c4fd(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b8a23(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_aacc1(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_89ee9(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_1b0bb(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7595e(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5b5dc(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_7c4fd(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_4b36c(ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_1b0bb(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bd7c6(ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d8fd5(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d6b05(ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_aacc1(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b52ad(ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5b5dc(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_314e3(ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_388a8(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b0957(ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2d6c4(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_60d14(ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ff6b9(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_9567a(ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5a8e8(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_16fc4(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_73bd4(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_1e485(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_93ac5(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_8895a(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_16030(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3123b(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_1e485(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_3e0db(
        ptr.obj
            as *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3123b(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bb89d(
        ptr.obj
            as *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_8895a(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_26d49(
        ptr.obj
            as *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_16fc4(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_40d5c(
        ptr.obj
            as *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_eb08f(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3b779(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0460e(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_366ab(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_366ab(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_93bfa(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3b779(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_50605(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0920c(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_28350(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6c16d(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d20b4(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d20b4(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_94396(
        ptr.obj
            as *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_28350(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f58b5(
        ptr.obj
            as *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0866f(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_167e2(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_b32e7(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_85e1c(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_167e2(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_81228(
        ptr.obj
            as *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_85e1c(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f0345(
        ptr.obj
            as *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_01ed1(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_02dbd(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_16c1c(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_88821(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_02dbd(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_7f4b4(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_88821(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f2588(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_1afbe(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_920f2(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5eb58(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_022d0(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_920f2(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_71b02(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_022d0(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_0a346(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f53b7(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ef3e3(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_dabea(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_655c1(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_655c1(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bde8e(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ef3e3(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bab44(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_07998(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d5916(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_370c5(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_cca2f(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d5916(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_79c39(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_cca2f(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b6fd9(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ee165(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c9420(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_2ab90(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_dd7b6(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_dd7b6(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b00a3(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c9420(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_16350(
        ptr.obj as *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_27da9(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ae774(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_0dccf(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5e5c3(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ae774(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_a2423(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5e5c3(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_a947a(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_060dc(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_10d72(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f1d50(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_045bd(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_10d72(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_66cb7(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_045bd(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_9328c(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bd574(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c5108(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a2d50(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_b9ea1(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_b9ea1(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_4cdb8(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c5108(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_fe788(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ee45d(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_be728(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_43d98(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f9ec0(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f9ec0(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_0a2f3(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_be728(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_470b9(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6aa05(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_dd0b7(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_4ebbd(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5623f(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5623f(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_5306d(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_dd0b7(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_20ec2(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ca525(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_4de13(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_62909(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_86695(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_86695(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b9f9f(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_4de13(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_94eef(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_2cd3b(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_e0089(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_bd1c3(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_086dd(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_e0089(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_4bd76(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_086dd(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_2fde0(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_659c7(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_e4b13(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_6fb0a(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5b05a(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_e4b13(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b98c2(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_5b05a(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_5ee94(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_813de(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_eb5b4(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7b480(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a3e24(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_eb5b4(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_eae8b(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a3e24(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_e3475(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_3b63a(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3221b(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_c72af(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a57b3(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a57b3(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_9e29f(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_3221b(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bef54(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a1e00(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c1f2f(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_aead2(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_bbdda(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_c1f2f(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_01ea9(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_bbdda(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_da459(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_e5082(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_6c501(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_51495(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2f6bb(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_6c501(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_3153e(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_2f6bb(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_59b3e(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_546b2(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_b0e39(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_95aca(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d234b(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_b0e39(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_6d2c2(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_d234b(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_f5695(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_f9948(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ba481(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_fc24a(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_cc1b9(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_cc1b9(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_e453f(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_ba481(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_c0127(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_ca1d2(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f6e64(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_12dfe(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_155ce(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_f6e64(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_09ee7(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_155ce(ptr: VoidPtr) -> ReduceResult {
    ReduceResult::new_Node_ptr(__Cr_invoke_Lambda_ref_Lambda_ref_28_38fd3(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907,
    ) as *mut Node)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_5b429(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a4664(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_a4fca(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_62b3d(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_62b3d(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_c4dac(
        ptr.obj as *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_a4664(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_b52c9(
        ptr.obj as *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_ab04a(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_215e2(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_215e2(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_d79e0(
        ptr.obj as *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    )
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_5be26(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_b9a25(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_b9a25(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_6ac79(
        ptr.obj as *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
    )
}

pub unsafe fn InvokeObject_Lambda_ref_void_8f00_plain(p0: usize, p1: u8, p2: u8) {
    InvokeObject_Lambda_ref_void_8f00(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn InvokeObject_Lambda_ref_void_8f00(ptr: VoidPtr, args: Register, args_3: Register) {
    __Cr_invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_28_18f6b(
        ptr.obj as *const RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn InvokeObject_Lambda_ref_void_6806_plain(p0: usize, p1: u8, p2: u8) {
    InvokeObject_Lambda_ref_void_6806(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

pub unsafe fn InvokeObject_Lambda_ref_void_6806(ptr: VoidPtr, args: Register, args_3: Register) {
    __Cr_invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_28_63634(
        ptr.obj as *const RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_4d4d0(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_2c41b(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_2c41b(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_177f1(
        ptr.obj as *const StackMemory_IterateWasmFXRoots_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_0b7ff(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_11f28(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_89aff(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_bb894(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_bb894(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_2654a(
        ptr.obj as *const GetBufferSizeAndAlignmentFor_ValueType_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_11f28(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_c3ba1(
        ptr.obj as *const GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_6c223(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_5c7d2(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_5c7d2(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_ece50(
        ptr.obj as *const TurboshaftGraphBuildingInterface_ContBind_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_b4e35(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_a0c82(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_a0c82(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_64da9(
        ptr.obj as *const TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_f9782(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_97845(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_97845(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_060ed(
        ptr.obj as *const TurboshaftGraphBuildingInterface_Resume_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_ac808(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_c111d(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_c111d(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_16dc1(
        ptr.obj as *const TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_31bc2(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_ea9d2(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_ea9d2(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_b7381(
        ptr.obj as *const TurboshaftGraphBuildingInterface_Switch_Lambda,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_4e4ae(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_9fd08(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_9fd08(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_6bf8d(
        ptr.obj as *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_plain_VoidPtr_usize_i32_73_eaa99(
    p0: usize,
    p1: usize,
    p2: i32,
) {
    functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_999d7(rt::same_bytes(p0), p1, p2)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_void_usize_i32_VoidPtr_usize_i32_73_999d7(
    ptr: VoidPtr,
    args: usize,
    args_3: i32,
) {
    __Cr_invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_28_0fb90(
        ptr.obj as *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
        args,
        args_3,
    );
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_plain_VoidPtr_73_335b8(p0: usize) -> bool {
    functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_5c061(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_bool_VoidPtr_73_5c061(ptr: VoidPtr) -> bool {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_bb338(ptr.obj as *const WasmCodeManager_NewNativeModule_Lambda)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_7d706(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_561b5(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_561b5(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_8fd9f(ptr.obj as *const MaglevGraphBuilder_Lambda_1172)
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_plain_VoidPtr_73_719fc(
    p0: usize,
) -> ReduceResult {
    functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_961e1(rt::same_bytes(p0))
}

pub unsafe fn functional_internal_InvokeObject_Lambda_ref_ReduceResult_VoidPtr_73_961e1(ptr: VoidPtr) -> ReduceResult {
    __Cr_invoke_Lambda_ref_Lambda_ref_28_74c6b(ptr.obj as *const MaglevGraphBuilder_Lambda_1182)
}
