// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/shared_ptr.h

use crate::imports::__get_deleter;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_platform::TaskRunner;
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__filesystem::path::path;
use crate::lib::__functional::function::{
    __Cr_function_7c2b3, __Cr_function_fn_1027a, __Cr_function_fn_3eedd, __Cr_function_fn_96194,
    __Cr_function_fn_ccfbc, __Cr_function_fn_d0930,
};
use crate::lib::__memory::allocation_guard::{
    __Cr___allocation_guard_3a6e_13a6e, __Cr___allocation_guard_ca2b_eca2b, __allocation_guard_007f,
    __allocation_guard_02d3, __allocation_guard_11cd, __allocation_guard_1390, __allocation_guard_1b70,
    __allocation_guard_1e33, __allocation_guard_2592, __allocation_guard_2ebe, __allocation_guard_36f1,
    __allocation_guard_3fd7, __allocation_guard_5102, __allocation_guard_5775, __allocation_guard_5a9d,
    __allocation_guard_5ef5, __allocation_guard_5fde, __allocation_guard_60c0, __allocation_guard_6162,
    __allocation_guard_629d, __allocation_guard_67ea, __allocation_guard_6f6c, __allocation_guard_6f9e,
    __allocation_guard_7103, __allocation_guard_721c, __allocation_guard_7354, __allocation_guard_78d4,
    __allocation_guard_7fe7, __allocation_guard_83c1, __allocation_guard_8683, __allocation_guard_8f5b,
    __allocation_guard_9072, __allocation_guard_9742, __allocation_guard_a0ea, __allocation_guard_a1df,
    __allocation_guard_a792, __allocation_guard_ad58, __allocation_guard_bddf, __allocation_guard_bf4b,
    __allocation_guard_c509, __allocation_guard_c7dc, __allocation_guard_dc65, __allocation_guard_ddb3,
    __allocation_guard_e588, __allocation_guard_f11e, __allocation_guard_f3a7, __allocation_guard_f5bb,
    __allocation_guard_f984,
};
use crate::lib::__memory::allocator::{
    __Cr_allocator_TestInfo_02f6d, __Cr_allocator_TestInfo_03725, __Cr_allocator_TestInfo_03bda,
    __Cr_allocator_TestInfo_08381, __Cr_allocator_TestInfo_16fe0, __Cr_allocator_TestInfo_1baa7,
    __Cr_allocator_TestInfo_2769f, __Cr_allocator_TestInfo_29417, __Cr_allocator_TestInfo_2a370,
    __Cr_allocator_TestInfo_2bc8e, __Cr_allocator_TestInfo_2e4cc, __Cr_allocator_TestInfo_3aea8,
    __Cr_allocator_TestInfo_48c29, __Cr_allocator_TestInfo_4c84b, __Cr_allocator_TestInfo_57a7f,
    __Cr_allocator_TestInfo_5a27d, __Cr_allocator_TestInfo_68337, __Cr_allocator_TestInfo_69acc,
    __Cr_allocator_TestInfo_6ec58, __Cr_allocator_TestInfo_7b14f, __Cr_allocator_TestInfo_8421e,
    __Cr_allocator_TestInfo_852db, __Cr_allocator_TestInfo_a1017, __Cr_allocator_TestInfo_a8881,
    __Cr_allocator_TestInfo_aa4be, __Cr_allocator_TestInfo_c1c24, __Cr_allocator_TestInfo_ca397,
    __Cr_allocator_TestInfo_d9e41, __Cr_allocator_TestInfo_e2b66, __Cr_allocator_TestInfo_e8c84,
    __Cr_allocator_TestInfo_ef386, __Cr_allocator_TestInfo_f2e39, __Cr_allocator_TestInfo_f7635, allocator,
    allocator_OnceImpl_usize, allocator_State,
};
use crate::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_OnceAction_fn_054af, __Cr_allocator_traits_allocator_OnceAction_fn_2695a,
    __Cr_allocator_traits_allocator_OnceAction_fn_51569, __Cr_allocator_traits_allocator_OnceAction_fn_551fb,
    __Cr_allocator_traits_allocator_OnceAction_fn_a5e62, __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c,
    allocator_traits, allocator_traits_39ba,
};
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_153ae,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a1e8,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a8fe,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1e6fe,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_2aedd,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_610e8,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_842e1,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_85b55,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_8716a,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_bd3f6,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_c9b49,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_e5b33,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_ee787,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_fa52d, __Cr_shared_ptr_OnceAction_fn_02670,
    __Cr_shared_ptr_OnceAction_fn_5608c, __Cr_shared_ptr_OnceAction_fn_89df8, __Cr_shared_ptr_OnceAction_fn_a7ddf,
    __Cr_shared_ptr_OnceAction_fn_f22f2, __Cr_shared_ptr_OnceAction_fn_fc157, __Cr_shared_ptr_TestInfo_012c5,
    __Cr_shared_ptr_TestInfo_01db1, __Cr_shared_ptr_TestInfo_03b8b, __Cr_shared_ptr_TestInfo_22a01,
    __Cr_shared_ptr_TestInfo_26190, __Cr_shared_ptr_TestInfo_292c7, __Cr_shared_ptr_TestInfo_32115,
    __Cr_shared_ptr_TestInfo_36875, __Cr_shared_ptr_TestInfo_42626, __Cr_shared_ptr_TestInfo_47978,
    __Cr_shared_ptr_TestInfo_48e9b, __Cr_shared_ptr_TestInfo_4a05c, __Cr_shared_ptr_TestInfo_58c94,
    __Cr_shared_ptr_TestInfo_70141, __Cr_shared_ptr_TestInfo_89a4d, __Cr_shared_ptr_TestInfo_8fbc1,
    __Cr_shared_ptr_TestInfo_906d9, __Cr_shared_ptr_TestInfo_99cfa, __Cr_shared_ptr_TestInfo_9a36f,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc,
    __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5, __Cr_shared_ptr_TestInfo_a4087,
    __Cr_shared_ptr_TestInfo_a4fb9, __Cr_shared_ptr_TestInfo_ac99e, __Cr_shared_ptr_TestInfo_ace03,
    __Cr_shared_ptr_TestInfo_acf37, __Cr_shared_ptr_TestInfo_b1149, __Cr_shared_ptr_TestInfo_b693c,
    __Cr_shared_ptr_TestInfo_d00de, __Cr_shared_ptr_TestInfo_d1edd, __Cr_shared_ptr_TestInfo_dd7a5,
    __Cr_shared_ptr_TestInfo_e090a, __Cr_shared_ptr_TestInfo_e1c50, __Cr_shared_ptr_TestInfo_e733f,
    __Cr_shared_ptr_TestInfo_f29e3, __shared_ptr_emplace, __shared_ptr_emplace_1b76_vtable,
    __shared_ptr_emplace_2e6a_vtable, __shared_ptr_emplace_33cf_vtable, __shared_ptr_emplace_4d27_vtable,
    __shared_ptr_emplace_5a6a_vtable, __shared_ptr_emplace_88de, __shared_ptr_emplace_88de_vtable,
    __shared_ptr_emplace_8bbb_vtable, __shared_ptr_emplace_9193_vtable,
    __shared_ptr_emplace_CompileResolver_b6fb_vtable, __shared_ptr_emplace_DeleteCounter_22f4_vtable,
    __shared_ptr_emplace_DeleteNative_c9db_vtable, __shared_ptr_emplace_EmptyResolver_1b3a_vtable,
    __shared_ptr_emplace_MetricsRecorder_be78_vtable, __shared_ptr_emplace_MockTaskRunner_605d_vtable,
    __shared_ptr_emplace_MockTaskRunner_68a3_vtable, __shared_ptr_emplace_MockTaskRunner_a44e_vtable,
    __shared_ptr_emplace_MockTaskRunner_f6a6_vtable, __shared_ptr_emplace_OnceAction_fn_1cdc,
    __shared_ptr_emplace_OnceAction_fn_1cdc_vtable, __shared_ptr_emplace_OnceAction_fn_1e17,
    __shared_ptr_emplace_OnceAction_fn_1e17_vtable, __shared_ptr_emplace_OnceAction_fn_3e31,
    __shared_ptr_emplace_OnceAction_fn_3e31_vtable, __shared_ptr_emplace_OnceAction_fn_61c0_vtable,
    __shared_ptr_emplace_OnceAction_fn_6654, __shared_ptr_emplace_OnceAction_fn_6654_vtable,
    __shared_ptr_emplace_OnceAction_fn_c866, __shared_ptr_emplace_OnceAction_fn_c866_vtable,
    __shared_ptr_emplace_OnceAction_fn_d780_vtable, __shared_ptr_emplace_OnceAction_fn_e0c9,
    __shared_ptr_emplace_OnceAction_fn_e0c9_vtable, __shared_ptr_emplace_OnceImpl_usize_97bf,
    __shared_ptr_emplace_OnceImpl_usize_97bf_vtable, __shared_ptr_emplace_TestResolver_8383_vtable,
    __shared_ptr_emplace_TestResolver_86cc_vtable, __shared_ptr_emplace_TestResolver_e693_vtable,
    __shared_ptr_emplace_b5db_vtable, __shared_ptr_emplace_e102_vtable, __shared_ptr_emplace_f34a_vtable,
    __shared_ptr_emplace_tuple_bool_bool_299d_vtable, __shared_ptr_pointer_0733, __shared_ptr_pointer_0733_vtable,
    __shared_ptr_pointer_0c07, __shared_ptr_pointer_0c07_vtable, __shared_ptr_pointer_11b2,
    __shared_ptr_pointer_11b2_vtable, __shared_ptr_pointer_11f5, __shared_ptr_pointer_11f5_vtable,
    __shared_ptr_pointer_1351, __shared_ptr_pointer_1351_vtable, __shared_ptr_pointer_15a0,
    __shared_ptr_pointer_15a0_vtable, __shared_ptr_pointer_1716, __shared_ptr_pointer_1716_vtable,
    __shared_ptr_pointer_1927, __shared_ptr_pointer_1927_vtable, __shared_ptr_pointer_1d1f,
    __shared_ptr_pointer_1d1f_vtable, __shared_ptr_pointer_209e, __shared_ptr_pointer_209e_vtable,
    __shared_ptr_pointer_2e81, __shared_ptr_pointer_2e81_vtable, __shared_ptr_pointer_311e,
    __shared_ptr_pointer_311e_vtable, __shared_ptr_pointer_39f7, __shared_ptr_pointer_39f7_vtable,
    __shared_ptr_pointer_46fa, __shared_ptr_pointer_46fa_vtable, __shared_ptr_pointer_5204,
    __shared_ptr_pointer_5204_vtable, __shared_ptr_pointer_52b6, __shared_ptr_pointer_52b6_vtable,
    __shared_ptr_pointer_56bf, __shared_ptr_pointer_56bf_vtable, __shared_ptr_pointer_582a,
    __shared_ptr_pointer_582a_vtable, __shared_ptr_pointer_5d3c, __shared_ptr_pointer_5d3c_vtable,
    __shared_ptr_pointer_5eb3, __shared_ptr_pointer_5eb3_vtable, __shared_ptr_pointer_5f8f,
    __shared_ptr_pointer_5f8f_vtable, __shared_ptr_pointer_621a, __shared_ptr_pointer_621a_vtable,
    __shared_ptr_pointer_62c3, __shared_ptr_pointer_62c3_vtable, __shared_ptr_pointer_6bd7,
    __shared_ptr_pointer_6bd7_vtable, __shared_ptr_pointer_6c58, __shared_ptr_pointer_6c58_vtable,
    __shared_ptr_pointer_71f7, __shared_ptr_pointer_71f7_vtable, __shared_ptr_pointer_75da,
    __shared_ptr_pointer_75da_vtable, __shared_ptr_pointer_7e9c, __shared_ptr_pointer_7e9c_vtable,
    __shared_ptr_pointer_83c7, __shared_ptr_pointer_83c7_vtable, __shared_ptr_pointer_83f6,
    __shared_ptr_pointer_83f6_vtable, __shared_ptr_pointer_848e, __shared_ptr_pointer_848e_vtable,
    __shared_ptr_pointer_85f1, __shared_ptr_pointer_85f1_vtable, __shared_ptr_pointer_9dd7,
    __shared_ptr_pointer_9dd7_vtable, __shared_ptr_pointer_Maybe_u32_ptr_bf42,
    __shared_ptr_pointer_Maybe_u32_ptr_bf42_vtable, __shared_ptr_pointer_Reduction_ptr_d69c,
    __shared_ptr_pointer_Reduction_ptr_d69c_vtable, __shared_ptr_pointer_State_ptr_272e,
    __shared_ptr_pointer_State_ptr_272e_vtable, __shared_ptr_pointer_State_ptr_8c82,
    __shared_ptr_pointer_State_ptr_8c82_vtable, __shared_ptr_pointer_State_ptr_c821,
    __shared_ptr_pointer_State_ptr_c821_vtable, __shared_ptr_pointer_TestInfo_ptr_1177,
    __shared_ptr_pointer_TestInfo_ptr_1177_vtable, __shared_ptr_pointer_TestInfo_ptr_21db,
    __shared_ptr_pointer_TestInfo_ptr_21db_vtable, __shared_ptr_pointer_TestInfo_ptr_2235,
    __shared_ptr_pointer_TestInfo_ptr_2235_vtable, __shared_ptr_pointer_TestInfo_ptr_3cc0,
    __shared_ptr_pointer_TestInfo_ptr_3cc0_vtable, __shared_ptr_pointer_TestInfo_ptr_49c9,
    __shared_ptr_pointer_TestInfo_ptr_49c9_vtable, __shared_ptr_pointer_TestInfo_ptr_4a59,
    __shared_ptr_pointer_TestInfo_ptr_4a59_vtable, __shared_ptr_pointer_TestInfo_ptr_4cf0,
    __shared_ptr_pointer_TestInfo_ptr_4cf0_vtable, __shared_ptr_pointer_TestInfo_ptr_637c,
    __shared_ptr_pointer_TestInfo_ptr_637c_vtable, __shared_ptr_pointer_TestInfo_ptr_650d,
    __shared_ptr_pointer_TestInfo_ptr_650d_vtable, __shared_ptr_pointer_TestInfo_ptr_6bc2,
    __shared_ptr_pointer_TestInfo_ptr_6bc2_vtable, __shared_ptr_pointer_TestInfo_ptr_6daa,
    __shared_ptr_pointer_TestInfo_ptr_6daa_vtable, __shared_ptr_pointer_TestInfo_ptr_7f04,
    __shared_ptr_pointer_TestInfo_ptr_7f04_vtable, __shared_ptr_pointer_TestInfo_ptr_82e9,
    __shared_ptr_pointer_TestInfo_ptr_82e9_vtable, __shared_ptr_pointer_TestInfo_ptr_8405,
    __shared_ptr_pointer_TestInfo_ptr_8405_vtable, __shared_ptr_pointer_TestInfo_ptr_90b2,
    __shared_ptr_pointer_TestInfo_ptr_90b2_vtable, __shared_ptr_pointer_TestInfo_ptr_92c2,
    __shared_ptr_pointer_TestInfo_ptr_92c2_vtable, __shared_ptr_pointer_TestInfo_ptr_9bae,
    __shared_ptr_pointer_TestInfo_ptr_9bae_vtable, __shared_ptr_pointer_TestInfo_ptr_a0ef,
    __shared_ptr_pointer_TestInfo_ptr_a0ef_vtable, __shared_ptr_pointer_TestInfo_ptr_a2ec,
    __shared_ptr_pointer_TestInfo_ptr_a2ec_vtable, __shared_ptr_pointer_TestInfo_ptr_ac00,
    __shared_ptr_pointer_TestInfo_ptr_ac00_vtable, __shared_ptr_pointer_TestInfo_ptr_b0f5,
    __shared_ptr_pointer_TestInfo_ptr_b0f5_vtable, __shared_ptr_pointer_TestInfo_ptr_ba8d,
    __shared_ptr_pointer_TestInfo_ptr_ba8d_vtable, __shared_ptr_pointer_TestInfo_ptr_bd47,
    __shared_ptr_pointer_TestInfo_ptr_bd47_vtable, __shared_ptr_pointer_TestInfo_ptr_c025,
    __shared_ptr_pointer_TestInfo_ptr_c025_vtable, __shared_ptr_pointer_TestInfo_ptr_cae9,
    __shared_ptr_pointer_TestInfo_ptr_cae9_vtable, __shared_ptr_pointer_TestInfo_ptr_d24f,
    __shared_ptr_pointer_TestInfo_ptr_d24f_vtable, __shared_ptr_pointer_TestInfo_ptr_db9a,
    __shared_ptr_pointer_TestInfo_ptr_db9a_vtable, __shared_ptr_pointer_TestInfo_ptr_dccc,
    __shared_ptr_pointer_TestInfo_ptr_dccc_vtable, __shared_ptr_pointer_TestInfo_ptr_e1ca,
    __shared_ptr_pointer_TestInfo_ptr_e1ca_vtable, __shared_ptr_pointer_TestInfo_ptr_eab1,
    __shared_ptr_pointer_TestInfo_ptr_eab1_vtable, __shared_ptr_pointer_TestInfo_ptr_f0fb,
    __shared_ptr_pointer_TestInfo_ptr_f0fb_vtable, __shared_ptr_pointer_TestInfo_ptr_f89a,
    __shared_ptr_pointer_TestInfo_ptr_f89a_vtable, __shared_ptr_pointer_TestInfo_ptr_fcda,
    __shared_ptr_pointer_TestInfo_ptr_fcda_vtable, __shared_ptr_pointer_WasmModule_ptr_0e93,
    __shared_ptr_pointer_WasmModule_ptr_0e93_vtable, __shared_ptr_pointer_a014, __shared_ptr_pointer_a014_vtable,
    __shared_ptr_pointer_a96f, __shared_ptr_pointer_a96f_vtable, __shared_ptr_pointer_aade,
    __shared_ptr_pointer_aade_vtable, __shared_ptr_pointer_ab88, __shared_ptr_pointer_ab88_vtable,
    __shared_ptr_pointer_b49a, __shared_ptr_pointer_b49a_vtable, __shared_ptr_pointer_b5dd,
    __shared_ptr_pointer_b5dd_vtable, __shared_ptr_pointer_b9f4, __shared_ptr_pointer_b9f4_vtable,
    __shared_ptr_pointer_bd4e, __shared_ptr_pointer_bd4e_vtable, __shared_ptr_pointer_cb1e,
    __shared_ptr_pointer_cb1e_vtable, __shared_ptr_pointer_const_RE_ptr_636d,
    __shared_ptr_pointer_const_RE_ptr_636d_vtable, __shared_ptr_pointer_ddd8, __shared_ptr_pointer_ddd8_vtable,
    __shared_ptr_pointer_e410, __shared_ptr_pointer_e410_vtable, __shared_ptr_pointer_e423,
    __shared_ptr_pointer_e423_vtable, __shared_ptr_pointer_e97a, __shared_ptr_pointer_e97a_vtable,
    __shared_ptr_pointer_eb79, __shared_ptr_pointer_eb79_vtable, __shared_ptr_pointer_ef66,
    __shared_ptr_pointer_ef66_vtable, __shared_ptr_pointer_f210, __shared_ptr_pointer_f210_vtable,
    __shared_ptr_pointer_f2a8, __shared_ptr_pointer_f2a8_vtable, __shared_ptr_pointer_f51d,
    __shared_ptr_pointer_f51d_vtable, __shared_ptr_pointer_f97a, __shared_ptr_pointer_f97a_vtable,
    __shared_ptr_pointer_i32_ptr_5ba0, __shared_ptr_pointer_i32_ptr_5ba0_vtable, shared_ptr, shared_ptr_027c,
    shared_ptr_0604, shared_ptr_0604___shared_ptr_default_delete_5967, shared_ptr_07b1,
    shared_ptr_07b1___shared_ptr_default_delete_676d, shared_ptr_0dfe,
    shared_ptr_0dfe___shared_ptr_default_delete_a10e, shared_ptr_0fa3,
    shared_ptr_0fa3___shared_ptr_default_delete_4d07, shared_ptr_1b88,
    shared_ptr_1b88___shared_ptr_default_delete_1ae4, shared_ptr_297a,
    shared_ptr_297a___shared_ptr_default_delete_9fda, shared_ptr_34b6,
    shared_ptr_34b6___shared_ptr_default_delete_1a02, shared_ptr_3c02,
    shared_ptr_3c02___shared_ptr_default_delete_e22c, shared_ptr_49e9,
    shared_ptr_49e9___shared_ptr_default_delete_3b5c, shared_ptr_4d50,
    shared_ptr_4d50___shared_ptr_default_delete_c1ea, shared_ptr_5cdb,
    shared_ptr_5cdb___shared_ptr_default_delete_589e, shared_ptr_5efa,
    shared_ptr_5efa___shared_ptr_default_delete_4919, shared_ptr_6082,
    shared_ptr_6082___shared_ptr_default_delete_b187, shared_ptr_7204,
    shared_ptr_7204___shared_ptr_default_delete_017e, shared_ptr_7843,
    shared_ptr_7843___shared_ptr_default_delete_4481, shared_ptr_9389,
    shared_ptr_9389___shared_ptr_default_delete_5456, shared_ptr_93ed,
    shared_ptr_93ed___shared_ptr_default_delete_09ab, shared_ptr_Maybe_u32,
    shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32, shared_ptr_OnceImpl_usize, shared_ptr_State,
    shared_ptr_State___shared_ptr_default_delete_State_State, shared_ptr___shared_ptr_default_delete, shared_ptr_aacc,
    shared_ptr_aacc___shared_ptr_default_delete_8c1a, shared_ptr_acf5,
    shared_ptr_acf5___shared_ptr_default_delete_1910, shared_ptr_af90,
    shared_ptr_af90___shared_ptr_default_delete_e9f0, shared_ptr_b022,
    shared_ptr_b022___shared_ptr_default_delete_3659, shared_ptr_c147,
    shared_ptr_c147___shared_ptr_default_delete_7fb2, shared_ptr_c78c,
    shared_ptr_c78c___shared_ptr_default_delete_73ab, shared_ptr_ccf1,
    shared_ptr_ccf1___shared_ptr_default_delete_d73a, shared_ptr_d655,
    shared_ptr_d655___shared_ptr_default_delete_0d4d, shared_ptr_d886,
    shared_ptr_d886___shared_ptr_default_delete_f40d, shared_ptr_db56,
    shared_ptr_db56___shared_ptr_default_delete_53e1, shared_ptr_de19,
    shared_ptr_de19___shared_ptr_default_delete_7034, shared_ptr_de95,
    shared_ptr_de95___shared_ptr_default_delete_f507, shared_ptr_e3c4,
    shared_ptr_e3c4___shared_ptr_default_delete_242e, shared_ptr_ef2c,
    shared_ptr_ef2c___shared_ptr_default_delete_c0a8, shared_ptr_f8e3,
    shared_ptr_f8e3___shared_ptr_default_delete_2104, shared_ptr_fa03,
    shared_ptr_fa03___shared_ptr_default_delete_62c4,
};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_24bc_624bc, __Cr_unique_ptr_3b85_73b85,
    __Cr_unique_ptr_57f4_88a6613dd46d57f4, __Cr_unique_ptr_9f94_99f94, __Cr_unique_ptr_MockTaskRunner_a8bc9,
    __Cr_unique_ptr_State_4e6ef, __Cr_unique_ptr_State_bca6a, __Cr_unique_ptr_State_f982e,
    __Cr_unique_ptr_TestInfo_08f2b, __Cr_unique_ptr_TestInfo_1a39f, __Cr_unique_ptr_TestInfo_1f819,
    __Cr_unique_ptr_TestInfo_24e0d, __Cr_unique_ptr_TestInfo_3ec8e, __Cr_unique_ptr_TestInfo_41a3f,
    __Cr_unique_ptr_TestInfo_4372e, __Cr_unique_ptr_TestInfo_57502, __Cr_unique_ptr_TestInfo_577e4,
    __Cr_unique_ptr_TestInfo_65181, __Cr_unique_ptr_TestInfo_6a64e, __Cr_unique_ptr_TestInfo_8419b,
    __Cr_unique_ptr_TestInfo_8fb1f, __Cr_unique_ptr_TestInfo_9208d, __Cr_unique_ptr_TestInfo_929c2,
    __Cr_unique_ptr_TestInfo_a1bea, __Cr_unique_ptr_TestInfo_a2019, __Cr_unique_ptr_TestInfo_a543b,
    __Cr_unique_ptr_TestInfo_a9c8d, __Cr_unique_ptr_TestInfo_ae222, __Cr_unique_ptr_TestInfo_b95c4,
    __Cr_unique_ptr_TestInfo_b9bee, __Cr_unique_ptr_TestInfo_baebe, __Cr_unique_ptr_TestInfo_cd4a8,
    __Cr_unique_ptr_TestInfo_d63e3, __Cr_unique_ptr_TestInfo_d7817, __Cr_unique_ptr_TestInfo_d7fbe,
    __Cr_unique_ptr_TestInfo_da1af, __Cr_unique_ptr_TestInfo_eb06b, __Cr_unique_ptr_TestInfo_f13d2,
    __Cr_unique_ptr_TestInfo_fbf14, __Cr_unique_ptr_TestInfo_fe9e9, __Cr_unique_ptr_TestInfo_ff92d,
    __Cr_unique_ptr_TypedExpectation_fn_585c6, __Cr_unique_ptr_TypedExpectation_fn_65219,
    __Cr_unique_ptr_TypedExpectation_fn_6f48b, __Cr_unique_ptr_TypedExpectation_fn_736fd,
    __Cr_unique_ptr_TypedExpectation_fn_81e51, __Cr_unique_ptr_TypedExpectation_fn_87738,
    __Cr_unique_ptr_TypedExpectation_fn_88059, __Cr_unique_ptr_TypedExpectation_fn_8d3e7,
    __Cr_unique_ptr_TypedExpectation_fn_977bf, __Cr_unique_ptr_TypedExpectation_fn_b38c9,
    __Cr_unique_ptr_TypedExpectation_fn_b61f6, __Cr_unique_ptr_TypedExpectation_fn_c0918,
    __Cr_unique_ptr_TypedExpectation_fn_c9c8d, __Cr_unique_ptr_TypedExpectation_fn_efdd1,
    __Cr_unique_ptr_TypedExpectation_fn_f0b9c, __Cr_unique_ptr_b9cf3, __Cr_unique_ptr_eb17_4eb17,
    __Cr_unique_ptr_ec37_8ec37, __Cr_unique_ptr_ffb4_cffb4, unique_ptr_0642, unique_ptr_1b04, unique_ptr_213c,
    unique_ptr_2f6e, unique_ptr_3f21, unique_ptr_40a8, unique_ptr_495e, unique_ptr_5558, unique_ptr_608a,
    unique_ptr_6f3c, unique_ptr_7438, unique_ptr_7e0e, unique_ptr_7fa3, unique_ptr_8094, unique_ptr_81af,
    unique_ptr_8381, unique_ptr_83d7, unique_ptr_9c50, unique_ptr_DelegatingTracingController, unique_ptr_Maybe_u32,
    unique_ptr_MockCompilationResolver, unique_ptr_ParamGeneratorInterface_bool,
    unique_ptr_ParamGeneratorInterface_i32, unique_ptr_ParamGeneratorInterface_path, unique_ptr_Reduction,
    unique_ptr_WasmModule, unique_ptr_a75f, unique_ptr_b0b7, unique_ptr_d017, unique_ptr_d0aa, unique_ptr_db3b,
    unique_ptr_e2bd, unique_ptr_fba2, unique_ptr_i32,
};
use crate::lib::string::string;
use crate::lib::tuple::{
    tuple_016c, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool,
    tuple_ce01, tuple_d5eb, tuple_i32_TestCaseData,
};
use crate::lib::typeinfo::type_info;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_engine::CompilationResultResolver;
use crate::src::wasm::wasm_module::{AddressType, WasmModule};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::test_::shared::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_TestPlatform_38ed_VTABLE;
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{ParameterType, SlotConstraintTest};
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::{
    MockPlatform, MockPlatform_MockForegroundTaskRunner,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
use crate::test_::unittests::heap::cppgc::gc_invoker_unittest::MockTaskRunner;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::BytecodeGeneratorTest;
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda;
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
};
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    CompilationState, MockPlatform_MockTaskRunner, TestResolver,
};
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
use crate::test_::unittests::wasm::wasm_metrics_unittest::{CompilationStatus, CompileResolver, MetricsRecorder};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::MockCompilationResolver;
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_string_f9bb;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction, OnceAction_IgnoreIncomingArguments, OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ReturnAction_Impl_State, ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    ReturnAction_Maybe_u32_Impl_Maybe_u32_State, ReturnAction_Maybe_u32_OnceImpl_Maybe_u32, ReturnAction_OnceImpl,
    testing_OnceAction_fn_a9deb, testing_OnceAction_fn_b5201,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    ExpectationBase, internal_TypedExpectation_fn_0a38c, internal_TypedExpectation_fn_288ca,
    internal_TypedExpectation_fn_2d598, internal_TypedExpectation_fn_40b6e, internal_TypedExpectation_fn_466db,
    internal_TypedExpectation_fn_4ad7a, internal_TypedExpectation_fn_51e9f, internal_TypedExpectation_fn_93854,
    internal_TypedExpectation_fn_94e9d, internal_TypedExpectation_fn_a107c, internal_TypedExpectation_fn_bd0b6,
    internal_TypedExpectation_fn_d81f1, internal_TypedExpectation_fn_e2b09, internal_TypedExpectation_fn_e88a1,
    internal_TypedExpectation_fn_f1f5f,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGeneratorInterface, ParamGeneratorInterface_SharedFlag, ParameterizedTestSuiteInfo_TestInfo,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::RE;

unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_0(p0: *mut __shared_ptr_pointer_e410) {
    __shared_ptr_pointer_e410::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_1(p0: *mut __shared_ptr_pointer_e410) {
    __shared_ptr_pointer_e410::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_2(p0: *mut __shared_ptr_pointer_e410) {
    __shared_ptr_pointer_e410::__Cr___on_zero_shared_4eb46(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_3(
    p0: *const __shared_ptr_pointer_e410,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_4(p0: *mut __shared_ptr_pointer_e410) {
    __shared_ptr_pointer_e410::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_e410_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_e410_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_e410_vtable {
            destroy: __shared_ptr_pointer_e410_VTABLE_0,
            delete: __shared_ptr_pointer_e410_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_e410_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_e410_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_e410_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_0(p0: *mut __shared_ptr_pointer_const_RE_ptr_636d) {
    __shared_ptr_pointer_const_RE_ptr_636d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_1(p0: *mut __shared_ptr_pointer_const_RE_ptr_636d) {
    __shared_ptr_pointer_const_RE_ptr_636d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_2(p0: *mut __shared_ptr_pointer_const_RE_ptr_636d) {
    __shared_ptr_pointer_const_RE_ptr_636d::__Cr___on_zero_shared_ae16b(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_3(
    p0: *const __shared_ptr_pointer_const_RE_ptr_636d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_4(p0: *mut __shared_ptr_pointer_const_RE_ptr_636d) {
    __shared_ptr_pointer_const_RE_ptr_636d::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_const_RE_ptr_636d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_const_RE_ptr_636d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_const_RE_ptr_636d_vtable {
        destroy: __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_0,
        delete: __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_0(p0: *mut __shared_ptr_pointer_1d1f) {
    __shared_ptr_pointer_1d1f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_1(p0: *mut __shared_ptr_pointer_1d1f) {
    __shared_ptr_pointer_1d1f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_2(p0: *mut __shared_ptr_pointer_1d1f) {
    __shared_ptr_pointer_1d1f::__Cr___on_zero_shared_a48ab(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_3(
    p0: *const __shared_ptr_pointer_1d1f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_4(p0: *mut __shared_ptr_pointer_1d1f) {
    __shared_ptr_pointer_1d1f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_1d1f_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_1d1f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_1d1f_vtable {
            destroy: __shared_ptr_pointer_1d1f_VTABLE_0,
            delete: __shared_ptr_pointer_1d1f_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_1d1f_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_1d1f_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_1d1f_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_0(p0: *mut __shared_ptr_pointer_i32_ptr_5ba0) {
    __shared_ptr_pointer_i32_ptr_5ba0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_1(p0: *mut __shared_ptr_pointer_i32_ptr_5ba0) {
    __shared_ptr_pointer_i32_ptr_5ba0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_2(p0: *mut __shared_ptr_pointer_i32_ptr_5ba0) {
    __shared_ptr_pointer_i32_ptr_5ba0::__Cr___on_zero_shared_a15dd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_3(
    p0: *const __shared_ptr_pointer_i32_ptr_5ba0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_4(p0: *mut __shared_ptr_pointer_i32_ptr_5ba0) {
    __shared_ptr_pointer_i32_ptr_5ba0::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_i32_ptr_5ba0_VTABLE: rt::Const<
    (rt::VTable<__shared_ptr_pointer_i32_ptr_5ba0_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_i32_ptr_5ba0_vtable {
        destroy: __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_0,
        delete: __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_0(p0: *mut __shared_ptr_pointer_15a0) {
    __shared_ptr_pointer_15a0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_1(p0: *mut __shared_ptr_pointer_15a0) {
    __shared_ptr_pointer_15a0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_2(p0: *mut __shared_ptr_pointer_15a0) {
    __shared_ptr_pointer_15a0::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_3(
    p0: *const __shared_ptr_pointer_15a0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_4(p0: *mut __shared_ptr_pointer_15a0) {
    __shared_ptr_pointer_15a0::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_15a0_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_15a0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_15a0_vtable {
            destroy: __shared_ptr_pointer_15a0_VTABLE_0,
            delete: __shared_ptr_pointer_15a0_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_15a0_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_15a0_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_15a0_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_0(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_1(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_2(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_3(
    p0: *const __shared_ptr_pointer_2e81,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_4(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_2e81_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_2e81_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_2e81_vtable {
            destroy: __shared_ptr_pointer_2e81_VTABLE_0,
            delete: __shared_ptr_pointer_2e81_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_2e81_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_2e81_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_2e81_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_0(p0: *mut __shared_ptr_pointer_9dd7) {
    __shared_ptr_pointer_9dd7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_1(p0: *mut __shared_ptr_pointer_9dd7) {
    __shared_ptr_pointer_9dd7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_2(p0: *mut __shared_ptr_pointer_9dd7) {
    __shared_ptr_pointer_9dd7::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_3(
    p0: *const __shared_ptr_pointer_9dd7,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_4(p0: *mut __shared_ptr_pointer_9dd7) {
    __shared_ptr_pointer_9dd7::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_9dd7_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_9dd7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_9dd7_vtable {
            destroy: __shared_ptr_pointer_9dd7_VTABLE_0,
            delete: __shared_ptr_pointer_9dd7_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_9dd7_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_9dd7_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_9dd7_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_0(p0: *mut __shared_ptr_pointer_f210) {
    __shared_ptr_pointer_f210::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_1(p0: *mut __shared_ptr_pointer_f210) {
    __shared_ptr_pointer_f210::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_2(p0: *mut __shared_ptr_pointer_f210) {
    __shared_ptr_pointer_f210::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_3(
    p0: *const __shared_ptr_pointer_f210,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_4(p0: *mut __shared_ptr_pointer_f210) {
    __shared_ptr_pointer_f210::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_f210_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_f210_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_f210_vtable {
            destroy: __shared_ptr_pointer_f210_VTABLE_0,
            delete: __shared_ptr_pointer_f210_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_f210_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_f210_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_f210_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_0(p0: *mut __shared_ptr_pointer_aade) {
    __shared_ptr_pointer_aade::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_1(p0: *mut __shared_ptr_pointer_aade) {
    __shared_ptr_pointer_aade::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_2(p0: *mut __shared_ptr_pointer_aade) {
    __shared_ptr_pointer_aade::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_3(
    p0: *const __shared_ptr_pointer_aade,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_4(p0: *mut __shared_ptr_pointer_aade) {
    __shared_ptr_pointer_aade::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_aade_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_aade_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_aade_vtable {
            destroy: __shared_ptr_pointer_aade_VTABLE_0,
            delete: __shared_ptr_pointer_aade_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_aade_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_aade_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_aade_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_0(p0: *mut __shared_ptr_pointer_f51d) {
    __shared_ptr_pointer_f51d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_1(p0: *mut __shared_ptr_pointer_f51d) {
    __shared_ptr_pointer_f51d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_2(p0: *mut __shared_ptr_pointer_f51d) {
    __shared_ptr_pointer_f51d::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_3(
    p0: *const __shared_ptr_pointer_f51d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_4(p0: *mut __shared_ptr_pointer_f51d) {
    __shared_ptr_pointer_f51d::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_f51d_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_f51d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_f51d_vtable {
            destroy: __shared_ptr_pointer_f51d_VTABLE_0,
            delete: __shared_ptr_pointer_f51d_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_f51d_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_f51d_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_f51d_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_0(p0: *mut __shared_ptr_pointer_5f8f) {
    __shared_ptr_pointer_5f8f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_1(p0: *mut __shared_ptr_pointer_5f8f) {
    __shared_ptr_pointer_5f8f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_2(p0: *mut __shared_ptr_pointer_5f8f) {
    __shared_ptr_pointer_5f8f::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_3(
    p0: *const __shared_ptr_pointer_5f8f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_4(p0: *mut __shared_ptr_pointer_5f8f) {
    __shared_ptr_pointer_5f8f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_5f8f_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_5f8f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_5f8f_vtable {
            destroy: __shared_ptr_pointer_5f8f_VTABLE_0,
            delete: __shared_ptr_pointer_5f8f_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_5f8f_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_5f8f_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_5f8f_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_0(p0: *mut __shared_ptr_pointer_6c58) {
    __shared_ptr_pointer_6c58::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_1(p0: *mut __shared_ptr_pointer_6c58) {
    __shared_ptr_pointer_6c58::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_2(p0: *mut __shared_ptr_pointer_6c58) {
    __shared_ptr_pointer_6c58::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_3(
    p0: *const __shared_ptr_pointer_6c58,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_4(p0: *mut __shared_ptr_pointer_6c58) {
    __shared_ptr_pointer_6c58::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_6c58_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_6c58_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_6c58_vtable {
            destroy: __shared_ptr_pointer_6c58_VTABLE_0,
            delete: __shared_ptr_pointer_6c58_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_6c58_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_6c58_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_6c58_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_0(p0: *mut __shared_ptr_pointer_cb1e) {
    __shared_ptr_pointer_cb1e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_1(p0: *mut __shared_ptr_pointer_cb1e) {
    __shared_ptr_pointer_cb1e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_2(p0: *mut __shared_ptr_pointer_cb1e) {
    __shared_ptr_pointer_cb1e::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_3(
    p0: *const __shared_ptr_pointer_cb1e,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_4(p0: *mut __shared_ptr_pointer_cb1e) {
    __shared_ptr_pointer_cb1e::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_cb1e_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_cb1e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_cb1e_vtable {
            destroy: __shared_ptr_pointer_cb1e_VTABLE_0,
            delete: __shared_ptr_pointer_cb1e_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_cb1e_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_cb1e_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_cb1e_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_0(p0: *mut __shared_ptr_pointer_62c3) {
    __shared_ptr_pointer_62c3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_1(p0: *mut __shared_ptr_pointer_62c3) {
    __shared_ptr_pointer_62c3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_2(p0: *mut __shared_ptr_pointer_62c3) {
    __shared_ptr_pointer_62c3::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_3(
    p0: *const __shared_ptr_pointer_62c3,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_4(p0: *mut __shared_ptr_pointer_62c3) {
    __shared_ptr_pointer_62c3::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_62c3_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_62c3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_62c3_vtable {
            destroy: __shared_ptr_pointer_62c3_VTABLE_0,
            delete: __shared_ptr_pointer_62c3_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_62c3_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_62c3_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_62c3_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_0(p0: *mut __shared_ptr_pointer_56bf) {
    __shared_ptr_pointer_56bf::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_1(p0: *mut __shared_ptr_pointer_56bf) {
    __shared_ptr_pointer_56bf::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_2(p0: *mut __shared_ptr_pointer_56bf) {
    __shared_ptr_pointer_56bf::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_3(
    p0: *const __shared_ptr_pointer_56bf,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_4(p0: *mut __shared_ptr_pointer_56bf) {
    __shared_ptr_pointer_56bf::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_56bf_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_56bf_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_56bf_vtable {
            destroy: __shared_ptr_pointer_56bf_VTABLE_0,
            delete: __shared_ptr_pointer_56bf_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_56bf_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_56bf_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_56bf_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_0(p0: *mut __shared_ptr_pointer_bd4e) {
    __shared_ptr_pointer_bd4e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_1(p0: *mut __shared_ptr_pointer_bd4e) {
    __shared_ptr_pointer_bd4e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_2(p0: *mut __shared_ptr_pointer_bd4e) {
    __shared_ptr_pointer_bd4e::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_3(
    p0: *const __shared_ptr_pointer_bd4e,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_4(p0: *mut __shared_ptr_pointer_bd4e) {
    __shared_ptr_pointer_bd4e::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_bd4e_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_bd4e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_bd4e_vtable {
            destroy: __shared_ptr_pointer_bd4e_VTABLE_0,
            delete: __shared_ptr_pointer_bd4e_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_bd4e_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_bd4e_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_bd4e_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_0(p0: *mut __shared_ptr_pointer_582a) {
    __shared_ptr_pointer_582a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_1(p0: *mut __shared_ptr_pointer_582a) {
    __shared_ptr_pointer_582a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_2(p0: *mut __shared_ptr_pointer_582a) {
    __shared_ptr_pointer_582a::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_3(
    p0: *const __shared_ptr_pointer_582a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_4(p0: *mut __shared_ptr_pointer_582a) {
    __shared_ptr_pointer_582a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_582a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_582a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_582a_vtable {
            destroy: __shared_ptr_pointer_582a_VTABLE_0,
            delete: __shared_ptr_pointer_582a_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_582a_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_582a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_582a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_0(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_1(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_2(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_3(
    p0: *const __shared_ptr_pointer_b5dd,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_4(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_b5dd_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_b5dd_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_b5dd_vtable {
            destroy: __shared_ptr_pointer_b5dd_VTABLE_0,
            delete: __shared_ptr_pointer_b5dd_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_b5dd_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_b5dd_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_b5dd_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_0(p0: *mut __shared_ptr_pointer_11f5) {
    __shared_ptr_pointer_11f5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_1(p0: *mut __shared_ptr_pointer_11f5) {
    __shared_ptr_pointer_11f5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_2(p0: *mut __shared_ptr_pointer_11f5) {
    __shared_ptr_pointer_11f5::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_3(
    p0: *const __shared_ptr_pointer_11f5,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_4(p0: *mut __shared_ptr_pointer_11f5) {
    __shared_ptr_pointer_11f5::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_11f5_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_11f5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_11f5_vtable {
            destroy: __shared_ptr_pointer_11f5_VTABLE_0,
            delete: __shared_ptr_pointer_11f5_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_11f5_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_11f5_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_11f5_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_0(p0: *mut __shared_ptr_pointer_75da) {
    __shared_ptr_pointer_75da::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_1(p0: *mut __shared_ptr_pointer_75da) {
    __shared_ptr_pointer_75da::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_2(p0: *mut __shared_ptr_pointer_75da) {
    __shared_ptr_pointer_75da::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_3(
    p0: *const __shared_ptr_pointer_75da,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_4(p0: *mut __shared_ptr_pointer_75da) {
    __shared_ptr_pointer_75da::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_75da_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_75da_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_75da_vtable {
            destroy: __shared_ptr_pointer_75da_VTABLE_0,
            delete: __shared_ptr_pointer_75da_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_75da_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_75da_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_75da_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_0(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_1(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_2(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_3(
    p0: *const __shared_ptr_pointer_2e81,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_4(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_b0ba_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_2e81_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_2e81_vtable {
            destroy: __shared_ptr_pointer_b0ba_VTABLE_0,
            delete: __shared_ptr_pointer_b0ba_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_b0ba_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_b0ba_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_b0ba_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_0(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_1(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_2(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_3(
    p0: *const __shared_ptr_pointer_2e81,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_4(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_fbee_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_2e81_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_2e81_vtable {
            destroy: __shared_ptr_pointer_fbee_VTABLE_0,
            delete: __shared_ptr_pointer_fbee_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_fbee_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_fbee_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_fbee_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_0(p0: *mut __shared_ptr_pointer_1716) {
    __shared_ptr_pointer_1716::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_1(p0: *mut __shared_ptr_pointer_1716) {
    __shared_ptr_pointer_1716::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_2(p0: *mut __shared_ptr_pointer_1716) {
    __shared_ptr_pointer_1716::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_3(
    p0: *const __shared_ptr_pointer_1716,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_4(p0: *mut __shared_ptr_pointer_1716) {
    __shared_ptr_pointer_1716::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_1716_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_1716_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_1716_vtable {
            destroy: __shared_ptr_pointer_1716_VTABLE_0,
            delete: __shared_ptr_pointer_1716_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_1716_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_1716_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_1716_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_0(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_1(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_2(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_3(
    p0: *const __shared_ptr_pointer_b5dd,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_4(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_4200_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_b5dd_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_b5dd_vtable {
            destroy: __shared_ptr_pointer_4200_VTABLE_0,
            delete: __shared_ptr_pointer_4200_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_4200_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_4200_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_4200_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_0(p0: *mut __shared_ptr_pointer_ab88) {
    __shared_ptr_pointer_ab88::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_1(p0: *mut __shared_ptr_pointer_ab88) {
    __shared_ptr_pointer_ab88::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_2(p0: *mut __shared_ptr_pointer_ab88) {
    __shared_ptr_pointer_ab88::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_3(
    p0: *const __shared_ptr_pointer_ab88,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_4(p0: *mut __shared_ptr_pointer_ab88) {
    __shared_ptr_pointer_ab88::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_ab88_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_ab88_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_ab88_vtable {
            destroy: __shared_ptr_pointer_ab88_VTABLE_0,
            delete: __shared_ptr_pointer_ab88_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_ab88_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_ab88_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_ab88_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_0(p0: *mut __shared_ptr_pointer_46fa) {
    __shared_ptr_pointer_46fa::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_1(p0: *mut __shared_ptr_pointer_46fa) {
    __shared_ptr_pointer_46fa::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_2(p0: *mut __shared_ptr_pointer_46fa) {
    __shared_ptr_pointer_46fa::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_3(
    p0: *const __shared_ptr_pointer_46fa,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_4(p0: *mut __shared_ptr_pointer_46fa) {
    __shared_ptr_pointer_46fa::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_46fa_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_46fa_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_46fa_vtable {
            destroy: __shared_ptr_pointer_46fa_VTABLE_0,
            delete: __shared_ptr_pointer_46fa_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_46fa_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_46fa_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_46fa_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_0(p0: *mut __shared_ptr_pointer_f97a) {
    __shared_ptr_pointer_f97a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_1(p0: *mut __shared_ptr_pointer_f97a) {
    __shared_ptr_pointer_f97a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_2(p0: *mut __shared_ptr_pointer_f97a) {
    __shared_ptr_pointer_f97a::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_3(
    p0: *const __shared_ptr_pointer_f97a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_4(p0: *mut __shared_ptr_pointer_f97a) {
    __shared_ptr_pointer_f97a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_f97a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_f97a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_f97a_vtable {
            destroy: __shared_ptr_pointer_f97a_VTABLE_0,
            delete: __shared_ptr_pointer_f97a_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_f97a_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_f97a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_f97a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_0(p0: *mut __shared_ptr_pointer_85f1) {
    __shared_ptr_pointer_85f1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_1(p0: *mut __shared_ptr_pointer_85f1) {
    __shared_ptr_pointer_85f1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_2(p0: *mut __shared_ptr_pointer_85f1) {
    __shared_ptr_pointer_85f1::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_3(
    p0: *const __shared_ptr_pointer_85f1,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_4(p0: *mut __shared_ptr_pointer_85f1) {
    __shared_ptr_pointer_85f1::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_85f1_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_85f1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_85f1_vtable {
            destroy: __shared_ptr_pointer_85f1_VTABLE_0,
            delete: __shared_ptr_pointer_85f1_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_85f1_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_85f1_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_85f1_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_0(p0: *mut __shared_ptr_pointer_0733) {
    __shared_ptr_pointer_0733::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_1(p0: *mut __shared_ptr_pointer_0733) {
    __shared_ptr_pointer_0733::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_2(p0: *mut __shared_ptr_pointer_0733) {
    __shared_ptr_pointer_0733::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_3(
    p0: *const __shared_ptr_pointer_0733,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_4(p0: *mut __shared_ptr_pointer_0733) {
    __shared_ptr_pointer_0733::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_0733_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_0733_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_0733_vtable {
            destroy: __shared_ptr_pointer_0733_VTABLE_0,
            delete: __shared_ptr_pointer_0733_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_0733_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_0733_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_0733_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_0(p0: *mut __shared_ptr_pointer_1351) {
    __shared_ptr_pointer_1351::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_1(p0: *mut __shared_ptr_pointer_1351) {
    __shared_ptr_pointer_1351::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_2(p0: *mut __shared_ptr_pointer_1351) {
    __shared_ptr_pointer_1351::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_3(
    p0: *const __shared_ptr_pointer_1351,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_4(p0: *mut __shared_ptr_pointer_1351) {
    __shared_ptr_pointer_1351::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_1351_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_1351_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_1351_vtable {
            destroy: __shared_ptr_pointer_1351_VTABLE_0,
            delete: __shared_ptr_pointer_1351_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_1351_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_1351_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_1351_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_0(p0: *mut __shared_ptr_pointer_39f7) {
    __shared_ptr_pointer_39f7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_1(p0: *mut __shared_ptr_pointer_39f7) {
    __shared_ptr_pointer_39f7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_2(p0: *mut __shared_ptr_pointer_39f7) {
    __shared_ptr_pointer_39f7::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_3(
    p0: *const __shared_ptr_pointer_39f7,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_4(p0: *mut __shared_ptr_pointer_39f7) {
    __shared_ptr_pointer_39f7::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_39f7_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_39f7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_39f7_vtable {
            destroy: __shared_ptr_pointer_39f7_VTABLE_0,
            delete: __shared_ptr_pointer_39f7_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_39f7_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_39f7_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_39f7_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_0(p0: *mut __shared_ptr_pointer_5d3c) {
    __shared_ptr_pointer_5d3c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_1(p0: *mut __shared_ptr_pointer_5d3c) {
    __shared_ptr_pointer_5d3c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_2(p0: *mut __shared_ptr_pointer_5d3c) {
    __shared_ptr_pointer_5d3c::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_3(
    p0: *const __shared_ptr_pointer_5d3c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_4(p0: *mut __shared_ptr_pointer_5d3c) {
    __shared_ptr_pointer_5d3c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_5d3c_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_5d3c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_5d3c_vtable {
            destroy: __shared_ptr_pointer_5d3c_VTABLE_0,
            delete: __shared_ptr_pointer_5d3c_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_5d3c_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_5d3c_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_5d3c_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_0(p0: *mut __shared_ptr_pointer_eb79) {
    __shared_ptr_pointer_eb79::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_1(p0: *mut __shared_ptr_pointer_eb79) {
    __shared_ptr_pointer_eb79::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_2(p0: *mut __shared_ptr_pointer_eb79) {
    __shared_ptr_pointer_eb79::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_3(
    p0: *const __shared_ptr_pointer_eb79,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_4(p0: *mut __shared_ptr_pointer_eb79) {
    __shared_ptr_pointer_eb79::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_eb79_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_eb79_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_eb79_vtable {
            destroy: __shared_ptr_pointer_eb79_VTABLE_0,
            delete: __shared_ptr_pointer_eb79_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_eb79_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_eb79_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_eb79_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_0(p0: *mut __shared_ptr_pointer_a014) {
    __shared_ptr_pointer_a014::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_1(p0: *mut __shared_ptr_pointer_a014) {
    __shared_ptr_pointer_a014::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_2(p0: *mut __shared_ptr_pointer_a014) {
    __shared_ptr_pointer_a014::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_3(
    p0: *const __shared_ptr_pointer_a014,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_4(p0: *mut __shared_ptr_pointer_a014) {
    __shared_ptr_pointer_a014::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_a014_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_a014_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_a014_vtable {
            destroy: __shared_ptr_pointer_a014_VTABLE_0,
            delete: __shared_ptr_pointer_a014_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_a014_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_a014_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_a014_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_0(p0: *mut __shared_ptr_pointer_83f6) {
    __shared_ptr_pointer_83f6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_1(p0: *mut __shared_ptr_pointer_83f6) {
    __shared_ptr_pointer_83f6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_2(p0: *mut __shared_ptr_pointer_83f6) {
    __shared_ptr_pointer_83f6::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_3(
    p0: *const __shared_ptr_pointer_83f6,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_4(p0: *mut __shared_ptr_pointer_83f6) {
    __shared_ptr_pointer_83f6::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_83f6_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_83f6_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_83f6_vtable {
            destroy: __shared_ptr_pointer_83f6_VTABLE_0,
            delete: __shared_ptr_pointer_83f6_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_83f6_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_83f6_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_83f6_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_0(p0: *mut __shared_ptr_pointer_b49a) {
    __shared_ptr_pointer_b49a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_1(p0: *mut __shared_ptr_pointer_b49a) {
    __shared_ptr_pointer_b49a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_2(p0: *mut __shared_ptr_pointer_b49a) {
    __shared_ptr_pointer_b49a::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_3(
    p0: *const __shared_ptr_pointer_b49a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_4(p0: *mut __shared_ptr_pointer_b49a) {
    __shared_ptr_pointer_b49a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_b49a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_b49a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_b49a_vtable {
            destroy: __shared_ptr_pointer_b49a_VTABLE_0,
            delete: __shared_ptr_pointer_b49a_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_b49a_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_b49a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_b49a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_0(p0: *mut __shared_ptr_pointer_6bd7) {
    __shared_ptr_pointer_6bd7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_1(p0: *mut __shared_ptr_pointer_6bd7) {
    __shared_ptr_pointer_6bd7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_2(p0: *mut __shared_ptr_pointer_6bd7) {
    __shared_ptr_pointer_6bd7::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_3(
    p0: *const __shared_ptr_pointer_6bd7,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_4(p0: *mut __shared_ptr_pointer_6bd7) {
    __shared_ptr_pointer_6bd7::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_6bd7_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_6bd7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_6bd7_vtable {
            destroy: __shared_ptr_pointer_6bd7_VTABLE_0,
            delete: __shared_ptr_pointer_6bd7_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_6bd7_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_6bd7_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_6bd7_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_0(p0: *mut __shared_ptr_pointer_0c07) {
    __shared_ptr_pointer_0c07::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_1(p0: *mut __shared_ptr_pointer_0c07) {
    __shared_ptr_pointer_0c07::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_2(p0: *mut __shared_ptr_pointer_0c07) {
    __shared_ptr_pointer_0c07::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_3(
    p0: *const __shared_ptr_pointer_0c07,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_4(p0: *mut __shared_ptr_pointer_0c07) {
    __shared_ptr_pointer_0c07::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_0c07_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_0c07_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_0c07_vtable {
            destroy: __shared_ptr_pointer_0c07_VTABLE_0,
            delete: __shared_ptr_pointer_0c07_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_0c07_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_0c07_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_0c07_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_0(p0: *mut __shared_ptr_pointer_311e) {
    __shared_ptr_pointer_311e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_1(p0: *mut __shared_ptr_pointer_311e) {
    __shared_ptr_pointer_311e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_2(p0: *mut __shared_ptr_pointer_311e) {
    __shared_ptr_pointer_311e::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_3(
    p0: *const __shared_ptr_pointer_311e,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_4(p0: *mut __shared_ptr_pointer_311e) {
    __shared_ptr_pointer_311e::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_311e_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_311e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_311e_vtable {
            destroy: __shared_ptr_pointer_311e_VTABLE_0,
            delete: __shared_ptr_pointer_311e_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_311e_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_311e_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_311e_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_0(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_1(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_2(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_3(
    p0: *const __shared_ptr_pointer_b5dd,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_4(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_5973_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_b5dd_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_b5dd_vtable {
            destroy: __shared_ptr_pointer_5973_VTABLE_0,
            delete: __shared_ptr_pointer_5973_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_5973_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_5973_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_5973_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_0(p0: *mut __shared_ptr_pointer_7e9c) {
    __shared_ptr_pointer_7e9c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_1(p0: *mut __shared_ptr_pointer_7e9c) {
    __shared_ptr_pointer_7e9c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_2(p0: *mut __shared_ptr_pointer_7e9c) {
    __shared_ptr_pointer_7e9c::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_3(
    p0: *const __shared_ptr_pointer_7e9c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_4(p0: *mut __shared_ptr_pointer_7e9c) {
    __shared_ptr_pointer_7e9c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_7e9c_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_7e9c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_7e9c_vtable {
            destroy: __shared_ptr_pointer_7e9c_VTABLE_0,
            delete: __shared_ptr_pointer_7e9c_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_7e9c_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_7e9c_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_7e9c_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_0(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_1(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_2(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_3(
    p0: *const __shared_ptr_pointer_2e81,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_4(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_d9f0_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_2e81_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_2e81_vtable {
            destroy: __shared_ptr_pointer_d9f0_VTABLE_0,
            delete: __shared_ptr_pointer_d9f0_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_d9f0_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_d9f0_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_d9f0_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_0(p0: *mut __shared_ptr_pointer_a96f) {
    __shared_ptr_pointer_a96f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_1(p0: *mut __shared_ptr_pointer_a96f) {
    __shared_ptr_pointer_a96f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_2(p0: *mut __shared_ptr_pointer_a96f) {
    __shared_ptr_pointer_a96f::__Cr___on_zero_shared_d1379(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_3(
    p0: *const __shared_ptr_pointer_a96f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_4(p0: *mut __shared_ptr_pointer_a96f) {
    __shared_ptr_pointer_a96f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_a96f_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_a96f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_a96f_vtable {
            destroy: __shared_ptr_pointer_a96f_VTABLE_0,
            delete: __shared_ptr_pointer_a96f_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_a96f_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_a96f_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_a96f_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_49c9) {
    __shared_ptr_pointer_TestInfo_ptr_49c9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_49c9) {
    __shared_ptr_pointer_TestInfo_ptr_49c9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_49c9) {
    __shared_ptr_pointer_TestInfo_ptr_49c9::__Cr___on_zero_shared_231b9::<i32>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_49c9,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_49c9) {
    __shared_ptr_pointer_TestInfo_ptr_49c9::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_49c9_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_49c9_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_92c2) {
    __shared_ptr_pointer_TestInfo_ptr_92c2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_92c2) {
    __shared_ptr_pointer_TestInfo_ptr_92c2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_92c2) {
    __shared_ptr_pointer_TestInfo_ptr_92c2::__Cr___on_zero_shared_231b9::<Runtime_FunctionId>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_92c2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_92c2) {
    __shared_ptr_pointer_TestInfo_ptr_92c2::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_92c2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_92c2_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_90b2) {
    __shared_ptr_pointer_TestInfo_ptr_90b2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_90b2) {
    __shared_ptr_pointer_TestInfo_ptr_90b2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_90b2) {
    __shared_ptr_pointer_TestInfo_ptr_90b2::__Cr___on_zero_shared_231b9::<FlagAndName>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_90b2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_90b2) {
    __shared_ptr_pointer_TestInfo_ptr_90b2::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_90b2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_90b2_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_82e9) {
    __shared_ptr_pointer_TestInfo_ptr_82e9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_82e9) {
    __shared_ptr_pointer_TestInfo_ptr_82e9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_82e9) {
    __shared_ptr_pointer_TestInfo_ptr_82e9::__Cr___on_zero_shared_231b9::<u16>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_82e9,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_82e9) {
    __shared_ptr_pointer_TestInfo_ptr_82e9::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_82e9_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_82e9_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec) {
    __shared_ptr_pointer_TestInfo_ptr_a2ec::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec) {
    __shared_ptr_pointer_TestInfo_ptr_a2ec::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec) {
    __shared_ptr_pointer_TestInfo_ptr_a2ec::__Cr___on_zero_shared_231b9::<usize>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_a2ec,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec) {
    __shared_ptr_pointer_TestInfo_ptr_a2ec::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_a2ec_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_a2ec_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ac00) {
    __shared_ptr_pointer_TestInfo_ptr_ac00::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ac00) {
    __shared_ptr_pointer_TestInfo_ptr_ac00::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ac00) {
    __shared_ptr_pointer_TestInfo_ptr_ac00::__Cr___on_zero_shared_231b9::<SharedOperator>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_ac00,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ac00) {
    __shared_ptr_pointer_TestInfo_ptr_ac00::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_ac00_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_ac00_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d) {
    __shared_ptr_pointer_TestInfo_ptr_ba8d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d) {
    __shared_ptr_pointer_TestInfo_ptr_ba8d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d) {
    __shared_ptr_pointer_TestInfo_ptr_ba8d::__Cr___on_zero_shared_231b9::<
        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    >(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_ba8d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d) {
    __shared_ptr_pointer_TestInfo_ptr_ba8d::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_ba8d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_ba8d_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_cae9) {
    __shared_ptr_pointer_TestInfo_ptr_cae9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_cae9) {
    __shared_ptr_pointer_TestInfo_ptr_cae9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_cae9) {
    __shared_ptr_pointer_TestInfo_ptr_cae9::__Cr___on_zero_shared_231b9::<tuple_ce01>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_cae9,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_cae9) {
    __shared_ptr_pointer_TestInfo_ptr_cae9::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_cae9_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_cae9_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_eab1) {
    __shared_ptr_pointer_TestInfo_ptr_eab1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_eab1) {
    __shared_ptr_pointer_TestInfo_ptr_eab1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_eab1) {
    __shared_ptr_pointer_TestInfo_ptr_eab1::__Cr___on_zero_shared_231b9::<tuple_d5eb>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_eab1,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_eab1) {
    __shared_ptr_pointer_TestInfo_ptr_eab1::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_eab1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_eab1_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_637c) {
    __shared_ptr_pointer_TestInfo_ptr_637c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_637c) {
    __shared_ptr_pointer_TestInfo_ptr_637c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_637c) {
    __shared_ptr_pointer_TestInfo_ptr_637c::__Cr___on_zero_shared_231b9::<ElementAccess>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_637c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_637c) {
    __shared_ptr_pointer_TestInfo_ptr_637c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_637c_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_637c_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_9bae) {
    __shared_ptr_pointer_TestInfo_ptr_9bae::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_9bae) {
    __shared_ptr_pointer_TestInfo_ptr_9bae::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_9bae) {
    __shared_ptr_pointer_TestInfo_ptr_9bae::__Cr___on_zero_shared_231b9::<PureOperator>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_9bae,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_9bae) {
    __shared_ptr_pointer_TestInfo_ptr_9bae::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_9bae_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_9bae_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f89a) {
    __shared_ptr_pointer_TestInfo_ptr_f89a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f89a) {
    __shared_ptr_pointer_TestInfo_ptr_f89a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f89a) {
    __shared_ptr_pointer_TestInfo_ptr_f89a::__Cr___on_zero_shared_231b9::<BoundedLoop>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_f89a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f89a) {
    __shared_ptr_pointer_TestInfo_ptr_f89a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_f89a_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_f89a_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_21db) {
    __shared_ptr_pointer_TestInfo_ptr_21db::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_21db) {
    __shared_ptr_pointer_TestInfo_ptr_21db::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_21db) {
    __shared_ptr_pointer_TestInfo_ptr_21db::__Cr___on_zero_shared_231b9::<BoundedPartialLoop>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_21db,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_21db) {
    __shared_ptr_pointer_TestInfo_ptr_21db::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_21db_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_21db_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_dccc) {
    __shared_ptr_pointer_TestInfo_ptr_dccc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_dccc) {
    __shared_ptr_pointer_TestInfo_ptr_dccc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_dccc) {
    __shared_ptr_pointer_TestInfo_ptr_dccc::__Cr___on_zero_shared_231b9::<u16>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_dccc,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_dccc) {
    __shared_ptr_pointer_TestInfo_ptr_dccc::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_dccc_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_dccc_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb) {
    __shared_ptr_pointer_TestInfo_ptr_f0fb::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb) {
    __shared_ptr_pointer_TestInfo_ptr_f0fb::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb) {
    __shared_ptr_pointer_TestInfo_ptr_f0fb::__Cr___on_zero_shared_231b9::<BinaryOperation>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_f0fb,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb) {
    __shared_ptr_pointer_TestInfo_ptr_f0fb::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_f0fb_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_f0fb_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef) {
    __shared_ptr_pointer_TestInfo_ptr_a0ef::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef) {
    __shared_ptr_pointer_TestInfo_ptr_a0ef::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef) {
    __shared_ptr_pointer_TestInfo_ptr_a0ef::__Cr___on_zero_shared_231b9::<usize>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_a0ef,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef) {
    __shared_ptr_pointer_TestInfo_ptr_a0ef::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_a0ef_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_a0ef_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6daa) {
    __shared_ptr_pointer_TestInfo_ptr_6daa::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6daa) {
    __shared_ptr_pointer_TestInfo_ptr_6daa::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6daa) {
    __shared_ptr_pointer_TestInfo_ptr_6daa::__Cr___on_zero_shared_231b9::<MachInst2>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_6daa,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6daa) {
    __shared_ptr_pointer_TestInfo_ptr_6daa::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_6daa_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_6daa_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_bd47) {
    __shared_ptr_pointer_TestInfo_ptr_bd47::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_bd47) {
    __shared_ptr_pointer_TestInfo_ptr_bd47::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_bd47) {
    __shared_ptr_pointer_TestInfo_ptr_bd47::__Cr___on_zero_shared_231b9::<MemoryAccess>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_bd47,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_bd47) {
    __shared_ptr_pointer_TestInfo_ptr_bd47::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_bd47_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_bd47_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_8405) {
    __shared_ptr_pointer_TestInfo_ptr_8405::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_8405) {
    __shared_ptr_pointer_TestInfo_ptr_8405::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_8405) {
    __shared_ptr_pointer_TestInfo_ptr_8405::__Cr___on_zero_shared_231b9::<usize>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_8405,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_8405) {
    __shared_ptr_pointer_TestInfo_ptr_8405::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_8405_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_8405_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4a59) {
    __shared_ptr_pointer_TestInfo_ptr_4a59::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4a59) {
    __shared_ptr_pointer_TestInfo_ptr_4a59::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4a59) {
    __shared_ptr_pointer_TestInfo_ptr_4a59::__Cr___on_zero_shared_231b9::<ArchShuffle>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_4a59,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4a59) {
    __shared_ptr_pointer_TestInfo_ptr_4a59::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_4a59_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_4a59_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0) {
    __shared_ptr_pointer_TestInfo_ptr_4cf0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0) {
    __shared_ptr_pointer_TestInfo_ptr_4cf0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0) {
    __shared_ptr_pointer_TestInfo_ptr_4cf0::__Cr___on_zero_shared_231b9::<OverflowBinopOp>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_4cf0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0) {
    __shared_ptr_pointer_TestInfo_ptr_4cf0::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_4cf0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_4cf0_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_1177) {
    __shared_ptr_pointer_TestInfo_ptr_1177::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_1177) {
    __shared_ptr_pointer_TestInfo_ptr_1177::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_1177) {
    __shared_ptr_pointer_TestInfo_ptr_1177::__Cr___on_zero_shared_231b9::<ShuffleWithZeroInput>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_1177,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_1177) {
    __shared_ptr_pointer_TestInfo_ptr_1177::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_1177_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_1177_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5) {
    __shared_ptr_pointer_TestInfo_ptr_b0f5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5) {
    __shared_ptr_pointer_TestInfo_ptr_b0f5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5) {
    __shared_ptr_pointer_TestInfo_ptr_b0f5::__Cr___on_zero_shared_231b9::<SwizzleConstants>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_b0f5,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5) {
    __shared_ptr_pointer_TestInfo_ptr_b0f5::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_b0f5_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_b0f5_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_db9a) {
    __shared_ptr_pointer_TestInfo_ptr_db9a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_db9a) {
    __shared_ptr_pointer_TestInfo_ptr_db9a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_db9a) {
    __shared_ptr_pointer_TestInfo_ptr_db9a::__Cr___on_zero_shared_231b9::<*mut path>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_db9a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_db9a) {
    __shared_ptr_pointer_TestInfo_ptr_db9a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_db9a_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_db9a_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_650d) {
    __shared_ptr_pointer_TestInfo_ptr_650d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_650d) {
    __shared_ptr_pointer_TestInfo_ptr_650d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_650d) {
    __shared_ptr_pointer_TestInfo_ptr_650d::__Cr___on_zero_shared_231b9::<tuple_i32_TestCaseData>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_650d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_650d) {
    __shared_ptr_pointer_TestInfo_ptr_650d::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_650d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_650d_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_d24f) {
    __shared_ptr_pointer_TestInfo_ptr_d24f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_d24f) {
    __shared_ptr_pointer_TestInfo_ptr_d24f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_d24f) {
    __shared_ptr_pointer_TestInfo_ptr_d24f::__Cr___on_zero_shared_231b9::<usize>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_d24f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_d24f) {
    __shared_ptr_pointer_TestInfo_ptr_d24f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_d24f_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_d24f_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca) {
    __shared_ptr_pointer_TestInfo_ptr_e1ca::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca) {
    __shared_ptr_pointer_TestInfo_ptr_e1ca::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca) {
    __shared_ptr_pointer_TestInfo_ptr_e1ca::__Cr___on_zero_shared_231b9::<usize>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_e1ca,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca) {
    __shared_ptr_pointer_TestInfo_ptr_e1ca::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_e1ca_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_e1ca_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_2235) {
    __shared_ptr_pointer_TestInfo_ptr_2235::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_2235) {
    __shared_ptr_pointer_TestInfo_ptr_2235::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_2235) {
    __shared_ptr_pointer_TestInfo_ptr_2235::__Cr___on_zero_shared_231b9::<usize>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_2235,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_2235) {
    __shared_ptr_pointer_TestInfo_ptr_2235::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_2235_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_2235_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2) {
    __shared_ptr_pointer_TestInfo_ptr_6bc2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2) {
    __shared_ptr_pointer_TestInfo_ptr_6bc2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2) {
    __shared_ptr_pointer_TestInfo_ptr_6bc2::__Cr___on_zero_shared_231b9::<AddressType>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_6bc2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2) {
    __shared_ptr_pointer_TestInfo_ptr_6bc2::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_6bc2_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_6bc2_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_fcda) {
    __shared_ptr_pointer_TestInfo_ptr_fcda::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_fcda) {
    __shared_ptr_pointer_TestInfo_ptr_fcda::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_fcda) {
    __shared_ptr_pointer_TestInfo_ptr_fcda::__Cr___on_zero_shared_231b9::<AddressType>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_fcda,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_fcda) {
    __shared_ptr_pointer_TestInfo_ptr_fcda::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_fcda_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_fcda_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_7f04) {
    __shared_ptr_pointer_TestInfo_ptr_7f04::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_7f04) {
    __shared_ptr_pointer_TestInfo_ptr_7f04::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_7f04) {
    __shared_ptr_pointer_TestInfo_ptr_7f04::__Cr___on_zero_shared_231b9::<u16>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_7f04,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_7f04) {
    __shared_ptr_pointer_TestInfo_ptr_7f04::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_7f04_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_7f04_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0) {
    __shared_ptr_pointer_TestInfo_ptr_3cc0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0) {
    __shared_ptr_pointer_TestInfo_ptr_3cc0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0) {
    __shared_ptr_pointer_TestInfo_ptr_3cc0::__Cr___on_zero_shared_231b9::<TrapHandlerStyle>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_3cc0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0) {
    __shared_ptr_pointer_TestInfo_ptr_3cc0::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_3cc0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_3cc0_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_c025) {
    __shared_ptr_pointer_TestInfo_ptr_c025::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_c025) {
    __shared_ptr_pointer_TestInfo_ptr_c025::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_c025) {
    __shared_ptr_pointer_TestInfo_ptr_c025::__Cr___on_zero_shared_231b9::<CompileType>(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_3(
    p0: *const __shared_ptr_pointer_TestInfo_ptr_c025,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_4(p0: *mut __shared_ptr_pointer_TestInfo_ptr_c025) {
    __shared_ptr_pointer_TestInfo_ptr_c025::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_TestInfo_ptr_c025_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_TestInfo_ptr_c025_vtable {
        destroy: __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_0,
        delete: __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_0(p0: *mut __shared_ptr_pointer_State_ptr_8c82) {
    __shared_ptr_pointer_State_ptr_8c82::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_1(p0: *mut __shared_ptr_pointer_State_ptr_8c82) {
    __shared_ptr_pointer_State_ptr_8c82::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_2(p0: *mut __shared_ptr_pointer_State_ptr_8c82) {
    __shared_ptr_pointer_State_ptr_8c82::__Cr___on_zero_shared_a15dd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_3(
    p0: *const __shared_ptr_pointer_State_ptr_8c82,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_4(p0: *mut __shared_ptr_pointer_State_ptr_8c82) {
    __shared_ptr_pointer_State_ptr_8c82::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_State_ptr_8c82_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_State_ptr_8c82_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_State_ptr_8c82_vtable {
        destroy: __shared_ptr_pointer_State_ptr_8c82_VTABLE_0,
        delete: __shared_ptr_pointer_State_ptr_8c82_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_State_ptr_8c82_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_State_ptr_8c82_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_State_ptr_8c82_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_0(p0: *mut __shared_ptr_pointer_State_ptr_c821) {
    __shared_ptr_pointer_State_ptr_c821::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_1(p0: *mut __shared_ptr_pointer_State_ptr_c821) {
    __shared_ptr_pointer_State_ptr_c821::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_2(p0: *mut __shared_ptr_pointer_State_ptr_c821) {
    __shared_ptr_pointer_State_ptr_c821::__Cr___on_zero_shared_a15dd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_3(
    p0: *const __shared_ptr_pointer_State_ptr_c821,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_4(p0: *mut __shared_ptr_pointer_State_ptr_c821) {
    __shared_ptr_pointer_State_ptr_c821::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_State_ptr_c821_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_State_ptr_c821_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_State_ptr_c821_vtable {
        destroy: __shared_ptr_pointer_State_ptr_c821_VTABLE_0,
        delete: __shared_ptr_pointer_State_ptr_c821_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_State_ptr_c821_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_State_ptr_c821_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_State_ptr_c821_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_0(p0: *mut __shared_ptr_pointer_State_ptr_272e) {
    __shared_ptr_pointer_State_ptr_272e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_1(p0: *mut __shared_ptr_pointer_State_ptr_272e) {
    __shared_ptr_pointer_State_ptr_272e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_2(p0: *mut __shared_ptr_pointer_State_ptr_272e) {
    __shared_ptr_pointer_State_ptr_272e::__Cr___on_zero_shared_a15dd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_3(
    p0: *const __shared_ptr_pointer_State_ptr_272e,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_4(p0: *mut __shared_ptr_pointer_State_ptr_272e) {
    __shared_ptr_pointer_State_ptr_272e::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_State_ptr_272e_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_State_ptr_272e_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_State_ptr_272e_vtable {
        destroy: __shared_ptr_pointer_State_ptr_272e_VTABLE_0,
        delete: __shared_ptr_pointer_State_ptr_272e_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_State_ptr_272e_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_State_ptr_272e_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_State_ptr_272e_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_0(p0: *mut __shared_ptr_pointer_f2a8) {
    __shared_ptr_pointer_f2a8::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_1(p0: *mut __shared_ptr_pointer_f2a8) {
    __shared_ptr_pointer_f2a8::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_2(p0: *mut __shared_ptr_pointer_f2a8) {
    __shared_ptr_pointer_f2a8::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_3(
    p0: *const __shared_ptr_pointer_f2a8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_4(p0: *mut __shared_ptr_pointer_f2a8) {
    __shared_ptr_pointer_f2a8::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_f2a8_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_f2a8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_f2a8_vtable {
            destroy: __shared_ptr_pointer_f2a8_VTABLE_0,
            delete: __shared_ptr_pointer_f2a8_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_f2a8_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_f2a8_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_f2a8_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_0(p0: *mut __shared_ptr_pointer_5eb3) {
    __shared_ptr_pointer_5eb3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_1(p0: *mut __shared_ptr_pointer_5eb3) {
    __shared_ptr_pointer_5eb3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_2(p0: *mut __shared_ptr_pointer_5eb3) {
    __shared_ptr_pointer_5eb3::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_3(
    p0: *const __shared_ptr_pointer_5eb3,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_4(p0: *mut __shared_ptr_pointer_5eb3) {
    __shared_ptr_pointer_5eb3::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_5eb3_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_5eb3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_5eb3_vtable {
            destroy: __shared_ptr_pointer_5eb3_VTABLE_0,
            delete: __shared_ptr_pointer_5eb3_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_5eb3_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_5eb3_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_5eb3_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_0(p0: *mut __shared_ptr_pointer_ddd8) {
    __shared_ptr_pointer_ddd8::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_1(p0: *mut __shared_ptr_pointer_ddd8) {
    __shared_ptr_pointer_ddd8::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_2(p0: *mut __shared_ptr_pointer_ddd8) {
    __shared_ptr_pointer_ddd8::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_3(
    p0: *const __shared_ptr_pointer_ddd8,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_4(p0: *mut __shared_ptr_pointer_ddd8) {
    __shared_ptr_pointer_ddd8::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_ddd8_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_ddd8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_ddd8_vtable {
            destroy: __shared_ptr_pointer_ddd8_VTABLE_0,
            delete: __shared_ptr_pointer_ddd8_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_ddd8_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_ddd8_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_ddd8_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_0(p0: *mut __shared_ptr_pointer_848e) {
    __shared_ptr_pointer_848e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_1(p0: *mut __shared_ptr_pointer_848e) {
    __shared_ptr_pointer_848e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_2(p0: *mut __shared_ptr_pointer_848e) {
    __shared_ptr_pointer_848e::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_3(
    p0: *const __shared_ptr_pointer_848e,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_4(p0: *mut __shared_ptr_pointer_848e) {
    __shared_ptr_pointer_848e::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_848e_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_848e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_848e_vtable {
            destroy: __shared_ptr_pointer_848e_VTABLE_0,
            delete: __shared_ptr_pointer_848e_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_848e_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_848e_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_848e_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_0(p0: *mut __shared_ptr_pointer_b9f4) {
    __shared_ptr_pointer_b9f4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_1(p0: *mut __shared_ptr_pointer_b9f4) {
    __shared_ptr_pointer_b9f4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_2(p0: *mut __shared_ptr_pointer_b9f4) {
    __shared_ptr_pointer_b9f4::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_3(
    p0: *const __shared_ptr_pointer_b9f4,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_4(p0: *mut __shared_ptr_pointer_b9f4) {
    __shared_ptr_pointer_b9f4::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_b9f4_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_b9f4_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_b9f4_vtable {
            destroy: __shared_ptr_pointer_b9f4_VTABLE_0,
            delete: __shared_ptr_pointer_b9f4_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_b9f4_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_b9f4_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_b9f4_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_0(p0: *mut __shared_ptr_pointer_621a) {
    __shared_ptr_pointer_621a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_1(p0: *mut __shared_ptr_pointer_621a) {
    __shared_ptr_pointer_621a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_2(p0: *mut __shared_ptr_pointer_621a) {
    __shared_ptr_pointer_621a::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_3(
    p0: *const __shared_ptr_pointer_621a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_4(p0: *mut __shared_ptr_pointer_621a) {
    __shared_ptr_pointer_621a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_621a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_621a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_621a_vtable {
            destroy: __shared_ptr_pointer_621a_VTABLE_0,
            delete: __shared_ptr_pointer_621a_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_621a_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_621a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_621a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_0(p0: *mut __shared_ptr_pointer_11b2) {
    __shared_ptr_pointer_11b2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_1(p0: *mut __shared_ptr_pointer_11b2) {
    __shared_ptr_pointer_11b2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_2(p0: *mut __shared_ptr_pointer_11b2) {
    __shared_ptr_pointer_11b2::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_3(
    p0: *const __shared_ptr_pointer_11b2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_4(p0: *mut __shared_ptr_pointer_11b2) {
    __shared_ptr_pointer_11b2::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_11b2_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_11b2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_11b2_vtable {
            destroy: __shared_ptr_pointer_11b2_VTABLE_0,
            delete: __shared_ptr_pointer_11b2_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_11b2_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_11b2_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_11b2_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_0(p0: *mut __shared_ptr_pointer_1927) {
    __shared_ptr_pointer_1927::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_1(p0: *mut __shared_ptr_pointer_1927) {
    __shared_ptr_pointer_1927::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_2(p0: *mut __shared_ptr_pointer_1927) {
    __shared_ptr_pointer_1927::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_3(
    p0: *const __shared_ptr_pointer_1927,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_4(p0: *mut __shared_ptr_pointer_1927) {
    __shared_ptr_pointer_1927::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_1927_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_1927_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_1927_vtable {
            destroy: __shared_ptr_pointer_1927_VTABLE_0,
            delete: __shared_ptr_pointer_1927_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_1927_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_1927_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_1927_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_0(p0: *mut __shared_ptr_pointer_209e) {
    __shared_ptr_pointer_209e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_1(p0: *mut __shared_ptr_pointer_209e) {
    __shared_ptr_pointer_209e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_2(p0: *mut __shared_ptr_pointer_209e) {
    __shared_ptr_pointer_209e::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_3(
    p0: *const __shared_ptr_pointer_209e,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_4(p0: *mut __shared_ptr_pointer_209e) {
    __shared_ptr_pointer_209e::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_209e_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_209e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_209e_vtable {
            destroy: __shared_ptr_pointer_209e_VTABLE_0,
            delete: __shared_ptr_pointer_209e_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_209e_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_209e_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_209e_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_0(p0: *mut __shared_ptr_pointer_5204) {
    __shared_ptr_pointer_5204::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_1(p0: *mut __shared_ptr_pointer_5204) {
    __shared_ptr_pointer_5204::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_2(p0: *mut __shared_ptr_pointer_5204) {
    __shared_ptr_pointer_5204::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_3(
    p0: *const __shared_ptr_pointer_5204,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_4(p0: *mut __shared_ptr_pointer_5204) {
    __shared_ptr_pointer_5204::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_5204_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_5204_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_5204_vtable {
            destroy: __shared_ptr_pointer_5204_VTABLE_0,
            delete: __shared_ptr_pointer_5204_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_5204_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_5204_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_5204_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_0(p0: *mut __shared_ptr_pointer_71f7) {
    __shared_ptr_pointer_71f7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_1(p0: *mut __shared_ptr_pointer_71f7) {
    __shared_ptr_pointer_71f7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_2(p0: *mut __shared_ptr_pointer_71f7) {
    __shared_ptr_pointer_71f7::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_3(
    p0: *const __shared_ptr_pointer_71f7,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_4(p0: *mut __shared_ptr_pointer_71f7) {
    __shared_ptr_pointer_71f7::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_71f7_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_71f7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_71f7_vtable {
            destroy: __shared_ptr_pointer_71f7_VTABLE_0,
            delete: __shared_ptr_pointer_71f7_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_71f7_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_71f7_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_71f7_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_0(p0: *mut __shared_ptr_pointer_e97a) {
    __shared_ptr_pointer_e97a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_1(p0: *mut __shared_ptr_pointer_e97a) {
    __shared_ptr_pointer_e97a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_2(p0: *mut __shared_ptr_pointer_e97a) {
    __shared_ptr_pointer_e97a::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_3(
    p0: *const __shared_ptr_pointer_e97a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_4(p0: *mut __shared_ptr_pointer_e97a) {
    __shared_ptr_pointer_e97a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_e97a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_e97a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_e97a_vtable {
            destroy: __shared_ptr_pointer_e97a_VTABLE_0,
            delete: __shared_ptr_pointer_e97a_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_e97a_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_e97a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_e97a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_0(p0: *mut __shared_ptr_pointer_ef66) {
    __shared_ptr_pointer_ef66::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_1(p0: *mut __shared_ptr_pointer_ef66) {
    __shared_ptr_pointer_ef66::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_2(p0: *mut __shared_ptr_pointer_ef66) {
    __shared_ptr_pointer_ef66::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_3(
    p0: *const __shared_ptr_pointer_ef66,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_4(p0: *mut __shared_ptr_pointer_ef66) {
    __shared_ptr_pointer_ef66::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_ef66_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_ef66_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_ef66_vtable {
            destroy: __shared_ptr_pointer_ef66_VTABLE_0,
            delete: __shared_ptr_pointer_ef66_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_ef66_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_ef66_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_ef66_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_0(p0: *mut __shared_ptr_pointer_e423) {
    __shared_ptr_pointer_e423::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_1(p0: *mut __shared_ptr_pointer_e423) {
    __shared_ptr_pointer_e423::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_2(p0: *mut __shared_ptr_pointer_e423) {
    __shared_ptr_pointer_e423::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_3(
    p0: *const __shared_ptr_pointer_e423,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_4(p0: *mut __shared_ptr_pointer_e423) {
    __shared_ptr_pointer_e423::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_e423_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_e423_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_e423_vtable {
            destroy: __shared_ptr_pointer_e423_VTABLE_0,
            delete: __shared_ptr_pointer_e423_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_e423_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_e423_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_e423_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_0(p0: *mut __shared_ptr_pointer_52b6) {
    __shared_ptr_pointer_52b6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_1(p0: *mut __shared_ptr_pointer_52b6) {
    __shared_ptr_pointer_52b6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_2(p0: *mut __shared_ptr_pointer_52b6) {
    __shared_ptr_pointer_52b6::__Cr___on_zero_shared_8c3cb(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_3(
    p0: *const __shared_ptr_pointer_52b6,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_4(p0: *mut __shared_ptr_pointer_52b6) {
    __shared_ptr_pointer_52b6::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_52b6_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_52b6_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_52b6_vtable {
            destroy: __shared_ptr_pointer_52b6_VTABLE_0,
            delete: __shared_ptr_pointer_52b6_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_52b6_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_52b6_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_52b6_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_0(
    p0: *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
) {
    __shared_ptr_pointer_Maybe_u32_ptr_bf42::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_1(
    p0: *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
) {
    __shared_ptr_pointer_Maybe_u32_ptr_bf42::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_2(
    p0: *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
) {
    __shared_ptr_pointer_Maybe_u32_ptr_bf42::__Cr___on_zero_shared_a15dd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_3(
    p0: *const __shared_ptr_pointer_Maybe_u32_ptr_bf42,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_4(
    p0: *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
) {
    __shared_ptr_pointer_Maybe_u32_ptr_bf42::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Maybe_u32_ptr_bf42_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Maybe_u32_ptr_bf42_vtable {
        destroy: __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_0,
        delete: __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_0(
    p0: *mut __shared_ptr_pointer_Reduction_ptr_d69c,
) {
    __shared_ptr_pointer_Reduction_ptr_d69c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_1(
    p0: *mut __shared_ptr_pointer_Reduction_ptr_d69c,
) {
    __shared_ptr_pointer_Reduction_ptr_d69c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_2(
    p0: *mut __shared_ptr_pointer_Reduction_ptr_d69c,
) {
    __shared_ptr_pointer_Reduction_ptr_d69c::__Cr___on_zero_shared_a15dd(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_3(
    p0: *const __shared_ptr_pointer_Reduction_ptr_d69c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_4(
    p0: *mut __shared_ptr_pointer_Reduction_ptr_d69c,
) {
    __shared_ptr_pointer_Reduction_ptr_d69c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Reduction_ptr_d69c_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Reduction_ptr_d69c_vtable {
        destroy: __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_0,
        delete: __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_0(
    p0: *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
) {
    __shared_ptr_pointer_WasmModule_ptr_0e93::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_1(
    p0: *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
) {
    __shared_ptr_pointer_WasmModule_ptr_0e93::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_2(
    p0: *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
) {
    __shared_ptr_pointer_WasmModule_ptr_0e93::__Cr___on_zero_shared_3c4de(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_3(
    p0: *const __shared_ptr_pointer_WasmModule_ptr_0e93,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_4(
    p0: *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
) {
    __shared_ptr_pointer_WasmModule_ptr_0e93::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_WasmModule_ptr_0e93_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_WasmModule_ptr_0e93_vtable {
        destroy: __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_0,
        delete: __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_0(p0: *mut __shared_ptr_pointer_83c7) {
    __shared_ptr_pointer_83c7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_1(p0: *mut __shared_ptr_pointer_83c7) {
    __shared_ptr_pointer_83c7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_2(p0: *mut __shared_ptr_pointer_83c7) {
    __shared_ptr_pointer_83c7::__Cr___on_zero_shared_1903d(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_3(
    p0: *const __shared_ptr_pointer_83c7,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_4(p0: *mut __shared_ptr_pointer_83c7) {
    __shared_ptr_pointer_83c7::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_83c7_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_83c7_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_83c7_vtable {
            destroy: __shared_ptr_pointer_83c7_VTABLE_0,
            delete: __shared_ptr_pointer_83c7_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_83c7_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_83c7_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_83c7_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

impl __shared_ptr_pointer_e410 {
    #[inline]
    pub unsafe fn new_flat_hash_map_string_f9bb_ptr(
        __p: *mut flat_hash_map_string_f9bb,
        __d: __Cr_default_delete_b7b17<flat_hash_map_string_f9bb>,
        __a: allocator<flat_hash_map_string_f9bb>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e410_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_4eb46(this: *mut Self) {
        __Cr_default_delete_b7b17::<flat_hash_map_string_f9bb> { _empty: 0, _of: std::marker::PhantomData }
            .call_flat_hash_map_string_f9bb_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_const_RE_ptr_636d {
    #[inline]
    pub unsafe fn new_RE_ptr(
        __p: *const RE,
        __d: shared_ptr___shared_ptr_default_delete<RE, RE>,
        __a: allocator<RE>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_const_RE_ptr_636d_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_ae16b(this: *mut Self) {
        __Cr_default_delete_b7b17::<RE> { _empty: 0, _of: std::marker::PhantomData }.call_RE_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_1d1f {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_ptr___shared_ptr_default_delete__e7a94(
        __p: *mut MockTaskRunner,
        __d: shared_ptr___shared_ptr_default_delete<TaskRunner, MockTaskRunner>,
        __a: allocator<MockTaskRunner>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1d1f_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a48ab(this: *mut Self) {
        __Cr_default_delete_b7b17::<MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }
            .__Cr_call_MockTaskRunner_ptr_const_0a963((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_i32_ptr_5ba0 {
    #[inline]
    pub unsafe fn new_i32_ptr(
        __p: *mut i32,
        __d: shared_ptr___shared_ptr_default_delete<i32, i32>,
        __a: allocator<i32>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_i32_ptr_5ba0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_15a0 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_bool_ptr(
        __p: *mut ParamGeneratorInterface<bool>,
        __d: shared_ptr_de95___shared_ptr_default_delete_f507,
        __a: allocator<ParamGeneratorInterface<bool>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_15a0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_2e81 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_i32_ptr(
        __p: *mut ParamGeneratorInterface<i32>,
        __d: shared_ptr_0604___shared_ptr_default_delete_5967,
        __a: allocator<ParamGeneratorInterface<i32>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_2e81_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_FunctionId_ptr(
        __p: *mut ParamGeneratorInterface<i32>,
        __d: shared_ptr_0604___shared_ptr_default_delete_5967,
        __a: allocator<ParamGeneratorInterface<i32>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b0ba_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_ParameterType_ptr(
        __p: *mut ParamGeneratorInterface<i32>,
        __d: shared_ptr_0604___shared_ptr_default_delete_5967,
        __a: allocator<ParamGeneratorInterface<i32>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_fbee_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_TrapHandlerStyle_ptr(
        __p: *mut ParamGeneratorInterface<i32>,
        __d: shared_ptr_0604___shared_ptr_default_delete_5967,
        __a: allocator<ParamGeneratorInterface<i32>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_d9f0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_9dd7 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_path_ptr(
        __p: *mut ParamGeneratorInterface<path>,
        __d: shared_ptr_b022___shared_ptr_default_delete_3659,
        __a: allocator<ParamGeneratorInterface<path>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_9dd7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f210 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_tuple_bool_bool_ptr(
        __p: *mut ParamGeneratorInterface<tuple_bool_bool>,
        __d: shared_ptr_34b6___shared_ptr_default_delete_1a02,
        __a: allocator<ParamGeneratorInterface<tuple_bool_bool>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f210_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_aade {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_tuple_i32_TestCaseData_ptr(
        __p: *mut ParamGeneratorInterface<tuple_i32_TestCaseData>,
        __d: shared_ptr_ef2c___shared_ptr_default_delete_c0a8,
        __a: allocator<ParamGeneratorInterface<tuple_i32_TestCaseData>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_aade_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f51d {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_8772_ptr(
        __p: *mut ParamGeneratorInterface<tuple_d5eb>,
        __d: shared_ptr_9389___shared_ptr_default_delete_5456,
        __a: allocator<ParamGeneratorInterface<tuple_d5eb>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f51d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5f8f {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_99f5_ptr(
        __p: *mut ParamGeneratorInterface<tuple_ce01>,
        __d: shared_ptr_297a___shared_ptr_default_delete_9fda,
        __a: allocator<ParamGeneratorInterface<tuple_ce01>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5f8f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_6c58 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_9c79_ptr(
        __p: *mut ParamGeneratorInterface<tuple_016c>,
        __d: shared_ptr_db56___shared_ptr_default_delete_53e1,
        __a: allocator<ParamGeneratorInterface<tuple_016c>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_6c58_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_cb1e {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_tuple_ParameterType_i32_ptr(
        __p: *mut ParamGeneratorInterface<tuple_ParameterType_i32>,
        __d: shared_ptr_49e9___shared_ptr_default_delete_3b5c,
        __a: allocator<ParamGeneratorInterface<tuple_ParameterType_i32>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_cb1e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_62c3 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag_ptr(
        __p: *mut ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>,
        __d: shared_ptr_0dfe___shared_ptr_default_delete_a10e,
        __a: allocator<ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_62c3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_56bf {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_tuple_ValueType_SharedFlag_ptr(
        __p: *mut ParamGeneratorInterface<tuple_ValueType_SharedFlag>,
        __d: shared_ptr_fa03___shared_ptr_default_delete_62c4,
        __a: allocator<ParamGeneratorInterface<tuple_ValueType_SharedFlag>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_56bf_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_bd4e {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_SharedFlag_ptr(
        __p: *mut ParamGeneratorInterface_SharedFlag,
        __d: shared_ptr___shared_ptr_default_delete<
            ParamGeneratorInterface_SharedFlag,
            ParamGeneratorInterface_SharedFlag,
        >,
        __a: allocator<ParamGeneratorInterface_SharedFlag>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_bd4e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_582a {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_FlagAndName_ptr(
        __p: *mut ParamGeneratorInterface<FlagAndName>,
        __d: shared_ptr_7843___shared_ptr_default_delete_4481,
        __a: allocator<ParamGeneratorInterface<FlagAndName>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_582a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_b5dd {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_MachineRepresentation_ptr(
        __p: *mut ParamGeneratorInterface<u8>,
        __d: shared_ptr_e3c4___shared_ptr_default_delete_242e,
        __a: allocator<ParamGeneratorInterface<u8>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b5dd_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_WriteBarrierKind_ptr(
        __p: *mut ParamGeneratorInterface<u8>,
        __d: shared_ptr_e3c4___shared_ptr_default_delete_242e,
        __a: allocator<ParamGeneratorInterface<u8>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_4200_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_AddressType_ptr(
        __p: *mut ParamGeneratorInterface<u8>,
        __d: shared_ptr_e3c4___shared_ptr_default_delete_242e,
        __a: allocator<ParamGeneratorInterface<u8>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5973_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_11f5 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_MachineType_ptr(
        __p: *mut ParamGeneratorInterface<MachineType>,
        __d: shared_ptr_c78c___shared_ptr_default_delete_73ab,
        __a: allocator<ParamGeneratorInterface<MachineType>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_11f5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_75da {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_MicrotaskQueueTestConfig_ptr(
        __p: *mut ParamGeneratorInterface<MicrotaskQueueTestConfig>,
        __d: shared_ptr_f8e3___shared_ptr_default_delete_2104,
        __a: allocator<ParamGeneratorInterface<MicrotaskQueueTestConfig>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_75da_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_1716 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_ElementAccess_ptr(
        __p: *mut ParamGeneratorInterface<ElementAccess>,
        __d: shared_ptr_de19___shared_ptr_default_delete_7034,
        __a: allocator<ParamGeneratorInterface<ElementAccess>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1716_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ab88 {
    #[inline]
    pub unsafe fn __Cr_new_ParamGeneratorInterface_SharedOperator_ptr___sh_6508c(
        __p: *mut ParamGeneratorInterface<SharedOperator>,
        __d: shared_ptr_4d50___shared_ptr_default_delete_c1ea,
        __a: allocator<ParamGeneratorInterface<SharedOperator>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ab88_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_46fa {
    #[inline]
    pub unsafe fn __Cr_new_ParamGeneratorInterface_SharedOperator_ptr___sh_95c9a(
        __p: *mut ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
        __d: shared_ptr_1b88___shared_ptr_default_delete_1ae4,
        __a: allocator<
            ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
        >,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_46fa_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f97a {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_PureOperator_ptr(
        __p: *mut ParamGeneratorInterface<PureOperator>,
        __d: shared_ptr_af90___shared_ptr_default_delete_e9f0,
        __a: allocator<ParamGeneratorInterface<PureOperator>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f97a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_85f1 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_BinaryOperation_ptr(
        __p: *mut ParamGeneratorInterface<BinaryOperation>,
        __d: shared_ptr_93ed___shared_ptr_default_delete_09ab,
        __a: allocator<ParamGeneratorInterface<BinaryOperation>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_85f1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_0733 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_LoadWithToInt64Extension_ptr(
        __p: *mut ParamGeneratorInterface<LoadWithToInt64Extension>,
        __d: shared_ptr_c147___shared_ptr_default_delete_7fb2,
        __a: allocator<ParamGeneratorInterface<LoadWithToInt64Extension>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_0733_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_1351 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_MachInst2_ptr(
        __p: *mut ParamGeneratorInterface<MachInst2>,
        __d: shared_ptr_acf5___shared_ptr_default_delete_1910,
        __a: allocator<ParamGeneratorInterface<MachInst2>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1351_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_39f7 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_MemoryAccess_ptr(
        __p: *mut ParamGeneratorInterface<MemoryAccess>,
        __d: shared_ptr_aacc___shared_ptr_default_delete_8c1a,
        __a: allocator<ParamGeneratorInterface<MemoryAccess>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_39f7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5d3c {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_AddOrSub128_ptr(
        __p: *mut ParamGeneratorInterface<AddOrSub128>,
        __d: shared_ptr_6082___shared_ptr_default_delete_b187,
        __a: allocator<ParamGeneratorInterface<AddOrSub128>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5d3c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_eb79 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_ArchShuffle_ptr(
        __p: *mut ParamGeneratorInterface<ArchShuffle>,
        __d: shared_ptr_7204___shared_ptr_default_delete_017e,
        __a: allocator<ParamGeneratorInterface<ArchShuffle>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_eb79_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_a014 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_BoundedLoop_ptr(
        __p: *mut ParamGeneratorInterface<BoundedLoop>,
        __d: shared_ptr_5cdb___shared_ptr_default_delete_589e,
        __a: allocator<ParamGeneratorInterface<BoundedLoop>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_a014_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_83f6 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_BoundedPartialLoop_ptr(
        __p: *mut ParamGeneratorInterface<BoundedPartialLoop>,
        __d: shared_ptr_0fa3___shared_ptr_default_delete_4d07,
        __a: allocator<ParamGeneratorInterface<BoundedPartialLoop>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_83f6_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_b49a {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_OverflowBinopOp_ptr(
        __p: *mut ParamGeneratorInterface<OverflowBinopOp>,
        __d: shared_ptr_d655___shared_ptr_default_delete_0d4d,
        __a: allocator<ParamGeneratorInterface<OverflowBinopOp>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b49a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_6bd7 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_ShuffleWithZeroInput_ptr(
        __p: *mut ParamGeneratorInterface<ShuffleWithZeroInput>,
        __d: shared_ptr_ccf1___shared_ptr_default_delete_d73a,
        __a: allocator<ParamGeneratorInterface<ShuffleWithZeroInput>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_6bd7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_0c07 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_SwizzleConstants_ptr(
        __p: *mut ParamGeneratorInterface<SwizzleConstants>,
        __d: shared_ptr_5efa___shared_ptr_default_delete_4919,
        __a: allocator<ParamGeneratorInterface<SwizzleConstants>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_0c07_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_311e {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_TestCaseData_ptr(
        __p: *mut ParamGeneratorInterface<TestCaseData>,
        __d: shared_ptr_3c02___shared_ptr_default_delete_e22c,
        __a: allocator<ParamGeneratorInterface<TestCaseData>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_311e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_7e9c {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_CompileType_ptr(
        __p: *mut ParamGeneratorInterface<CompileType>,
        __d: shared_ptr_07b1___shared_ptr_default_delete_676d,
        __a: allocator<ParamGeneratorInterface<CompileType>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_7e9c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_a96f {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_ValueType_ptr(
        __p: *mut ParamGeneratorInterface<ValueType>,
        __d: shared_ptr_d886___shared_ptr_default_delete_f40d,
        __a: allocator<ParamGeneratorInterface<ValueType>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_a96f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_49c9 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_913f3(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873,
        __a: __Cr_allocator_TestInfo_2a370,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_92c2 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_1b2a6(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b,
        __a: __Cr_allocator_TestInfo_02f6d,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_90b2 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_9952d(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145,
        __a: __Cr_allocator_TestInfo_8421e,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_82e9 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_fa4d0(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da,
        __a: __Cr_allocator_TestInfo_5a27d,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a2ec {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_fcd0a(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2,
        __a: __Cr_allocator_TestInfo_f7635,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ac00 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_90ecb(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025,
        __a: __Cr_allocator_TestInfo_e8c84,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ba8d {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_bd5e2(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            JSSharedOperatorTest,
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545,
        __a: __Cr_allocator_TestInfo_c1c24,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_cae9 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_8b539(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3,
        __a: __Cr_allocator_TestInfo_03725,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_eab1 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_7f4da(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d,
        __a: __Cr_allocator_TestInfo_2e4cc,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_637c {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_a9e81(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4,
        __a: __Cr_allocator_TestInfo_68337,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_9bae {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_be508(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008,
        __a: __Cr_allocator_TestInfo_ca397,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f89a {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_e9482(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38,
        __a: __Cr_allocator_TestInfo_ef386,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_21db {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_77b9d(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1,
        __a: __Cr_allocator_TestInfo_03bda,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_dccc {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_9e428(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorTestWithParam_MachineType,
            MachineType,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135,
        __a: __Cr_allocator_TestInfo_a1017,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f0fb {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_14a60(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
            BinaryOperation,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99,
        __a: __Cr_allocator_TestInfo_4c84b,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a0ef {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_b6491(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173,
        __a: __Cr_allocator_TestInfo_7b14f,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6daa {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_8657c(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
            MachInst2,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362,
        __a: __Cr_allocator_TestInfo_6ec58,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_bd47 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_2a348(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a,
        __a: __Cr_allocator_TestInfo_f2e39,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_8405 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_45d63(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5,
        __a: __Cr_allocator_TestInfo_a8881,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4a59 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_d8acd(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96,
        __a: __Cr_allocator_TestInfo_08381,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4cf0 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_91b04(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorBranchIfOverflowTest,
            OverflowBinopOp,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f,
        __a: __Cr_allocator_TestInfo_e2b66,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_1177 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_fe8d8(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c,
        __a: __Cr_allocator_TestInfo_29417,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_b0f5 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_87d30(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
            SwizzleConstants,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b,
        __a: __Cr_allocator_TestInfo_852db,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_db9a {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_3e621(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc,
        __a: __Cr_allocator_TestInfo_1baa7,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_650d {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_3a912(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b,
        __a: __Cr_allocator_TestInfo_16fe0,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_d24f {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_93019(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c,
        __a: __Cr_allocator_TestInfo_aa4be,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_e1ca {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_16b7f(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            tuple_ValueType_SharedFlag,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7,
        __a: __Cr_allocator_TestInfo_48c29,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_2235 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_c66fb(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicRMWInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe,
        __a: __Cr_allocator_TestInfo_57a7f,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6bc2 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_b17a8(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128,
        __a: __Cr_allocator_TestInfo_2bc8e,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_fcda {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_49ff5(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880,
        __a: __Cr_allocator_TestInfo_2769f,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_7f04 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_a8de5(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            ParameterizedMemoryProtectionTestWithSignalHandling,
            tuple_bool_bool,
        >,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78,
        __a: __Cr_allocator_TestInfo_d9e41,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_3cc0 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_79d92(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22,
        __a: __Cr_allocator_TestInfo_3aea8,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_c025 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_f10c6(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6,
        __a: __Cr_allocator_TestInfo_69acc,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_State_ptr_8c82 {
    #[inline]
    pub unsafe fn __Cr_new_State_ptr___shared_ptr_default_delete_State_Sta_7d01a(
        __p: *mut ReturnAction_Impl_State<i32, usize>,
        __d: shared_ptr_State___shared_ptr_default_delete_State_State,
        __a: allocator_State,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_State_ptr_8c82_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_State_ptr_c821 {
    #[inline]
    pub unsafe fn __Cr_new_State_ptr___shared_ptr_default_delete_State_Sta_7b229(
        __p: *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        __d: shared_ptr___shared_ptr_default_delete<
            ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
            ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        >,
        __a: allocator<ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_State_ptr_c821_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_State_ptr_272e {
    #[inline]
    pub unsafe fn __Cr_new_State_ptr___shared_ptr_default_delete_State_Sta_632f6(
        __p: *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
        __d: shared_ptr___shared_ptr_default_delete<
            ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
            ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
        >,
        __a: allocator<ReturnAction_Maybe_u32_Impl_Maybe_u32_State>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_State_ptr_272e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f2a8 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_f8fd2(
        __p: *mut internal_TypedExpectation_fn_0a38c,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_0a38c>,
        __a: allocator<internal_TypedExpectation_fn_0a38c>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f2a8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5eb3 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_93bbf(
        __p: *mut internal_TypedExpectation_fn_4ad7a,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_4ad7a>,
        __a: allocator<internal_TypedExpectation_fn_4ad7a>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5eb3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ddd8 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_d0d41(
        __p: *mut internal_TypedExpectation_fn_40b6e,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_40b6e>,
        __a: allocator<internal_TypedExpectation_fn_40b6e>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ddd8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_848e {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_90821(
        __p: *mut internal_TypedExpectation_fn_bd0b6,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_bd0b6>,
        __a: allocator<internal_TypedExpectation_fn_bd0b6>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_848e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_b9f4 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_b998e(
        __p: *mut internal_TypedExpectation_fn_e88a1,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e88a1>,
        __a: allocator<internal_TypedExpectation_fn_e88a1>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b9f4_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_621a {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_d9871(
        __p: *mut internal_TypedExpectation_fn_51e9f,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_51e9f>,
        __a: allocator<internal_TypedExpectation_fn_51e9f>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_621a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_11b2 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_7fe64(
        __p: *mut internal_TypedExpectation_fn_e2b09,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e2b09>,
        __a: allocator<internal_TypedExpectation_fn_e2b09>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_11b2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_1927 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_4f4b6(
        __p: *mut internal_TypedExpectation_fn_f1f5f,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_f1f5f>,
        __a: allocator<internal_TypedExpectation_fn_f1f5f>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1927_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_209e {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_6d8e6(
        __p: *mut internal_TypedExpectation_fn_a107c,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_a107c>,
        __a: allocator<internal_TypedExpectation_fn_a107c>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_209e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5204 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_dd8b3(
        __p: *mut internal_TypedExpectation_fn_93854,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_93854>,
        __a: allocator<internal_TypedExpectation_fn_93854>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5204_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_71f7 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_5691d(
        __p: *mut internal_TypedExpectation_fn_288ca,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_288ca>,
        __a: allocator<internal_TypedExpectation_fn_288ca>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_71f7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_e97a {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_68754(
        __p: *mut internal_TypedExpectation_fn_94e9d,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_94e9d>,
        __a: allocator<internal_TypedExpectation_fn_94e9d>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e97a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ef66 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_db540(
        __p: *mut internal_TypedExpectation_fn_466db,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_466db>,
        __a: allocator<internal_TypedExpectation_fn_466db>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ef66_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_e423 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_ff22f(
        __p: *mut internal_TypedExpectation_fn_d81f1,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_d81f1>,
        __a: allocator<internal_TypedExpectation_fn_d81f1>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e423_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_52b6 {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_92f91(
        __p: *mut internal_TypedExpectation_fn_2d598,
        __d: shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_2d598>,
        __a: allocator<internal_TypedExpectation_fn_2d598>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_52b6_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Maybe_u32_ptr_bf42 {
    #[inline]
    pub unsafe fn new_Maybe_u32_ptr(
        __p: *mut Maybe<u32>,
        __d: shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32,
        __a: allocator<Maybe<u32>>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Reduction_ptr_d69c {
    #[inline]
    pub unsafe fn new_Reduction_ptr(
        __p: *mut Reduction,
        __d: shared_ptr___shared_ptr_default_delete<Reduction, Reduction>,
        __a: allocator<Reduction>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_WasmModule_ptr_0e93 {
    #[inline]
    pub unsafe fn new_WasmModule_ptr(
        __p: *mut WasmModule,
        __d: shared_ptr___shared_ptr_default_delete<WasmModule, WasmModule>,
        __a: allocator<WasmModule>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_3c4de(this: *mut Self) {
        __Cr_default_delete_b7b17::<WasmModule> { _empty: 0, _of: std::marker::PhantomData }
            .call_WasmModule_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_83c7 {
    #[inline]
    pub unsafe fn new_MockCompilationResolver_ptr(
        __p: *mut MockCompilationResolver,
        __d: __Cr_default_delete_b7b17<MockCompilationResolver>,
        __a: allocator<MockCompilationResolver>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_83c7_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_1903d(this: *mut Self) {
        __Cr_default_delete_b7b17::<MockCompilationResolver> { _empty: 0, _of: std::marker::PhantomData }
            .call_MockCompilationResolver_ptr((*this).__ptr_);
    }
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_0(
    p0: *mut __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_1(
    p0: *mut __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_2(
    p0: *mut __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_3(
    p0: *const __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_4(
    p0: *mut __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_85b55>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_85b55 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_0(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_1(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_2(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_3(
    p0: *const __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_4(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a8fe>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a8fe {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_0(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_1(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>::dtor(
        p0,
    );
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_2(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_3(
    p0: *const __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_4(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1e6fe>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1e6fe {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_0(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_1(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>::dtor(
        p0,
    );
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_2(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_3(
    p0: *const __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_4(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_153ae>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_153ae {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_0(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_1(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_2(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_4(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_e5b33>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_e5b33 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_0(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>::dtor(
        p0,
    )
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_1(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>::dtor(
        p0,
    );
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_2(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
        1,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_4(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_610e8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_610e8 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_0(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>::dtor(
        p0,
    )
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_1(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>::dtor(
        p0,
    );
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_2(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
        8,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_4(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_842e1>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_842e1 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_0(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>::dtor(
        p0,
    )
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_1(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>::dtor(
        p0,
    );
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_2(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
        8,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_4(
    p0: *mut __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a1e8>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a1e8 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_0(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>::dtor(
        p0,
    )
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_1(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>::dtor(
        p0,
    );
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_2(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        1,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_4(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_8716a>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_8716a {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_0(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_1(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_2(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        1,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_4(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        1,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_bd3f6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_bd3f6 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_0(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_1(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_2(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        8,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_4(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_c9b49>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_c9b49 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_0(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_1(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_2(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        8,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_4(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        8,
    >,
) {
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_ee787>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_ee787 {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_0(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_1(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_2(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_4(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_fa52d>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_fa52d {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_0(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_1(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_2(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_3(
    p0: *const __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_4(
    p0: *mut __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >,
) {
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7: rt::Const<(
    rt::VTable<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_2aedd>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_2aedd {
        destroy: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_0,
        delete: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_1,
        __on_zero_shared: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_2,
        __get_deleter: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_3,
        __on_zero_shared_weak: __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_0(
    p0: *mut __shared_ptr_emplace<tuple_bool_bool, 2>,
) {
    __shared_ptr_emplace::<tuple_bool_bool, 2>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_1(
    p0: *mut __shared_ptr_emplace<tuple_bool_bool, 2>,
) {
    __shared_ptr_emplace::<tuple_bool_bool, 2>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_2(
    p0: *mut __shared_ptr_emplace<tuple_bool_bool, 2>,
) {
    __shared_ptr_emplace::<tuple_bool_bool, 2>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_bool_bool, 2>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_4(
    p0: *mut __shared_ptr_emplace<tuple_bool_bool, 2>,
) {
    __shared_ptr_emplace::<tuple_bool_bool, 2>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_tuple_bool_bool_299d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_tuple_bool_bool_299d_vtable {
        destroy: __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_0,
        delete: __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_0(p0: *mut __shared_ptr_emplace<tuple_i32_TestCaseData, 32>) {
    __shared_ptr_emplace::<tuple_i32_TestCaseData, 32>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_1(p0: *mut __shared_ptr_emplace<tuple_i32_TestCaseData, 32>) {
    __shared_ptr_emplace::<tuple_i32_TestCaseData, 32>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_2(p0: *mut __shared_ptr_emplace<tuple_i32_TestCaseData, 32>) {
    __shared_ptr_emplace::<tuple_i32_TestCaseData, 32>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_i32_TestCaseData, 32>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_4(p0: *mut __shared_ptr_emplace<tuple_i32_TestCaseData, 32>) {
    __shared_ptr_emplace::<tuple_i32_TestCaseData, 32>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_1b76_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_1b76_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_1b76_vtable {
            destroy: __shared_ptr_emplace_1b76_VTABLE_0,
            delete: __shared_ptr_emplace_1b76_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_1b76_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_1b76_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_1b76_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_0(p0: *mut __shared_ptr_emplace<tuple_d5eb, 3>) {
    __shared_ptr_emplace::<tuple_d5eb, 3>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_1(p0: *mut __shared_ptr_emplace<tuple_d5eb, 3>) {
    __shared_ptr_emplace::<tuple_d5eb, 3>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_2(p0: *mut __shared_ptr_emplace<tuple_d5eb, 3>) {
    __shared_ptr_emplace::<tuple_d5eb, 3>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_d5eb, 3>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_4(p0: *mut __shared_ptr_emplace<tuple_d5eb, 3>) {
    __shared_ptr_emplace::<tuple_d5eb, 3>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_b5db_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_b5db_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_b5db_vtable {
            destroy: __shared_ptr_emplace_b5db_VTABLE_0,
            delete: __shared_ptr_emplace_b5db_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_b5db_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_b5db_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_b5db_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_0(p0: *mut __shared_ptr_emplace<tuple_ce01, 3>) {
    __shared_ptr_emplace::<tuple_ce01, 3>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_1(p0: *mut __shared_ptr_emplace<tuple_ce01, 3>) {
    __shared_ptr_emplace::<tuple_ce01, 3>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_2(p0: *mut __shared_ptr_emplace<tuple_ce01, 3>) {
    __shared_ptr_emplace::<tuple_ce01, 3>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_ce01, 3>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_4(p0: *mut __shared_ptr_emplace<tuple_ce01, 3>) {
    __shared_ptr_emplace::<tuple_ce01, 3>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_4d27_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_4d27_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_4d27_vtable {
            destroy: __shared_ptr_emplace_4d27_VTABLE_0,
            delete: __shared_ptr_emplace_4d27_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_4d27_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_4d27_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_4d27_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_0(p0: *mut __shared_ptr_emplace<tuple_016c, 2>) {
    __shared_ptr_emplace::<tuple_016c, 2>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_1(p0: *mut __shared_ptr_emplace<tuple_016c, 2>) {
    __shared_ptr_emplace::<tuple_016c, 2>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_2(p0: *mut __shared_ptr_emplace<tuple_016c, 2>) {
    __shared_ptr_emplace::<tuple_016c, 2>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_016c, 2>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_4(p0: *mut __shared_ptr_emplace<tuple_016c, 2>) {
    __shared_ptr_emplace::<tuple_016c, 2>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_8bbb_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_8bbb_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_8bbb_vtable {
            destroy: __shared_ptr_emplace_8bbb_VTABLE_0,
            delete: __shared_ptr_emplace_8bbb_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_8bbb_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_8bbb_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_8bbb_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_0(p0: *mut __shared_ptr_emplace<tuple_ParameterType_i32, 8>) {
    __shared_ptr_emplace::<tuple_ParameterType_i32, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_1(p0: *mut __shared_ptr_emplace<tuple_ParameterType_i32, 8>) {
    __shared_ptr_emplace::<tuple_ParameterType_i32, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_2(p0: *mut __shared_ptr_emplace<tuple_ParameterType_i32, 8>) {
    __shared_ptr_emplace::<tuple_ParameterType_i32, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_ParameterType_i32, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_4(p0: *mut __shared_ptr_emplace<tuple_ParameterType_i32, 8>) {
    __shared_ptr_emplace::<tuple_ParameterType_i32, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_f34a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_f34a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_f34a_vtable {
            destroy: __shared_ptr_emplace_f34a_VTABLE_0,
            delete: __shared_ptr_emplace_f34a_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_f34a_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_f34a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_f34a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_0(
    p0: *mut __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>,
) {
    __shared_ptr_emplace::<tuple_ValueType_bool_SharedFlag, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_1(
    p0: *mut __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>,
) {
    __shared_ptr_emplace::<tuple_ValueType_bool_SharedFlag, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_2(
    p0: *mut __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>,
) {
    __shared_ptr_emplace::<tuple_ValueType_bool_SharedFlag, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_4(
    p0: *mut __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>,
) {
    __shared_ptr_emplace::<tuple_ValueType_bool_SharedFlag, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_33cf_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_33cf_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_33cf_vtable {
            destroy: __shared_ptr_emplace_33cf_VTABLE_0,
            delete: __shared_ptr_emplace_33cf_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_33cf_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_33cf_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_33cf_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_0(p0: *mut __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>) {
    __shared_ptr_emplace::<tuple_ValueType_SharedFlag, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_1(p0: *mut __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>) {
    __shared_ptr_emplace::<tuple_ValueType_SharedFlag, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_2(p0: *mut __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>) {
    __shared_ptr_emplace::<tuple_ValueType_SharedFlag, 8>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_3(
    p0: *const __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_4(p0: *mut __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>) {
    __shared_ptr_emplace::<tuple_ValueType_SharedFlag, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_9193_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_9193_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_9193_vtable {
            destroy: __shared_ptr_emplace_9193_VTABLE_0,
            delete: __shared_ptr_emplace_9193_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_9193_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_9193_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_9193_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_0(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_b5201, 32>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_1(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_b5201, 32>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_2(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_b5201, 32>::__Cr___on_zero_shared_a730d(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_3(
    p0: *const __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_4(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_b5201, 32>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_61c0_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_61c0_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
) {
    __shared_ptr_emplace_OnceAction_fn_3e31::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
) {
    __shared_ptr_emplace_OnceAction_fn_3e31::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
) {
    __shared_ptr_emplace_OnceAction_fn_3e31::__Cr___on_zero_shared_1b4d9(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_3e31,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
) {
    __shared_ptr_emplace_OnceAction_fn_3e31::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_3e31_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_3e31_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_6654,
) {
    __shared_ptr_emplace_OnceAction_fn_6654::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_6654,
) {
    __shared_ptr_emplace_OnceAction_fn_6654::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_6654,
) {
    __shared_ptr_emplace_OnceAction_fn_6654::__Cr___on_zero_shared_ce6a6(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_6654,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_6654,
) {
    __shared_ptr_emplace_OnceAction_fn_6654::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_6654_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_6654_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_6654_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_6654_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
) {
    __shared_ptr_emplace_OnceAction_fn_e0c9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
) {
    __shared_ptr_emplace_OnceAction_fn_e0c9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
) {
    __shared_ptr_emplace_OnceAction_fn_e0c9::__Cr___on_zero_shared_29048(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_e0c9,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
) {
    __shared_ptr_emplace_OnceAction_fn_e0c9::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_e0c9_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_e0c9_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_0(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_1(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_2(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::__Cr___on_zero_shared_67c33(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_3(
    p0: *const __shared_ptr_emplace_88de,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_4(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_88de_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_88de_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_88de_vtable {
            destroy: __shared_ptr_emplace_88de_VTABLE_0,
            delete: __shared_ptr_emplace_88de_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_88de_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_88de_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_88de_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
) {
    __shared_ptr_emplace_OnceAction_fn_1cdc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
) {
    __shared_ptr_emplace_OnceAction_fn_1cdc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
) {
    __shared_ptr_emplace_OnceAction_fn_1cdc::__Cr___on_zero_shared_9f295(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_1cdc,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
) {
    __shared_ptr_emplace_OnceAction_fn_1cdc::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_1cdc_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_1cdc_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_c866,
) {
    __shared_ptr_emplace_OnceAction_fn_c866::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_c866,
) {
    __shared_ptr_emplace_OnceAction_fn_c866::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_c866,
) {
    __shared_ptr_emplace_OnceAction_fn_c866::__Cr___on_zero_shared_332f4(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_c866,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_c866,
) {
    __shared_ptr_emplace_OnceAction_fn_c866::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_c866_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_c866_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_c866_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_c866_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_0(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_a9deb, 32>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_1(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_a9deb, 32>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_2(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_a9deb, 32>::__Cr___on_zero_shared_3b8f0(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_3(
    p0: *const __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_4(
    p0: *mut __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>,
) {
    __shared_ptr_emplace::<testing_OnceAction_fn_a9deb, 32>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_d780_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_d780_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_d780_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_0(
    p0: *mut __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
) {
    __shared_ptr_emplace::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_1(
    p0: *mut __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
) {
    __shared_ptr_emplace::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_2(
    p0: *mut __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
) {
    __shared_ptr_emplace::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>::__Cr___on_zero_shared_67c33(
        p0,
    )
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_3(
    p0: *const __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_4(
    p0: *mut __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
) {
    __shared_ptr_emplace::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_5a6a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_5a6a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_5a6a_vtable {
            destroy: __shared_ptr_emplace_5a6a_VTABLE_0,
            delete: __shared_ptr_emplace_5a6a_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_5a6a_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_5a6a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_5a6a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
) {
    __shared_ptr_emplace_OnceAction_fn_1e17::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
) {
    __shared_ptr_emplace_OnceAction_fn_1e17::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
) {
    __shared_ptr_emplace_OnceAction_fn_1e17::__Cr___on_zero_shared_2550f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_1e17,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
) {
    __shared_ptr_emplace_OnceAction_fn_1e17::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceAction_fn_1e17_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceAction_fn_1e17_vtable {
        destroy: __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_0,
        delete: __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
) {
    __shared_ptr_emplace_OnceImpl_usize_97bf::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
) {
    __shared_ptr_emplace_OnceImpl_usize_97bf::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
) {
    __shared_ptr_emplace_OnceImpl_usize_97bf::__Cr___on_zero_shared_c0374(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceImpl_usize_97bf,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
) {
    __shared_ptr_emplace_OnceImpl_usize_97bf::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_OnceImpl_usize_97bf_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_OnceImpl_usize_97bf_vtable {
        destroy: __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_0,
        delete: __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_0(p0: *mut __shared_ptr_emplace<DeleteNative, 1>) {
    __shared_ptr_emplace::<DeleteNative, 1>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_1(p0: *mut __shared_ptr_emplace<DeleteNative, 1>) {
    __shared_ptr_emplace::<DeleteNative, 1>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_2(p0: *mut __shared_ptr_emplace<DeleteNative, 1>) {
    __shared_ptr_emplace::<DeleteNative, 1>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_3(
    p0: *const __shared_ptr_emplace<DeleteNative, 1>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_4(p0: *mut __shared_ptr_emplace<DeleteNative, 1>) {
    __shared_ptr_emplace::<DeleteNative, 1>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_DeleteNative_c9db_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_DeleteNative_c9db_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_DeleteNative_c9db_vtable {
        destroy: __shared_ptr_emplace_DeleteNative_c9db_VTABLE_0,
        delete: __shared_ptr_emplace_DeleteNative_c9db_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_DeleteNative_c9db_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_DeleteNative_c9db_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_DeleteNative_c9db_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_0(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>,
) {
    __shared_ptr_emplace::<MockPlatform_MockForegroundTaskRunner, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_1(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>,
) {
    __shared_ptr_emplace::<MockPlatform_MockForegroundTaskRunner, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_2(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>,
) {
    __shared_ptr_emplace::<MockPlatform_MockForegroundTaskRunner, 16>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_3(
    p0: *const __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_4(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>,
) {
    __shared_ptr_emplace::<MockPlatform_MockForegroundTaskRunner, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_e102_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_e102_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_e102_vtable {
            destroy: __shared_ptr_emplace_e102_VTABLE_0,
            delete: __shared_ptr_emplace_e102_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_e102_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_e102_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_e102_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_0(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_1(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_2(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>::__Cr___on_zero_shared_3fe77(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_3(
    p0: *const __shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_4(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_MockTaskRunner_f6a6_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_MockTaskRunner_f6a6_vtable {
        destroy: __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_0,
        delete: __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_0(p0: *mut __shared_ptr_emplace<DeleteCounter, 8>) {
    __shared_ptr_emplace::<DeleteCounter, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_1(p0: *mut __shared_ptr_emplace<DeleteCounter, 8>) {
    __shared_ptr_emplace::<DeleteCounter, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_2(p0: *mut __shared_ptr_emplace<DeleteCounter, 8>) {
    __shared_ptr_emplace::<DeleteCounter, 8>::__Cr___on_zero_shared_434dd(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_3(
    p0: *const __shared_ptr_emplace<DeleteCounter, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_4(p0: *mut __shared_ptr_emplace<DeleteCounter, 8>) {
    __shared_ptr_emplace::<DeleteCounter, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_DeleteCounter_22f4_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_DeleteCounter_22f4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_DeleteCounter_22f4_vtable {
        destroy: __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_0,
        delete: __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_0(p0: *mut __shared_ptr_emplace<WithSharedManagedTag, 4>) {
    __shared_ptr_emplace::<WithSharedManagedTag, 4>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_1(p0: *mut __shared_ptr_emplace<WithSharedManagedTag, 4>) {
    __shared_ptr_emplace::<WithSharedManagedTag, 4>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_2(p0: *mut __shared_ptr_emplace<WithSharedManagedTag, 4>) {
    __shared_ptr_emplace::<WithSharedManagedTag, 4>::__Cr___on_zero_shared_4427f(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_3(
    p0: *const __shared_ptr_emplace<WithSharedManagedTag, 4>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_4(p0: *mut __shared_ptr_emplace<WithSharedManagedTag, 4>) {
    __shared_ptr_emplace::<WithSharedManagedTag, 4>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_2e6a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_2e6a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_2e6a_vtable {
            destroy: __shared_ptr_emplace_2e6a_VTABLE_0,
            delete: __shared_ptr_emplace_2e6a_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_2e6a_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_2e6a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_2e6a_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_0(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_1(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_2(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>::__Cr___on_zero_shared_37e09(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_3(
    p0: *const __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_4(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_MockTaskRunner_605d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_MockTaskRunner_605d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_MockTaskRunner_605d_vtable {
        destroy: __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_0,
        delete: __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_0(
    p0: *mut __shared_ptr_emplace<CompileResolver, 40>,
) {
    __shared_ptr_emplace::<CompileResolver, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_1(
    p0: *mut __shared_ptr_emplace<CompileResolver, 40>,
) {
    __shared_ptr_emplace::<CompileResolver, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_2(
    p0: *mut __shared_ptr_emplace<CompileResolver, 40>,
) {
    __shared_ptr_emplace::<CompileResolver, 40>::__Cr___on_zero_shared_50654(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_3(
    p0: *const __shared_ptr_emplace<CompileResolver, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_4(
    p0: *mut __shared_ptr_emplace<CompileResolver, 40>,
) {
    __shared_ptr_emplace::<CompileResolver, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_CompileResolver_b6fb_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_CompileResolver_b6fb_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_CompileResolver_b6fb_vtable {
        destroy: __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_0,
        delete: __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_0(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockTaskRunner, 136>,
) {
    __shared_ptr_emplace::<MockPlatform_MockTaskRunner, 136>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_1(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockTaskRunner, 136>,
) {
    __shared_ptr_emplace::<MockPlatform_MockTaskRunner, 136>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_2(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockTaskRunner, 136>,
) {
    __shared_ptr_emplace::<MockPlatform_MockTaskRunner, 136>::__Cr___on_zero_shared_d047d(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_3(
    p0: *const __shared_ptr_emplace<MockPlatform_MockTaskRunner, 136>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_4(
    p0: *mut __shared_ptr_emplace<MockPlatform_MockTaskRunner, 136>,
) {
    __shared_ptr_emplace::<MockPlatform_MockTaskRunner, 136>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_MockTaskRunner_68a3_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_MockTaskRunner_68a3_vtable {
        destroy: __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_0,
        delete: __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_0(
    p0: *mut __shared_ptr_emplace<
        crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
        64,
    >,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>::dtor(
        p0,
    )
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_1(
    p0: *mut __shared_ptr_emplace<
        crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
        64,
    >,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>::dtor(
        p0,
    );
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_2(
    p0: *mut __shared_ptr_emplace<
        crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
        64,
    >,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>::__Cr___on_zero_shared_60bb9(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_3(
    p0: *const __shared_ptr_emplace<
        crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
        64,
    >,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_4(
    p0: *mut __shared_ptr_emplace<
        crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
        64,
    >,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_MockTaskRunner_a44e_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_MockTaskRunner_a44e_vtable {
        destroy: __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_0,
        delete: __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_0(p0: *mut __shared_ptr_emplace<TestResolver, 40>) {
    __shared_ptr_emplace::<TestResolver, 40>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_1(p0: *mut __shared_ptr_emplace<TestResolver, 40>) {
    __shared_ptr_emplace::<TestResolver, 40>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_2(p0: *mut __shared_ptr_emplace<TestResolver, 40>) {
    __shared_ptr_emplace::<TestResolver, 40>::__Cr___on_zero_shared_4cbcf(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_3(
    p0: *const __shared_ptr_emplace<TestResolver, 40>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_4(p0: *mut __shared_ptr_emplace<TestResolver, 40>) {
    __shared_ptr_emplace::<TestResolver, 40>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_TestResolver_86cc_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_TestResolver_86cc_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_TestResolver_86cc_vtable {
        destroy: __shared_ptr_emplace_TestResolver_86cc_VTABLE_0,
        delete: __shared_ptr_emplace_TestResolver_86cc_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_TestResolver_86cc_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_TestResolver_86cc_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_TestResolver_86cc_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_0(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_1(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_2(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>::__Cr___on_zero_shared_07086(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_3(
    p0: *const __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_4(
    p0: *mut __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
) {
    __shared_ptr_emplace::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_TestResolver_e693_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_TestResolver_e693_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_TestResolver_e693_vtable {
        destroy: __shared_ptr_emplace_TestResolver_e693_VTABLE_0,
        delete: __shared_ptr_emplace_TestResolver_e693_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_TestResolver_e693_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_TestResolver_e693_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_TestResolver_e693_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_0(p0: *mut __shared_ptr_emplace<EmptyResolver, 8>) {
    __shared_ptr_emplace::<EmptyResolver, 8>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_1(p0: *mut __shared_ptr_emplace<EmptyResolver, 8>) {
    __shared_ptr_emplace::<EmptyResolver, 8>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_2(p0: *mut __shared_ptr_emplace<EmptyResolver, 8>) {
    __shared_ptr_emplace::<EmptyResolver, 8>::__Cr___on_zero_shared_bcbbf(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_3(
    p0: *const __shared_ptr_emplace<EmptyResolver, 8>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_4(p0: *mut __shared_ptr_emplace<EmptyResolver, 8>) {
    __shared_ptr_emplace::<EmptyResolver, 8>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_EmptyResolver_1b3a_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_EmptyResolver_1b3a_vtable {
        destroy: __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_0,
        delete: __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_0(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 80>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 80>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_1(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 80>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 80>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_2(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 80>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 80>::__Cr___on_zero_shared_ca19d(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_3(
    p0: *const __shared_ptr_emplace<MetricsRecorder, 80>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_4(
    p0: *mut __shared_ptr_emplace<MetricsRecorder, 80>,
) {
    __shared_ptr_emplace::<MetricsRecorder, 80>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_MetricsRecorder_be78_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_MetricsRecorder_be78_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_MetricsRecorder_be78_vtable {
        destroy: __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_0,
        delete: __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_0(
    p0: *mut __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>,
) {
    __shared_ptr_emplace::<WasmCompileHelper_TestResolver, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_1(
    p0: *mut __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>,
) {
    __shared_ptr_emplace::<WasmCompileHelper_TestResolver, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_2(
    p0: *mut __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>,
) {
    __shared_ptr_emplace::<WasmCompileHelper_TestResolver, 16>::__Cr___on_zero_shared_8030c(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_3(
    p0: *const __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_4(
    p0: *mut __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>,
) {
    __shared_ptr_emplace::<WasmCompileHelper_TestResolver, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_TestResolver_8383_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_TestResolver_8383_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_TestResolver_8383_vtable {
        destroy: __shared_ptr_emplace_TestResolver_8383_VTABLE_0,
        delete: __shared_ptr_emplace_TestResolver_8383_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_TestResolver_8383_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_TestResolver_8383_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_TestResolver_8383_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_c90dc(
        this: *mut Self,
        __a: allocator<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
        __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>, DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>(allocator::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_c2af6(this: *mut Self, __a: allocator<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>, __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>, ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>(allocator::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_a5acc(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>, ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>(allocator::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_5dc50(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>, ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>(allocator::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl
    __shared_ptr_emplace<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_0c6cc(
        this: *mut Self,
        __a: allocator<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        >,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e.0.0.slots as *const rt::Table;
        allocator_traits::<
            allocator<
                ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
            >,
        >::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<
                ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
            >,
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        >(
            allocator::<
                ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_02fbf(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>, ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>(allocator::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_5c201(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>, ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>(allocator::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_2d7b9(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>, ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>(allocator::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_fd812(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>, ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>(allocator::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_88556(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093.0.0.slots as *const rt::Table;
        allocator_traits::<
            allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
        >::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        >(
            allocator::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_0b1e9(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317.0.0.slots as *const rt::Table;
        allocator_traits::<
            allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
        >::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        >(
            allocator::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_22c95(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf.0.0.slots as *const rt::Table;
        allocator_traits::<
            allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
        >::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        >(
            allocator::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_f03ea(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439>,
        __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff.0.0.slots as *const rt::Table;
        allocator_traits::<
            allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439>,
        >::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439>,
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        >(
            allocator::<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl
    __shared_ptr_emplace<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >
{
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_15d1b(
        this: *mut Self,
        __a: allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445>,
        __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7.0.0.slots as *const rt::Table;
        allocator_traits::<
            allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445>,
        >::__Cr_construct_T_T_T_361_5c3b5::<
            allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445>,
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        >(
            allocator::<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<TestPlatform, 24> {
    #[inline]
    pub unsafe fn ctor_04ed(
        this: *mut Self,
        __a: allocator<TestPlatform>,
        __args: *mut unique_ptr_DelegatingTracingController,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestPlatform_38ed_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<TestPlatform>>::construct_TestPlatform_e2fe(
            allocator::<TestPlatform> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<tuple_bool_bool, 2> {
    #[inline]
    pub unsafe fn ctor_bool_ref_bool_ref(
        this: *mut Self,
        __a: allocator<tuple_bool_bool>,
        __args: bool,
        __args_3: bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_bool_bool>>::construct_tuple_bool_bool_e185(
            allocator::<tuple_bool_bool> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<tuple_i32_TestCaseData, 32> {
    #[inline]
    pub unsafe fn ctor_i32_ref_TestCaseData_ref(
        this: *mut Self,
        __a: allocator<tuple_i32_TestCaseData>,
        __args: i32,
        __args_3: *const TestCaseData,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_1b76_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_i32_TestCaseData>>::construct_bc89(
            allocator::<tuple_i32_TestCaseData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<tuple_d5eb, 3> {
    #[inline]
    pub unsafe fn ctor_61a4(
        this: *mut Self,
        __a: allocator<tuple_d5eb>,
        __args: MachineRepresentation,
        __args_3: tuple_016c,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_b5db_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_d5eb>>::construct_00a3(
            allocator::<tuple_d5eb> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<tuple_ce01, 3> {
    #[inline]
    pub unsafe fn ctor_c26a(
        this: *mut Self,
        __a: allocator<tuple_ce01>,
        __args: MachineRepresentation,
        __args_3: MachineType,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_4d27_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_ce01>>::construct_a1dd(
            allocator::<tuple_ce01> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<tuple_016c, 2> {
    #[inline]
    pub unsafe fn ctor_247e(
        this: *mut Self,
        __a: allocator<tuple_016c>,
        __args: MachineRepresentation,
        __args_3: WriteBarrierKind,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_8bbb_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_016c>>::construct_de21(
            allocator::<tuple_016c> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<tuple_ParameterType_i32, 8> {
    #[inline]
    pub unsafe fn ctor_ParameterType_ref_i32_ref(
        this: *mut Self,
        __a: allocator<tuple_ParameterType_i32>,
        __args: ParameterType,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_f34a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_ParameterType_i32>>::construct_1d0d(
            allocator::<tuple_ParameterType_i32> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8> {
    #[inline]
    pub unsafe fn ctor_ValueType_ref_ca5a(
        this: *mut Self,
        __a: allocator<tuple_ValueType_bool_SharedFlag>,
        __args: ValueType,
        __args_3: bool,
        __args_4: StrongAlias<SharedFlagTag, bool>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_33cf_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_ValueType_bool_SharedFlag>>::construct_f2a4(
            allocator::<tuple_ValueType_bool_SharedFlag> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace<tuple_ValueType_SharedFlag, 8> {
    #[inline]
    pub unsafe fn ctor_ValueType_ref_SharedFlag_ref(
        this: *mut Self,
        __a: allocator<tuple_ValueType_SharedFlag>,
        __args: ValueType,
        __args_3: StrongAlias<SharedFlagTag, bool>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_9193_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<tuple_ValueType_SharedFlag>>::construct_3d3d(
            allocator::<tuple_ValueType_SharedFlag> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace<testing_OnceAction_fn_b5201, 32> {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_cdef8(
        this: *mut Self,
        __a: allocator<testing_OnceAction_fn_b5201>,
        __args: *mut testing_OnceAction_fn_b5201,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<testing_OnceAction_fn_b5201>>::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_830e1(allocator::<testing_OnceAction_fn_b5201> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a730d(this: *mut Self) {
        allocator_traits::<allocator<testing_OnceAction_fn_b5201>>::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_f2c15(allocator::<testing_OnceAction_fn_b5201> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_OnceAction_fn_3e31 {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_c9960(
        this: *mut Self,
        __a: allocator<OnceAction<__Cr_function_7c2b3<usize>>>,
        __args: *mut OnceAction<__Cr_function_7c2b3<usize>>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_a5e62::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_94010(allocator::<OnceAction<__Cr_function_7c2b3<usize>>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_1b4d9(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_a5e62::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_5f9ef(allocator::<OnceAction<__Cr_function_7c2b3<usize>>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_OnceAction_fn_6654 {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_adaa8(
        this: *mut Self,
        __a: allocator<OnceAction<__Cr_function_fn_ccfbc>>,
        __args: *mut OnceAction<__Cr_function_fn_ccfbc>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_6654_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_551fb::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_21d6a(allocator::<OnceAction<__Cr_function_fn_ccfbc>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_ce6a6(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_551fb::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_5d67b(allocator::<OnceAction<__Cr_function_fn_ccfbc>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_OnceAction_fn_e0c9 {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_fd5e0(
        this: *mut Self,
        __a: allocator<OnceAction<__Cr_function_fn_1027a>>,
        __args: *mut OnceAction<__Cr_function_fn_1027a>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_51bbe(allocator::<OnceAction<__Cr_function_fn_1027a>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_29048(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_46bbd(allocator::<OnceAction<__Cr_function_fn_1027a>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_88de {
    #[inline]
    pub unsafe fn ctor_bda1(
        this: *mut Self,
        __a: allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>>,
        __args: OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_88de_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_39ba::__Cr_construct_T_T_T_361_e8859(
            allocator::<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>> {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1cdc {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_8c6a4(
        this: *mut Self,
        __a: allocator<OnceAction<__Cr_function_fn_96194>>,
        __args: *mut OnceAction<__Cr_function_fn_96194>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_2695a::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_d782f(allocator::<OnceAction<__Cr_function_fn_96194>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_9f295(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_2695a::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_5b37a(allocator::<OnceAction<__Cr_function_fn_96194>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_OnceAction_fn_c866 {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_22077(
        this: *mut Self,
        __a: allocator<OnceAction<__Cr_function_fn_3eedd>>,
        __args: *mut OnceAction<__Cr_function_fn_3eedd>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_c866_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_51569::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_dfb9a(allocator::<OnceAction<__Cr_function_fn_3eedd>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_332f4(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_51569::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_f52d3(allocator::<OnceAction<__Cr_function_fn_3eedd>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32> {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_845ab(
        this: *mut Self,
        __a: allocator<testing_OnceAction_fn_a9deb>,
        __args: *mut testing_OnceAction_fn_a9deb,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_d780_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<testing_OnceAction_fn_a9deb>>::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_d383c(allocator::<testing_OnceAction_fn_a9deb> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_3b8f0(this: *mut Self) {
        allocator_traits::<allocator<testing_OnceAction_fn_a9deb>>::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_0b695(allocator::<testing_OnceAction_fn_a9deb> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16> {
    #[inline]
    pub unsafe fn ctor_ad8c(
        this: *mut Self,
        __a: allocator<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
        __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_5a6a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>>::__Cr_construct_T_T_T_361_e8859(allocator::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1e17 {
    #[inline]
    pub unsafe fn __Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_aac10(
        this: *mut Self,
        __a: allocator<OnceAction<__Cr_function_fn_d0930>>,
        __args: *mut OnceAction<__Cr_function_fn_d0930>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_054af::__Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_2fe6f(allocator::<OnceAction<__Cr_function_fn_d0930>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_2550f(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_054af::__Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_4a104(allocator::<OnceAction<__Cr_function_fn_d0930>> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_OnceImpl_usize_97bf {
    #[inline]
    pub unsafe fn ctor_OnceImpl_usize(
        this: *mut Self,
        __a: allocator_OnceImpl_usize,
        __args: ReturnAction_OnceImpl<i32, usize>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator_OnceImpl_usize>::construct_OnceImpl_usize_OnceImpl_usize_0(
            allocator_OnceImpl_usize { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_c0374(this: *mut Self) {
        allocator_traits::<allocator_OnceImpl_usize>::destroy_OnceImpl_usize_0(
            allocator_OnceImpl_usize { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<DeleteNative, 1> {
    #[inline]
    pub unsafe fn ctor_allocator_DeleteNative(this: *mut Self, __a: allocator<DeleteNative>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_DeleteNative_c9db_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DeleteNative>>::__Cr_construct_T_T_361_564e9::<DeleteNative>(
            allocator::<DeleteNative> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16> {
    #[inline]
    pub unsafe fn ctor_MockPlatform_ptr(
        this: *mut Self,
        __a: allocator<MockPlatform_MockForegroundTaskRunner>,
        __args: *mut MockPlatform,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_e102_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<MockPlatform_MockForegroundTaskRunner>>::construct_339a(
            allocator::<MockPlatform_MockForegroundTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_MockTaskRunner_136_544ac(
        this: *mut Self,
        __a: allocator<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>>::__Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_89421(allocator::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_3fe77(this: *mut Self) {
        allocator_traits::<allocator<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>>::__Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_fcd09(allocator::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<DeleteCounter, 8> {
    #[inline]
    pub unsafe fn ctor_i32_ptr(this: *mut Self, __a: allocator<DeleteCounter>, __args: *mut i32) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DeleteCounter_22f4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DeleteCounter>>::construct_DeleteCounter_i32_ptr_0(
            allocator::<DeleteCounter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_434dd(this: *mut Self) {
        allocator_traits::<allocator<DeleteCounter>>::destroy_DeleteCounter_0(
            allocator::<DeleteCounter> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<WithSharedManagedTag, 4> {
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, __a: allocator<WithSharedManagedTag>, __args: i32) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_2e6a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WithSharedManagedTag>>::construct_WithSharedManagedTag_i32_0(
            allocator::<WithSharedManagedTag> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_MockTaskRunner_136_2b529(
        this: *mut Self,
        __a: allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_605d_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>>::__Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_20894(allocator::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_37e09(this: *mut Self) {
        allocator_traits::<allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>>::__Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_3f971(allocator::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<CompileResolver, 40> {
    #[inline]
    pub unsafe fn ctor_293e(
        this: *mut Self,
        __a: allocator<CompileResolver>,
        __args: *mut CompilationStatus,
        __args_3: *mut string,
        __args_4: *mut Isolate,
        __args_5: *mut CppGCManaged_Ptr<NativeModule>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_CompileResolver_b6fb_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<CompileResolver>>::construct_CompileResolver_4337(
            allocator::<CompileResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_50654(this: *mut Self) {
        allocator_traits::<allocator<CompileResolver>>::destroy_CompileResolver_0(
            allocator::<CompileResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<MockPlatform_MockTaskRunner, 136> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_MockTaskRunner_136_d4468(
        this: *mut Self,
        __a: allocator<MockPlatform_MockTaskRunner>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<MockPlatform_MockTaskRunner>>::__Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_85c26(allocator::<MockPlatform_MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_d047d(this: *mut Self) {
        allocator_traits::<allocator<MockPlatform_MockTaskRunner>>::__Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_38b04(allocator::<MockPlatform_MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64> {
    #[inline]
    pub unsafe fn __Cr_ctor_allocator_MockTaskRunner_136_e54f9(
        this: *mut Self,
        __a: allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>>::__Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_82602(allocator::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_60bb9(this: *mut Self) {
        allocator_traits::<allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>>::__Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_f25ac(allocator::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32> {
    #[inline]
    pub unsafe fn ctor_atomic_i32_ptr(
        this: *mut Self,
        __a: allocator<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>,
        __args: *mut atomic_i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_e693_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>>::construct_TestResolver_atomic_i32_ptr_0(allocator::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_07086(this: *mut Self) {
        allocator_traits::<allocator<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>>::__Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_7d640(allocator::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<TestResolver, 40> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_396c(
        this: *mut Self,
        __a: allocator<TestResolver>,
        __args: *mut Isolate,
        __args_3: *mut CompilationState,
        __args_4: *mut string,
        __args_5: *mut Handle<WasmModuleObject>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_86cc_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<TestResolver>>::construct_TestResolver_aa03(
            allocator::<TestResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_4cbcf(this: *mut Self) {
        allocator_traits::<allocator<TestResolver>>::__Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_3f68a(allocator::<TestResolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<EmptyResolver, 8> {
    #[inline]
    pub unsafe fn ctor_allocator_EmptyResolver(this: *mut Self, __a: allocator<EmptyResolver>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<EmptyResolver>>::construct_EmptyResolver_0(
            allocator::<EmptyResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_bcbbf(this: *mut Self) {
        allocator_traits::<allocator<EmptyResolver>>::destroy_EmptyResolver_0(
            allocator::<EmptyResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<MetricsRecorder, 80> {
    #[inline]
    pub unsafe fn ctor_allocator_MetricsRecorder(this: *mut Self, __a: allocator<MetricsRecorder>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MetricsRecorder_be78_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<MetricsRecorder>>::construct_MetricsRecorder_0(
            allocator::<MetricsRecorder> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_ca19d(this: *mut Self) {
        allocator_traits::<allocator<MetricsRecorder>>::__Cr_destroy_MetricsRecorder_0_allocator_MetricsRecorder_ref_MetricsRecorder_p_6d1d1(allocator::<MetricsRecorder> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace<WasmCompileHelper_TestResolver, 16> {
    #[inline]
    pub unsafe fn ctor_allocator_TestResolver(this: *mut Self, __a: allocator<WasmCompileHelper_TestResolver>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_8383_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<WasmCompileHelper_TestResolver>>::construct_TestResolver_0(
            allocator::<WasmCompileHelper_TestResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_8030c(this: *mut Self) {
        allocator_traits::<allocator<WasmCompileHelper_TestResolver>>::__Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_26472(allocator::<WasmCompileHelper_TestResolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

impl shared_ptr_de95 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_bool_0(__p: *mut ParamGeneratorInterface<bool>) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_bool::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_15a0>()) as *mut __shared_ptr_pointer_15a0,
                __shared_ptr_pointer_15a0::new_ParamGeneratorInterface_bool_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_de95___shared_ptr_default_delete_f507),
                    rt::zeroed!(allocator<ParamGeneratorInterface<bool>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_ParamGeneratorInterface_bool::release(&raw mut hold);
        this
    }
}

impl shared_ptr_0604 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_i32_0(__p: *mut ParamGeneratorInterface<i32>) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_i32::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e81>()) as *mut __shared_ptr_pointer_2e81,
                __shared_ptr_pointer_2e81::new_ParamGeneratorInterface_i32_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_0604___shared_ptr_default_delete_5967),
                    rt::zeroed!(allocator<ParamGeneratorInterface<i32>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_ParamGeneratorInterface_i32::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_4027(__p: *mut ParamGeneratorInterface<i32>) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_i32::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e81>()) as *mut __shared_ptr_pointer_2e81,
                __shared_ptr_pointer_2e81::new_ParamGeneratorInterface_FunctionId_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_0604___shared_ptr_default_delete_5967),
                    rt::zeroed!(allocator<ParamGeneratorInterface<i32>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_ParamGeneratorInterface_i32::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_59ee(__p: *mut ParamGeneratorInterface<i32>) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_i32::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e81>()) as *mut __shared_ptr_pointer_2e81,
                __shared_ptr_pointer_2e81::new_ParamGeneratorInterface_ParameterType_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_0604___shared_ptr_default_delete_5967),
                    rt::zeroed!(allocator<ParamGeneratorInterface<i32>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_ParamGeneratorInterface_i32::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_920e(__p: *mut ParamGeneratorInterface<i32>) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_i32::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e81>()) as *mut __shared_ptr_pointer_2e81,
                __shared_ptr_pointer_2e81::new_ParamGeneratorInterface_TrapHandlerStyle_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_0604___shared_ptr_default_delete_5967),
                    rt::zeroed!(allocator<ParamGeneratorInterface<i32>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_ParamGeneratorInterface_i32::release(&raw mut hold);
        this
    }
}

impl shared_ptr_b022 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_path_0(__p: *mut ParamGeneratorInterface<path>) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_path::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_9dd7>()) as *mut __shared_ptr_pointer_9dd7,
                __shared_ptr_pointer_9dd7::new_ParamGeneratorInterface_path_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_b022___shared_ptr_default_delete_3659),
                    rt::zeroed!(allocator<ParamGeneratorInterface<path>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_ParamGeneratorInterface_path::release(&raw mut hold);
        this
    }
}

impl shared_ptr_34b6 {
    #[inline]
    pub unsafe fn new_0013(__p: *mut ParamGeneratorInterface<tuple_bool_bool>) -> Self {
        let mut hold = unique_ptr_83d7::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f210>()) as *mut __shared_ptr_pointer_f210,
                __shared_ptr_pointer_f210::new_ParamGeneratorInterface_tuple_bool_bool_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_34b6___shared_ptr_default_delete_1a02),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_bool_bool>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_83d7::release(&raw mut hold);
        this
    }
}

impl shared_ptr_ef2c {
    #[inline]
    pub unsafe fn new_bd9d(__p: *mut ParamGeneratorInterface<tuple_i32_TestCaseData>) -> Self {
        let mut hold = unique_ptr_d017::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_aade>()) as *mut __shared_ptr_pointer_aade,
                __shared_ptr_pointer_aade::new_ParamGeneratorInterface_tuple_i32_TestCaseData_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_ef2c___shared_ptr_default_delete_c0a8),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_i32_TestCaseData>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_d017::release(&raw mut hold);
        this
    }
}

impl shared_ptr_9389 {
    #[inline]
    pub unsafe fn new_8891(__p: *mut ParamGeneratorInterface<tuple_d5eb>) -> Self {
        let mut hold = unique_ptr_8381::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f51d>()) as *mut __shared_ptr_pointer_f51d,
                __shared_ptr_pointer_f51d::new_ParamGeneratorInterface_8772_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_9389___shared_ptr_default_delete_5456),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_d5eb>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_8381::release(&raw mut hold);
        this
    }
}

impl shared_ptr_297a {
    #[inline]
    pub unsafe fn new_cddc(__p: *mut ParamGeneratorInterface<tuple_ce01>) -> Self {
        let mut hold = unique_ptr_495e::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5f8f>()) as *mut __shared_ptr_pointer_5f8f,
                __shared_ptr_pointer_5f8f::new_ParamGeneratorInterface_99f5_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_297a___shared_ptr_default_delete_9fda),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_ce01>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_495e::release(&raw mut hold);
        this
    }
}

impl shared_ptr_db56 {
    #[inline]
    pub unsafe fn new_4349(__p: *mut ParamGeneratorInterface<tuple_016c>) -> Self {
        let mut hold = unique_ptr_fba2::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_6c58>()) as *mut __shared_ptr_pointer_6c58,
                __shared_ptr_pointer_6c58::new_ParamGeneratorInterface_9c79_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_db56___shared_ptr_default_delete_53e1),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_016c>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_fba2::release(&raw mut hold);
        this
    }
}

impl shared_ptr_49e9 {
    #[inline]
    pub unsafe fn new_8e9b(__p: *mut ParamGeneratorInterface<tuple_ParameterType_i32>) -> Self {
        let mut hold = __Cr_unique_ptr_ffb4_cffb4::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_cb1e>()) as *mut __shared_ptr_pointer_cb1e,
                __shared_ptr_pointer_cb1e::new_ParamGeneratorInterface_tuple_ParameterType_i32_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_49e9___shared_ptr_default_delete_3b5c),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_ParameterType_i32>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_ffb4_cffb4::release(&raw mut hold);
        this
    }
}

impl shared_ptr_0dfe {
    #[inline]
    pub unsafe fn new_3f9f(__p: *mut ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>) -> Self {
        let mut hold = unique_ptr_8094::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_62c3>()) as *mut __shared_ptr_pointer_62c3,
                __shared_ptr_pointer_62c3::new_ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_0dfe___shared_ptr_default_delete_a10e),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_ValueType_bool_SharedFlag>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_8094::release(&raw mut hold);
        this
    }
}

impl shared_ptr_fa03 {
    #[inline]
    pub unsafe fn new_3116(__p: *mut ParamGeneratorInterface<tuple_ValueType_SharedFlag>) -> Self {
        let mut hold = unique_ptr_2f6e::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_56bf>()) as *mut __shared_ptr_pointer_56bf,
                __shared_ptr_pointer_56bf::new_ParamGeneratorInterface_tuple_ValueType_SharedFlag_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_fa03___shared_ptr_default_delete_62c4),
                    rt::zeroed!(allocator<ParamGeneratorInterface<tuple_ValueType_SharedFlag>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_2f6e::release(&raw mut hold);
        this
    }
}

impl shared_ptr<ParamGeneratorInterface_SharedFlag, *const ParamGeneratorInterface_SharedFlag> {
    #[inline]
    pub unsafe fn new_7bf3(__p: *mut ParamGeneratorInterface_SharedFlag) -> Self {
        let mut hold = unique_ptr_9c50::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_bd4e>()) as *mut __shared_ptr_pointer_bd4e,
                __shared_ptr_pointer_bd4e::new_ParamGeneratorInterface_SharedFlag_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ParamGeneratorInterface_SharedFlag, ParamGeneratorInterface_SharedFlag>),
                    rt::zeroed!(allocator<ParamGeneratorInterface_SharedFlag>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_9c50::release(&raw mut hold);
        this
    }
}

impl shared_ptr_7843 {
    #[inline]
    pub unsafe fn new_5af9(__p: *mut ParamGeneratorInterface<FlagAndName>) -> Self {
        let mut hold = __Cr_unique_ptr_24bc_624bc::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_582a>()) as *mut __shared_ptr_pointer_582a,
                __shared_ptr_pointer_582a::new_ParamGeneratorInterface_FlagAndName_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_7843___shared_ptr_default_delete_4481),
                    rt::zeroed!(allocator<ParamGeneratorInterface<FlagAndName>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_24bc_624bc::release(&raw mut hold);
        this
    }
}

impl shared_ptr_e3c4 {
    #[inline]
    pub unsafe fn new_7af4(__p: *mut ParamGeneratorInterface<u8>) -> Self {
        let mut hold = unique_ptr_40a8::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b5dd>()) as *mut __shared_ptr_pointer_b5dd,
                __shared_ptr_pointer_b5dd::new_ParamGeneratorInterface_MachineRepresentation_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_e3c4___shared_ptr_default_delete_242e),
                    rt::zeroed!(allocator<ParamGeneratorInterface<u8>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_40a8::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_514f(__p: *mut ParamGeneratorInterface<u8>) -> Self {
        let mut hold = unique_ptr_40a8::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b5dd>()) as *mut __shared_ptr_pointer_b5dd,
                __shared_ptr_pointer_b5dd::new_ParamGeneratorInterface_WriteBarrierKind_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_e3c4___shared_ptr_default_delete_242e),
                    rt::zeroed!(allocator<ParamGeneratorInterface<u8>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_40a8::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn new_5374(__p: *mut ParamGeneratorInterface<u8>) -> Self {
        let mut hold = unique_ptr_40a8::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b5dd>()) as *mut __shared_ptr_pointer_b5dd,
                __shared_ptr_pointer_b5dd::new_ParamGeneratorInterface_AddressType_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_e3c4___shared_ptr_default_delete_242e),
                    rt::zeroed!(allocator<ParamGeneratorInterface<u8>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_40a8::release(&raw mut hold);
        this
    }
}

impl shared_ptr_c78c {
    #[inline]
    pub unsafe fn new_a739(__p: *mut ParamGeneratorInterface<MachineType>) -> Self {
        let mut hold = unique_ptr_213c::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_11f5>()) as *mut __shared_ptr_pointer_11f5,
                __shared_ptr_pointer_11f5::new_ParamGeneratorInterface_MachineType_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_c78c___shared_ptr_default_delete_73ab),
                    rt::zeroed!(allocator<ParamGeneratorInterface<MachineType>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_213c::release(&raw mut hold);
        this
    }
}

impl shared_ptr_f8e3 {
    #[inline]
    pub unsafe fn new_1612(__p: *mut ParamGeneratorInterface<MicrotaskQueueTestConfig>) -> Self {
        let mut hold = unique_ptr_5558::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_75da>()) as *mut __shared_ptr_pointer_75da,
                __shared_ptr_pointer_75da::new_ParamGeneratorInterface_MicrotaskQueueTestConfig_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_f8e3___shared_ptr_default_delete_2104),
                    rt::zeroed!(allocator<ParamGeneratorInterface<MicrotaskQueueTestConfig>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_5558::release(&raw mut hold);
        this
    }
}

impl shared_ptr_de19 {
    #[inline]
    pub unsafe fn new_98fd(__p: *mut ParamGeneratorInterface<ElementAccess>) -> Self {
        let mut hold = unique_ptr_608a::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1716>()) as *mut __shared_ptr_pointer_1716,
                __shared_ptr_pointer_1716::new_ParamGeneratorInterface_ElementAccess_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_de19___shared_ptr_default_delete_7034),
                    rt::zeroed!(allocator<ParamGeneratorInterface<ElementAccess>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_608a::release(&raw mut hold);
        this
    }
}

impl shared_ptr_4d50 {
    #[inline]
    pub unsafe fn new_2196(__p: *mut ParamGeneratorInterface<SharedOperator>) -> Self {
        let mut hold = unique_ptr_1b04::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ab88>()) as *mut __shared_ptr_pointer_ab88,
                __shared_ptr_pointer_ab88::__Cr_new_ParamGeneratorInterface_SharedOperator_ptr___sh_6508c(
                    __p,
                    rt::zeroed!(shared_ptr_4d50___shared_ptr_default_delete_c1ea),
                    rt::zeroed!(allocator<ParamGeneratorInterface<SharedOperator>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_1b04::release(&raw mut hold);
        this
    }
}

impl shared_ptr_1b88 {
    #[inline]
    pub unsafe fn new_dc2b(
        __p: *mut ParamGeneratorInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>,
    ) -> Self {
        let mut hold = unique_ptr_81af::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_46fa>()) as *mut __shared_ptr_pointer_46fa,
                __shared_ptr_pointer_46fa::__Cr_new_ParamGeneratorInterface_SharedOperator_ptr___sh_95c9a(
                    __p,
                    rt::zeroed!(shared_ptr_1b88___shared_ptr_default_delete_1ae4),
                    rt::zeroed!(
                        allocator<
                            ParamGeneratorInterface<
                                crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
                            >,
                        >
                    ),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_81af::release(&raw mut hold);
        this
    }
}

impl shared_ptr_af90 {
    #[inline]
    pub unsafe fn new_da01(__p: *mut ParamGeneratorInterface<PureOperator>) -> Self {
        let mut hold = __Cr_unique_ptr_ec37_8ec37::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f97a>()) as *mut __shared_ptr_pointer_f97a,
                __shared_ptr_pointer_f97a::new_ParamGeneratorInterface_PureOperator_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_af90___shared_ptr_default_delete_e9f0),
                    rt::zeroed!(allocator<ParamGeneratorInterface<PureOperator>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_ec37_8ec37::release(&raw mut hold);
        this
    }
}

impl shared_ptr_93ed {
    #[inline]
    pub unsafe fn new_e300(__p: *mut ParamGeneratorInterface<BinaryOperation>) -> Self {
        let mut hold = unique_ptr_b0b7::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_85f1>()) as *mut __shared_ptr_pointer_85f1,
                __shared_ptr_pointer_85f1::new_ParamGeneratorInterface_BinaryOperation_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_93ed___shared_ptr_default_delete_09ab),
                    rt::zeroed!(allocator<ParamGeneratorInterface<BinaryOperation>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_b0b7::release(&raw mut hold);
        this
    }
}

impl shared_ptr_c147 {
    #[inline]
    pub unsafe fn new_5b60(__p: *mut ParamGeneratorInterface<LoadWithToInt64Extension>) -> Self {
        let mut hold = unique_ptr_d0aa::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_0733>()) as *mut __shared_ptr_pointer_0733,
                __shared_ptr_pointer_0733::new_ParamGeneratorInterface_LoadWithToInt64Extension_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_c147___shared_ptr_default_delete_7fb2),
                    rt::zeroed!(allocator<ParamGeneratorInterface<LoadWithToInt64Extension>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_d0aa::release(&raw mut hold);
        this
    }
}

impl shared_ptr_acf5 {
    #[inline]
    pub unsafe fn new_7b50(__p: *mut ParamGeneratorInterface<MachInst2>) -> Self {
        let mut hold = unique_ptr_db3b::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1351>()) as *mut __shared_ptr_pointer_1351,
                __shared_ptr_pointer_1351::new_ParamGeneratorInterface_MachInst2_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_acf5___shared_ptr_default_delete_1910),
                    rt::zeroed!(allocator<ParamGeneratorInterface<MachInst2>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_db3b::release(&raw mut hold);
        this
    }
}

impl shared_ptr_aacc {
    #[inline]
    pub unsafe fn new_33ee(__p: *mut ParamGeneratorInterface<MemoryAccess>) -> Self {
        let mut hold = unique_ptr_7e0e::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_39f7>()) as *mut __shared_ptr_pointer_39f7,
                __shared_ptr_pointer_39f7::new_ParamGeneratorInterface_MemoryAccess_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_aacc___shared_ptr_default_delete_8c1a),
                    rt::zeroed!(allocator<ParamGeneratorInterface<MemoryAccess>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_7e0e::release(&raw mut hold);
        this
    }
}

impl shared_ptr_6082 {
    #[inline]
    pub unsafe fn new_e724(__p: *mut ParamGeneratorInterface<AddOrSub128>) -> Self {
        let mut hold = unique_ptr_7fa3::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5d3c>()) as *mut __shared_ptr_pointer_5d3c,
                __shared_ptr_pointer_5d3c::new_ParamGeneratorInterface_AddOrSub128_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_6082___shared_ptr_default_delete_b187),
                    rt::zeroed!(allocator<ParamGeneratorInterface<AddOrSub128>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_7fa3::release(&raw mut hold);
        this
    }
}

impl shared_ptr_7204 {
    #[inline]
    pub unsafe fn new_a860(__p: *mut ParamGeneratorInterface<ArchShuffle>) -> Self {
        let mut hold = unique_ptr_e2bd::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_eb79>()) as *mut __shared_ptr_pointer_eb79,
                __shared_ptr_pointer_eb79::new_ParamGeneratorInterface_ArchShuffle_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_7204___shared_ptr_default_delete_017e),
                    rt::zeroed!(allocator<ParamGeneratorInterface<ArchShuffle>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_e2bd::release(&raw mut hold);
        this
    }
}

impl shared_ptr_5cdb {
    #[inline]
    pub unsafe fn new_b510(__p: *mut ParamGeneratorInterface<BoundedLoop>) -> Self {
        let mut hold = unique_ptr_0642::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_a014>()) as *mut __shared_ptr_pointer_a014,
                __shared_ptr_pointer_a014::new_ParamGeneratorInterface_BoundedLoop_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_5cdb___shared_ptr_default_delete_589e),
                    rt::zeroed!(allocator<ParamGeneratorInterface<BoundedLoop>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_0642::release(&raw mut hold);
        this
    }
}

impl shared_ptr_0fa3 {
    #[inline]
    pub unsafe fn new_06e4(__p: *mut ParamGeneratorInterface<BoundedPartialLoop>) -> Self {
        let mut hold = unique_ptr_6f3c::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_83f6>()) as *mut __shared_ptr_pointer_83f6,
                __shared_ptr_pointer_83f6::new_ParamGeneratorInterface_BoundedPartialLoop_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_0fa3___shared_ptr_default_delete_4d07),
                    rt::zeroed!(allocator<ParamGeneratorInterface<BoundedPartialLoop>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_6f3c::release(&raw mut hold);
        this
    }
}

impl shared_ptr_d655 {
    #[inline]
    pub unsafe fn new_2f5c(__p: *mut ParamGeneratorInterface<OverflowBinopOp>) -> Self {
        let mut hold = __Cr_unique_ptr_eb17_4eb17::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b49a>()) as *mut __shared_ptr_pointer_b49a,
                __shared_ptr_pointer_b49a::new_ParamGeneratorInterface_OverflowBinopOp_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_d655___shared_ptr_default_delete_0d4d),
                    rt::zeroed!(allocator<ParamGeneratorInterface<OverflowBinopOp>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_eb17_4eb17::release(&raw mut hold);
        this
    }
}

impl shared_ptr_ccf1 {
    #[inline]
    pub unsafe fn new_f7f1(__p: *mut ParamGeneratorInterface<ShuffleWithZeroInput>) -> Self {
        let mut hold = unique_ptr_3f21::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_6bd7>()) as *mut __shared_ptr_pointer_6bd7,
                __shared_ptr_pointer_6bd7::new_ParamGeneratorInterface_ShuffleWithZeroInput_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_ccf1___shared_ptr_default_delete_d73a),
                    rt::zeroed!(allocator<ParamGeneratorInterface<ShuffleWithZeroInput>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_3f21::release(&raw mut hold);
        this
    }
}

impl shared_ptr_5efa {
    #[inline]
    pub unsafe fn new_8abb(__p: *mut ParamGeneratorInterface<SwizzleConstants>) -> Self {
        let mut hold = __Cr_unique_ptr_57f4_88a6613dd46d57f4::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_0c07>()) as *mut __shared_ptr_pointer_0c07,
                __shared_ptr_pointer_0c07::new_ParamGeneratorInterface_SwizzleConstants_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_5efa___shared_ptr_default_delete_4919),
                    rt::zeroed!(allocator<ParamGeneratorInterface<SwizzleConstants>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_57f4_88a6613dd46d57f4::release(&raw mut hold);
        this
    }
}

impl shared_ptr_3c02 {
    #[inline]
    pub unsafe fn new_d803(__p: *mut ParamGeneratorInterface<TestCaseData>) -> Self {
        let mut hold = unique_ptr_a75f::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_311e>()) as *mut __shared_ptr_pointer_311e,
                __shared_ptr_pointer_311e::new_ParamGeneratorInterface_TestCaseData_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_3c02___shared_ptr_default_delete_e22c),
                    rt::zeroed!(allocator<ParamGeneratorInterface<TestCaseData>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_a75f::release(&raw mut hold);
        this
    }
}

impl shared_ptr_07b1 {
    #[inline]
    pub unsafe fn new_68ab(__p: *mut ParamGeneratorInterface<CompileType>) -> Self {
        let mut hold = __Cr_unique_ptr_9f94_99f94::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_7e9c>()) as *mut __shared_ptr_pointer_7e9c,
                __shared_ptr_pointer_7e9c::new_ParamGeneratorInterface_CompileType_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_07b1___shared_ptr_default_delete_676d),
                    rt::zeroed!(allocator<ParamGeneratorInterface<CompileType>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_9f94_99f94::release(&raw mut hold);
        this
    }
}

impl shared_ptr_d886 {
    #[inline]
    pub unsafe fn new_fabb(__p: *mut ParamGeneratorInterface<ValueType>) -> Self {
        let mut hold = unique_ptr_7438::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_a96f>()) as *mut __shared_ptr_pointer_a96f,
                __shared_ptr_pointer_a96f::new_ParamGeneratorInterface_ValueType_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_d886___shared_ptr_default_delete_f40d),
                    rt::zeroed!(allocator<ParamGeneratorInterface<ValueType>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_7438::release(&raw mut hold);
        this
    }
}

impl shared_ptr<RE, *const RE> {
    #[inline]
    pub unsafe fn new_const_RE_0(__p: *const RE) -> Self {
        let mut hold = __Cr_unique_ptr_b9cf3::<RE>::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_const_RE_ptr_636d>())
                    as *mut __shared_ptr_pointer_const_RE_ptr_636d,
                __shared_ptr_pointer_const_RE_ptr_636d::new_RE_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<RE, RE>),
                    rt::zeroed!(allocator<RE>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_b9cf3::<RE>::release(&raw mut hold);
        this
    }
}

impl shared_ptr<i32, *mut i32> {
    #[inline]
    pub unsafe fn new_i32_0(__p: *mut i32) -> Self {
        let mut hold = unique_ptr_i32::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_i32_ptr_5ba0>())
                    as *mut __shared_ptr_pointer_i32_ptr_5ba0,
                __shared_ptr_pointer_i32_ptr_5ba0::new_i32_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<i32, i32>),
                    rt::zeroed!(allocator<i32>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_i32::release(&raw mut hold);
        this
    }
}

impl shared_ptr<ExpectationBase, *mut ExpectationBase> {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_ea49a(
        __p: *mut internal_TypedExpectation_fn_0a38c,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_efdd1::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f2a8>()) as *mut __shared_ptr_pointer_f2a8,
                __shared_ptr_pointer_f2a8::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_f8fd2(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_0a38c>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_0a38c>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_efdd1::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_6bbcf(
        __p: *mut internal_TypedExpectation_fn_4ad7a,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_65219::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5eb3>()) as *mut __shared_ptr_pointer_5eb3,
                __shared_ptr_pointer_5eb3::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_93bbf(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_4ad7a>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_4ad7a>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_65219::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_0f369(
        __p: *mut internal_TypedExpectation_fn_40b6e,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_736fd::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ddd8>()) as *mut __shared_ptr_pointer_ddd8,
                __shared_ptr_pointer_ddd8::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_d0d41(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_40b6e>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_40b6e>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_736fd::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d4a18(
        __p: *mut internal_TypedExpectation_fn_bd0b6,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_6f48b::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_848e>()) as *mut __shared_ptr_pointer_848e,
                __shared_ptr_pointer_848e::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_90821(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_bd0b6>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_bd0b6>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_6f48b::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_2a618(
        __p: *mut internal_TypedExpectation_fn_e88a1,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_f0b9c::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b9f4>()) as *mut __shared_ptr_pointer_b9f4,
                __shared_ptr_pointer_b9f4::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_b998e(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e88a1>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_e88a1>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_f0b9c::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_b57d7(
        __p: *mut internal_TypedExpectation_fn_51e9f,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_8d3e7::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_621a>()) as *mut __shared_ptr_pointer_621a,
                __shared_ptr_pointer_621a::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_d9871(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_51e9f>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_51e9f>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_8d3e7::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_3f902(
        __p: *mut internal_TypedExpectation_fn_e2b09,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_977bf::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_11b2>()) as *mut __shared_ptr_pointer_11b2,
                __shared_ptr_pointer_11b2::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_7fe64(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_e2b09>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_e2b09>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_977bf::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_9d9b2(
        __p: *mut internal_TypedExpectation_fn_f1f5f,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_b38c9::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1927>()) as *mut __shared_ptr_pointer_1927,
                __shared_ptr_pointer_1927::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_4f4b6(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_f1f5f>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_f1f5f>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_b38c9::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_20e5b(
        __p: *mut internal_TypedExpectation_fn_a107c,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_c0918::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_209e>()) as *mut __shared_ptr_pointer_209e,
                __shared_ptr_pointer_209e::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_6d8e6(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_a107c>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_a107c>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_c0918::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_1388c(
        __p: *mut internal_TypedExpectation_fn_93854,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_c9c8d::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5204>()) as *mut __shared_ptr_pointer_5204,
                __shared_ptr_pointer_5204::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_dd8b3(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_93854>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_93854>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_c9c8d::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_7df42(
        __p: *mut internal_TypedExpectation_fn_288ca,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_81e51::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_71f7>()) as *mut __shared_ptr_pointer_71f7,
                __shared_ptr_pointer_71f7::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_5691d(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_288ca>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_288ca>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_81e51::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_1da2f(
        __p: *mut internal_TypedExpectation_fn_94e9d,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_585c6::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e97a>()) as *mut __shared_ptr_pointer_e97a,
                __shared_ptr_pointer_e97a::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_68754(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_94e9d>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_94e9d>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_585c6::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_82c17(
        __p: *mut internal_TypedExpectation_fn_466db,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_88059::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ef66>()) as *mut __shared_ptr_pointer_ef66,
                __shared_ptr_pointer_ef66::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_db540(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_466db>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_466db>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_88059::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d5b7f(
        __p: *mut internal_TypedExpectation_fn_d81f1,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_87738::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e423>()) as *mut __shared_ptr_pointer_e423,
                __shared_ptr_pointer_e423::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_ff22f(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_d81f1>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_d81f1>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_87738::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d54b2(
        __p: *mut internal_TypedExpectation_fn_2d598,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_b61f6::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_52b6>()) as *mut __shared_ptr_pointer_52b6,
                __shared_ptr_pointer_52b6::__Cr_new_TypedExpectation_fn_ptr___shared_ptr_default_de_92f91(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ExpectationBase, internal_TypedExpectation_fn_2d598>),
                    rt::zeroed!(allocator<internal_TypedExpectation_fn_2d598>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TypedExpectation_fn_b61f6::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_32115 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_9e40f(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_4372e::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_49c9>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_49c9,
                __shared_ptr_pointer_TestInfo_ptr_49c9::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_913f3(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873),
                    rt::zeroed!(__Cr_allocator_TestInfo_2a370),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_4372e::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_48e9b {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_2cd00(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeVerifierForbiddenRuntimeFunctionTest, Runtime_FunctionId>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_cd4a8::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_92c2>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_92c2,
                __shared_ptr_pointer_TestInfo_ptr_92c2::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_1b2a6(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b),
                    rt::zeroed!(__Cr_allocator_TestInfo_02f6d),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_cd4a8::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_a4087 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_6692a(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_ae222::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_90b2>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_90b2,
                __shared_ptr_pointer_TestInfo_ptr_90b2::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_9952d(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145),
                    rt::zeroed!(__Cr_allocator_TestInfo_8421e),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_ae222::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_ace03 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_9c7b9(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_f13d2::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_82e9>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_82e9,
                __shared_ptr_pointer_TestInfo_ptr_82e9::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_fa4d0(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da),
                    rt::zeroed!(__Cr_allocator_TestInfo_5a27d),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_f13d2::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_e1c50 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_59483(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a1bea::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_a2ec>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_a2ec,
                __shared_ptr_pointer_TestInfo_ptr_a2ec::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_fcd0a(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2),
                    rt::zeroed!(__Cr_allocator_TestInfo_f7635),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_a1bea::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_e090a {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_33a5b(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_fbf14::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_ac00>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_ac00,
                __shared_ptr_pointer_TestInfo_ptr_ac00::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_90ecb(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025),
                    rt::zeroed!(__Cr_allocator_TestInfo_e8c84),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_fbf14::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_70141 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_a95c2(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            JSSharedOperatorTest,
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_1f819::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_ba8d>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_ba8d,
                __shared_ptr_pointer_TestInfo_ptr_ba8d::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_bd5e2(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545),
                    rt::zeroed!(__Cr_allocator_TestInfo_c1c24),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_1f819::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_d1edd {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_5cce1(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_8419b::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_cae9>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_cae9,
                __shared_ptr_pointer_TestInfo_ptr_cae9::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_8b539(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3),
                    rt::zeroed!(__Cr_allocator_TestInfo_03725),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_8419b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_dd7a5 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_c0a16(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_65181::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_eab1>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_eab1,
                __shared_ptr_pointer_TestInfo_ptr_eab1::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_7f4da(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d),
                    rt::zeroed!(__Cr_allocator_TestInfo_2e4cc),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_65181::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_292c7 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_94857(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_8fb1f::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_637c>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_637c,
                __shared_ptr_pointer_TestInfo_ptr_637c::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_a9e81(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4),
                    rt::zeroed!(__Cr_allocator_TestInfo_68337),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_8fb1f::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_b1149 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_8d4d1(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_b95c4::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_9bae>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_9bae,
                __shared_ptr_pointer_TestInfo_ptr_9bae::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_be508(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008),
                    rt::zeroed!(__Cr_allocator_TestInfo_ca397),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_b95c4::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_58c94 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_3c8f9(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_d7fbe::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_f89a>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_f89a,
                __shared_ptr_pointer_TestInfo_ptr_f89a::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_e9482(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38),
                    rt::zeroed!(__Cr_allocator_TestInfo_ef386),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_d7fbe::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_47978 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_0ca96(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_1a39f::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_21db>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_21db,
                __shared_ptr_pointer_TestInfo_ptr_21db::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_77b9d(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1),
                    rt::zeroed!(__Cr_allocator_TestInfo_03bda),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_1a39f::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_a4fb9 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_ee877(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorTestWithParam_MachineType,
            MachineType,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_41a3f::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_dccc>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_dccc,
                __shared_ptr_pointer_TestInfo_ptr_dccc::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_9e428(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135),
                    rt::zeroed!(__Cr_allocator_TestInfo_a1017),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_41a3f::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_8fbc1 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_c02df(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
            BinaryOperation,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_3ec8e::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_f0fb>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_f0fb,
                __shared_ptr_pointer_TestInfo_ptr_f0fb::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_14a60(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99),
                    rt::zeroed!(__Cr_allocator_TestInfo_4c84b),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_3ec8e::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_acf37 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_9cde2(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_08f2b::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_a0ef>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_a0ef,
                __shared_ptr_pointer_TestInfo_ptr_a0ef::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_b6491(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173),
                    rt::zeroed!(__Cr_allocator_TestInfo_7b14f),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_08f2b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_e733f {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_0de18(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
            MachInst2,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_929c2::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_6daa>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_6daa,
                __shared_ptr_pointer_TestInfo_ptr_6daa::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_8657c(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362),
                    rt::zeroed!(__Cr_allocator_TestInfo_6ec58),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_929c2::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_906d9 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_ef03a(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_eb06b::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_bd47>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_bd47,
                __shared_ptr_pointer_TestInfo_ptr_bd47::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_2a348(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a),
                    rt::zeroed!(__Cr_allocator_TestInfo_f2e39),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_eb06b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_36875 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_860fd(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_9208d::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_8405>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_8405,
                __shared_ptr_pointer_TestInfo_ptr_8405::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_45d63(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5),
                    rt::zeroed!(__Cr_allocator_TestInfo_a8881),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_9208d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_ac99e {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_5e64b(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_ff92d::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_4a59>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_4a59,
                __shared_ptr_pointer_TestInfo_ptr_4a59::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_d8acd(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96),
                    rt::zeroed!(__Cr_allocator_TestInfo_08381),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_ff92d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_d00de {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_2d0d5(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorBranchIfOverflowTest,
            OverflowBinopOp,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_577e4::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_4cf0>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_4cf0,
                __shared_ptr_pointer_TestInfo_ptr_4cf0::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_91b04(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f),
                    rt::zeroed!(__Cr_allocator_TestInfo_e2b66),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_577e4::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_03b8b {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_e6117(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_57502::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_1177>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_1177,
                __shared_ptr_pointer_TestInfo_ptr_1177::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_fe8d8(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c),
                    rt::zeroed!(__Cr_allocator_TestInfo_29417),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_57502::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_f29e3 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_de313(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
            SwizzleConstants,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a9c8d::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_b0f5>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_b0f5,
                __shared_ptr_pointer_TestInfo_ptr_b0f5::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_87d30(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b),
                    rt::zeroed!(__Cr_allocator_TestInfo_852db),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_a9c8d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_01db1 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_6531e(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a2019::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_db9a>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_db9a,
                __shared_ptr_pointer_TestInfo_ptr_db9a::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_3e621(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc),
                    rt::zeroed!(__Cr_allocator_TestInfo_1baa7),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_a2019::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_26190 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_2f5f2(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_6a64e::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_650d>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_650d,
                __shared_ptr_pointer_TestInfo_ptr_650d::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_3a912(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b),
                    rt::zeroed!(__Cr_allocator_TestInfo_16fe0),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_6a64e::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_99cfa {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_a75e3(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_b9bee::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_d24f>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_d24f,
                __shared_ptr_pointer_TestInfo_ptr_d24f::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_93019(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c),
                    rt::zeroed!(__Cr_allocator_TestInfo_aa4be),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_b9bee::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_9a36f {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_1b37f(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            tuple_ValueType_SharedFlag,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_baebe::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_e1ca>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_e1ca,
                __shared_ptr_pointer_TestInfo_ptr_e1ca::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_16b7f(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7),
                    rt::zeroed!(__Cr_allocator_TestInfo_48c29),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_baebe::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_89a4d {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_787da(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicRMWInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_d7817::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_2235>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_2235,
                __shared_ptr_pointer_TestInfo_ptr_2235::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_c66fb(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe),
                    rt::zeroed!(__Cr_allocator_TestInfo_57a7f),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_d7817::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_22a01 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_34a2b(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_24e0d::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_6bc2>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_6bc2,
                __shared_ptr_pointer_TestInfo_ptr_6bc2::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_b17a8(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128),
                    rt::zeroed!(__Cr_allocator_TestInfo_2bc8e),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_24e0d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_b693c {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_912b9(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a543b::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_fcda>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_fcda,
                __shared_ptr_pointer_TestInfo_ptr_fcda::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_49ff5(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880),
                    rt::zeroed!(__Cr_allocator_TestInfo_2769f),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_a543b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_42626 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_37e68(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<
            ParameterizedMemoryProtectionTestWithSignalHandling,
            tuple_bool_bool,
        >,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_da1af::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_7f04>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_7f04,
                __shared_ptr_pointer_TestInfo_ptr_7f04::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_a8de5(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78),
                    rt::zeroed!(__Cr_allocator_TestInfo_d9e41),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_da1af::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_4a05c {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_26831(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_fe9e9::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_3cc0>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_3cc0,
                __shared_ptr_pointer_TestInfo_ptr_3cc0::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_79d92(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22),
                    rt::zeroed!(__Cr_allocator_TestInfo_3aea8),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_fe9e9::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_012c5 {
    #[inline]
    pub unsafe fn __Cr_new_TestInfo_0_TestInfo_ptr_300_b3da6(
        __p: *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_d63e3::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_c025>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_c025,
                __shared_ptr_pointer_TestInfo_ptr_c025::__Cr_new_TestInfo_ptr___shared_ptr_default_delete_TestIn_f10c6(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6),
                    rt::zeroed!(__Cr_allocator_TestInfo_69acc),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_TestInfo_d63e3::release(&raw mut hold);
        this
    }
}

impl shared_ptr_State {
    #[inline]
    pub unsafe fn __Cr_new_State_0_State_ptr_300_c0ef8(__p: *mut ReturnAction_Impl_State<i32, usize>) -> Self {
        let mut hold = __Cr_unique_ptr_State_bca6a::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_State_ptr_8c82>())
                    as *mut __shared_ptr_pointer_State_ptr_8c82,
                __shared_ptr_pointer_State_ptr_8c82::__Cr_new_State_ptr___shared_ptr_default_delete_State_Sta_7d01a(
                    __p,
                    rt::zeroed!(shared_ptr_State___shared_ptr_default_delete_State_State),
                    rt::zeroed!(allocator_State),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_State_bca6a::release(&raw mut hold);
        this
    }
}

impl
    shared_ptr<
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    >
{
    #[inline]
    pub unsafe fn __Cr_new_State_0_State_ptr_300_141df(
        __p: *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_State_4e6ef::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_State_ptr_c821>())
                    as *mut __shared_ptr_pointer_State_ptr_c821,
                __shared_ptr_pointer_State_ptr_c821::__Cr_new_State_ptr___shared_ptr_default_delete_State_Sta_7b229(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State, ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State>),
                    rt::zeroed!(
                        allocator<ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State>
                    ),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_State_4e6ef::release(&raw mut hold);
        this
    }
}

impl shared_ptr<ReturnAction_Maybe_u32_Impl_Maybe_u32_State, *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State> {
    #[inline]
    pub unsafe fn __Cr_new_State_0_State_ptr_300_448b4(__p: *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State) -> Self {
        let mut hold = __Cr_unique_ptr_State_f982e::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_State_ptr_272e>())
                    as *mut __shared_ptr_pointer_State_ptr_272e,
                __shared_ptr_pointer_State_ptr_272e::__Cr_new_State_ptr___shared_ptr_default_delete_State_Sta_632f6(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<ReturnAction_Maybe_u32_Impl_Maybe_u32_State, ReturnAction_Maybe_u32_Impl_Maybe_u32_State>),
                    rt::zeroed!(allocator<ReturnAction_Maybe_u32_Impl_Maybe_u32_State>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_State_f982e::release(&raw mut hold);
        this
    }
}

impl shared_ptr_Maybe_u32 {
    #[inline]
    pub unsafe fn new_Maybe_u32_0(__p: *mut Maybe<u32>) -> Self {
        let mut hold = unique_ptr_Maybe_u32::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Maybe_u32_ptr_bf42>())
                    as *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
                __shared_ptr_pointer_Maybe_u32_ptr_bf42::new_Maybe_u32_ptr(
                    __p,
                    rt::zeroed!(shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32),
                    rt::zeroed!(allocator<Maybe<u32>>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_Maybe_u32::release(&raw mut hold);
        this
    }
}

impl shared_ptr<TaskRunner, *mut TaskRunner> {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_MockTaskRunner_ptr_300_03eb2(__p: *mut MockTaskRunner) -> Self {
        let mut hold = __Cr_unique_ptr_MockTaskRunner_a8bc9::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut TaskRunner,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1d1f>()) as *mut __shared_ptr_pointer_1d1f,
                __shared_ptr_pointer_1d1f::__Cr_new_MockTaskRunner_ptr___shared_ptr_default_delete__e7a94(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<TaskRunner, MockTaskRunner>),
                    rt::zeroed!(allocator<MockTaskRunner>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_MockTaskRunner_a8bc9::release(&raw mut hold);
        this
    }
}

impl shared_ptr<Reduction, *mut Reduction> {
    #[inline]
    pub unsafe fn new_Reduction_0(__p: *mut Reduction) -> Self {
        let mut hold = unique_ptr_Reduction::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Reduction_ptr_d69c>())
                    as *mut __shared_ptr_pointer_Reduction_ptr_d69c,
                __shared_ptr_pointer_Reduction_ptr_d69c::new_Reduction_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<Reduction, Reduction>),
                    rt::zeroed!(allocator<Reduction>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_Reduction::release(&raw mut hold);
        this
    }
}

impl shared_ptr<WasmModule, *mut WasmModule> {
    #[inline]
    pub unsafe fn new_WasmModule_0(__p: *mut WasmModule) -> Self {
        let mut hold = unique_ptr_WasmModule::new_165(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_WasmModule_ptr_0e93>())
                    as *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
                __shared_ptr_pointer_WasmModule_ptr_0e93::new_WasmModule_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<WasmModule, WasmModule>),
                    rt::zeroed!(allocator<WasmModule>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_WasmModule::release(&raw mut hold);
        this
    }
}

impl shared_ptr<Platform, *mut Platform> {
    #[inline]
    pub unsafe fn new_TestPlatform_0(__r: shared_ptr<TestPlatform, *mut TestPlatform>) -> Self {
        let this =
            Self { __ptr_: &raw mut (*__r.__ptr_).base.base, __cntrl_: __r.__cntrl_, _of: std::marker::PhantomData };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr<flat_hash_map_string_f9bb, *const flat_hash_map_string_f9bb> {
    #[inline]
    pub unsafe fn new_83d8(__r: *mut __Cr_unique_ptr_3b85_73b85) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e410>()) as *mut __shared_ptr_pointer_e410,
                __shared_ptr_pointer_e410::new_flat_hash_map_string_f9bb_ptr(
                    (*__r).get(),
                    *__Cr_unique_ptr_3b85_73b85::get_deleter(__r),
                    rt::zeroed!(allocator<flat_hash_map_string_f9bb>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_e410>()
        } as *mut __shared_weak_count;
        __Cr_unique_ptr_3b85_73b85::release(__r);
        this
    }
}

impl shared_ptr<CompilationResultResolver, *mut CompilationResultResolver> {
    #[inline]
    pub unsafe fn new_e258(__r: *mut unique_ptr_MockCompilationResolver) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get() as *mut CompilationResultResolver,
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
            _of: std::marker::PhantomData,
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_83c7>()) as *mut __shared_ptr_pointer_83c7,
                __shared_ptr_pointer_83c7::new_MockCompilationResolver_ptr(
                    (*__r).get(),
                    *unique_ptr_MockCompilationResolver::get_deleter(__r),
                    rt::zeroed!(allocator<MockCompilationResolver>),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_83c7>()
        } as *mut __shared_weak_count;
        unique_ptr_MockCompilationResolver::release(__r);
        this
    }
}

pub unsafe fn __allocate_shared_impl_de22(
    __alloc: allocator<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> shared_ptr<
    DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
> {
    rt::local!(guard, __allocation_guard_2592);
    __allocation_guard_2592::__Cr_ctor_T_usize_52_dbd29::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>(
        guard, __alloc, 1,
    );
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_2592::__get(guard);
    __shared_ptr_emplace::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_c90dc(p_1, __alloc, __args);
    let control_block = __allocation_guard_2592::__release_ptr(guard);
    shared_ptr::<
        DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
        *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>,
    >(
        __shared_ptr_emplace::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda, 8>::__get_elem(
            control_block,
        ),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_8651(__alloc: allocator<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>, __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda) -> shared_ptr<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>{
    rt::local!(guard, __allocation_guard_36f1);
    __allocation_guard_36f1::__Cr_ctor_T_usize_52_dbd29::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_36f1::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_c2af6(p_1, __alloc, __args);
    let control_block = __allocation_guard_36f1::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>>(__shared_ptr_emplace::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_0b24(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
> {
    rt::local!(guard, __allocation_guard_f5bb);
    __allocation_guard_f5bb::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_f5bb::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_a5acc(p_1, __alloc, __args);
    let control_block = __allocation_guard_f5bb::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_efad(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
> {
    rt::local!(guard, __allocation_guard_60c0);
    __allocation_guard_60c0::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_60c0::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_5dc50(p_1, __alloc, __args);
    let control_block = __allocation_guard_60c0::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_ad4c(
    __alloc: allocator<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    >,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
> {
    rt::local!(guard, __allocation_guard_9742);
    __allocation_guard_9742::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_9742::__get(guard);
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        1,
    >::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_0c6cc(p_1, __alloc, __args);
    let control_block = __allocation_guard_9742::__release_ptr(guard);
    shared_ptr::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
            1,
        >,
    >(
        __shared_ptr_emplace::<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
            1,
        >::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_422d(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
> {
    rt::local!(guard, __allocation_guard_6162);
    __allocation_guard_6162::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_6162::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_02fbf(p_1, __alloc, __args);
    let control_block = __allocation_guard_6162::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335, 1>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_148d(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
> {
    rt::local!(guard, __allocation_guard_67ea);
    __allocation_guard_67ea::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_67ea::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_5c201(p_1, __alloc, __args);
    let control_block = __allocation_guard_67ea::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_b16a(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
> {
    rt::local!(guard, __allocation_guard_5ef5);
    __allocation_guard_5ef5::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_5ef5::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_2d7b9(p_1, __alloc, __args);
    let control_block = __allocation_guard_5ef5::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_6977(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
> {
    rt::local!(guard, __allocation_guard_7103);
    __allocation_guard_7103::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_7103::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_fd812(p_1, __alloc, __args);
    let control_block = __allocation_guard_7103::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367, 1>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_94ae(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
> {
    rt::local!(guard, __allocation_guard_e588);
    __allocation_guard_e588::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_e588::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_88556(p_1, __alloc, __args);
    let control_block = __allocation_guard_e588::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392, 1>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_6d61(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
> {
    rt::local!(guard, __allocation_guard_8f5b);
    __allocation_guard_8f5b::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_8f5b::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_0b1e9(p_1, __alloc, __args);
    let control_block = __allocation_guard_8f5b::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_bf21(
    __alloc: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
> {
    rt::local!(guard, __Cr___allocation_guard_3a6e_13a6e);
    __Cr___allocation_guard_3a6e_13a6e::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __Cr___allocation_guard_3a6e_13a6e::__get(guard);
    __shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_22c95(p_1, __alloc, __args);
    let control_block = __Cr___allocation_guard_3a6e_13a6e::__release_ptr(guard);
    shared_ptr::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>>(__shared_ptr_emplace::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_93ba(
    __alloc: allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439>,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> shared_ptr<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
> {
    rt::local!(guard, __allocation_guard_1390);
    __allocation_guard_1390::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_1390::__get(guard);
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        8,
    >::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_f03ea(p_1, __alloc, __args);
    let control_block = __allocation_guard_1390::__release_ptr(guard);
    shared_ptr::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
            8,
        >,
    >(
        __shared_ptr_emplace::<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
            8,
        >::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_10c2(
    __alloc: allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445>,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> shared_ptr<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
> {
    rt::local!(guard, __Cr___allocation_guard_ca2b_eca2b);
    __Cr___allocation_guard_ca2b_eca2b::__Cr_ctor_T_usize_52_dbd29::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __Cr___allocation_guard_ca2b_eca2b::__get(guard);
    __shared_ptr_emplace::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        8,
    >::__Cr_ctor_Lambda_allocator_Lambda_Lambda_ref_136_15d1b(p_1, __alloc, __args);
    let control_block = __Cr___allocation_guard_ca2b_eca2b::__release_ptr(guard);
    shared_ptr::<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
            8,
        >,
    >(
        __shared_ptr_emplace::<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
            8,
        >::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_45a3(
    __alloc: allocator<TestPlatform>,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> shared_ptr<TestPlatform, *mut TestPlatform> {
    rt::local!(guard, __allocation_guard_f11e);
    __allocation_guard_f11e::__Cr_ctor_T_usize_52_dbd29::<TestPlatform>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_f11e::__get(guard);
    __shared_ptr_emplace::<TestPlatform, 24>::ctor_04ed(p_1, __alloc, __args);
    let control_block = __allocation_guard_f11e::__release_ptr(guard);
    shared_ptr::<TestPlatform, *mut TestPlatform>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<TestPlatform, 24>,
    >(__shared_ptr_emplace::<TestPlatform, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_b5b5(
    __alloc: allocator<tuple_bool_bool>,
    __args: bool,
    __args_3: bool,
) -> shared_ptr<tuple_bool_bool, *mut tuple_bool_bool> {
    rt::local!(guard, __allocation_guard_dc65);
    __allocation_guard_dc65::__Cr_ctor_T_usize_52_dbd29::<tuple_bool_bool>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_dc65::__get(guard);
    __shared_ptr_emplace::<tuple_bool_bool, 2>::ctor_bool_ref_bool_ref(p_1, __alloc, __args, __args_3);
    let control_block = __allocation_guard_dc65::__release_ptr(guard);
    shared_ptr::<tuple_bool_bool, *mut tuple_bool_bool>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<tuple_bool_bool, 2>,
    >(__shared_ptr_emplace::<tuple_bool_bool, 2>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_2eb1(
    __alloc: allocator<tuple_i32_TestCaseData>,
    __args: i32,
    __args_3: *const TestCaseData,
) -> shared_ptr<tuple_i32_TestCaseData, *mut tuple_i32_TestCaseData> {
    rt::local!(guard, __allocation_guard_5a9d);
    __allocation_guard_5a9d::__Cr_ctor_T_usize_52_dbd29::<tuple_i32_TestCaseData>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_5a9d::__get(guard);
    __shared_ptr_emplace::<tuple_i32_TestCaseData, 32>::ctor_i32_ref_TestCaseData_ref(p_1, __alloc, __args, __args_3);
    let control_block = __allocation_guard_5a9d::__release_ptr(guard);
    shared_ptr::<tuple_i32_TestCaseData, *mut tuple_i32_TestCaseData>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<tuple_i32_TestCaseData, 32>,
    >(__shared_ptr_emplace::<tuple_i32_TestCaseData, 32>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_a0c4(
    __alloc: allocator<tuple_d5eb>,
    __args: MachineRepresentation,
    __args_3: tuple_016c,
) -> shared_ptr<tuple_d5eb, *mut tuple_d5eb> {
    rt::local!(guard, __allocation_guard_2ebe);
    __allocation_guard_2ebe::__Cr_ctor_T_usize_52_dbd29::<tuple_d5eb>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_2ebe::__get(guard);
    __shared_ptr_emplace::<tuple_d5eb, 3>::ctor_61a4(p_1, __alloc, __args, __args_3);
    let control_block = __allocation_guard_2ebe::__release_ptr(guard);
    shared_ptr::<tuple_d5eb, *mut tuple_d5eb>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<tuple_d5eb, 3>,
    >(__shared_ptr_emplace::<tuple_d5eb, 3>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_03a4(
    __alloc: allocator<tuple_ce01>,
    __args: MachineRepresentation,
    __args_3: MachineType,
) -> shared_ptr<tuple_ce01, *mut tuple_ce01> {
    rt::local!(guard, __allocation_guard_721c);
    __allocation_guard_721c::__Cr_ctor_T_usize_52_dbd29::<tuple_ce01>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_721c::__get(guard);
    __shared_ptr_emplace::<tuple_ce01, 3>::ctor_c26a(p_1, __alloc, __args, __args_3);
    let control_block = __allocation_guard_721c::__release_ptr(guard);
    shared_ptr::<tuple_ce01, *mut tuple_ce01>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<tuple_ce01, 3>,
    >(__shared_ptr_emplace::<tuple_ce01, 3>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_57eb(
    __alloc: allocator<tuple_016c>,
    __args: MachineRepresentation,
    __args_3: WriteBarrierKind,
) -> shared_ptr<tuple_016c, *mut tuple_016c> {
    rt::local!(guard, __allocation_guard_bddf);
    __allocation_guard_bddf::__Cr_ctor_T_usize_52_dbd29::<tuple_016c>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_bddf::__get(guard);
    __shared_ptr_emplace::<tuple_016c, 2>::ctor_247e(p_1, __alloc, __args, __args_3);
    let control_block = __allocation_guard_bddf::__release_ptr(guard);
    shared_ptr::<tuple_016c, *mut tuple_016c>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<tuple_016c, 2>,
    >(__shared_ptr_emplace::<tuple_016c, 2>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_c43d(
    __alloc: allocator<tuple_ParameterType_i32>,
    __args: ParameterType,
    __args_3: i32,
) -> shared_ptr<tuple_ParameterType_i32, *mut tuple_ParameterType_i32> {
    rt::local!(guard, __allocation_guard_ad58);
    __allocation_guard_ad58::__Cr_ctor_T_usize_52_dbd29::<tuple_ParameterType_i32>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_ad58::__get(guard);
    __shared_ptr_emplace::<tuple_ParameterType_i32, 8>::ctor_ParameterType_ref_i32_ref(p_1, __alloc, __args, __args_3);
    let control_block = __allocation_guard_ad58::__release_ptr(guard);
    shared_ptr::<tuple_ParameterType_i32, *mut tuple_ParameterType_i32>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<tuple_ParameterType_i32, 8>,
    >(__shared_ptr_emplace::<tuple_ParameterType_i32, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_8e55(
    __alloc: allocator<tuple_ValueType_bool_SharedFlag>,
    __args: ValueType,
    __args_3: bool,
    __args_4: StrongAlias<SharedFlagTag, bool>,
) -> shared_ptr<tuple_ValueType_bool_SharedFlag, *mut tuple_ValueType_bool_SharedFlag> {
    rt::local!(guard, __allocation_guard_83c1);
    __allocation_guard_83c1::__Cr_ctor_T_usize_52_dbd29::<tuple_ValueType_bool_SharedFlag>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_83c1::__get(guard);
    __shared_ptr_emplace::<tuple_ValueType_bool_SharedFlag, 8>::ctor_ValueType_ref_ca5a(
        p_1, __alloc, __args, __args_3, __args_4,
    );
    let control_block = __allocation_guard_83c1::__release_ptr(guard);
    shared_ptr::<tuple_ValueType_bool_SharedFlag, *mut tuple_ValueType_bool_SharedFlag>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<tuple_ValueType_bool_SharedFlag, 8>>(__shared_ptr_emplace::<tuple_ValueType_bool_SharedFlag, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_209b(
    __alloc: allocator<tuple_ValueType_SharedFlag>,
    __args: ValueType,
    __args_3: StrongAlias<SharedFlagTag, bool>,
) -> shared_ptr<tuple_ValueType_SharedFlag, *mut tuple_ValueType_SharedFlag> {
    rt::local!(guard, __allocation_guard_629d);
    __allocation_guard_629d::__Cr_ctor_T_usize_52_dbd29::<tuple_ValueType_SharedFlag>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_629d::__get(guard);
    __shared_ptr_emplace::<tuple_ValueType_SharedFlag, 8>::ctor_ValueType_ref_SharedFlag_ref(
        p_1, __alloc, __args, __args_3,
    );
    let control_block = __allocation_guard_629d::__release_ptr(guard);
    shared_ptr::<tuple_ValueType_SharedFlag, *mut tuple_ValueType_SharedFlag>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<tuple_ValueType_SharedFlag, 8>>(__shared_ptr_emplace::<tuple_ValueType_SharedFlag, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_4443(
    __alloc: allocator<testing_OnceAction_fn_b5201>,
    __args: *mut testing_OnceAction_fn_b5201,
) -> shared_ptr<testing_OnceAction_fn_b5201, *mut testing_OnceAction_fn_b5201> {
    rt::local!(guard, __allocation_guard_3fd7);
    __allocation_guard_3fd7::__Cr_ctor_T_usize_52_dbd29::<testing_OnceAction_fn_b5201>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_3fd7::__get(guard);
    __shared_ptr_emplace::<testing_OnceAction_fn_b5201, 32>::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_cdef8(p_1, __alloc, __args);
    let control_block = __allocation_guard_3fd7::__release_ptr(guard);
    shared_ptr::<testing_OnceAction_fn_b5201, *mut testing_OnceAction_fn_b5201>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<testing_OnceAction_fn_b5201, 32>>(__shared_ptr_emplace::<testing_OnceAction_fn_b5201, 32>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_991e(
    __alloc: allocator<OnceAction<__Cr_function_7c2b3<usize>>>,
    __args: *mut OnceAction<__Cr_function_7c2b3<usize>>,
) -> __Cr_shared_ptr_OnceAction_fn_f22f2 {
    rt::local!(guard, __allocation_guard_5775);
    __allocation_guard_5775::__Cr_ctor_T_usize_52_dbd29::<OnceAction<__Cr_function_7c2b3<usize>>>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_5775::__get(guard);
    __shared_ptr_emplace_OnceAction_fn_3e31::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_c9960(p_1, __alloc, __args);
    let control_block = __allocation_guard_5775::__release_ptr(guard);
    __Cr_shared_ptr_OnceAction_fn_f22f2::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace_OnceAction_fn_3e31,
    >(__shared_ptr_emplace_OnceAction_fn_3e31::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_026c(
    __alloc: allocator<OnceAction<__Cr_function_fn_ccfbc>>,
    __args: *mut OnceAction<__Cr_function_fn_ccfbc>,
) -> __Cr_shared_ptr_OnceAction_fn_89df8 {
    rt::local!(guard, __allocation_guard_f3a7);
    __allocation_guard_f3a7::__Cr_ctor_T_usize_52_dbd29::<OnceAction<__Cr_function_fn_ccfbc>>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_f3a7::__get(guard);
    __shared_ptr_emplace_OnceAction_fn_6654::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_adaa8(p_1, __alloc, __args);
    let control_block = __allocation_guard_f3a7::__release_ptr(guard);
    __Cr_shared_ptr_OnceAction_fn_89df8::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace_OnceAction_fn_6654,
    >(__shared_ptr_emplace_OnceAction_fn_6654::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_d402(
    __alloc: allocator<OnceAction<__Cr_function_fn_1027a>>,
    __args: *mut OnceAction<__Cr_function_fn_1027a>,
) -> __Cr_shared_ptr_OnceAction_fn_fc157 {
    rt::local!(guard, __allocation_guard_a0ea);
    __allocation_guard_a0ea::__Cr_ctor_T_usize_52_dbd29::<OnceAction<__Cr_function_fn_1027a>>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_a0ea::__get(guard);
    __shared_ptr_emplace_OnceAction_fn_e0c9::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_fd5e0(p_1, __alloc, __args);
    let control_block = __allocation_guard_a0ea::__release_ptr(guard);
    __Cr_shared_ptr_OnceAction_fn_fc157::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace_OnceAction_fn_e0c9,
    >(__shared_ptr_emplace_OnceAction_fn_e0c9::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_379d(
    __alloc: allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>>,
    __args: OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
) -> shared_ptr_027c {
    rt::local!(guard, __allocation_guard_c509);
    __allocation_guard_c509::__Cr_ctor_T_usize_52_dbd29::<
        OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_c509::__get(guard);
    __shared_ptr_emplace_88de::ctor_bda1(p_1, __alloc, __args);
    let control_block = __allocation_guard_c509::__release_ptr(guard);
    shared_ptr_027c::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace_88de>(
        __shared_ptr_emplace_88de::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_0d1e(
    __alloc: allocator<OnceAction<__Cr_function_fn_96194>>,
    __args: *mut OnceAction<__Cr_function_fn_96194>,
) -> __Cr_shared_ptr_OnceAction_fn_a7ddf {
    rt::local!(guard, __allocation_guard_5fde);
    __allocation_guard_5fde::__Cr_ctor_T_usize_52_dbd29::<OnceAction<__Cr_function_fn_96194>>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_5fde::__get(guard);
    __shared_ptr_emplace_OnceAction_fn_1cdc::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_8c6a4(p_1, __alloc, __args);
    let control_block = __allocation_guard_5fde::__release_ptr(guard);
    __Cr_shared_ptr_OnceAction_fn_a7ddf::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace_OnceAction_fn_1cdc,
    >(__shared_ptr_emplace_OnceAction_fn_1cdc::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_3cea(
    __alloc: allocator<OnceAction<__Cr_function_fn_3eedd>>,
    __args: *mut OnceAction<__Cr_function_fn_3eedd>,
) -> __Cr_shared_ptr_OnceAction_fn_02670 {
    rt::local!(guard, __allocation_guard_8683);
    __allocation_guard_8683::__Cr_ctor_T_usize_52_dbd29::<OnceAction<__Cr_function_fn_3eedd>>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_8683::__get(guard);
    __shared_ptr_emplace_OnceAction_fn_c866::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_22077(p_1, __alloc, __args);
    let control_block = __allocation_guard_8683::__release_ptr(guard);
    __Cr_shared_ptr_OnceAction_fn_02670::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace_OnceAction_fn_c866,
    >(__shared_ptr_emplace_OnceAction_fn_c866::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_9308(
    __alloc: allocator<testing_OnceAction_fn_a9deb>,
    __args: *mut testing_OnceAction_fn_a9deb,
) -> shared_ptr<testing_OnceAction_fn_a9deb, *mut testing_OnceAction_fn_a9deb> {
    rt::local!(guard, __allocation_guard_1e33);
    __allocation_guard_1e33::__Cr_ctor_T_usize_52_dbd29::<testing_OnceAction_fn_a9deb>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_1e33::__get(guard);
    __shared_ptr_emplace::<testing_OnceAction_fn_a9deb, 32>::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_845ab(p_1, __alloc, __args);
    let control_block = __allocation_guard_1e33::__release_ptr(guard);
    shared_ptr::<testing_OnceAction_fn_a9deb, *mut testing_OnceAction_fn_a9deb>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<testing_OnceAction_fn_a9deb, 32>>(__shared_ptr_emplace::<testing_OnceAction_fn_a9deb, 32>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_6a00(
    __alloc: allocator<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
    __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> shared_ptr<
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
> {
    rt::local!(guard, __allocation_guard_5102);
    __allocation_guard_5102::__Cr_ctor_T_usize_52_dbd29::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>(
        guard, __alloc, 1,
    );
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_5102::__get(guard);
    __shared_ptr_emplace::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>::ctor_ad8c(
        p_1, __alloc, __args,
    );
    let control_block = __allocation_guard_5102::__release_ptr(guard);
    shared_ptr::<
        OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
        *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>,
    >(
        __shared_ptr_emplace::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction, 16>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_557b(
    __alloc: allocator<OnceAction<__Cr_function_fn_d0930>>,
    __args: *mut OnceAction<__Cr_function_fn_d0930>,
) -> __Cr_shared_ptr_OnceAction_fn_5608c {
    rt::local!(guard, __allocation_guard_1b70);
    __allocation_guard_1b70::__Cr_ctor_T_usize_52_dbd29::<OnceAction<__Cr_function_fn_d0930>>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_1b70::__get(guard);
    __shared_ptr_emplace_OnceAction_fn_1e17::__Cr_ctor_OnceAction_fn_allocator_OnceAction_fn_OnceAction_fn_ref_136_aac10(p_1, __alloc, __args);
    let control_block = __allocation_guard_1b70::__release_ptr(guard);
    __Cr_shared_ptr_OnceAction_fn_5608c::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace_OnceAction_fn_1e17,
    >(__shared_ptr_emplace_OnceAction_fn_1e17::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_b6cf(
    __alloc: allocator_OnceImpl_usize,
    __args: ReturnAction_OnceImpl<i32, usize>,
) -> shared_ptr_OnceImpl_usize {
    rt::local!(guard, __allocation_guard_02d3);
    __allocation_guard_02d3::__Cr_ctor_T_usize_52_dbd29::<ReturnAction_OnceImpl<i32, usize>>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_02d3::__get(guard);
    __shared_ptr_emplace_OnceImpl_usize_97bf::ctor_OnceImpl_usize(p_1, __alloc, __args);
    let control_block = __allocation_guard_02d3::__release_ptr(guard);
    shared_ptr_OnceImpl_usize::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace_OnceImpl_usize_97bf>(
        __shared_ptr_emplace_OnceImpl_usize_97bf::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_125b(
    __alloc: allocator<DeleteNative>,
) -> shared_ptr<DeleteNative, *mut DeleteNative> {
    rt::local!(guard, __allocation_guard_ddb3);
    __allocation_guard_ddb3::__Cr_ctor_T_usize_52_dbd29::<DeleteNative>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_ddb3::__get(guard);
    __shared_ptr_emplace::<DeleteNative, 1>::ctor_allocator_DeleteNative(p_1, __alloc);
    let control_block = __allocation_guard_ddb3::__release_ptr(guard);
    shared_ptr::<DeleteNative, *mut DeleteNative>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<DeleteNative, 1>,
    >(__shared_ptr_emplace::<DeleteNative, 1>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_aa4b(
    __alloc: allocator<MockPlatform_MockForegroundTaskRunner>,
    __args: *mut MockPlatform,
) -> shared_ptr<MockPlatform_MockForegroundTaskRunner, *mut MockPlatform_MockForegroundTaskRunner> {
    rt::local!(guard, __allocation_guard_f984);
    __allocation_guard_f984::__Cr_ctor_T_usize_52_dbd29::<MockPlatform_MockForegroundTaskRunner>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_f984::__get(guard);
    __shared_ptr_emplace::<MockPlatform_MockForegroundTaskRunner, 16>::ctor_MockPlatform_ptr(p_1, __alloc, __args);
    let control_block = __allocation_guard_f984::__release_ptr(guard);
    shared_ptr::<MockPlatform_MockForegroundTaskRunner, *mut MockPlatform_MockForegroundTaskRunner>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<MockPlatform_MockForegroundTaskRunner, 16>>(__shared_ptr_emplace::<MockPlatform_MockForegroundTaskRunner, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_637b(
    __alloc: allocator<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>,
) -> shared_ptr<
    crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
    *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
> {
    rt::local!(guard, __allocation_guard_6f6c);
    __allocation_guard_6f6c::__Cr_ctor_T_usize_52_dbd29::<
        crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_6f6c::__get(guard);
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>::__Cr_ctor_allocator_MockTaskRunner_136_544ac(p_1, __alloc);
    let control_block = __allocation_guard_6f6c::__release_ptr(guard);
    shared_ptr::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>>(__shared_ptr_emplace::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_05fb(
    __alloc: allocator<DeleteCounter>,
    __args: *mut i32,
) -> shared_ptr<DeleteCounter, *mut DeleteCounter> {
    rt::local!(guard, __allocation_guard_9072);
    __allocation_guard_9072::__Cr_ctor_T_usize_52_dbd29::<DeleteCounter>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_9072::__get(guard);
    __shared_ptr_emplace::<DeleteCounter, 8>::ctor_i32_ptr(p_1, __alloc, __args);
    let control_block = __allocation_guard_9072::__release_ptr(guard);
    shared_ptr::<DeleteCounter, *mut DeleteCounter>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<DeleteCounter, 8>,
    >(__shared_ptr_emplace::<DeleteCounter, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_f968(
    __alloc: allocator<WithSharedManagedTag>,
    __args: i32,
) -> shared_ptr<WithSharedManagedTag, *mut WithSharedManagedTag> {
    rt::local!(guard, __allocation_guard_007f);
    __allocation_guard_007f::__Cr_ctor_T_usize_52_dbd29::<WithSharedManagedTag>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_007f::__get(guard);
    __shared_ptr_emplace::<WithSharedManagedTag, 4>::ctor_i32(p_1, __alloc, __args);
    let control_block = __allocation_guard_007f::__release_ptr(guard);
    shared_ptr::<WithSharedManagedTag, *mut WithSharedManagedTag>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<WithSharedManagedTag, 4>,
    >(__shared_ptr_emplace::<WithSharedManagedTag, 4>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_d16f(
    __alloc: allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>,
) -> shared_ptr<
    crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
> {
    rt::local!(guard, __allocation_guard_7354);
    __allocation_guard_7354::__Cr_ctor_T_usize_52_dbd29::<
        crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_7354::__get(guard);
    __shared_ptr_emplace::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>::__Cr_ctor_allocator_MockTaskRunner_136_2b529(p_1, __alloc);
    let control_block = __allocation_guard_7354::__release_ptr(guard);
    shared_ptr::<
        crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
        *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>,
    >(
        __shared_ptr_emplace::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner, 24>::__get_elem(
            control_block,
        ),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_56f5(
    __alloc: allocator<CompileResolver>,
    __args: *mut CompilationStatus,
    __args_3: *mut string,
    __args_4: *mut Isolate,
    __args_5: *mut CppGCManaged_Ptr<NativeModule>,
) -> shared_ptr<CompileResolver, *mut CompileResolver> {
    rt::local!(guard, __allocation_guard_a1df);
    __allocation_guard_a1df::__Cr_ctor_T_usize_52_dbd29::<CompileResolver>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_a1df::__get(guard);
    __shared_ptr_emplace::<CompileResolver, 40>::ctor_293e(p_1, __alloc, __args, __args_3, __args_4, __args_5);
    let control_block = __allocation_guard_a1df::__release_ptr(guard);
    shared_ptr::<CompileResolver, *mut CompileResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<CompileResolver, 40>,
    >(__shared_ptr_emplace::<CompileResolver, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_9922(
    __alloc: allocator<MockPlatform_MockTaskRunner>,
) -> shared_ptr<MockPlatform_MockTaskRunner, *mut MockPlatform_MockTaskRunner> {
    rt::local!(guard, __allocation_guard_c7dc);
    __allocation_guard_c7dc::__Cr_ctor_T_usize_52_dbd29::<MockPlatform_MockTaskRunner>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_c7dc::__get(guard);
    __shared_ptr_emplace::<MockPlatform_MockTaskRunner, 136>::__Cr_ctor_allocator_MockTaskRunner_136_d4468(
        p_1, __alloc,
    );
    let control_block = __allocation_guard_c7dc::__release_ptr(guard);
    shared_ptr::<MockPlatform_MockTaskRunner, *mut MockPlatform_MockTaskRunner>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<MockPlatform_MockTaskRunner, 136>>(__shared_ptr_emplace::<MockPlatform_MockTaskRunner, 136>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_4321(
    __alloc: allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>,
) -> shared_ptr<
    crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
> {
    rt::local!(guard, __allocation_guard_78d4);
    __allocation_guard_78d4::__Cr_ctor_T_usize_52_dbd29::<
        crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_78d4::__get(guard);
    __shared_ptr_emplace::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>::__Cr_ctor_allocator_MockTaskRunner_136_e54f9(p_1, __alloc);
    let control_block = __allocation_guard_78d4::__release_ptr(guard);
    shared_ptr::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>>(__shared_ptr_emplace::<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner, 64>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_68e8(
    __alloc: allocator<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>,
    __args: *mut atomic_i32,
) -> shared_ptr<
    crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
    *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
> {
    rt::local!(guard, __allocation_guard_bf4b);
    __allocation_guard_bf4b::__Cr_ctor_T_usize_52_dbd29::<
        crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
    >(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_bf4b::__get(guard);
    __shared_ptr_emplace::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>::ctor_atomic_i32_ptr(p_1, __alloc, __args);
    let control_block = __allocation_guard_bf4b::__release_ptr(guard);
    shared_ptr::<
        crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
        *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
    >::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>,
    >(
        __shared_ptr_emplace::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver, 32>::__get_elem(
            control_block,
        ),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_a792(
    __alloc: allocator<TestResolver>,
    __args: *mut Isolate,
    __args_3: *mut CompilationState,
    __args_4: *mut string,
    __args_5: *mut Handle<WasmModuleObject>,
) -> shared_ptr<TestResolver, *mut TestResolver> {
    rt::local!(guard, __allocation_guard_6f9e);
    __allocation_guard_6f9e::__Cr_ctor_T_usize_52_dbd29::<TestResolver>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_6f9e::__get(guard);
    __shared_ptr_emplace::<TestResolver, 40>::ctor_Isolate_ptr_ref_396c(
        p_1, __alloc, __args, __args_3, __args_4, __args_5,
    );
    let control_block = __allocation_guard_6f9e::__release_ptr(guard);
    shared_ptr::<TestResolver, *mut TestResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<TestResolver, 40>,
    >(__shared_ptr_emplace::<TestResolver, 40>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_c0b8(
    __alloc: allocator<EmptyResolver>,
) -> shared_ptr<EmptyResolver, *mut EmptyResolver> {
    rt::local!(guard, __allocation_guard_7fe7);
    __allocation_guard_7fe7::__Cr_ctor_T_usize_52_dbd29::<EmptyResolver>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_7fe7::__get(guard);
    __shared_ptr_emplace::<EmptyResolver, 8>::ctor_allocator_EmptyResolver(p_1, __alloc);
    let control_block = __allocation_guard_7fe7::__release_ptr(guard);
    shared_ptr::<EmptyResolver, *mut EmptyResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<EmptyResolver, 8>,
    >(__shared_ptr_emplace::<EmptyResolver, 8>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_7cc3(
    __alloc: allocator<MetricsRecorder>,
) -> shared_ptr<MetricsRecorder, *mut MetricsRecorder> {
    rt::local!(guard, __allocation_guard_a792);
    __allocation_guard_a792::__Cr_ctor_T_usize_52_dbd29::<MetricsRecorder>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_a792::__get(guard);
    __shared_ptr_emplace::<MetricsRecorder, 80>::ctor_allocator_MetricsRecorder(p_1, __alloc);
    let control_block = __allocation_guard_a792::__release_ptr(guard);
    shared_ptr::<MetricsRecorder, *mut MetricsRecorder>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<MetricsRecorder, 80>,
    >(__shared_ptr_emplace::<MetricsRecorder, 80>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_4c10(
    __alloc: allocator<WasmCompileHelper_TestResolver>,
) -> shared_ptr<WasmCompileHelper_TestResolver, *mut WasmCompileHelper_TestResolver> {
    rt::local!(guard, __allocation_guard_11cd);
    __allocation_guard_11cd::__Cr_ctor_T_usize_52_dbd29::<WasmCompileHelper_TestResolver>(guard, __alloc, 1);
    let ___guard = rt::guard(guard);
    let p_1 = __allocation_guard_11cd::__get(guard);
    __shared_ptr_emplace::<WasmCompileHelper_TestResolver, 16>::ctor_allocator_TestResolver(p_1, __alloc);
    let control_block = __allocation_guard_11cd::__release_ptr(guard);
    shared_ptr::<WasmCompileHelper_TestResolver, *mut WasmCompileHelper_TestResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<WasmCompileHelper_TestResolver, 16>>(__shared_ptr_emplace::<WasmCompileHelper_TestResolver, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_20378(
    __a: allocator<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> shared_ptr<
    DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
> {
    __allocate_shared_impl_de22(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_a00e6(__a: allocator<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>, __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda) -> shared_ptr<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>{
    __allocate_shared_impl_8651(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_2164c(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
> {
    __allocate_shared_impl_0b24(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_65be4(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
> {
    __allocate_shared_impl_efad(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_ce95e(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
> {
    __allocate_shared_impl_ad4c(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_e122f(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
> {
    __allocate_shared_impl_422d(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_87955(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
> {
    __allocate_shared_impl_148d(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_3fde8(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
> {
    __allocate_shared_impl_b16a(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_1d3a3(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
> {
    __allocate_shared_impl_6977(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_59adf(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
> {
    __allocate_shared_impl_94ae(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_721a3(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
> {
    __allocate_shared_impl_6d61(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_7c91a(
    __a: allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
> {
    __allocate_shared_impl_bf21(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_c3456(
    __a: allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439>,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> shared_ptr<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
> {
    __allocate_shared_impl_93ba(__a, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_38912(
    __a: allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445>,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> shared_ptr<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
> {
    __allocate_shared_impl_10c2(__a, __args)
}

pub unsafe fn allocate_shared_TestPlatform_93e6(
    __a: allocator<TestPlatform>,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> shared_ptr<TestPlatform, *mut TestPlatform> {
    __allocate_shared_impl_45a3(__a, __args)
}

pub unsafe fn allocate_shared_tuple_bool_bool_c288(
    __a: allocator<tuple_bool_bool>,
    __args: bool,
    __args_3: bool,
) -> shared_ptr<tuple_bool_bool, *mut tuple_bool_bool> {
    __allocate_shared_impl_b5b5(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_dadd(
    __a: allocator<tuple_i32_TestCaseData>,
    __args: i32,
    __args_3: *const TestCaseData,
) -> shared_ptr<tuple_i32_TestCaseData, *mut tuple_i32_TestCaseData> {
    __allocate_shared_impl_2eb1(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_b111(
    __a: allocator<tuple_d5eb>,
    __args: MachineRepresentation,
    __args_3: tuple_016c,
) -> shared_ptr<tuple_d5eb, *mut tuple_d5eb> {
    __allocate_shared_impl_a0c4(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_65d6(
    __a: allocator<tuple_ce01>,
    __args: MachineRepresentation,
    __args_3: MachineType,
) -> shared_ptr<tuple_ce01, *mut tuple_ce01> {
    __allocate_shared_impl_03a4(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_128c(
    __a: allocator<tuple_016c>,
    __args: MachineRepresentation,
    __args_3: WriteBarrierKind,
) -> shared_ptr<tuple_016c, *mut tuple_016c> {
    __allocate_shared_impl_57eb(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_e2d1(
    __a: allocator<tuple_ParameterType_i32>,
    __args: ParameterType,
    __args_3: i32,
) -> shared_ptr<tuple_ParameterType_i32, *mut tuple_ParameterType_i32> {
    __allocate_shared_impl_c43d(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_532f(
    __a: allocator<tuple_ValueType_bool_SharedFlag>,
    __args: ValueType,
    __args_3: bool,
    __args_4: StrongAlias<SharedFlagTag, bool>,
) -> shared_ptr<tuple_ValueType_bool_SharedFlag, *mut tuple_ValueType_bool_SharedFlag> {
    __allocate_shared_impl_8e55(__a, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_c9af(
    __a: allocator<tuple_ValueType_SharedFlag>,
    __args: ValueType,
    __args_3: StrongAlias<SharedFlagTag, bool>,
) -> shared_ptr<tuple_ValueType_SharedFlag, *mut tuple_ValueType_SharedFlag> {
    __allocate_shared_impl_209b(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_OnceAction_fn_7e5a(
    __a: allocator<testing_OnceAction_fn_b5201>,
    __args: *mut testing_OnceAction_fn_b5201,
) -> shared_ptr<testing_OnceAction_fn_b5201, *mut testing_OnceAction_fn_b5201> {
    __allocate_shared_impl_4443(__a, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_8604(
    __a: allocator<OnceAction<__Cr_function_7c2b3<usize>>>,
    __args: *mut OnceAction<__Cr_function_7c2b3<usize>>,
) -> __Cr_shared_ptr_OnceAction_fn_f22f2 {
    __allocate_shared_impl_991e(__a, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_9616(
    __a: allocator<OnceAction<__Cr_function_fn_ccfbc>>,
    __args: *mut OnceAction<__Cr_function_fn_ccfbc>,
) -> __Cr_shared_ptr_OnceAction_fn_89df8 {
    __allocate_shared_impl_026c(__a, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_d057(
    __a: allocator<OnceAction<__Cr_function_fn_1027a>>,
    __args: *mut OnceAction<__Cr_function_fn_1027a>,
) -> __Cr_shared_ptr_OnceAction_fn_fc157 {
    __allocate_shared_impl_d402(__a, __args)
}

pub unsafe fn allocate_shared_0a97(
    __a: allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>>,
    __args: OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
) -> shared_ptr_027c {
    __allocate_shared_impl_379d(__a, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_4db1(
    __a: allocator<OnceAction<__Cr_function_fn_96194>>,
    __args: *mut OnceAction<__Cr_function_fn_96194>,
) -> __Cr_shared_ptr_OnceAction_fn_a7ddf {
    __allocate_shared_impl_0d1e(__a, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_2d80(
    __a: allocator<OnceAction<__Cr_function_fn_3eedd>>,
    __args: *mut OnceAction<__Cr_function_fn_3eedd>,
) -> __Cr_shared_ptr_OnceAction_fn_02670 {
    __allocate_shared_impl_3cea(__a, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_e9e0(
    __a: allocator<testing_OnceAction_fn_a9deb>,
    __args: *mut testing_OnceAction_fn_a9deb,
) -> shared_ptr<testing_OnceAction_fn_a9deb, *mut testing_OnceAction_fn_a9deb> {
    __allocate_shared_impl_9308(__a, __args)
}

pub unsafe fn allocate_shared_17da(
    __a: allocator<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
    __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> shared_ptr<
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
> {
    __allocate_shared_impl_6a00(__a, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_2470(
    __a: allocator<OnceAction<__Cr_function_fn_d0930>>,
    __args: *mut OnceAction<__Cr_function_fn_d0930>,
) -> __Cr_shared_ptr_OnceAction_fn_5608c {
    __allocate_shared_impl_557b(__a, __args)
}

pub unsafe fn allocate_shared_OnceImpl_usize_5ada(
    __a: allocator_OnceImpl_usize,
    __args: ReturnAction_OnceImpl<i32, usize>,
) -> shared_ptr_OnceImpl_usize {
    __allocate_shared_impl_b6cf(__a, __args)
}

pub unsafe fn allocate_shared_DeleteNative_fb0c(
    __a: allocator<DeleteNative>,
) -> shared_ptr<DeleteNative, *mut DeleteNative> {
    __allocate_shared_impl_125b(__a)
}

pub unsafe fn allocate_shared_a87c(
    __a: allocator<MockPlatform_MockForegroundTaskRunner>,
    __args: *mut MockPlatform,
) -> shared_ptr<MockPlatform_MockForegroundTaskRunner, *mut MockPlatform_MockForegroundTaskRunner> {
    __allocate_shared_impl_aa4b(__a, __args)
}

pub unsafe fn allocate_shared_MockTaskRunner_d34b(
    __a: allocator<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>,
) -> shared_ptr<
    crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
    *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
> {
    __allocate_shared_impl_637b(__a)
}

pub unsafe fn allocate_shared_DeleteCounter_2c95(
    __a: allocator<DeleteCounter>,
    __args: *mut i32,
) -> shared_ptr<DeleteCounter, *mut DeleteCounter> {
    __allocate_shared_impl_05fb(__a, __args)
}

pub unsafe fn allocate_shared_7157(
    __a: allocator<WithSharedManagedTag>,
    __args: i32,
) -> shared_ptr<WithSharedManagedTag, *mut WithSharedManagedTag> {
    __allocate_shared_impl_f968(__a, __args)
}

pub unsafe fn allocate_shared_MockTaskRunner_6849(
    __a: allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>,
) -> shared_ptr<
    crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
> {
    __allocate_shared_impl_d16f(__a)
}

pub unsafe fn allocate_shared_CompileResolver_1fd3(
    __a: allocator<CompileResolver>,
    __args: *mut CompilationStatus,
    __args_3: *mut string,
    __args_4: *mut Isolate,
    __args_5: *mut CppGCManaged_Ptr<NativeModule>,
) -> shared_ptr<CompileResolver, *mut CompileResolver> {
    __allocate_shared_impl_56f5(__a, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_MockTaskRunner_221a(
    __a: allocator<MockPlatform_MockTaskRunner>,
) -> shared_ptr<MockPlatform_MockTaskRunner, *mut MockPlatform_MockTaskRunner> {
    __allocate_shared_impl_9922(__a)
}

pub unsafe fn allocate_shared_MockTaskRunner_8209(
    __a: allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>,
) -> shared_ptr<
    crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
> {
    __allocate_shared_impl_4321(__a)
}

pub unsafe fn allocate_shared_TestResolver_a795(
    __a: allocator<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>,
    __args: *mut atomic_i32,
) -> shared_ptr<
    crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
    *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
> {
    __allocate_shared_impl_68e8(__a, __args)
}

pub unsafe fn allocate_shared_TestResolver_d474(
    __a: allocator<TestResolver>,
    __args: *mut Isolate,
    __args_3: *mut CompilationState,
    __args_4: *mut string,
    __args_5: *mut Handle<WasmModuleObject>,
) -> shared_ptr<TestResolver, *mut TestResolver> {
    __allocate_shared_impl_a792(__a, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_EmptyResolver_efc5(
    __a: allocator<EmptyResolver>,
) -> shared_ptr<EmptyResolver, *mut EmptyResolver> {
    __allocate_shared_impl_c0b8(__a)
}

pub unsafe fn allocate_shared_MetricsRecorder_d7cf(
    __a: allocator<MetricsRecorder>,
) -> shared_ptr<MetricsRecorder, *mut MetricsRecorder> {
    __allocate_shared_impl_7cc3(__a)
}

pub unsafe fn allocate_shared_TestResolver_dd45(
    __a: allocator<WasmCompileHelper_TestResolver>,
) -> shared_ptr<WasmCompileHelper_TestResolver, *mut WasmCompileHelper_TestResolver> {
    __allocate_shared_impl_4c10(__a)
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f55b4(
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> shared_ptr<
    DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_20378(
        rt::zeroed!(allocator<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a37f9(__args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda) -> shared_ptr<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>{
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_a00e6(rt::zeroed!(allocator<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>), __args)
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_2294f(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_2164c(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f6e3c(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_65be4(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f4422(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_ce95e(
        rt::zeroed!(
            allocator<
                ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
            >
        ),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_45cfc(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_e122f(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_48b18(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_87955(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a8166(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_3fde8(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_e9cbb(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_1d3a3(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_5ae7f(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_59adf(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8d3f0(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_721a3(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_9eec4(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> shared_ptr<
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_7c91a(
        rt::zeroed!(allocator<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_11a94(
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> shared_ptr<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_c3456(
        rt::zeroed!(
            allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439>
        ),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8b61c(
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> shared_ptr<
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
> {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_38912(
        rt::zeroed!(
            allocator<ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445>
        ),
        __args,
    )
}

pub unsafe fn make_shared_TestPlatform_8e3f(
    __args: *mut unique_ptr_DelegatingTracingController,
) -> shared_ptr<TestPlatform, *mut TestPlatform> {
    allocate_shared_TestPlatform_93e6(rt::zeroed!(allocator<TestPlatform>), __args)
}

pub unsafe fn make_shared_tuple_bool_bool_3c83(
    __args: bool,
    __args_2: bool,
) -> shared_ptr<tuple_bool_bool, *mut tuple_bool_bool> {
    allocate_shared_tuple_bool_bool_c288(rt::zeroed!(allocator<tuple_bool_bool>), __args, __args_2)
}

pub unsafe fn make_shared_b728(
    __args: i32,
    __args_2: *const TestCaseData,
) -> shared_ptr<tuple_i32_TestCaseData, *mut tuple_i32_TestCaseData> {
    allocate_shared_dadd(rt::zeroed!(allocator<tuple_i32_TestCaseData>), __args, __args_2)
}

pub unsafe fn make_shared_e200(
    __args: MachineRepresentation,
    __args_2: tuple_016c,
) -> shared_ptr<tuple_d5eb, *mut tuple_d5eb> {
    allocate_shared_b111(rt::zeroed!(allocator<tuple_d5eb>), __args, __args_2)
}

pub unsafe fn make_shared_1a42(
    __args: MachineRepresentation,
    __args_2: MachineType,
) -> shared_ptr<tuple_ce01, *mut tuple_ce01> {
    allocate_shared_65d6(rt::zeroed!(allocator<tuple_ce01>), __args, __args_2)
}

pub unsafe fn make_shared_1013(
    __args: MachineRepresentation,
    __args_2: WriteBarrierKind,
) -> shared_ptr<tuple_016c, *mut tuple_016c> {
    allocate_shared_128c(rt::zeroed!(allocator<tuple_016c>), __args, __args_2)
}

pub unsafe fn make_shared_d826(
    __args: ParameterType,
    __args_2: i32,
) -> shared_ptr<tuple_ParameterType_i32, *mut tuple_ParameterType_i32> {
    allocate_shared_e2d1(rt::zeroed!(allocator<tuple_ParameterType_i32>), __args, __args_2)
}

pub unsafe fn make_shared_4538(
    __args: ValueType,
    __args_2: bool,
    __args_3: StrongAlias<SharedFlagTag, bool>,
) -> shared_ptr<tuple_ValueType_bool_SharedFlag, *mut tuple_ValueType_bool_SharedFlag> {
    allocate_shared_532f(rt::zeroed!(allocator<tuple_ValueType_bool_SharedFlag>), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_f24d(
    __args: ValueType,
    __args_2: StrongAlias<SharedFlagTag, bool>,
) -> shared_ptr<tuple_ValueType_SharedFlag, *mut tuple_ValueType_SharedFlag> {
    allocate_shared_c9af(rt::zeroed!(allocator<tuple_ValueType_SharedFlag>), __args, __args_2)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_946b0(
    __args: *mut testing_OnceAction_fn_b5201,
) -> shared_ptr<testing_OnceAction_fn_b5201, *mut testing_OnceAction_fn_b5201> {
    allocate_shared_OnceAction_fn_7e5a(rt::zeroed!(allocator<testing_OnceAction_fn_b5201>), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_4b418(
    __args: *mut OnceAction<__Cr_function_7c2b3<usize>>,
) -> __Cr_shared_ptr_OnceAction_fn_f22f2 {
    allocate_shared_OnceAction_fn_8604(rt::zeroed!(allocator<OnceAction<__Cr_function_7c2b3<usize>>>), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_44c25(
    __args: *mut OnceAction<__Cr_function_fn_ccfbc>,
) -> __Cr_shared_ptr_OnceAction_fn_89df8 {
    allocate_shared_OnceAction_fn_9616(rt::zeroed!(allocator<OnceAction<__Cr_function_fn_ccfbc>>), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_45348(
    __args: *mut OnceAction<__Cr_function_fn_1027a>,
) -> __Cr_shared_ptr_OnceAction_fn_fc157 {
    allocate_shared_OnceAction_fn_d057(rt::zeroed!(allocator<OnceAction<__Cr_function_fn_1027a>>), __args)
}

pub unsafe fn make_shared_eb84(
    __args: OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
) -> shared_ptr_027c {
    allocate_shared_0a97(
        rt::zeroed!(allocator<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>>),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ef07c(
    __args: *mut OnceAction<__Cr_function_fn_96194>,
) -> __Cr_shared_ptr_OnceAction_fn_a7ddf {
    allocate_shared_OnceAction_fn_4db1(rt::zeroed!(allocator<OnceAction<__Cr_function_fn_96194>>), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_a3b1e(
    __args: *mut OnceAction<__Cr_function_fn_3eedd>,
) -> __Cr_shared_ptr_OnceAction_fn_02670 {
    allocate_shared_OnceAction_fn_2d80(rt::zeroed!(allocator<OnceAction<__Cr_function_fn_3eedd>>), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ed03a(
    __args: *mut testing_OnceAction_fn_a9deb,
) -> shared_ptr<testing_OnceAction_fn_a9deb, *mut testing_OnceAction_fn_a9deb> {
    allocate_shared_OnceAction_fn_e9e0(rt::zeroed!(allocator<testing_OnceAction_fn_a9deb>), __args)
}

pub unsafe fn make_shared_71e9(
    __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> shared_ptr<
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
> {
    allocate_shared_17da(rt::zeroed!(allocator<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_2be08(
    __args: *mut OnceAction<__Cr_function_fn_d0930>,
) -> __Cr_shared_ptr_OnceAction_fn_5608c {
    allocate_shared_OnceAction_fn_2470(rt::zeroed!(allocator<OnceAction<__Cr_function_fn_d0930>>), __args)
}

pub unsafe fn make_shared_OnceImpl_usize_OnceImpl_usize_0(
    __args: ReturnAction_OnceImpl<i32, usize>,
) -> shared_ptr_OnceImpl_usize {
    allocate_shared_OnceImpl_usize_5ada(rt::zeroed!(allocator_OnceImpl_usize), __args)
}

pub unsafe fn make_shared_DeleteNative_0() -> shared_ptr<DeleteNative, *mut DeleteNative> {
    allocate_shared_DeleteNative_fb0c(rt::zeroed!(allocator<DeleteNative>))
}

pub unsafe fn make_shared_1d71(
    __args: *mut MockPlatform,
) -> shared_ptr<MockPlatform_MockForegroundTaskRunner, *mut MockPlatform_MockForegroundTaskRunner> {
    allocate_shared_a87c(rt::zeroed!(allocator<MockPlatform_MockForegroundTaskRunner>), __args)
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_eb3eb() -> shared_ptr<
    crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
    *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
> {
    allocate_shared_MockTaskRunner_d34b(rt::zeroed!(
        allocator<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>
    ))
}

pub unsafe fn make_shared_DeleteCounter_i32_ptr_0(__args: *mut i32) -> shared_ptr<DeleteCounter, *mut DeleteCounter> {
    allocate_shared_DeleteCounter_2c95(rt::zeroed!(allocator<DeleteCounter>), __args)
}

pub unsafe fn make_shared_WithSharedManagedTag_i32_0(
    __args: i32,
) -> shared_ptr<WithSharedManagedTag, *mut WithSharedManagedTag> {
    allocate_shared_7157(rt::zeroed!(allocator<WithSharedManagedTag>), __args)
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_d0799() -> shared_ptr<
    crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
> {
    allocate_shared_MockTaskRunner_6849(rt::zeroed!(
        allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>
    ))
}

pub unsafe fn make_shared_CompileResolver_d169(
    __args: *mut CompilationStatus,
    __args_2: *mut string,
    __args_3: *mut Isolate,
    __args_4: *mut CppGCManaged_Ptr<NativeModule>,
) -> shared_ptr<CompileResolver, *mut CompileResolver> {
    allocate_shared_CompileResolver_1fd3(rt::zeroed!(allocator<CompileResolver>), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_faca2()
-> shared_ptr<MockPlatform_MockTaskRunner, *mut MockPlatform_MockTaskRunner> {
    allocate_shared_MockTaskRunner_221a(rt::zeroed!(allocator<MockPlatform_MockTaskRunner>))
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_9262b() -> shared_ptr<
    crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
> {
    allocate_shared_MockTaskRunner_8209(rt::zeroed!(
        allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>
    ))
}

pub unsafe fn make_shared_TestResolver_atomic_i32_ptr_0(
    __args: *mut atomic_i32,
) -> shared_ptr<
    crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
    *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
> {
    allocate_shared_TestResolver_a795(
        rt::zeroed!(allocator<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>),
        __args,
    )
}

pub unsafe fn make_shared_TestResolver_8dca(
    __args: *mut Isolate,
    __args_2: *mut CompilationState,
    __args_3: *mut string,
    __args_4: *mut Handle<WasmModuleObject>,
) -> shared_ptr<TestResolver, *mut TestResolver> {
    allocate_shared_TestResolver_d474(rt::zeroed!(allocator<TestResolver>), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_EmptyResolver_0() -> shared_ptr<EmptyResolver, *mut EmptyResolver> {
    allocate_shared_EmptyResolver_efc5(rt::zeroed!(allocator<EmptyResolver>))
}

pub unsafe fn make_shared_MetricsRecorder_0() -> shared_ptr<MetricsRecorder, *mut MetricsRecorder> {
    allocate_shared_MetricsRecorder_d7cf(rt::zeroed!(allocator<MetricsRecorder>))
}

pub unsafe fn make_shared_TestResolver_0()
-> shared_ptr<WasmCompileHelper_TestResolver, *mut WasmCompileHelper_TestResolver> {
    allocate_shared_TestResolver_dd45(rt::zeroed!(allocator<WasmCompileHelper_TestResolver>))
}
