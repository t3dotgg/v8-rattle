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

use crate::imports::{__Cr_dtor_ae4bc, __get_deleter};
use crate::include::v8_maybe::Maybe_u32;
use crate::include::v8_metrics::Recorder;
use crate::include::v8_platform::{TaskPriority, TaskRunner};
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_Recorder_1edf9, __shared_ptr_emplace_DefaultJobState_f6ca,
    __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE, shared_ptr_CompilationResultResolver, shared_ptr_Coverage,
    shared_ptr_DefaultJobState, shared_ptr_NativeModule, shared_ptr_Platform, shared_ptr_StreamingDecoder,
    shared_ptr_TaskRunner, shared_ptr_WasmModule, shared_ptr_WasmStreaming, shared_ptr_WasmWrapperHandle,
    shared_ptr_bool, shared_ptr_const_WasmModule,
};
use crate::lib::string::string;
use crate::lib::typeinfo::type_info;
use crate::opaque::recursive_directory_iterator___shared_imp;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__memory::allocation_guard::__allocation_guard_fa51;
use crate::src::copies::lib::__memory::allocator::{allocator_DefaultJobState, allocator_WasmModule, allocator_i32};
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_DefaultJobState;
use crate::src::copies::lib::__memory::pointer_traits::__to_address_700f;
use crate::src::copies::lib::__utility::swap::swap___shared_weak_count_ptr;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_WasmModuleObject;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::wasm::streaming_decoder::StreamingDecoder;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::CompilationResultResolver;
use crate::src::wasm::wasm_module::WasmModule;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::unique_ptr::{default_delete_WasmModule, unique_ptr_WasmModule};
use crate::test_::shared::copies::lib::__memory::allocation_guard::__allocation_guard_f11e;
use crate::test_::shared::copies::lib::__memory::allocator::allocator_TestPlatform;
use crate::test_::shared::copies::lib::__memory::allocator_traits::allocator_traits_allocator_TestPlatform;
use crate::test_::shared::copies::lib::__memory::pointer_traits::__to_address_fee9;
use crate::test_::shared::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_TestPlatform_38ed, __shared_ptr_emplace_TestPlatform_38ed_VTABLE, shared_ptr_TestPlatform,
};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::{
    MockPlatform, MockPlatform_MockForegroundTaskRunner,
};
use crate::test_::unittests::copies::lib::__memory::allocation_guard::{
    __allocation_guard_007f, __allocation_guard_02d3, __allocation_guard_11cd, __allocation_guard_1390,
    __allocation_guard_1b70, __allocation_guard_1e33, __allocation_guard_2592, __allocation_guard_2ebe,
    __allocation_guard_36f1, __allocation_guard_3a6e, __allocation_guard_3fd7, __allocation_guard_5102,
    __allocation_guard_5775, __allocation_guard_5a9d, __allocation_guard_5ef5, __allocation_guard_5fde,
    __allocation_guard_60c0, __allocation_guard_6162, __allocation_guard_629d, __allocation_guard_67ea,
    __allocation_guard_6f6c, __allocation_guard_6f9e, __allocation_guard_7103, __allocation_guard_721c,
    __allocation_guard_7354, __allocation_guard_78d4, __allocation_guard_7fe7, __allocation_guard_83c1,
    __allocation_guard_8683, __allocation_guard_8f5b, __allocation_guard_9072, __allocation_guard_9742,
    __allocation_guard_a0ea, __allocation_guard_a1df, __allocation_guard_a792, __allocation_guard_ad58,
    __allocation_guard_bddf, __allocation_guard_bf4b, __allocation_guard_c509, __allocation_guard_c7dc,
    __allocation_guard_ca2b, __allocation_guard_dc65, __allocation_guard_ddb3, __allocation_guard_e588,
    __allocation_guard_f3a7, __allocation_guard_f5bb, __allocation_guard_f984,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_Lambda_20cc3, __Cr_allocator_Lambda_487b5, __Cr_allocator_Lambda_790e4, __Cr_allocator_Lambda_81981,
    __Cr_allocator_Lambda_8a9e9, __Cr_allocator_Lambda_90fbc, __Cr_allocator_Lambda_9a196, __Cr_allocator_Lambda_abe67,
    __Cr_allocator_Lambda_c4585, __Cr_allocator_Lambda_d9188, __Cr_allocator_Lambda_e9ee4, __Cr_allocator_Lambda_fa120,
    __Cr_allocator_Lambda_fb430, __Cr_allocator_Lambda_fea2d, __Cr_allocator_MockTaskRunner_70191,
    __Cr_allocator_MockTaskRunner_78e73, __Cr_allocator_MockTaskRunner_dc469, __Cr_allocator_MockTaskRunner_f667d,
    __Cr_allocator_MockTaskRunner_f73bf, __Cr_allocator_OnceAction_fn_01d1c, __Cr_allocator_OnceAction_fn_12dd2,
    __Cr_allocator_OnceAction_fn_545b0, __Cr_allocator_OnceAction_fn_55b5d, __Cr_allocator_OnceAction_fn_8c7c9,
    __Cr_allocator_OnceAction_fn_9b26a, __Cr_allocator_OnceAction_fn_9d6ef, __Cr_allocator_OnceAction_fn_c1490,
    __Cr_allocator_State_550f7, __Cr_allocator_State_b87d9, __Cr_allocator_State_fe3a6, __Cr_allocator_TestInfo_02f6d,
    __Cr_allocator_TestInfo_03725, __Cr_allocator_TestInfo_03bda, __Cr_allocator_TestInfo_08381,
    __Cr_allocator_TestInfo_16fe0, __Cr_allocator_TestInfo_1baa7, __Cr_allocator_TestInfo_2769f,
    __Cr_allocator_TestInfo_29417, __Cr_allocator_TestInfo_2a370, __Cr_allocator_TestInfo_2bc8e,
    __Cr_allocator_TestInfo_2e4cc, __Cr_allocator_TestInfo_3aea8, __Cr_allocator_TestInfo_48c29,
    __Cr_allocator_TestInfo_4c84b, __Cr_allocator_TestInfo_57a7f, __Cr_allocator_TestInfo_5a27d,
    __Cr_allocator_TestInfo_68337, __Cr_allocator_TestInfo_69acc, __Cr_allocator_TestInfo_6ec58,
    __Cr_allocator_TestInfo_7b14f, __Cr_allocator_TestInfo_8421e, __Cr_allocator_TestInfo_852db,
    __Cr_allocator_TestInfo_a1017, __Cr_allocator_TestInfo_a8881, __Cr_allocator_TestInfo_aa4be,
    __Cr_allocator_TestInfo_c1c24, __Cr_allocator_TestInfo_ca397, __Cr_allocator_TestInfo_d9e41,
    __Cr_allocator_TestInfo_e2b66, __Cr_allocator_TestInfo_e8c84, __Cr_allocator_TestInfo_ef386,
    __Cr_allocator_TestInfo_f2e39, __Cr_allocator_TestInfo_f7635, __Cr_allocator_TestResolver_5deff,
    __Cr_allocator_TestResolver_e0773, __Cr_allocator_TestResolver_fa028, __Cr_allocator_TypedExpectation_fn_27e00,
    __Cr_allocator_TypedExpectation_fn_397b6, __Cr_allocator_TypedExpectation_fn_48603,
    __Cr_allocator_TypedExpectation_fn_53ff9, __Cr_allocator_TypedExpectation_fn_6ae94,
    __Cr_allocator_TypedExpectation_fn_75531, __Cr_allocator_TypedExpectation_fn_7a145,
    __Cr_allocator_TypedExpectation_fn_7c350, __Cr_allocator_TypedExpectation_fn_ae198,
    __Cr_allocator_TypedExpectation_fn_b0846, __Cr_allocator_TypedExpectation_fn_b1338,
    __Cr_allocator_TypedExpectation_fn_bc516, __Cr_allocator_TypedExpectation_fn_bf1f5,
    __Cr_allocator_TypedExpectation_fn_e64dd, __Cr_allocator_TypedExpectation_fn_f31cb, allocator_00ce, allocator_00ec,
    allocator_02df, allocator_03bf, allocator_0432, allocator_046f, allocator_060e, allocator_0642, allocator_076a,
    allocator_079f, allocator_0846, allocator_0c7a, allocator_0d80, allocator_1138, allocator_14eb, allocator_17cc,
    allocator_183d, allocator_1844, allocator_1978, allocator_19b6, allocator_1ae5, allocator_1d39, allocator_208e,
    allocator_20a5, allocator_2191, allocator_2245, allocator_22dd, allocator_2404, allocator_25fa, allocator_2615,
    allocator_2638, allocator_2661, allocator_26d6, allocator_286a, allocator_28ef, allocator_2c38, allocator_2c48,
    allocator_2c56, allocator_2d86, allocator_311b, allocator_32b4, allocator_3373, allocator_33b8, allocator_38d5,
    allocator_3b40, allocator_3cba, allocator_3d99, allocator_4188, allocator_45a4, allocator_4818, allocator_48a3,
    allocator_4941, allocator_4abd, allocator_4b01, allocator_4bc4, allocator_4c58, allocator_4d57, allocator_4fc2,
    allocator_503d, allocator_5094, allocator_50fa, allocator_52f3, allocator_5460, allocator_54d0, allocator_55d6,
    allocator_5698, allocator_5a0a, allocator_5bcc, allocator_5bfa, allocator_5e31, allocator_60cd, allocator_60f0,
    allocator_6132, allocator_62ae, allocator_641b, allocator_6599, allocator_6712, allocator_6970, allocator_6aba,
    allocator_6b92, allocator_6c62, allocator_6e22, allocator_6f63, allocator_6fba, allocator_7139, allocator_715e,
    allocator_71d5, allocator_767c, allocator_7986, allocator_7a0a, allocator_7b9a, allocator_7d96, allocator_7e24,
    allocator_7ffa, allocator_8047, allocator_8174, allocator_8335, allocator_852a, allocator_88b0, allocator_8f3b,
    allocator_8f8c, allocator_9350, allocator_9447, allocator_964f, allocator_9669, allocator_9963, allocator_999a,
    allocator_9aa3, allocator_9b92, allocator_9c8f, allocator_9d80, allocator_9db1, allocator_9f39,
    allocator_CompileResolver, allocator_DeleteCounter, allocator_DeleteNative, allocator_EmptyResolver,
    allocator_Maybe_u32, allocator_MetricsRecorder, allocator_MockCompilationResolver,
    allocator_MockForegroundTaskRunner, allocator_OnceImpl_usize, allocator_ParamGeneratorInterface_bool,
    allocator_ParamGeneratorInterface_i32, allocator_ParamGeneratorInterface_path, allocator_RE, allocator_Reduction,
    allocator_WithSharedManagedTag, allocator_a0d4, allocator_a283, allocator_a3dd, allocator_a495, allocator_a50e,
    allocator_a705, allocator_a725, allocator_a97d, allocator_aa34, allocator_ab95, allocator_ac31, allocator_af17,
    allocator_b197, allocator_b1c8, allocator_b220, allocator_b262, allocator_b298, allocator_b37e, allocator_b431,
    allocator_b4e5, allocator_b504, allocator_b53f, allocator_b5bf, allocator_b6b9, allocator_ba6e, allocator_ba73,
    allocator_baf7, allocator_bc18, allocator_be5f, allocator_be62, allocator_bf49, allocator_c01e, allocator_c094,
    allocator_c2da, allocator_c329, allocator_c3f0, allocator_c466, allocator_c6eb, allocator_c8d9, allocator_c9e2,
    allocator_c9e7, allocator_cc66, allocator_ce48, allocator_cf56, allocator_d261, allocator_d2f0, allocator_d4c8,
    allocator_d5a7, allocator_d688, allocator_d825, allocator_d865, allocator_dbbe, allocator_dc6e, allocator_dee4,
    allocator_df2f, allocator_e2ac, allocator_e88a, allocator_e963, allocator_ec32, allocator_ecac, allocator_ee3e,
    allocator_eeef, allocator_efdc, allocator_f0f8, allocator_f212, allocator_f4ad, allocator_f584, allocator_f5e3,
    allocator_f768, allocator_f90c, allocator_f991, allocator_fcec, allocator_fdad, allocator_fdb8,
    allocator_tuple_ParameterType_i32, allocator_tuple_ValueType_SharedFlag, allocator_tuple_ValueType_bool_SharedFlag,
    allocator_tuple_bool_bool, allocator_tuple_i32_TestCaseData,
};
use crate::test_::unittests::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Lambda_22b2f, __Cr_allocator_traits_allocator_Lambda_2406f,
    __Cr_allocator_traits_allocator_Lambda_34722, __Cr_allocator_traits_allocator_Lambda_3cb38,
    __Cr_allocator_traits_allocator_Lambda_5fd26, __Cr_allocator_traits_allocator_Lambda_649e7,
    __Cr_allocator_traits_allocator_Lambda_7be8f, __Cr_allocator_traits_allocator_Lambda_88cc5,
    __Cr_allocator_traits_allocator_Lambda_aeb85, __Cr_allocator_traits_allocator_Lambda_c3131,
    __Cr_allocator_traits_allocator_Lambda_cc5df, __Cr_allocator_traits_allocator_Lambda_e81a1,
    __Cr_allocator_traits_allocator_Lambda_f22b6, __Cr_allocator_traits_allocator_Lambda_f72e0,
    __Cr_allocator_traits_allocator_MockTaskRunner_93998, __Cr_allocator_traits_allocator_MockTaskRunner_9e78e,
    __Cr_allocator_traits_allocator_MockTaskRunner_abf78, __Cr_allocator_traits_allocator_MockTaskRunner_f4245,
    __Cr_allocator_traits_allocator_OnceAction_fn_054af, __Cr_allocator_traits_allocator_OnceAction_fn_2695a,
    __Cr_allocator_traits_allocator_OnceAction_fn_3ca1b, __Cr_allocator_traits_allocator_OnceAction_fn_51569,
    __Cr_allocator_traits_allocator_OnceAction_fn_551fb, __Cr_allocator_traits_allocator_OnceAction_fn_75a5a,
    __Cr_allocator_traits_allocator_OnceAction_fn_a5e62, __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c,
    __Cr_allocator_traits_allocator_TestResolver_9e8ce, __Cr_allocator_traits_allocator_TestResolver_a7f2c,
    __Cr_allocator_traits_allocator_TestResolver_ddbe2, allocator_traits_139a, allocator_traits_1673,
    allocator_traits_16b3, allocator_traits_1e05, allocator_traits_233c, allocator_traits_2887, allocator_traits_2bea,
    allocator_traits_31a6, allocator_traits_3432, allocator_traits_37a4, allocator_traits_3816, allocator_traits_39ba,
    allocator_traits_3aa8, allocator_traits_402f, allocator_traits_40c9, allocator_traits_44ff, allocator_traits_4989,
    allocator_traits_4c40, allocator_traits_4c9d, allocator_traits_4cf6, allocator_traits_4dbe, allocator_traits_4ef2,
    allocator_traits_4ef9, allocator_traits_4f5f, allocator_traits_525b, allocator_traits_5387, allocator_traits_54bc,
    allocator_traits_57b1, allocator_traits_5961, allocator_traits_5b9b, allocator_traits_5f1b, allocator_traits_6373,
    allocator_traits_6563, allocator_traits_6824, allocator_traits_691e, allocator_traits_76c6, allocator_traits_797b,
    allocator_traits_8407, allocator_traits_8c77, allocator_traits_92be, allocator_traits_9393,
    allocator_traits_allocator_CompileResolver, allocator_traits_allocator_DeleteCounter,
    allocator_traits_allocator_DeleteNative, allocator_traits_allocator_EmptyResolver,
    allocator_traits_allocator_MetricsRecorder, allocator_traits_allocator_OnceImpl_usize,
    allocator_traits_allocator_WithSharedManagedTag, allocator_traits_allocator_tuple_bool_bool,
    allocator_traits_allocator_tuple_i32_TestCaseData, allocator_traits_b14a, allocator_traits_b4df,
    allocator_traits_b4f9, allocator_traits_b6f3, allocator_traits_b9f6, allocator_traits_bc3b, allocator_traits_bc71,
    allocator_traits_c27a, allocator_traits_c2ce, allocator_traits_c451, allocator_traits_d0ed, allocator_traits_d0fa,
    allocator_traits_dc1e, allocator_traits_dc33, allocator_traits_ea18,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    __to_address_0373, __to_address_0d70, __to_address_2824, __to_address_2cdc, __to_address_34ea, __to_address_3d90,
    __to_address_4f1f, __to_address_51c1, __to_address_51c7, __to_address_5e5e, __to_address_6441, __to_address_6586,
    __to_address_6f33, __to_address_7032, __to_address_7311, __to_address_7574, __to_address_770c, __to_address_80fd,
    __to_address_82df, __to_address_86ab, __to_address_870e, __to_address_8d04, __to_address_8d45, __to_address_9bed,
    __to_address_9d83, __to_address_9f3f, __to_address_a3a3, __to_address_a6cc, __to_address_ac46, __to_address_badd,
    __to_address_bdfd, __to_address_c836, __to_address_c8b2, __to_address_c8fb, __to_address_cac7, __to_address_cd6c,
    __to_address_d190, __to_address_d4e8, __to_address_d7f5, __to_address_d993, __to_address_e2a4, __to_address_e3c6,
    __to_address_e4de, __to_address_ee33, __to_address_f36f, __to_address_f3e5, __to_address_fca1, pointer_traits_02c5,
    pointer_traits_0335, pointer_traits_037f, pointer_traits_0959, pointer_traits_0973, pointer_traits_0a57,
    pointer_traits_0afc, pointer_traits_0b74, pointer_traits_0dae, pointer_traits_0e28, pointer_traits_0fb5,
    pointer_traits_1069, pointer_traits_116b, pointer_traits_12ad, pointer_traits_13d3, pointer_traits_13ef,
    pointer_traits_1488, pointer_traits_14c2, pointer_traits_1611, pointer_traits_1969, pointer_traits_19a5,
    pointer_traits_1d07, pointer_traits_1db6, pointer_traits_1ddb, pointer_traits_20ed, pointer_traits_217e,
    pointer_traits_2383, pointer_traits_2481, pointer_traits_297b, pointer_traits_2a54, pointer_traits_2bdc,
    pointer_traits_2d31, pointer_traits_2e52, pointer_traits_3116, pointer_traits_332b, pointer_traits_332e,
    pointer_traits_34f0, pointer_traits_35ad, pointer_traits_35d5, pointer_traits_3716, pointer_traits_3938,
    pointer_traits_3bbe, pointer_traits_3f86, pointer_traits_40c2, pointer_traits_40de, pointer_traits_4533,
    pointer_traits_4676, pointer_traits_46ba, pointer_traits_4776, pointer_traits_48cf, pointer_traits_4cad,
    pointer_traits_4cba, pointer_traits_4d20, pointer_traits_5094, pointer_traits_514b, pointer_traits_515d,
    pointer_traits_56a4, pointer_traits_5abc, pointer_traits_5b67, pointer_traits_5c0d, pointer_traits_5d96,
    pointer_traits_5e57, pointer_traits_5f36, pointer_traits_601c, pointer_traits_61c1, pointer_traits_62a1,
    pointer_traits_649c, pointer_traits_67c4, pointer_traits_68f8, pointer_traits_69e3, pointer_traits_6bdc,
    pointer_traits_710a, pointer_traits_71e5, pointer_traits_733f, pointer_traits_73e9, pointer_traits_793c,
    pointer_traits_7d05, pointer_traits_7d63, pointer_traits_808a, pointer_traits_8180, pointer_traits_8204,
    pointer_traits_85dd, pointer_traits_88b4, pointer_traits_8ab2, pointer_traits_8c7e, pointer_traits_8c94,
    pointer_traits_8d62, pointer_traits_90b7, pointer_traits_93ca, pointer_traits_94c2, pointer_traits_9725,
    pointer_traits_992a, pointer_traits_9ede, pointer_traits_a372, pointer_traits_a477, pointer_traits_a4c1,
    pointer_traits_a60a, pointer_traits_a686, pointer_traits_aa41, pointer_traits_ad5c, pointer_traits_aec8,
    pointer_traits_b049, pointer_traits_b135, pointer_traits_b229, pointer_traits_b3d7, pointer_traits_b40b,
    pointer_traits_b81c, pointer_traits_b85f, pointer_traits_b98d, pointer_traits_b9dc, pointer_traits_ba52,
    pointer_traits_ba64, pointer_traits_bc26, pointer_traits_bd35, pointer_traits_c0e9, pointer_traits_c1f0,
    pointer_traits_c2c6, pointer_traits_c585, pointer_traits_c5cd, pointer_traits_ca9b, pointer_traits_ccdc,
    pointer_traits_cee9, pointer_traits_ceee, pointer_traits_cf9f, pointer_traits_d1fd, pointer_traits_daf1,
    pointer_traits_deb4, pointer_traits_e041, pointer_traits_e256, pointer_traits_e3e4, pointer_traits_e509,
    pointer_traits_e61e, pointer_traits_e642, pointer_traits_e6aa, pointer_traits_edd9, pointer_traits_ef96,
    pointer_traits_f0a6, pointer_traits_f119, pointer_traits_f361, pointer_traits_f53a, pointer_traits_f890,
    pointer_traits_f903, pointer_traits_fb36, pointer_traits_fbb9, pointer_traits_fe36,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_default_delete_650a_6650a, __Cr_default_delete_7147_57147, __Cr_default_delete_8900_38900,
    __Cr_default_delete_State_3240a, __Cr_default_delete_State_75d84, __Cr_default_delete_State_7d1e6,
    __Cr_default_delete_TestInfo_08ba2, __Cr_default_delete_TestInfo_0bc00, __Cr_default_delete_TestInfo_19e9c,
    __Cr_default_delete_TestInfo_2412f, __Cr_default_delete_TestInfo_2504b, __Cr_default_delete_TestInfo_2da22,
    __Cr_default_delete_TestInfo_3b4ac, __Cr_default_delete_TestInfo_3ce7a, __Cr_default_delete_TestInfo_40f15,
    __Cr_default_delete_TestInfo_44f6e, __Cr_default_delete_TestInfo_562cc, __Cr_default_delete_TestInfo_59ed4,
    __Cr_default_delete_TestInfo_74ee4, __Cr_default_delete_TestInfo_786e4, __Cr_default_delete_TestInfo_7adf4,
    __Cr_default_delete_TestInfo_87761, __Cr_default_delete_TestInfo_8a095, __Cr_default_delete_TestInfo_9eff4,
    __Cr_default_delete_TestInfo_9f937, __Cr_default_delete_TestInfo_a5e5d, __Cr_default_delete_TestInfo_a7de5,
    __Cr_default_delete_TestInfo_a9f9e, __Cr_default_delete_TestInfo_b78b4, __Cr_default_delete_TestInfo_bbb33,
    __Cr_default_delete_TestInfo_c4549, __Cr_default_delete_TestInfo_c4ad7, __Cr_default_delete_TestInfo_cb2ce,
    __Cr_default_delete_TestInfo_cbc94, __Cr_default_delete_TestInfo_d21f3, __Cr_default_delete_TestInfo_d9118,
    __Cr_default_delete_TestInfo_e4604, __Cr_default_delete_TestInfo_e7f74, __Cr_default_delete_TestInfo_f890e,
    __Cr_default_delete_TypedExpectation_fn_2f18d, __Cr_default_delete_TypedExpectation_fn_5786e,
    __Cr_default_delete_TypedExpectation_fn_98ff5, __Cr_default_delete_TypedExpectation_fn_99d5b,
    __Cr_default_delete_TypedExpectation_fn_b3323, __Cr_default_delete_TypedExpectation_fn_b53c7,
    __Cr_default_delete_TypedExpectation_fn_be6e9, __Cr_default_delete_TypedExpectation_fn_bed7a,
    __Cr_default_delete_TypedExpectation_fn_c7b51, __Cr_default_delete_TypedExpectation_fn_c9a11,
    __Cr_default_delete_TypedExpectation_fn_d700f, __Cr_default_delete_TypedExpectation_fn_e1eb6,
    __Cr_default_delete_TypedExpectation_fn_e80ba, __Cr_default_delete_TypedExpectation_fn_ed018,
    __Cr_default_delete_TypedExpectation_fn_f6fe3, __Cr_default_delete_a29c_6a29c, __Cr_default_delete_d2b9_ad2b9,
    __Cr_unique_ptr_24bc_624bc, __Cr_unique_ptr_3b85_73b85, __Cr_unique_ptr_57f4_88a6613dd46d57f4,
    __Cr_unique_ptr_7ec2_f7ec2, __Cr_unique_ptr_9f94_99f94, __Cr_unique_ptr_JobTest_05ebb,
    __Cr_unique_ptr_JobTest_0eb16, __Cr_unique_ptr_JobTest_276e7, __Cr_unique_ptr_JobTest_61dc3,
    __Cr_unique_ptr_JobTest_7f568, __Cr_unique_ptr_JobTest_9c28a, __Cr_unique_ptr_JobTest_dd431,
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
    __Cr_unique_ptr_TypedExpectation_fn_f0b9c, __Cr_unique_ptr_eb17_4eb17, __Cr_unique_ptr_ec37_8ec37,
    __Cr_unique_ptr_ffb4_cffb4, default_delete_140c, default_delete_1473, default_delete_155d, default_delete_1beb,
    default_delete_2311, default_delete_2427, default_delete_2876, default_delete_2cd3, default_delete_2ecd,
    default_delete_3742, default_delete_3980, default_delete_3994, default_delete_5f68, default_delete_6826,
    default_delete_6bcf, default_delete_74ee, default_delete_7af9, default_delete_8654, default_delete_9434,
    default_delete_9e8a, default_delete_9f26, default_delete_Maybe_u32, default_delete_MockCompilationResolver,
    default_delete_MockTaskRunner, default_delete_ParamGeneratorInterface_bool,
    default_delete_ParamGeneratorInterface_i32, default_delete_ParamGeneratorInterface_path, default_delete_Reduction,
    default_delete_a9cf, default_delete_c5a7, default_delete_c8b9, default_delete_cba5, default_delete_cc5a,
    default_delete_const_RE, default_delete_d145, default_delete_d39e, default_delete_d571, default_delete_d6d0,
    default_delete_e309, default_delete_ebcd, default_delete_i32, unique_ptr_0642, unique_ptr_1b04, unique_ptr_213c,
    unique_ptr_2f6e, unique_ptr_3f21, unique_ptr_40a8, unique_ptr_495e, unique_ptr_5558, unique_ptr_608a,
    unique_ptr_6f3c, unique_ptr_7438, unique_ptr_7e0e, unique_ptr_7fa3, unique_ptr_8094, unique_ptr_81af,
    unique_ptr_8381, unique_ptr_83d7, unique_ptr_83f7, unique_ptr_9512, unique_ptr_9c50, unique_ptr_9cf0,
    unique_ptr_DelegatingTracingController, unique_ptr_Maybe_u32, unique_ptr_MockCompilationResolver,
    unique_ptr_MockTaskRunner, unique_ptr_ParamGeneratorInterface_bool, unique_ptr_ParamGeneratorInterface_i32,
    unique_ptr_ParamGeneratorInterface_path, unique_ptr_Reduction, unique_ptr_a75f, unique_ptr_b0b7, unique_ptr_cd97,
    unique_ptr_const_RE, unique_ptr_d017, unique_ptr_d0aa, unique_ptr_db3b, unique_ptr_e2bd, unique_ptr_fba2,
    unique_ptr_i32,
};
use crate::test_::unittests::copies::lib::__utility::swap::{
    swap_3b03, swap_9081, swap_Coverage_ptr, swap_DeleteCounter_ptr, swap_a111, swap_bfeb,
    swap_tuple_ParameterType_i32_ptr, swap_tuple_ValueType_SharedFlag_ptr, swap_tuple_bool_bool_ptr,
    swap_tuple_i32_TestCaseData_ptr,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_016c, tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool,
    tuple_ce01, tuple_d5eb, tuple_i32_TestCaseData,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_string_f9bb;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_TypedExpectation_fn_0a38c, internal_TypedExpectation_fn_288ca, internal_TypedExpectation_fn_2d598,
    internal_TypedExpectation_fn_40b6e, internal_TypedExpectation_fn_466db, internal_TypedExpectation_fn_4ad7a,
    internal_TypedExpectation_fn_51e9f, internal_TypedExpectation_fn_93854, internal_TypedExpectation_fn_94e9d,
    internal_TypedExpectation_fn_a107c, internal_TypedExpectation_fn_bd0b6, internal_TypedExpectation_fn_d81f1,
    internal_TypedExpectation_fn_e2b09, internal_TypedExpectation_fn_e88a1, internal_TypedExpectation_fn_f1f5f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParamGeneratorInterface_8772,
    ParamGeneratorInterface_99f5, ParamGeneratorInterface_9c79, ParamGeneratorInterface_AddOrSub128, ParamGeneratorInterface_AddressType,
    ParamGeneratorInterface_ArchShuffle, ParamGeneratorInterface_BinaryOperation, ParamGeneratorInterface_BoundedLoop, ParamGeneratorInterface_BoundedPartialLoop,
    ParamGeneratorInterface_CompileType, ParamGeneratorInterface_ElementAccess, ParamGeneratorInterface_FlagAndName, ParamGeneratorInterface_FunctionId,
    ParamGeneratorInterface_LoadWithToInt64Extension, ParamGeneratorInterface_MachInst2, ParamGeneratorInterface_MachineRepresentation,
    ParamGeneratorInterface_MachineType, ParamGeneratorInterface_MemoryAccess, ParamGeneratorInterface_MicrotaskQueueTestConfig,
    ParamGeneratorInterface_OverflowBinopOp, ParamGeneratorInterface_ParameterType, ParamGeneratorInterface_PureOperator, ParamGeneratorInterface_SharedFlag,
    ParamGeneratorInterface_ShuffleWithZeroInput, ParamGeneratorInterface_SwizzleConstants, ParamGeneratorInterface_TestCaseData,
    ParamGeneratorInterface_TrapHandlerStyle, ParamGeneratorInterface_ValueType, ParamGeneratorInterface_WriteBarrierKind, ParamGeneratorInterface_bool,
    ParamGeneratorInterface_i32, ParamGeneratorInterface_path, ParamGeneratorInterface_tuple_ParameterType_i32, ParamGeneratorInterface_tuple_ValueType_SharedFlag,
    ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag, ParamGeneratorInterface_tuple_bool_bool, ParamGeneratorInterface_tuple_i32_TestCaseData,
    ParameterizedTestSuiteInfo_03b1_TestInfo, ParameterizedTestSuiteInfo_1ec9_TestInfo, ParameterizedTestSuiteInfo_35d5_TestInfo,
    ParameterizedTestSuiteInfo_6818_TestInfo, ParameterizedTestSuiteInfo_6b70_TestInfo, ParameterizedTestSuiteInfo_86e2_TestInfo,
    ParameterizedTestSuiteInfo_8d2e_TestInfo, ParameterizedTestSuiteInfo_9090_TestInfo, ParameterizedTestSuiteInfo_9591_TestInfo,
    ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo, ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo, ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo, ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo, ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo, ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo, ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo,
    ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo, ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo, ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo,
    ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo, ParameterizedTestSuiteInfo_a031_TestInfo, ParameterizedTestSuiteInfo_ab71_TestInfo,
    ParameterizedTestSuiteInfo_b4c7_TestInfo, ParameterizedTestSuiteInfo_cc61_TestInfo, ParameterizedTestSuiteInfo_d072_TestInfo,
    ParameterizedTestSuiteInfo_d5b8_TestInfo, ParameterizedTestSuiteInfo_e22d_TestInfo, ParameterizedTestSuiteInfo_e542_TestInfo,
    ParameterizedTestSuiteInfo_ee71_TestInfo, ParameterizedTestSuiteInfo_f291_TestInfo, internal_ParamGeneratorInterface_SharedOperator_26c33,
internal_ParamGeneratorInterface_SharedOperator_799fb};
use crate::test_::unittests::heap::cppgc::gc_invoker_unittest::MockTaskRunner;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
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
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    CompilationState, MockPlatform_MockTaskRunner, TestResolver,
};
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
use crate::test_::unittests::wasm::wasm_metrics_unittest::{CompilationStatus, CompileResolver, MetricsRecorder};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::MockCompilationResolver;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32, OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    ReturnAction_Maybe_u32_Impl_Maybe_u32_State, ReturnAction_i32_Impl_usize_State, ReturnAction_i32_OnceImpl_usize,
    testing_OnceAction_fn_0502b, testing_OnceAction_fn_4ad44, testing_OnceAction_fn_4c147, testing_OnceAction_fn_5842d,
    testing_OnceAction_fn_9f2f6, testing_OnceAction_fn_a9deb, testing_OnceAction_fn_b2a95, testing_OnceAction_fn_b5201,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::RE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e410 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut flat_hash_map_string_f9bb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e410_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_e410),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_e410),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_e410),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_e410, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_e410),
}

unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_0(p0: *mut __shared_ptr_pointer_e410) {
    __shared_ptr_pointer_e410::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_1(p0: *mut __shared_ptr_pointer_e410) {
    __shared_ptr_pointer_e410::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e410_VTABLE_2(p0: *mut __shared_ptr_pointer_e410) {
    __shared_ptr_pointer_e410::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_e410 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_const_RE_ptr_636d {
    pub base: __shared_weak_count,
    pub __ptr_: *const RE,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_const_RE_ptr_636d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_const_RE_ptr_636d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_const_RE_ptr_636d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_const_RE_ptr_636d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_const_RE_ptr_636d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_const_RE_ptr_636d),
}

unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_0(p0: *mut __shared_ptr_pointer_const_RE_ptr_636d) {
    __shared_ptr_pointer_const_RE_ptr_636d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_1(p0: *mut __shared_ptr_pointer_const_RE_ptr_636d) {
    __shared_ptr_pointer_const_RE_ptr_636d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_const_RE_ptr_636d_VTABLE_2(p0: *mut __shared_ptr_pointer_const_RE_ptr_636d) {
    __shared_ptr_pointer_const_RE_ptr_636d::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_const_RE_ptr_636d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1d1f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut MockTaskRunner,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1d1f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_1d1f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_1d1f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_1d1f),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_1d1f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_1d1f),
}

unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_0(p0: *mut __shared_ptr_pointer_1d1f) {
    __shared_ptr_pointer_1d1f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_1(p0: *mut __shared_ptr_pointer_1d1f) {
    __shared_ptr_pointer_1d1f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1d1f_VTABLE_2(p0: *mut __shared_ptr_pointer_1d1f) {
    __shared_ptr_pointer_1d1f::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_1d1f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_i32_ptr_5ba0 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_i32_ptr_5ba0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_i32_ptr_5ba0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_i32_ptr_5ba0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_i32_ptr_5ba0),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_i32_ptr_5ba0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_i32_ptr_5ba0),
}

unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_0(p0: *mut __shared_ptr_pointer_i32_ptr_5ba0) {
    __shared_ptr_pointer_i32_ptr_5ba0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_1(p0: *mut __shared_ptr_pointer_i32_ptr_5ba0) {
    __shared_ptr_pointer_i32_ptr_5ba0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_i32_ptr_5ba0_VTABLE_2(p0: *mut __shared_ptr_pointer_i32_ptr_5ba0) {
    __shared_ptr_pointer_i32_ptr_5ba0::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_i32_ptr_5ba0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_15a0 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_15a0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_15a0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_15a0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_15a0),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_15a0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_15a0),
}

unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_0(p0: *mut __shared_ptr_pointer_15a0) {
    __shared_ptr_pointer_15a0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_1(p0: *mut __shared_ptr_pointer_15a0) {
    __shared_ptr_pointer_15a0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_15a0_VTABLE_2(p0: *mut __shared_ptr_pointer_15a0) {
    __shared_ptr_pointer_15a0::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_15a0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_2e81 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_2e81_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e81),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e81),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e81),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_2e81, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_2e81),
}

unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_0(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_1(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_2e81_VTABLE_2(p0: *mut __shared_ptr_pointer_2e81) {
    __shared_ptr_pointer_2e81::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_2e81 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_9dd7 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_9dd7_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_9dd7),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_9dd7),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_9dd7),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_9dd7, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_9dd7),
}

unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_0(p0: *mut __shared_ptr_pointer_9dd7) {
    __shared_ptr_pointer_9dd7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_1(p0: *mut __shared_ptr_pointer_9dd7) {
    __shared_ptr_pointer_9dd7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_9dd7_VTABLE_2(p0: *mut __shared_ptr_pointer_9dd7) {
    __shared_ptr_pointer_9dd7::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_9dd7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f210 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_tuple_bool_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f210_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_f210),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_f210),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_f210),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_f210, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_f210),
}

unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_0(p0: *mut __shared_ptr_pointer_f210) {
    __shared_ptr_pointer_f210::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_1(p0: *mut __shared_ptr_pointer_f210) {
    __shared_ptr_pointer_f210::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f210_VTABLE_2(p0: *mut __shared_ptr_pointer_f210) {
    __shared_ptr_pointer_f210::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_f210 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_aade {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_tuple_i32_TestCaseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_aade_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_aade),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_aade),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_aade),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_aade, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_aade),
}

unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_0(p0: *mut __shared_ptr_pointer_aade) {
    __shared_ptr_pointer_aade::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_1(p0: *mut __shared_ptr_pointer_aade) {
    __shared_ptr_pointer_aade::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_aade_VTABLE_2(p0: *mut __shared_ptr_pointer_aade) {
    __shared_ptr_pointer_aade::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_aade {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f51d {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_8772,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f51d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_f51d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_f51d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_f51d),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_f51d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_f51d),
}

unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_0(p0: *mut __shared_ptr_pointer_f51d) {
    __shared_ptr_pointer_f51d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_1(p0: *mut __shared_ptr_pointer_f51d) {
    __shared_ptr_pointer_f51d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f51d_VTABLE_2(p0: *mut __shared_ptr_pointer_f51d) {
    __shared_ptr_pointer_f51d::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_f51d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5f8f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_99f5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5f8f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_5f8f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_5f8f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_5f8f),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_5f8f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_5f8f),
}

unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_0(p0: *mut __shared_ptr_pointer_5f8f) {
    __shared_ptr_pointer_5f8f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_1(p0: *mut __shared_ptr_pointer_5f8f) {
    __shared_ptr_pointer_5f8f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5f8f_VTABLE_2(p0: *mut __shared_ptr_pointer_5f8f) {
    __shared_ptr_pointer_5f8f::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_5f8f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_6c58 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_9c79,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_6c58_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_6c58),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_6c58),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_6c58),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_6c58, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_6c58),
}

unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_0(p0: *mut __shared_ptr_pointer_6c58) {
    __shared_ptr_pointer_6c58::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_1(p0: *mut __shared_ptr_pointer_6c58) {
    __shared_ptr_pointer_6c58::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_6c58_VTABLE_2(p0: *mut __shared_ptr_pointer_6c58) {
    __shared_ptr_pointer_6c58::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_6c58 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_cb1e {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_tuple_ParameterType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_cb1e_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_cb1e),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_cb1e),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_cb1e),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_cb1e, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_cb1e),
}

unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_0(p0: *mut __shared_ptr_pointer_cb1e) {
    __shared_ptr_pointer_cb1e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_1(p0: *mut __shared_ptr_pointer_cb1e) {
    __shared_ptr_pointer_cb1e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_cb1e_VTABLE_2(p0: *mut __shared_ptr_pointer_cb1e) {
    __shared_ptr_pointer_cb1e::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_cb1e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_62c3 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_62c3_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_62c3),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_62c3),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_62c3),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_62c3, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_62c3),
}

unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_0(p0: *mut __shared_ptr_pointer_62c3) {
    __shared_ptr_pointer_62c3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_1(p0: *mut __shared_ptr_pointer_62c3) {
    __shared_ptr_pointer_62c3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_62c3_VTABLE_2(p0: *mut __shared_ptr_pointer_62c3) {
    __shared_ptr_pointer_62c3::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_62c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_56bf {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_tuple_ValueType_SharedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_56bf_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_56bf),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_56bf),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_56bf),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_56bf, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_56bf),
}

unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_0(p0: *mut __shared_ptr_pointer_56bf) {
    __shared_ptr_pointer_56bf::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_1(p0: *mut __shared_ptr_pointer_56bf) {
    __shared_ptr_pointer_56bf::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_56bf_VTABLE_2(p0: *mut __shared_ptr_pointer_56bf) {
    __shared_ptr_pointer_56bf::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_56bf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_bd4e {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_SharedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_bd4e_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_bd4e),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_bd4e),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_bd4e),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_bd4e, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_bd4e),
}

unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_0(p0: *mut __shared_ptr_pointer_bd4e) {
    __shared_ptr_pointer_bd4e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_1(p0: *mut __shared_ptr_pointer_bd4e) {
    __shared_ptr_pointer_bd4e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_bd4e_VTABLE_2(p0: *mut __shared_ptr_pointer_bd4e) {
    __shared_ptr_pointer_bd4e::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_bd4e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_582a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_FlagAndName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_582a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_582a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_582a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_582a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_582a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_582a),
}

unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_0(p0: *mut __shared_ptr_pointer_582a) {
    __shared_ptr_pointer_582a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_1(p0: *mut __shared_ptr_pointer_582a) {
    __shared_ptr_pointer_582a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_582a_VTABLE_2(p0: *mut __shared_ptr_pointer_582a) {
    __shared_ptr_pointer_582a::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_582a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b5dd {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b5dd_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_b5dd),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_b5dd),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_b5dd),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_b5dd, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_b5dd),
}

unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_0(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_1(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b5dd_VTABLE_2(p0: *mut __shared_ptr_pointer_b5dd) {
    __shared_ptr_pointer_b5dd::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_b5dd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_11f5 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_11f5_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_11f5),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_11f5),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_11f5),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_11f5, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_11f5),
}

unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_0(p0: *mut __shared_ptr_pointer_11f5) {
    __shared_ptr_pointer_11f5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_1(p0: *mut __shared_ptr_pointer_11f5) {
    __shared_ptr_pointer_11f5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_11f5_VTABLE_2(p0: *mut __shared_ptr_pointer_11f5) {
    __shared_ptr_pointer_11f5::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_11f5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_75da {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_MicrotaskQueueTestConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_75da_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_75da),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_75da),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_75da),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_75da, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_75da),
}

unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_0(p0: *mut __shared_ptr_pointer_75da) {
    __shared_ptr_pointer_75da::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_1(p0: *mut __shared_ptr_pointer_75da) {
    __shared_ptr_pointer_75da::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_75da_VTABLE_2(p0: *mut __shared_ptr_pointer_75da) {
    __shared_ptr_pointer_75da::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_75da {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b0ba {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_FunctionId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b0ba_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_b0ba),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_b0ba),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_b0ba),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_b0ba, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_b0ba),
}

unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_0(p0: *mut __shared_ptr_pointer_b0ba) {
    __shared_ptr_pointer_b0ba::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_1(p0: *mut __shared_ptr_pointer_b0ba) {
    __shared_ptr_pointer_b0ba::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_2(p0: *mut __shared_ptr_pointer_b0ba) {
    __shared_ptr_pointer_b0ba::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_3(
    p0: *const __shared_ptr_pointer_b0ba,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_b0ba_VTABLE_4(p0: *mut __shared_ptr_pointer_b0ba) {
    __shared_ptr_pointer_b0ba::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_b0ba_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_b0ba_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_b0ba_vtable {
            destroy: __shared_ptr_pointer_b0ba_VTABLE_0,
            delete: __shared_ptr_pointer_b0ba_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_b0ba_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_b0ba_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_b0ba_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_b0ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_fbee {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_ParameterType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_fbee_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_fbee),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_fbee),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_fbee),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_fbee, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_fbee),
}

unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_0(p0: *mut __shared_ptr_pointer_fbee) {
    __shared_ptr_pointer_fbee::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_1(p0: *mut __shared_ptr_pointer_fbee) {
    __shared_ptr_pointer_fbee::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_2(p0: *mut __shared_ptr_pointer_fbee) {
    __shared_ptr_pointer_fbee::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_3(
    p0: *const __shared_ptr_pointer_fbee,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_fbee_VTABLE_4(p0: *mut __shared_ptr_pointer_fbee) {
    __shared_ptr_pointer_fbee::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_fbee_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_fbee_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_fbee_vtable {
            destroy: __shared_ptr_pointer_fbee_VTABLE_0,
            delete: __shared_ptr_pointer_fbee_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_fbee_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_fbee_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_fbee_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_fbee {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1716 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_ElementAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1716_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_1716),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_1716),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_1716),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_1716, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_1716),
}

unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_0(p0: *mut __shared_ptr_pointer_1716) {
    __shared_ptr_pointer_1716::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_1(p0: *mut __shared_ptr_pointer_1716) {
    __shared_ptr_pointer_1716::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1716_VTABLE_2(p0: *mut __shared_ptr_pointer_1716) {
    __shared_ptr_pointer_1716::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_1716 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_4200 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_WriteBarrierKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_4200_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_4200),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_4200),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_4200),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_4200, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_4200),
}

unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_0(p0: *mut __shared_ptr_pointer_4200) {
    __shared_ptr_pointer_4200::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_1(p0: *mut __shared_ptr_pointer_4200) {
    __shared_ptr_pointer_4200::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_2(p0: *mut __shared_ptr_pointer_4200) {
    __shared_ptr_pointer_4200::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_3(
    p0: *const __shared_ptr_pointer_4200,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_4200_VTABLE_4(p0: *mut __shared_ptr_pointer_4200) {
    __shared_ptr_pointer_4200::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_4200_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_4200_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_4200_vtable {
            destroy: __shared_ptr_pointer_4200_VTABLE_0,
            delete: __shared_ptr_pointer_4200_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_4200_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_4200_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_4200_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_4200 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ab88 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_ParamGeneratorInterface_SharedOperator_26c33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ab88_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_ab88),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_ab88),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_ab88),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_ab88, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_ab88),
}

unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_0(p0: *mut __shared_ptr_pointer_ab88) {
    __shared_ptr_pointer_ab88::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_1(p0: *mut __shared_ptr_pointer_ab88) {
    __shared_ptr_pointer_ab88::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ab88_VTABLE_2(p0: *mut __shared_ptr_pointer_ab88) {
    __shared_ptr_pointer_ab88::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_ab88 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_46fa {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_ParamGeneratorInterface_SharedOperator_799fb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_46fa_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_46fa),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_46fa),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_46fa),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_46fa, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_46fa),
}

unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_0(p0: *mut __shared_ptr_pointer_46fa) {
    __shared_ptr_pointer_46fa::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_1(p0: *mut __shared_ptr_pointer_46fa) {
    __shared_ptr_pointer_46fa::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_46fa_VTABLE_2(p0: *mut __shared_ptr_pointer_46fa) {
    __shared_ptr_pointer_46fa::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_46fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f97a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_PureOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f97a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_f97a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_f97a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_f97a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_f97a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_f97a),
}

unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_0(p0: *mut __shared_ptr_pointer_f97a) {
    __shared_ptr_pointer_f97a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_1(p0: *mut __shared_ptr_pointer_f97a) {
    __shared_ptr_pointer_f97a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f97a_VTABLE_2(p0: *mut __shared_ptr_pointer_f97a) {
    __shared_ptr_pointer_f97a::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_f97a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_85f1 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_BinaryOperation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_85f1_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_85f1),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_85f1),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_85f1),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_85f1, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_85f1),
}

unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_0(p0: *mut __shared_ptr_pointer_85f1) {
    __shared_ptr_pointer_85f1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_1(p0: *mut __shared_ptr_pointer_85f1) {
    __shared_ptr_pointer_85f1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_85f1_VTABLE_2(p0: *mut __shared_ptr_pointer_85f1) {
    __shared_ptr_pointer_85f1::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_85f1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_0733 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_LoadWithToInt64Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_0733_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_0733),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_0733),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_0733),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_0733, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_0733),
}

unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_0(p0: *mut __shared_ptr_pointer_0733) {
    __shared_ptr_pointer_0733::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_1(p0: *mut __shared_ptr_pointer_0733) {
    __shared_ptr_pointer_0733::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_0733_VTABLE_2(p0: *mut __shared_ptr_pointer_0733) {
    __shared_ptr_pointer_0733::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_0733 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1351 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_MachInst2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1351_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_1351),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_1351),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_1351),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_1351, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_1351),
}

unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_0(p0: *mut __shared_ptr_pointer_1351) {
    __shared_ptr_pointer_1351::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_1(p0: *mut __shared_ptr_pointer_1351) {
    __shared_ptr_pointer_1351::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1351_VTABLE_2(p0: *mut __shared_ptr_pointer_1351) {
    __shared_ptr_pointer_1351::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_1351 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_39f7 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_MemoryAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_39f7_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_39f7),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_39f7),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_39f7),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_39f7, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_39f7),
}

unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_0(p0: *mut __shared_ptr_pointer_39f7) {
    __shared_ptr_pointer_39f7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_1(p0: *mut __shared_ptr_pointer_39f7) {
    __shared_ptr_pointer_39f7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_39f7_VTABLE_2(p0: *mut __shared_ptr_pointer_39f7) {
    __shared_ptr_pointer_39f7::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_39f7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5d3c {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_AddOrSub128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5d3c_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_5d3c),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_5d3c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_5d3c),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_5d3c, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_5d3c),
}

unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_0(p0: *mut __shared_ptr_pointer_5d3c) {
    __shared_ptr_pointer_5d3c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_1(p0: *mut __shared_ptr_pointer_5d3c) {
    __shared_ptr_pointer_5d3c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5d3c_VTABLE_2(p0: *mut __shared_ptr_pointer_5d3c) {
    __shared_ptr_pointer_5d3c::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_5d3c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_eb79 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_ArchShuffle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_eb79_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_eb79),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_eb79),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_eb79),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_eb79, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_eb79),
}

unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_0(p0: *mut __shared_ptr_pointer_eb79) {
    __shared_ptr_pointer_eb79::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_1(p0: *mut __shared_ptr_pointer_eb79) {
    __shared_ptr_pointer_eb79::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_eb79_VTABLE_2(p0: *mut __shared_ptr_pointer_eb79) {
    __shared_ptr_pointer_eb79::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_eb79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_a014 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_BoundedLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_a014_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_a014),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_a014),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_a014),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_a014, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_a014),
}

unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_0(p0: *mut __shared_ptr_pointer_a014) {
    __shared_ptr_pointer_a014::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_1(p0: *mut __shared_ptr_pointer_a014) {
    __shared_ptr_pointer_a014::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_a014_VTABLE_2(p0: *mut __shared_ptr_pointer_a014) {
    __shared_ptr_pointer_a014::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_a014 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_83f6 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_BoundedPartialLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_83f6_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_83f6),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_83f6),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_83f6),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_83f6, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_83f6),
}

unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_0(p0: *mut __shared_ptr_pointer_83f6) {
    __shared_ptr_pointer_83f6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_1(p0: *mut __shared_ptr_pointer_83f6) {
    __shared_ptr_pointer_83f6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_83f6_VTABLE_2(p0: *mut __shared_ptr_pointer_83f6) {
    __shared_ptr_pointer_83f6::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_83f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b49a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_OverflowBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b49a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_b49a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_b49a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_b49a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_b49a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_b49a),
}

unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_0(p0: *mut __shared_ptr_pointer_b49a) {
    __shared_ptr_pointer_b49a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_1(p0: *mut __shared_ptr_pointer_b49a) {
    __shared_ptr_pointer_b49a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b49a_VTABLE_2(p0: *mut __shared_ptr_pointer_b49a) {
    __shared_ptr_pointer_b49a::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_b49a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_6bd7 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_ShuffleWithZeroInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_6bd7_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_6bd7),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_6bd7),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_6bd7),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_6bd7, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_6bd7),
}

unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_0(p0: *mut __shared_ptr_pointer_6bd7) {
    __shared_ptr_pointer_6bd7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_1(p0: *mut __shared_ptr_pointer_6bd7) {
    __shared_ptr_pointer_6bd7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_6bd7_VTABLE_2(p0: *mut __shared_ptr_pointer_6bd7) {
    __shared_ptr_pointer_6bd7::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_6bd7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_0c07 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_SwizzleConstants,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_0c07_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_0c07),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_0c07),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_0c07),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_0c07, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_0c07),
}

unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_0(p0: *mut __shared_ptr_pointer_0c07) {
    __shared_ptr_pointer_0c07::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_1(p0: *mut __shared_ptr_pointer_0c07) {
    __shared_ptr_pointer_0c07::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_0c07_VTABLE_2(p0: *mut __shared_ptr_pointer_0c07) {
    __shared_ptr_pointer_0c07::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_0c07 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_311e {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_TestCaseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_311e_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_311e),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_311e),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_311e),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_311e, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_311e),
}

unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_0(p0: *mut __shared_ptr_pointer_311e) {
    __shared_ptr_pointer_311e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_1(p0: *mut __shared_ptr_pointer_311e) {
    __shared_ptr_pointer_311e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_311e_VTABLE_2(p0: *mut __shared_ptr_pointer_311e) {
    __shared_ptr_pointer_311e::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_311e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5973 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_AddressType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5973_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_5973),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_5973),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_5973),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_5973, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_5973),
}

unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_0(p0: *mut __shared_ptr_pointer_5973) {
    __shared_ptr_pointer_5973::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_1(p0: *mut __shared_ptr_pointer_5973) {
    __shared_ptr_pointer_5973::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_2(p0: *mut __shared_ptr_pointer_5973) {
    __shared_ptr_pointer_5973::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_3(
    p0: *const __shared_ptr_pointer_5973,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_5973_VTABLE_4(p0: *mut __shared_ptr_pointer_5973) {
    __shared_ptr_pointer_5973::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_5973_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_5973_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_5973_vtable {
            destroy: __shared_ptr_pointer_5973_VTABLE_0,
            delete: __shared_ptr_pointer_5973_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_5973_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_5973_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_5973_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_5973 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_7e9c {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_CompileType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_7e9c_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_7e9c),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_7e9c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_7e9c),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_7e9c, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_7e9c),
}

unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_0(p0: *mut __shared_ptr_pointer_7e9c) {
    __shared_ptr_pointer_7e9c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_1(p0: *mut __shared_ptr_pointer_7e9c) {
    __shared_ptr_pointer_7e9c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_7e9c_VTABLE_2(p0: *mut __shared_ptr_pointer_7e9c) {
    __shared_ptr_pointer_7e9c::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_7e9c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_d9f0 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_TrapHandlerStyle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_d9f0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_d9f0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_d9f0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_d9f0),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_d9f0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_d9f0),
}

unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_0(p0: *mut __shared_ptr_pointer_d9f0) {
    __shared_ptr_pointer_d9f0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_1(p0: *mut __shared_ptr_pointer_d9f0) {
    __shared_ptr_pointer_d9f0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_2(p0: *mut __shared_ptr_pointer_d9f0) {
    __shared_ptr_pointer_d9f0::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_3(
    p0: *const __shared_ptr_pointer_d9f0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_d9f0_VTABLE_4(p0: *mut __shared_ptr_pointer_d9f0) {
    __shared_ptr_pointer_d9f0::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_d9f0_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_d9f0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_d9f0_vtable {
            destroy: __shared_ptr_pointer_d9f0_VTABLE_0,
            delete: __shared_ptr_pointer_d9f0_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_d9f0_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_d9f0_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_d9f0_VTABLE_4,
        },
    },));

impl __shared_ptr_pointer_d9f0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_a96f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParamGeneratorInterface_ValueType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_a96f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_a96f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_a96f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_a96f),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_a96f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_a96f),
}

unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_0(p0: *mut __shared_ptr_pointer_a96f) {
    __shared_ptr_pointer_a96f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_1(p0: *mut __shared_ptr_pointer_a96f) {
    __shared_ptr_pointer_a96f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_a96f_VTABLE_2(p0: *mut __shared_ptr_pointer_a96f) {
    __shared_ptr_pointer_a96f::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_a96f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_49c9 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_49c9_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_49c9),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_49c9),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_49c9),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_49c9, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_49c9),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_49c9) {
    __shared_ptr_pointer_TestInfo_ptr_49c9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_49c9) {
    __shared_ptr_pointer_TestInfo_ptr_49c9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_49c9) {
    __shared_ptr_pointer_TestInfo_ptr_49c9::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_49c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_92c2 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_d072_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_92c2_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_92c2),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_92c2),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_92c2),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_92c2, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_92c2),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_92c2) {
    __shared_ptr_pointer_TestInfo_ptr_92c2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_92c2) {
    __shared_ptr_pointer_TestInfo_ptr_92c2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_92c2) {
    __shared_ptr_pointer_TestInfo_ptr_92c2::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_92c2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_90b2 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_90b2_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_90b2),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_90b2),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_90b2),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_90b2, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_90b2),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_90b2) {
    __shared_ptr_pointer_TestInfo_ptr_90b2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_90b2) {
    __shared_ptr_pointer_TestInfo_ptr_90b2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_90b2) {
    __shared_ptr_pointer_TestInfo_ptr_90b2::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_90b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_82e9 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_82e9_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_82e9),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_82e9),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_82e9),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_82e9, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_82e9),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_82e9) {
    __shared_ptr_pointer_TestInfo_ptr_82e9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_82e9) {
    __shared_ptr_pointer_TestInfo_ptr_82e9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_82e9) {
    __shared_ptr_pointer_TestInfo_ptr_82e9::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_82e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_a2ec {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_a2ec_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a2ec),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a2ec),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a2ec),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_a2ec, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a2ec),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec) {
    __shared_ptr_pointer_TestInfo_ptr_a2ec::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec) {
    __shared_ptr_pointer_TestInfo_ptr_a2ec::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a2ec) {
    __shared_ptr_pointer_TestInfo_ptr_a2ec::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_a2ec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_ac00 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_ac00_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ac00),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ac00),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ac00),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_ac00, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ac00),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ac00) {
    __shared_ptr_pointer_TestInfo_ptr_ac00::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ac00) {
    __shared_ptr_pointer_TestInfo_ptr_ac00::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ac00) {
    __shared_ptr_pointer_TestInfo_ptr_ac00::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_ac00 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_ba8d {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_ba8d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ba8d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ba8d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ba8d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_ba8d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_ba8d),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d) {
    __shared_ptr_pointer_TestInfo_ptr_ba8d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d) {
    __shared_ptr_pointer_TestInfo_ptr_ba8d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_ba8d) {
    __shared_ptr_pointer_TestInfo_ptr_ba8d::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_ba8d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_cae9 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_cae9_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_cae9),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_cae9),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_cae9),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_cae9, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_cae9),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_cae9) {
    __shared_ptr_pointer_TestInfo_ptr_cae9::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_cae9) {
    __shared_ptr_pointer_TestInfo_ptr_cae9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_cae9) {
    __shared_ptr_pointer_TestInfo_ptr_cae9::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_cae9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_eab1 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_eab1_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_eab1),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_eab1),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_eab1),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_eab1, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_eab1),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_eab1) {
    __shared_ptr_pointer_TestInfo_ptr_eab1::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_eab1) {
    __shared_ptr_pointer_TestInfo_ptr_eab1::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_eab1) {
    __shared_ptr_pointer_TestInfo_ptr_eab1::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_eab1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_637c {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_9591_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_637c_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_637c),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_637c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_637c),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_637c, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_637c),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_637c) {
    __shared_ptr_pointer_TestInfo_ptr_637c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_637c) {
    __shared_ptr_pointer_TestInfo_ptr_637c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_637c) {
    __shared_ptr_pointer_TestInfo_ptr_637c::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_637c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_9bae {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_9bae_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_9bae),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_9bae),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_9bae),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_9bae, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_9bae),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_9bae) {
    __shared_ptr_pointer_TestInfo_ptr_9bae::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_9bae) {
    __shared_ptr_pointer_TestInfo_ptr_9bae::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_9bae) {
    __shared_ptr_pointer_TestInfo_ptr_9bae::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_9bae {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_f89a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_cc61_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_f89a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f89a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f89a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f89a),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_f89a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f89a),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f89a) {
    __shared_ptr_pointer_TestInfo_ptr_f89a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f89a) {
    __shared_ptr_pointer_TestInfo_ptr_f89a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f89a) {
    __shared_ptr_pointer_TestInfo_ptr_f89a::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_f89a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_21db {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_1ec9_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_21db_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_21db),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_21db),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_21db),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_21db, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_21db),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_21db) {
    __shared_ptr_pointer_TestInfo_ptr_21db::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_21db) {
    __shared_ptr_pointer_TestInfo_ptr_21db::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_21db) {
    __shared_ptr_pointer_TestInfo_ptr_21db::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_21db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_dccc {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_f291_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_dccc_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_dccc),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_dccc),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_dccc),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_dccc, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_dccc),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_dccc) {
    __shared_ptr_pointer_TestInfo_ptr_dccc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_dccc) {
    __shared_ptr_pointer_TestInfo_ptr_dccc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_dccc) {
    __shared_ptr_pointer_TestInfo_ptr_dccc::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_dccc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_f0fb {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_d5b8_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_f0fb_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f0fb),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f0fb),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f0fb),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_f0fb, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_f0fb),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb) {
    __shared_ptr_pointer_TestInfo_ptr_f0fb::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb) {
    __shared_ptr_pointer_TestInfo_ptr_f0fb::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_f0fb) {
    __shared_ptr_pointer_TestInfo_ptr_f0fb::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_f0fb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_a0ef {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_e542_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_a0ef_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a0ef),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a0ef),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a0ef),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_a0ef, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_a0ef),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef) {
    __shared_ptr_pointer_TestInfo_ptr_a0ef::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef) {
    __shared_ptr_pointer_TestInfo_ptr_a0ef::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_a0ef) {
    __shared_ptr_pointer_TestInfo_ptr_a0ef::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_a0ef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_6daa {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_6b70_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_6daa_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6daa),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6daa),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6daa),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_6daa, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6daa),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6daa) {
    __shared_ptr_pointer_TestInfo_ptr_6daa::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6daa) {
    __shared_ptr_pointer_TestInfo_ptr_6daa::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6daa) {
    __shared_ptr_pointer_TestInfo_ptr_6daa::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_6daa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_bd47 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_a031_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_bd47_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_bd47),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_bd47),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_bd47),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_bd47, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_bd47),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_bd47) {
    __shared_ptr_pointer_TestInfo_ptr_bd47::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_bd47) {
    __shared_ptr_pointer_TestInfo_ptr_bd47::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_bd47) {
    __shared_ptr_pointer_TestInfo_ptr_bd47::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_bd47 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_8405 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_35d5_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_8405_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_8405),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_8405),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_8405),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_8405, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_8405),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_8405) {
    __shared_ptr_pointer_TestInfo_ptr_8405::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_8405) {
    __shared_ptr_pointer_TestInfo_ptr_8405::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_8405) {
    __shared_ptr_pointer_TestInfo_ptr_8405::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_8405 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_4a59 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_86e2_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_4a59_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4a59),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4a59),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4a59),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_4a59, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4a59),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4a59) {
    __shared_ptr_pointer_TestInfo_ptr_4a59::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4a59) {
    __shared_ptr_pointer_TestInfo_ptr_4a59::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4a59) {
    __shared_ptr_pointer_TestInfo_ptr_4a59::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_4a59 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_4cf0 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_ab71_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_4cf0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4cf0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4cf0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4cf0),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_4cf0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_4cf0),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0) {
    __shared_ptr_pointer_TestInfo_ptr_4cf0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0) {
    __shared_ptr_pointer_TestInfo_ptr_4cf0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_4cf0) {
    __shared_ptr_pointer_TestInfo_ptr_4cf0::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_4cf0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_1177 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_6818_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_1177_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_1177),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_1177),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_1177),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_1177, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_1177),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_1177) {
    __shared_ptr_pointer_TestInfo_ptr_1177::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_1177) {
    __shared_ptr_pointer_TestInfo_ptr_1177::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_1177) {
    __shared_ptr_pointer_TestInfo_ptr_1177::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_1177 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_b0f5 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_ee71_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_b0f5_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_b0f5),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_b0f5),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_b0f5),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_b0f5, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_b0f5),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5) {
    __shared_ptr_pointer_TestInfo_ptr_b0f5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5) {
    __shared_ptr_pointer_TestInfo_ptr_b0f5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_b0f5) {
    __shared_ptr_pointer_TestInfo_ptr_b0f5::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_b0f5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_db9a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_db9a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_db9a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_db9a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_db9a),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_db9a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_db9a),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_db9a) {
    __shared_ptr_pointer_TestInfo_ptr_db9a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_db9a) {
    __shared_ptr_pointer_TestInfo_ptr_db9a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_db9a) {
    __shared_ptr_pointer_TestInfo_ptr_db9a::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_db9a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_650d {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_650d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_650d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_650d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_650d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_650d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_650d),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_650d) {
    __shared_ptr_pointer_TestInfo_ptr_650d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_650d) {
    __shared_ptr_pointer_TestInfo_ptr_650d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_650d) {
    __shared_ptr_pointer_TestInfo_ptr_650d::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_650d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_d24f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_9090_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_d24f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_d24f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_d24f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_d24f),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_d24f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_d24f),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_d24f) {
    __shared_ptr_pointer_TestInfo_ptr_d24f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_d24f) {
    __shared_ptr_pointer_TestInfo_ptr_d24f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_d24f) {
    __shared_ptr_pointer_TestInfo_ptr_d24f::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_d24f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_e1ca {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_e22d_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_e1ca_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_e1ca),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_e1ca),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_e1ca),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_e1ca, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_e1ca),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca) {
    __shared_ptr_pointer_TestInfo_ptr_e1ca::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca) {
    __shared_ptr_pointer_TestInfo_ptr_e1ca::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_e1ca) {
    __shared_ptr_pointer_TestInfo_ptr_e1ca::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_e1ca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_2235 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_8d2e_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_2235_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_2235),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_2235),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_2235),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_2235, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_2235),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_2235) {
    __shared_ptr_pointer_TestInfo_ptr_2235::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_2235) {
    __shared_ptr_pointer_TestInfo_ptr_2235::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_2235) {
    __shared_ptr_pointer_TestInfo_ptr_2235::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_2235 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_6bc2 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_03b1_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_6bc2_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6bc2),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6bc2),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6bc2),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_6bc2, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_6bc2),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2) {
    __shared_ptr_pointer_TestInfo_ptr_6bc2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2) {
    __shared_ptr_pointer_TestInfo_ptr_6bc2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_6bc2) {
    __shared_ptr_pointer_TestInfo_ptr_6bc2::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_6bc2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_fcda {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_fcda_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_fcda),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_fcda),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_fcda),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_fcda, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_fcda),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_fcda) {
    __shared_ptr_pointer_TestInfo_ptr_fcda::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_fcda) {
    __shared_ptr_pointer_TestInfo_ptr_fcda::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_fcda) {
    __shared_ptr_pointer_TestInfo_ptr_fcda::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_fcda {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_7f04 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_b4c7_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_7f04_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_7f04),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_7f04),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_7f04),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_7f04, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_7f04),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_7f04) {
    __shared_ptr_pointer_TestInfo_ptr_7f04::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_7f04) {
    __shared_ptr_pointer_TestInfo_ptr_7f04::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_7f04) {
    __shared_ptr_pointer_TestInfo_ptr_7f04::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_7f04 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_3cc0 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_3cc0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_3cc0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_3cc0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_3cc0),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_3cc0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_3cc0),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0) {
    __shared_ptr_pointer_TestInfo_ptr_3cc0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0) {
    __shared_ptr_pointer_TestInfo_ptr_3cc0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_3cc0) {
    __shared_ptr_pointer_TestInfo_ptr_3cc0::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_3cc0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_c025 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_TestInfo_ptr_c025_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_c025),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_c025),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_c025),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_TestInfo_ptr_c025, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_TestInfo_ptr_c025),
}

unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_0(p0: *mut __shared_ptr_pointer_TestInfo_ptr_c025) {
    __shared_ptr_pointer_TestInfo_ptr_c025::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_1(p0: *mut __shared_ptr_pointer_TestInfo_ptr_c025) {
    __shared_ptr_pointer_TestInfo_ptr_c025::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE_2(p0: *mut __shared_ptr_pointer_TestInfo_ptr_c025) {
    __shared_ptr_pointer_TestInfo_ptr_c025::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_TestInfo_ptr_c025 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_State_ptr_8c82 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ReturnAction_i32_Impl_usize_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_State_ptr_8c82_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_8c82),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_8c82),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_8c82),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_State_ptr_8c82, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_8c82),
}

unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_0(p0: *mut __shared_ptr_pointer_State_ptr_8c82) {
    __shared_ptr_pointer_State_ptr_8c82::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_1(p0: *mut __shared_ptr_pointer_State_ptr_8c82) {
    __shared_ptr_pointer_State_ptr_8c82::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_8c82_VTABLE_2(p0: *mut __shared_ptr_pointer_State_ptr_8c82) {
    __shared_ptr_pointer_State_ptr_8c82::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_State_ptr_8c82 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_State_ptr_c821 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_State_ptr_c821_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_c821),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_c821),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_c821),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_State_ptr_c821, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_c821),
}

unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_0(p0: *mut __shared_ptr_pointer_State_ptr_c821) {
    __shared_ptr_pointer_State_ptr_c821::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_1(p0: *mut __shared_ptr_pointer_State_ptr_c821) {
    __shared_ptr_pointer_State_ptr_c821::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_c821_VTABLE_2(p0: *mut __shared_ptr_pointer_State_ptr_c821) {
    __shared_ptr_pointer_State_ptr_c821::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_State_ptr_c821 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_State_ptr_272e {
    pub base: __shared_weak_count,
    pub __ptr_: *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_State_ptr_272e_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_272e),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_272e),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_272e),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_State_ptr_272e, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_State_ptr_272e),
}

unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_0(p0: *mut __shared_ptr_pointer_State_ptr_272e) {
    __shared_ptr_pointer_State_ptr_272e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_1(p0: *mut __shared_ptr_pointer_State_ptr_272e) {
    __shared_ptr_pointer_State_ptr_272e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_State_ptr_272e_VTABLE_2(p0: *mut __shared_ptr_pointer_State_ptr_272e) {
    __shared_ptr_pointer_State_ptr_272e::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_State_ptr_272e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f2a8 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_0a38c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_f2a8_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_f2a8),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_f2a8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_f2a8),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_f2a8, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_f2a8),
}

unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_0(p0: *mut __shared_ptr_pointer_f2a8) {
    __shared_ptr_pointer_f2a8::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_1(p0: *mut __shared_ptr_pointer_f2a8) {
    __shared_ptr_pointer_f2a8::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f2a8_VTABLE_2(p0: *mut __shared_ptr_pointer_f2a8) {
    __shared_ptr_pointer_f2a8::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_f2a8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5eb3 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_4ad7a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5eb3_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_5eb3),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_5eb3),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_5eb3),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_5eb3, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_5eb3),
}

unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_0(p0: *mut __shared_ptr_pointer_5eb3) {
    __shared_ptr_pointer_5eb3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_1(p0: *mut __shared_ptr_pointer_5eb3) {
    __shared_ptr_pointer_5eb3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5eb3_VTABLE_2(p0: *mut __shared_ptr_pointer_5eb3) {
    __shared_ptr_pointer_5eb3::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_5eb3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ddd8 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_40b6e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ddd8_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_ddd8),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_ddd8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_ddd8),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_ddd8, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_ddd8),
}

unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_0(p0: *mut __shared_ptr_pointer_ddd8) {
    __shared_ptr_pointer_ddd8::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_1(p0: *mut __shared_ptr_pointer_ddd8) {
    __shared_ptr_pointer_ddd8::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ddd8_VTABLE_2(p0: *mut __shared_ptr_pointer_ddd8) {
    __shared_ptr_pointer_ddd8::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_ddd8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_848e {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_bd0b6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_848e_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_848e),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_848e),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_848e),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_848e, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_848e),
}

unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_0(p0: *mut __shared_ptr_pointer_848e) {
    __shared_ptr_pointer_848e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_1(p0: *mut __shared_ptr_pointer_848e) {
    __shared_ptr_pointer_848e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_848e_VTABLE_2(p0: *mut __shared_ptr_pointer_848e) {
    __shared_ptr_pointer_848e::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_848e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b9f4 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_e88a1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_b9f4_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_b9f4),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_b9f4),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_b9f4),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_b9f4, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_b9f4),
}

unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_0(p0: *mut __shared_ptr_pointer_b9f4) {
    __shared_ptr_pointer_b9f4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_1(p0: *mut __shared_ptr_pointer_b9f4) {
    __shared_ptr_pointer_b9f4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_b9f4_VTABLE_2(p0: *mut __shared_ptr_pointer_b9f4) {
    __shared_ptr_pointer_b9f4::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_b9f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_621a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_51e9f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_621a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_621a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_621a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_621a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_621a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_621a),
}

unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_0(p0: *mut __shared_ptr_pointer_621a) {
    __shared_ptr_pointer_621a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_1(p0: *mut __shared_ptr_pointer_621a) {
    __shared_ptr_pointer_621a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_621a_VTABLE_2(p0: *mut __shared_ptr_pointer_621a) {
    __shared_ptr_pointer_621a::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_621a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_11b2 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_e2b09,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_11b2_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_11b2),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_11b2),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_11b2),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_11b2, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_11b2),
}

unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_0(p0: *mut __shared_ptr_pointer_11b2) {
    __shared_ptr_pointer_11b2::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_1(p0: *mut __shared_ptr_pointer_11b2) {
    __shared_ptr_pointer_11b2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_11b2_VTABLE_2(p0: *mut __shared_ptr_pointer_11b2) {
    __shared_ptr_pointer_11b2::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_11b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1927 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_f1f5f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_1927_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_1927),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_1927),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_1927),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_1927, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_1927),
}

unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_0(p0: *mut __shared_ptr_pointer_1927) {
    __shared_ptr_pointer_1927::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_1(p0: *mut __shared_ptr_pointer_1927) {
    __shared_ptr_pointer_1927::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_1927_VTABLE_2(p0: *mut __shared_ptr_pointer_1927) {
    __shared_ptr_pointer_1927::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_1927 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_209e {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_a107c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_209e_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_209e),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_209e),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_209e),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_209e, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_209e),
}

unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_0(p0: *mut __shared_ptr_pointer_209e) {
    __shared_ptr_pointer_209e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_1(p0: *mut __shared_ptr_pointer_209e) {
    __shared_ptr_pointer_209e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_209e_VTABLE_2(p0: *mut __shared_ptr_pointer_209e) {
    __shared_ptr_pointer_209e::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_209e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5204 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_93854,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_5204_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_5204),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_5204),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_5204),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_5204, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_5204),
}

unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_0(p0: *mut __shared_ptr_pointer_5204) {
    __shared_ptr_pointer_5204::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_1(p0: *mut __shared_ptr_pointer_5204) {
    __shared_ptr_pointer_5204::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_5204_VTABLE_2(p0: *mut __shared_ptr_pointer_5204) {
    __shared_ptr_pointer_5204::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_5204 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_71f7 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_288ca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_71f7_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_71f7),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_71f7),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_71f7),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_71f7, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_71f7),
}

unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_0(p0: *mut __shared_ptr_pointer_71f7) {
    __shared_ptr_pointer_71f7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_1(p0: *mut __shared_ptr_pointer_71f7) {
    __shared_ptr_pointer_71f7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_71f7_VTABLE_2(p0: *mut __shared_ptr_pointer_71f7) {
    __shared_ptr_pointer_71f7::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_71f7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e97a {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_94e9d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e97a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_e97a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_e97a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_e97a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_e97a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_e97a),
}

unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_0(p0: *mut __shared_ptr_pointer_e97a) {
    __shared_ptr_pointer_e97a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_1(p0: *mut __shared_ptr_pointer_e97a) {
    __shared_ptr_pointer_e97a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e97a_VTABLE_2(p0: *mut __shared_ptr_pointer_e97a) {
    __shared_ptr_pointer_e97a::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_e97a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ef66 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_466db,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_ef66_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_ef66),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_ef66),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_ef66),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_ef66, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_ef66),
}

unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_0(p0: *mut __shared_ptr_pointer_ef66) {
    __shared_ptr_pointer_ef66::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_1(p0: *mut __shared_ptr_pointer_ef66) {
    __shared_ptr_pointer_ef66::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_ef66_VTABLE_2(p0: *mut __shared_ptr_pointer_ef66) {
    __shared_ptr_pointer_ef66::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_ef66 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e423 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_d81f1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_e423_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_e423),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_e423),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_e423),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_e423, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_e423),
}

unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_0(p0: *mut __shared_ptr_pointer_e423) {
    __shared_ptr_pointer_e423::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_1(p0: *mut __shared_ptr_pointer_e423) {
    __shared_ptr_pointer_e423::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_e423_VTABLE_2(p0: *mut __shared_ptr_pointer_e423) {
    __shared_ptr_pointer_e423::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_e423 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_52b6 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut internal_TypedExpectation_fn_2d598,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_52b6_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_52b6),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_52b6),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_52b6),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_52b6, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_52b6),
}

unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_0(p0: *mut __shared_ptr_pointer_52b6) {
    __shared_ptr_pointer_52b6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_1(p0: *mut __shared_ptr_pointer_52b6) {
    __shared_ptr_pointer_52b6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_52b6_VTABLE_2(p0: *mut __shared_ptr_pointer_52b6) {
    __shared_ptr_pointer_52b6::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_52b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Maybe_u32_ptr_bf42 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Maybe_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Maybe_u32_ptr_bf42_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Maybe_u32_ptr_bf42),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Maybe_u32_ptr_bf42),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Maybe_u32_ptr_bf42),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Maybe_u32_ptr_bf42, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Maybe_u32_ptr_bf42),
}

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
    __shared_ptr_pointer_Maybe_u32_ptr_bf42::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_Maybe_u32_ptr_bf42 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Reduction_ptr_d69c {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Reduction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Reduction_ptr_d69c_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Reduction_ptr_d69c),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Reduction_ptr_d69c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Reduction_ptr_d69c),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Reduction_ptr_d69c, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Reduction_ptr_d69c),
}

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
    __shared_ptr_pointer_Reduction_ptr_d69c::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_Reduction_ptr_d69c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_WasmModule_ptr_0e93 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut WasmModule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_WasmModule_ptr_0e93_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_WasmModule_ptr_0e93),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_WasmModule_ptr_0e93),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_WasmModule_ptr_0e93),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_WasmModule_ptr_0e93, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_WasmModule_ptr_0e93),
}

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
    __shared_ptr_pointer_WasmModule_ptr_0e93::__on_zero_shared(p0)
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
    },
},));

impl __shared_ptr_pointer_WasmModule_ptr_0e93 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_83c7 {
    pub base: __shared_weak_count,
    pub __ptr_: *mut MockCompilationResolver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_83c7_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_83c7),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_83c7),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_83c7),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_pointer_83c7, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_83c7),
}

unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_0(p0: *mut __shared_ptr_pointer_83c7) {
    __shared_ptr_pointer_83c7::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_1(p0: *mut __shared_ptr_pointer_83c7) {
    __shared_ptr_pointer_83c7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_83c7_VTABLE_2(p0: *mut __shared_ptr_pointer_83c7) {
    __shared_ptr_pointer_83c7::__on_zero_shared(p0)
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
        },
    },));

impl __shared_ptr_pointer_83c7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_pointer_e410 {
    #[inline]
    pub unsafe fn new(__p: *mut flat_hash_map_string_f9bb, __d: default_delete_2cd3, __a: allocator_6599) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e410_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_const_RE_ptr_636d {
    #[inline]
    pub unsafe fn new(
        __p: *const RE,
        __d: shared_ptr_const_RE___shared_ptr_default_delete_const_RE_const_RE,
        __a: allocator_RE,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_const_RE_ptr_636d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_1d1f {
    #[inline]
    pub unsafe fn new(
        __p: *mut MockTaskRunner,
        __d: shared_ptr_TaskRunner___shared_ptr_default_delete_TaskRunner_MockTaskRunner,
        __a: __Cr_allocator_MockTaskRunner_f667d,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1d1f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_i32_ptr_5ba0 {
    #[inline]
    pub unsafe fn new(
        __p: *mut i32,
        __d: shared_ptr_i32___shared_ptr_default_delete_i32_i32,
        __a: allocator_i32,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_i32_ptr_5ba0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_15a0 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_bool,
        __d: shared_ptr_de95___shared_ptr_default_delete_f507,
        __a: allocator_ParamGeneratorInterface_bool,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_15a0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_2e81 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_i32,
        __d: shared_ptr_0604___shared_ptr_default_delete_5967,
        __a: allocator_ParamGeneratorInterface_i32,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_2e81_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_9dd7 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_path,
        __d: shared_ptr_b022___shared_ptr_default_delete_3659,
        __a: allocator_ParamGeneratorInterface_path,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_9dd7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f210 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_tuple_bool_bool,
        __d: shared_ptr_34b6___shared_ptr_default_delete_1a02,
        __a: allocator_a495,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f210_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_aade {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_tuple_i32_TestCaseData,
        __d: shared_ptr_ef2c___shared_ptr_default_delete_c0a8,
        __a: allocator_b6b9,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_aade_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f51d {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_8772,
        __d: shared_ptr_9389___shared_ptr_default_delete_5456,
        __a: allocator_c01e,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f51d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5f8f {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_99f5,
        __d: shared_ptr_297a___shared_ptr_default_delete_9fda,
        __a: allocator_4d57,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5f8f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_6c58 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_9c79,
        __d: shared_ptr_db56___shared_ptr_default_delete_53e1,
        __a: allocator_b4e5,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_6c58_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_cb1e {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_tuple_ParameterType_i32,
        __d: shared_ptr_49e9___shared_ptr_default_delete_3b5c,
        __a: allocator_50fa,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_cb1e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_62c3 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag,
        __d: shared_ptr_0dfe___shared_ptr_default_delete_a10e,
        __a: allocator_964f,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_62c3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_56bf {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_tuple_ValueType_SharedFlag,
        __d: shared_ptr_fa03___shared_ptr_default_delete_62c4,
        __a: allocator_ab95,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_56bf_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_bd4e {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_SharedFlag,
        __d: shared_ptr_3b1c___shared_ptr_default_delete_0dc2,
        __a: allocator_e88a,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_bd4e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_582a {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_FlagAndName,
        __d: shared_ptr_7843___shared_ptr_default_delete_4481,
        __a: allocator_0846,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_582a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_b5dd {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_MachineRepresentation,
        __d: shared_ptr_e3c4___shared_ptr_default_delete_242e,
        __a: allocator_3373,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b5dd_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_11f5 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_MachineType,
        __d: shared_ptr_c78c___shared_ptr_default_delete_73ab,
        __a: allocator_9db1,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_11f5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_75da {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_MicrotaskQueueTestConfig,
        __d: shared_ptr_f8e3___shared_ptr_default_delete_2104,
        __a: allocator_c466,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_75da_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_b0ba {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_FunctionId,
        __d: shared_ptr_bd7d___shared_ptr_default_delete_a659,
        __a: allocator_5a0a,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b0ba_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_fbee {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_ParameterType,
        __d: shared_ptr_344c___shared_ptr_default_delete_76f6,
        __a: allocator_54d0,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_fbee_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_1716 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_ElementAccess,
        __d: shared_ptr_de19___shared_ptr_default_delete_7034,
        __a: allocator_b1c8,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1716_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_4200 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_WriteBarrierKind,
        __d: shared_ptr_f2db___shared_ptr_default_delete_a147,
        __a: allocator_71d5,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_4200_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ab88 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_ParamGeneratorInterface_SharedOperator_26c33,
        __d: shared_ptr_4d50___shared_ptr_default_delete_c1ea,
        __a: allocator_b298,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ab88_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_46fa {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_ParamGeneratorInterface_SharedOperator_799fb,
        __d: shared_ptr_1b88___shared_ptr_default_delete_1ae4,
        __a: allocator_183d,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_46fa_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f97a {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_PureOperator,
        __d: shared_ptr_af90___shared_ptr_default_delete_e9f0,
        __a: allocator_7139,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f97a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_85f1 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_BinaryOperation,
        __d: shared_ptr_93ed___shared_ptr_default_delete_09ab,
        __a: allocator_88b0,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_85f1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_0733 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_LoadWithToInt64Extension,
        __d: shared_ptr_c147___shared_ptr_default_delete_7fb2,
        __a: allocator_286a,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_0733_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_1351 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_MachInst2,
        __d: shared_ptr_acf5___shared_ptr_default_delete_1910,
        __a: allocator_26d6,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1351_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_39f7 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_MemoryAccess,
        __d: shared_ptr_aacc___shared_ptr_default_delete_8c1a,
        __a: allocator_a705,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_39f7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5d3c {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_AddOrSub128,
        __d: shared_ptr_6082___shared_ptr_default_delete_b187,
        __a: allocator_fcec,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5d3c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_eb79 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_ArchShuffle,
        __d: shared_ptr_7204___shared_ptr_default_delete_017e,
        __a: allocator_6970,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_eb79_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_a014 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_BoundedLoop,
        __d: shared_ptr_5cdb___shared_ptr_default_delete_589e,
        __a: allocator_d261,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_a014_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_83f6 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_BoundedPartialLoop,
        __d: shared_ptr_0fa3___shared_ptr_default_delete_4d07,
        __a: allocator_060e,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_83f6_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_b49a {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_OverflowBinopOp,
        __d: shared_ptr_d655___shared_ptr_default_delete_0d4d,
        __a: allocator_2404,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b49a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_6bd7 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_ShuffleWithZeroInput,
        __d: shared_ptr_ccf1___shared_ptr_default_delete_d73a,
        __a: allocator_5698,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_6bd7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_0c07 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_SwizzleConstants,
        __d: shared_ptr_5efa___shared_ptr_default_delete_4919,
        __a: allocator_ec32,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_0c07_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_311e {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_TestCaseData,
        __d: shared_ptr_3c02___shared_ptr_default_delete_e22c,
        __a: allocator_62ae,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_311e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5973 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_AddressType,
        __d: shared_ptr_19b9___shared_ptr_default_delete_1b18,
        __a: allocator_f768,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5973_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_7e9c {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_CompileType,
        __d: shared_ptr_07b1___shared_ptr_default_delete_676d,
        __a: allocator_852a,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_7e9c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_d9f0 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_TrapHandlerStyle,
        __d: shared_ptr_62b7___shared_ptr_default_delete_996e,
        __a: allocator_4188,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_d9f0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_a96f {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParamGeneratorInterface_ValueType,
        __d: shared_ptr_d886___shared_ptr_default_delete_f40d,
        __a: allocator_4b01,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_a96f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_49c9 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873,
        __a: __Cr_allocator_TestInfo_2a370,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_49c9_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_92c2 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_d072_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b,
        __a: __Cr_allocator_TestInfo_02f6d,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_92c2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_90b2 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145,
        __a: __Cr_allocator_TestInfo_8421e,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_90b2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_82e9 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da,
        __a: __Cr_allocator_TestInfo_5a27d,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_82e9_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a2ec {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2,
        __a: __Cr_allocator_TestInfo_f7635,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_a2ec_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ac00 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025,
        __a: __Cr_allocator_TestInfo_e8c84,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_ac00_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ba8d {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545,
        __a: __Cr_allocator_TestInfo_c1c24,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_ba8d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_cae9 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3,
        __a: __Cr_allocator_TestInfo_03725,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_cae9_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_eab1 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d,
        __a: __Cr_allocator_TestInfo_2e4cc,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_eab1_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_637c {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_9591_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4,
        __a: __Cr_allocator_TestInfo_68337,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_637c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_9bae {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008,
        __a: __Cr_allocator_TestInfo_ca397,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_9bae_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f89a {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_cc61_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38,
        __a: __Cr_allocator_TestInfo_ef386,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_f89a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_21db {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_1ec9_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1,
        __a: __Cr_allocator_TestInfo_03bda,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_21db_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_dccc {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_f291_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135,
        __a: __Cr_allocator_TestInfo_a1017,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_dccc_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f0fb {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_d5b8_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99,
        __a: __Cr_allocator_TestInfo_4c84b,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_f0fb_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a0ef {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_e542_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173,
        __a: __Cr_allocator_TestInfo_7b14f,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_a0ef_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6daa {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_6b70_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362,
        __a: __Cr_allocator_TestInfo_6ec58,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_6daa_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_bd47 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_a031_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a,
        __a: __Cr_allocator_TestInfo_f2e39,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_bd47_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_8405 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_35d5_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5,
        __a: __Cr_allocator_TestInfo_a8881,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_8405_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4a59 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_86e2_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96,
        __a: __Cr_allocator_TestInfo_08381,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_4a59_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4cf0 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_ab71_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f,
        __a: __Cr_allocator_TestInfo_e2b66,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_4cf0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_1177 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_6818_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c,
        __a: __Cr_allocator_TestInfo_29417,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_1177_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_b0f5 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_ee71_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b,
        __a: __Cr_allocator_TestInfo_852db,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_b0f5_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_db9a {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc,
        __a: __Cr_allocator_TestInfo_1baa7,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_db9a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_650d {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b,
        __a: __Cr_allocator_TestInfo_16fe0,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_650d_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_d24f {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_9090_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c,
        __a: __Cr_allocator_TestInfo_aa4be,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_d24f_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_e1ca {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_e22d_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7,
        __a: __Cr_allocator_TestInfo_48c29,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_e1ca_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_2235 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_8d2e_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe,
        __a: __Cr_allocator_TestInfo_57a7f,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_2235_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6bc2 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_03b1_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128,
        __a: __Cr_allocator_TestInfo_2bc8e,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_6bc2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_fcda {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880,
        __a: __Cr_allocator_TestInfo_2769f,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_fcda_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_7f04 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_b4c7_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78,
        __a: __Cr_allocator_TestInfo_d9e41,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_7f04_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_3cc0 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22,
        __a: __Cr_allocator_TestInfo_3aea8,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_3cc0_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_c025 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo,
        __d: __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6,
        __a: __Cr_allocator_TestInfo_69acc,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_TestInfo_ptr_c025_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_State_ptr_8c82 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ReturnAction_i32_Impl_usize_State,
        __d: __Cr_shared_ptr_State___shared_ptr_default_delete_State_State_d59d9,
        __a: __Cr_allocator_State_550f7,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_State_ptr_8c82_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_State_ptr_c821 {
    #[inline]
    pub unsafe fn new(
        __p: *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        __d: __Cr_shared_ptr_State___shared_ptr_default_delete_State_State_1f540,
        __a: __Cr_allocator_State_fe3a6,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_State_ptr_c821_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_State_ptr_272e {
    #[inline]
    pub unsafe fn new(
        __p: *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
        __d: __Cr_shared_ptr_State___shared_ptr_default_delete_State_State_c1236,
        __a: __Cr_allocator_State_b87d9,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_State_ptr_272e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_f2a8 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_0a38c,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_f206,
        __a: __Cr_allocator_TypedExpectation_fn_27e00,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f2a8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5eb3 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_4ad7a,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_cbf0,
        __a: __Cr_allocator_TypedExpectation_fn_7a145,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5eb3_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ddd8 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_40b6e,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_fd51,
        __a: __Cr_allocator_TypedExpectation_fn_f31cb,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ddd8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_848e {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_bd0b6,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_f22f,
        __a: __Cr_allocator_TypedExpectation_fn_53ff9,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_848e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_b9f4 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_e88a1,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_9402,
        __a: __Cr_allocator_TypedExpectation_fn_75531,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_b9f4_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_621a {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_51e9f,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_526c,
        __a: __Cr_allocator_TypedExpectation_fn_ae198,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_621a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_11b2 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_e2b09,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_bb94,
        __a: __Cr_allocator_TypedExpectation_fn_bf1f5,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_11b2_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_1927 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_f1f5f,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_9374,
        __a: __Cr_allocator_TypedExpectation_fn_7c350,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_1927_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_209e {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_a107c,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_5e0d,
        __a: __Cr_allocator_TypedExpectation_fn_b1338,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_209e_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_5204 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_93854,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_339b,
        __a: __Cr_allocator_TypedExpectation_fn_6ae94,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_5204_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_71f7 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_288ca,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_48ca,
        __a: __Cr_allocator_TypedExpectation_fn_e64dd,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_71f7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_e97a {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_94e9d,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_dd5e,
        __a: __Cr_allocator_TypedExpectation_fn_48603,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e97a_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_ef66 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_466db,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_7f7e,
        __a: __Cr_allocator_TypedExpectation_fn_397b6,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_ef66_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_e423 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_d81f1,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_580b,
        __a: __Cr_allocator_TypedExpectation_fn_bc516,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_e423_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_52b6 {
    #[inline]
    pub unsafe fn new(
        __p: *mut internal_TypedExpectation_fn_2d598,
        __d: shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_2a12,
        __a: __Cr_allocator_TypedExpectation_fn_b0846,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_52b6_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Maybe_u32_ptr_bf42 {
    #[inline]
    pub unsafe fn new(
        __p: *mut Maybe_u32,
        __d: shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32,
        __a: allocator_Maybe_u32,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Maybe_u32_ptr_bf42_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_Reduction_ptr_d69c {
    #[inline]
    pub unsafe fn new(
        __p: *mut Reduction,
        __d: shared_ptr_Reduction___shared_ptr_default_delete_Reduction_Reduction,
        __a: allocator_Reduction,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Reduction_ptr_d69c_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_WasmModule_ptr_0e93 {
    #[inline]
    pub unsafe fn new(
        __p: *mut WasmModule,
        __d: shared_ptr_WasmModule___shared_ptr_default_delete_WasmModule_WasmModule,
        __a: allocator_WasmModule,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_WasmModule_ptr_0e93_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_83c7 {
    #[inline]
    pub unsafe fn new(
        __p: *mut MockCompilationResolver,
        __d: default_delete_MockCompilationResolver,
        __a: allocator_MockCompilationResolver,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_83c7_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl __shared_ptr_pointer_e410 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_2cd3)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_const_RE_ptr_636d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_const_RE)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_1d1f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_MockTaskRunner)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_i32_ptr_5ba0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_i32)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_15a0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_ParamGeneratorInterface_bool)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_2e81 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_ParamGeneratorInterface_i32)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_9dd7 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_ParamGeneratorInterface_path)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_f210 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_5f68)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_aade {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_140c)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_f51d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_2427)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_5f8f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_d39e)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_6c58 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_d571)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_cb1e {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_8900_38900)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_62c3 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_d6d0)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_56bf {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_3994)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_bd4e {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_e309)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_582a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_cba5)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_b5dd {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_7147_57147)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_11f5 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_9434)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_75da {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_155d)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_b0ba {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_6bcf)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_fbee {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_9e8a)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_1716 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_1473)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_4200 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_cc5a)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_ab88 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_2ecd)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_46fa {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_8654)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_f97a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_ebcd)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_85f1 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_650a_6650a)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_0733 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_74ee)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_1351 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_2876)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_39f7 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_a9cf)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_5d3c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_a29c_6a29c)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_eb79 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_1beb)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_a014 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_2311)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_83f6 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_c5a7)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_b49a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_d2b9_ad2b9)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_6bd7 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_6826)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_0c07 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_d145)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_311e {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_7af9)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_5973 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_3980)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_7e9c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_3742)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_d9f0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_9f26)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_a96f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_c8b9)).call((*this).__ptr_); }
}

impl __shared_ptr_pointer_TestInfo_ptr_49c9 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_c4ad7)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_92c2 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_b78b4)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_90b2 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_cbc94)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_82e9 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_a7de5)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a2ec {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_2412f)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ac00 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_0bc00)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ba8d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_2504b)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_cae9 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_f890e)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_eab1 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_40f15)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_637c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_74ee4)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_9bae {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_bbb33)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f89a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_d21f3)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_21db {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_9f937)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_dccc {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_c4549)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f0fb {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_a9f9e)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a0ef {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_87761)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6daa {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_7adf4)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_bd47 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_786e4)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_8405 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_9eff4)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4a59 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_08ba2)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4cf0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_44f6e)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_1177 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_3b4ac)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_b0f5 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_3ce7a)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_db9a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_cb2ce)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_650d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_8a095)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_d24f {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_d9118)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_e1ca {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_e7f74)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_2235 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_2da22)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6bc2 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_562cc)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_fcda {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_19e9c)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_7f04 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_a5e5d)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_3cc0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_59ed4)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_c025 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TestInfo_e4604)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_State_ptr_8c82 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_State_7d1e6)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_State_ptr_c821 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_State_75d84)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_State_ptr_272e {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_State_3240a)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_f2a8 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_f6fe3)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_5eb3 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_5786e)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_ddd8 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_c7b51)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_848e {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_2f18d)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_b9f4 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_99d5b)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_621a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_d700f)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_11b2 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_e80ba)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_1927 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_ed018)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_209e {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_b53c7)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_5204 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_98ff5)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_71f7 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_e1eb6)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_e97a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_bed7a)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_ef66 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_be6e9)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_e423 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_c9a11)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_52b6 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const __Cr_default_delete_TypedExpectation_fn_b3323)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Maybe_u32_ptr_bf42 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_Maybe_u32)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Reduction_ptr_d69c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_Reduction)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_WasmModule_ptr_0e93 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_WasmModule)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_83c7 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        (*(this as *const default_delete_MockCompilationResolver)).call((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_e410 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_076a::new_35e6(*(this as *mut allocator_6599));
        allocator_076a::deallocate(&raw mut a, pointer_traits_b81c::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_const_RE_ptr_636d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_60cd::new_RE(*(this as *mut allocator_RE));
        allocator_60cd::deallocate(&raw mut a, pointer_traits_56a4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_1d1f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_bf49::new_MockTaskRunner(*(this as *mut __Cr_allocator_MockTaskRunner_f667d));
        allocator_bf49::deallocate(&raw mut a, pointer_traits_ceee::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_i32_ptr_5ba0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_b220::new_i32(*(this as *mut allocator_i32));
        allocator_b220::deallocate(&raw mut a, pointer_traits_2383::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_15a0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a =
            allocator_dee4::new_ParamGeneratorInterface_bool(*(this as *mut allocator_ParamGeneratorInterface_bool));
        allocator_dee4::deallocate(&raw mut a, pointer_traits_7d63::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_2e81 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a =
            allocator_32b4::new_ParamGeneratorInterface_i32(*(this as *mut allocator_ParamGeneratorInterface_i32));
        allocator_32b4::deallocate(&raw mut a, pointer_traits_88b4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_9dd7 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a =
            allocator_ce48::new_ParamGeneratorInterface_path(*(this as *mut allocator_ParamGeneratorInterface_path));
        allocator_ce48::deallocate(&raw mut a, pointer_traits_b049::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_f210 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_2c48::new_420c(*(this as *mut allocator_a495));
        allocator_2c48::deallocate(&raw mut a, pointer_traits_7d05::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_aade {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_c9e7::new_19ca(*(this as *mut allocator_b6b9));
        allocator_c9e7::deallocate(&raw mut a, pointer_traits_67c4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_f51d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_bc18::new_d2a6(*(this as *mut allocator_c01e));
        allocator_bc18::deallocate(&raw mut a, pointer_traits_9725::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_5f8f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_6b92::new_0226(*(this as *mut allocator_4d57));
        allocator_6b92::deallocate(&raw mut a, pointer_traits_40de::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_6c58 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_02df::new_4a10(*(this as *mut allocator_b4e5));
        allocator_02df::deallocate(&raw mut a, pointer_traits_1488::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_cb1e {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_079f::new_f6ec(*(this as *mut allocator_50fa));
        allocator_079f::deallocate(&raw mut a, pointer_traits_e61e::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_62c3 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_7a0a::new_d5d9(*(this as *mut allocator_964f));
        allocator_7a0a::deallocate(&raw mut a, pointer_traits_5b67::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_56bf {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_38d5::new_a47d(*(this as *mut allocator_ab95));
        allocator_38d5::deallocate(&raw mut a, pointer_traits_93ca::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_bd4e {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_aa34::new_1669(*(this as *mut allocator_e88a));
        allocator_aa34::deallocate(&raw mut a, pointer_traits_40c2::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_582a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_f4ad::new_a8da(*(this as *mut allocator_0846));
        allocator_f4ad::deallocate(&raw mut a, pointer_traits_a686::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_b5dd {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_7b9a::new_6bd4(*(this as *mut allocator_3373));
        allocator_7b9a::deallocate(&raw mut a, pointer_traits_f361::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_11f5 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_c2da::new_3d1a(*(this as *mut allocator_9db1));
        allocator_c2da::deallocate(&raw mut a, pointer_traits_4cba::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_75da {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_33b8::new_759d(*(this as *mut allocator_c466));
        allocator_33b8::deallocate(&raw mut a, pointer_traits_1969::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_b0ba {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_00ec::new_5f2c(*(this as *mut allocator_5a0a));
        allocator_00ec::deallocate(&raw mut a, pointer_traits_b40b::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_fbee {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_19b6::new_6c48(*(this as *mut allocator_54d0));
        allocator_19b6::deallocate(&raw mut a, pointer_traits_69e3::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_1716 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_48a3::new_60b3(*(this as *mut allocator_b1c8));
        allocator_48a3::deallocate(&raw mut a, pointer_traits_71e5::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_4200 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_0d80::new_548a(*(this as *mut allocator_71d5));
        allocator_0d80::deallocate(&raw mut a, pointer_traits_4676::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_ab88 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_d5a7::new_4355(*(this as *mut allocator_b298));
        allocator_d5a7::deallocate(&raw mut a, pointer_traits_35d5::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_46fa {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_efdc::new_d235(*(this as *mut allocator_183d));
        allocator_efdc::deallocate(&raw mut a, pointer_traits_deb4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_f97a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_25fa::new_fcfb(*(this as *mut allocator_7139));
        allocator_25fa::deallocate(&raw mut a, pointer_traits_a4c1::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_85f1 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9350::new_9475(*(this as *mut allocator_88b0));
        allocator_9350::deallocate(&raw mut a, pointer_traits_e041::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_0733 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_14eb::new_19fe(*(this as *mut allocator_286a));
        allocator_14eb::deallocate(&raw mut a, pointer_traits_601c::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_1351 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_5094::new_0a1a(*(this as *mut allocator_26d6));
        allocator_5094::deallocate(&raw mut a, pointer_traits_a372::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_39f7 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_0642::new_e291(*(this as *mut allocator_a705));
        allocator_0642::deallocate(&raw mut a, pointer_traits_34f0::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_5d3c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_ecac::new_0b0d(*(this as *mut allocator_fcec));
        allocator_ecac::deallocate(&raw mut a, pointer_traits_3bbe::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_eb79 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9b92::new_b60b(*(this as *mut allocator_6970));
        allocator_9b92::deallocate(&raw mut a, pointer_traits_0fb5::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_a014 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_d688::new_5660(*(this as *mut allocator_d261));
        allocator_d688::deallocate(&raw mut a, pointer_traits_aa41::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_83f6 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_a3dd::new_01ef(*(this as *mut allocator_060e));
        allocator_a3dd::deallocate(&raw mut a, pointer_traits_2bdc::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_b49a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_b504::new_a114(*(this as *mut allocator_2404));
        allocator_b504::deallocate(&raw mut a, pointer_traits_8c94::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_6bd7 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_7d96::new_6e46(*(this as *mut allocator_5698));
        allocator_7d96::deallocate(&raw mut a, pointer_traits_4533::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_0c07 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_6c62::new_6f50(*(this as *mut allocator_ec32));
        allocator_6c62::deallocate(&raw mut a, pointer_traits_8ab2::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_311e {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_7ffa::new_b23e(*(this as *mut allocator_62ae));
        allocator_7ffa::deallocate(&raw mut a, pointer_traits_fb36::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_5973 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_55d6::new_0600(*(this as *mut allocator_f768));
        allocator_55d6::deallocate(&raw mut a, pointer_traits_48cf::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_7e9c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_503d::new_5759(*(this as *mut allocator_852a));
        allocator_503d::deallocate(&raw mut a, pointer_traits_19a5::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_d9f0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_8f3b::new_602f(*(this as *mut allocator_4188));
        allocator_8f3b::deallocate(&raw mut a, pointer_traits_2481::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_a96f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_2c56::new_d743(*(this as *mut allocator_4b01));
        allocator_2c56::deallocate(&raw mut a, pointer_traits_217e::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_49c9 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_6fba::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_2a370));
        allocator_6fba::deallocate(&raw mut a, pointer_traits_fbb9::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_92c2 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_a97d::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_02f6d));
        allocator_a97d::deallocate(&raw mut a, pointer_traits_b229::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_90b2 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_ac31::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_8421e));
        allocator_ac31::deallocate(&raw mut a, pointer_traits_0dae::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_82e9 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_cc66::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_5a27d));
        allocator_cc66::deallocate(&raw mut a, pointer_traits_2d31::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a2ec {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_ba73::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_f7635));
        allocator_ba73::deallocate(&raw mut a, pointer_traits_68f8::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ac00 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_ba6e::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_e8c84));
        allocator_ba6e::deallocate(&raw mut a, pointer_traits_116b::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_ba8d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_8174::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_c1c24));
        allocator_8174::deallocate(&raw mut a, pointer_traits_0afc::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_cae9 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_cf56::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_03725));
        allocator_cf56::deallocate(&raw mut a, pointer_traits_6bdc::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_eab1 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_a0d4::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_2e4cc));
        allocator_a0d4::deallocate(&raw mut a, pointer_traits_c2c6::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_637c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_ee3e::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_68337));
        allocator_ee3e::deallocate(&raw mut a, pointer_traits_62a1::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_9bae {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_8047::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_ca397));
        allocator_8047::deallocate(&raw mut a, pointer_traits_710a::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f89a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_6f63::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_ef386));
        allocator_6f63::deallocate(&raw mut a, pointer_traits_1db6::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_21db {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9d80::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_03bda));
        allocator_9d80::deallocate(&raw mut a, pointer_traits_4d20::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_dccc {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_20a5::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_a1017));
        allocator_20a5::deallocate(&raw mut a, pointer_traits_0a57::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_f0fb {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_4818::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_4c84b));
        allocator_4818::deallocate(&raw mut a, pointer_traits_3716::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_a0ef {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_c094::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_7b14f));
        allocator_c094::deallocate(&raw mut a, pointer_traits_5c0d::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6daa {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_715e::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_6ec58));
        allocator_715e::deallocate(&raw mut a, pointer_traits_b3d7::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_bd47 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_d825::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_f2e39));
        allocator_d825::deallocate(&raw mut a, pointer_traits_f903::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_8405 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_c9e2::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_a8881));
        allocator_c9e2::deallocate(&raw mut a, pointer_traits_332b::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4a59 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_2c38::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_08381));
        allocator_2c38::deallocate(&raw mut a, pointer_traits_ca9b::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_4cf0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_28ef::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_e2b66));
        allocator_28ef::deallocate(&raw mut a, pointer_traits_e6aa::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_1177 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_1978::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_29417));
        allocator_1978::deallocate(&raw mut a, pointer_traits_02c5::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_b0f5 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_5e31::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_852db));
        allocator_5e31::deallocate(&raw mut a, pointer_traits_b135::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_db9a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_4bc4::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_1baa7));
        allocator_4bc4::deallocate(&raw mut a, pointer_traits_037f::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_650d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_b197::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_16fe0));
        allocator_b197::deallocate(&raw mut a, pointer_traits_0959::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_d24f {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9447::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_aa4be));
        allocator_9447::deallocate(&raw mut a, pointer_traits_12ad::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_e1ca {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_4fc2::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_48c29));
        allocator_4fc2::deallocate(&raw mut a, pointer_traits_733f::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_2235 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_dc6e::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_57a7f));
        allocator_dc6e::deallocate(&raw mut a, pointer_traits_a60a::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_6bc2 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_52f3::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_2bc8e));
        allocator_52f3::deallocate(&raw mut a, pointer_traits_e3e4::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_fcda {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_b37e::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_2769f));
        allocator_b37e::deallocate(&raw mut a, pointer_traits_3938::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_7f04 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_d4c8::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_d9e41));
        allocator_d4c8::deallocate(&raw mut a, pointer_traits_3f86::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_3cc0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_5bfa::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_3aea8));
        allocator_5bfa::deallocate(&raw mut a, pointer_traits_cee9::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_TestInfo_ptr_c025 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_be5f::new_TestInfo(*(this as *mut __Cr_allocator_TestInfo_69acc));
        allocator_be5f::deallocate(&raw mut a, pointer_traits_c1f0::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_State_ptr_8c82 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_f584::new_State(*(this as *mut __Cr_allocator_State_550f7));
        allocator_f584::deallocate(&raw mut a, pointer_traits_8d62::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_State_ptr_c821 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_f991::new_State(*(this as *mut __Cr_allocator_State_fe3a6));
        allocator_f991::deallocate(&raw mut a, pointer_traits_4776::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_State_ptr_272e {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_0432::new_State(*(this as *mut __Cr_allocator_State_b87d9));
        allocator_0432::deallocate(&raw mut a, pointer_traits_c585::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_f2a8 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_00ce::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_27e00));
        allocator_00ce::deallocate(&raw mut a, pointer_traits_a477::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_5eb3 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_7e24::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_7a145));
        allocator_7e24::deallocate(&raw mut a, pointer_traits_5abc::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_ddd8 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_dbbe::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_f31cb));
        allocator_dbbe::deallocate(&raw mut a, pointer_traits_4cad::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_848e {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_9963::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_53ff9));
        allocator_9963::deallocate(&raw mut a, pointer_traits_0e28::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_b9f4 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_999a::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_75531));
        allocator_999a::deallocate(&raw mut a, pointer_traits_5f36::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_621a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_1138::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_ae198));
        allocator_1138::deallocate(&raw mut a, pointer_traits_f119::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_11b2 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_b262::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_bf1f5));
        allocator_b262::deallocate(&raw mut a, pointer_traits_daf1::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_1927 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_c3f0::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_7c350));
        allocator_c3f0::deallocate(&raw mut a, pointer_traits_fe36::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_209e {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_03bf::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_b1338));
        allocator_03bf::deallocate(&raw mut a, pointer_traits_13d3::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_5204 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_a725::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_6ae94));
        allocator_a725::deallocate(&raw mut a, pointer_traits_2a54::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_71f7 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_311b::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_e64dd));
        allocator_311b::deallocate(&raw mut a, pointer_traits_ad5c::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_e97a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_3d99::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_48603));
        allocator_3d99::deallocate(&raw mut a, pointer_traits_ba64::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_ef66 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_fdad::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_397b6));
        allocator_fdad::deallocate(&raw mut a, pointer_traits_e642::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_e423 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_2661::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_bc516));
        allocator_2661::deallocate(&raw mut a, pointer_traits_515d::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_52b6 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_8f8c::new_TypedExpectation_fn(*(this as *mut __Cr_allocator_TypedExpectation_fn_b0846));
        allocator_8f8c::deallocate(&raw mut a, pointer_traits_e509::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Maybe_u32_ptr_bf42 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_a50e::new_Maybe_u32(*(this as *mut allocator_Maybe_u32));
        allocator_a50e::deallocate(&raw mut a, pointer_traits_b98d::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_Reduction_ptr_d69c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_22dd::new_Reduction(*(this as *mut allocator_Reduction));
        allocator_22dd::deallocate(&raw mut a, pointer_traits_808a::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_WasmModule_ptr_0e93 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_2615::new_WasmModule(*(this as *mut allocator_WasmModule));
        allocator_2615::deallocate(&raw mut a, pointer_traits_edd9::pointer_to(this), 1);
    }
}

impl __shared_ptr_pointer_83c7 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_f90c::new_MockCompilationResolver(*(this as *mut allocator_MockCompilationResolver));
        allocator_f90c::deallocate(&raw mut a, pointer_traits_1611::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_85b55 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a8fe {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1e6fe {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_153ae {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_e5b33 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_610e8 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_842e1 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_1a1e8 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_8716a {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_bd3f6 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_c9b49 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_ee787 {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_fa52d {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_vtable_2aedd {
    pub destroy: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004),
    pub delete: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004),
    pub __get_deleter: unsafe extern "C" fn(
        *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004),
}

unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_0(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004::dtor(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_1(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_2(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004::__on_zero_shared(p0)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_3(
    p0: *const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7_4(
    p0: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
) {
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004::__on_zero_shared_weak(p0)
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
    },
},));

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_tuple_bool_bool_299d {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_tuple_bool_bool_299d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_tuple_bool_bool_299d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_tuple_bool_bool_299d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_tuple_bool_bool_299d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_tuple_bool_bool_299d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_tuple_bool_bool_299d),
}

unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_0(
    p0: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
) {
    __shared_ptr_emplace_tuple_bool_bool_299d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_1(
    p0: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
) {
    __shared_ptr_emplace_tuple_bool_bool_299d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_2(
    p0: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
) {
    __shared_ptr_emplace_tuple_bool_bool_299d::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_3(
    p0: *const __shared_ptr_emplace_tuple_bool_bool_299d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE_4(
    p0: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
) {
    __shared_ptr_emplace_tuple_bool_bool_299d::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_tuple_bool_bool_299d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_1b76 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_1b76_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_1b76),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_1b76),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_1b76),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_1b76, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_1b76),
}

unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_0(p0: *mut __shared_ptr_emplace_1b76) {
    __shared_ptr_emplace_1b76::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_1(p0: *mut __shared_ptr_emplace_1b76) {
    __shared_ptr_emplace_1b76::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_2(p0: *mut __shared_ptr_emplace_1b76) {
    __shared_ptr_emplace_1b76::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_3(
    p0: *const __shared_ptr_emplace_1b76,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_1b76_VTABLE_4(p0: *mut __shared_ptr_emplace_1b76) {
    __shared_ptr_emplace_1b76::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_1b76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_b5db {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_b5db_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_b5db),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_b5db),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_b5db),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_b5db, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_b5db),
}

unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_0(p0: *mut __shared_ptr_emplace_b5db) {
    __shared_ptr_emplace_b5db::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_1(p0: *mut __shared_ptr_emplace_b5db) {
    __shared_ptr_emplace_b5db::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_2(p0: *mut __shared_ptr_emplace_b5db) {
    __shared_ptr_emplace_b5db::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_3(
    p0: *const __shared_ptr_emplace_b5db,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_b5db_VTABLE_4(p0: *mut __shared_ptr_emplace_b5db) {
    __shared_ptr_emplace_b5db::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_b5db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_4d27 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_4d27_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_4d27),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_4d27),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_4d27),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_4d27, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_4d27),
}

unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_0(p0: *mut __shared_ptr_emplace_4d27) {
    __shared_ptr_emplace_4d27::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_1(p0: *mut __shared_ptr_emplace_4d27) {
    __shared_ptr_emplace_4d27::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_2(p0: *mut __shared_ptr_emplace_4d27) {
    __shared_ptr_emplace_4d27::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_3(
    p0: *const __shared_ptr_emplace_4d27,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_4d27_VTABLE_4(p0: *mut __shared_ptr_emplace_4d27) {
    __shared_ptr_emplace_4d27::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_4d27 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_8bbb {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_8bbb_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_8bbb),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_8bbb),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_8bbb),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_8bbb, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_8bbb),
}

unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_0(p0: *mut __shared_ptr_emplace_8bbb) {
    __shared_ptr_emplace_8bbb::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_1(p0: *mut __shared_ptr_emplace_8bbb) {
    __shared_ptr_emplace_8bbb::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_2(p0: *mut __shared_ptr_emplace_8bbb) {
    __shared_ptr_emplace_8bbb::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_3(
    p0: *const __shared_ptr_emplace_8bbb,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_8bbb_VTABLE_4(p0: *mut __shared_ptr_emplace_8bbb) {
    __shared_ptr_emplace_8bbb::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_8bbb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_f34a {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_f34a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_f34a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_f34a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_f34a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_f34a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_f34a),
}

unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_0(p0: *mut __shared_ptr_emplace_f34a) {
    __shared_ptr_emplace_f34a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_1(p0: *mut __shared_ptr_emplace_f34a) {
    __shared_ptr_emplace_f34a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_2(p0: *mut __shared_ptr_emplace_f34a) {
    __shared_ptr_emplace_f34a::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_3(
    p0: *const __shared_ptr_emplace_f34a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_f34a_VTABLE_4(p0: *mut __shared_ptr_emplace_f34a) {
    __shared_ptr_emplace_f34a::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_f34a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_33cf {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_33cf_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_33cf),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_33cf),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_33cf),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_33cf, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_33cf),
}

unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_0(p0: *mut __shared_ptr_emplace_33cf) {
    __shared_ptr_emplace_33cf::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_1(p0: *mut __shared_ptr_emplace_33cf) {
    __shared_ptr_emplace_33cf::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_2(p0: *mut __shared_ptr_emplace_33cf) {
    __shared_ptr_emplace_33cf::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_3(
    p0: *const __shared_ptr_emplace_33cf,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_33cf_VTABLE_4(p0: *mut __shared_ptr_emplace_33cf) {
    __shared_ptr_emplace_33cf::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_33cf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_9193 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_9193_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_9193),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_9193),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_9193),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_9193, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_9193),
}

unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_0(p0: *mut __shared_ptr_emplace_9193) {
    __shared_ptr_emplace_9193::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_1(p0: *mut __shared_ptr_emplace_9193) {
    __shared_ptr_emplace_9193::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_2(p0: *mut __shared_ptr_emplace_9193) {
    __shared_ptr_emplace_9193::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_3(
    p0: *const __shared_ptr_emplace_9193,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_9193_VTABLE_4(p0: *mut __shared_ptr_emplace_9193) {
    __shared_ptr_emplace_9193::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_9193 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_61c0 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_61c0_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_61c0),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_61c0),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_61c0),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_61c0, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_61c0),
}

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
) {
    __shared_ptr_emplace_OnceAction_fn_61c0::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
) {
    __shared_ptr_emplace_OnceAction_fn_61c0::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
) {
    __shared_ptr_emplace_OnceAction_fn_61c0::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_61c0,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
) {
    __shared_ptr_emplace_OnceAction_fn_61c0::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_61c0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_3e31 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_3e31_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_3e31),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_3e31),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_3e31),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_3e31, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_3e31),
}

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
    __shared_ptr_emplace_OnceAction_fn_3e31::__on_zero_shared(p0)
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
    __shared_ptr_emplace_OnceAction_fn_3e31::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_3e31 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_6654 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_6654_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_6654),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_6654),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_6654),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_6654, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_6654),
}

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
    __shared_ptr_emplace_OnceAction_fn_6654::__on_zero_shared(p0)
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
    __shared_ptr_emplace_OnceAction_fn_6654::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_6654 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_e0c9 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_e0c9_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_e0c9),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_e0c9),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_e0c9),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_e0c9, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_e0c9),
}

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
    __shared_ptr_emplace_OnceAction_fn_e0c9::__on_zero_shared(p0)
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
    __shared_ptr_emplace_OnceAction_fn_e0c9::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_e0c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_88de {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_88de_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_88de),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_88de),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_88de),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_88de, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_88de),
}

unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_0(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_1(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_2(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_3(
    p0: *const __shared_ptr_emplace_88de,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_88de_VTABLE_4(p0: *mut __shared_ptr_emplace_88de) {
    __shared_ptr_emplace_88de::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_88de {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_1cdc {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_1cdc_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1cdc),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1cdc),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1cdc),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_1cdc, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1cdc),
}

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
    __shared_ptr_emplace_OnceAction_fn_1cdc::__on_zero_shared(p0)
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
    __shared_ptr_emplace_OnceAction_fn_1cdc::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_1cdc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_c866 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_c866_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_c866),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_c866),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_c866),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_c866, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_c866),
}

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
    __shared_ptr_emplace_OnceAction_fn_c866::__on_zero_shared(p0)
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
    __shared_ptr_emplace_OnceAction_fn_c866::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_c866 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_d780 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_d780_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_d780),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_d780),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_d780),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_d780, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_d780),
}

unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_0(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_d780,
) {
    __shared_ptr_emplace_OnceAction_fn_d780::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_1(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_d780,
) {
    __shared_ptr_emplace_OnceAction_fn_d780::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_2(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_d780,
) {
    __shared_ptr_emplace_OnceAction_fn_d780::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_3(
    p0: *const __shared_ptr_emplace_OnceAction_fn_d780,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_OnceAction_fn_d780_VTABLE_4(
    p0: *mut __shared_ptr_emplace_OnceAction_fn_d780,
) {
    __shared_ptr_emplace_OnceAction_fn_d780::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_d780 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_5a6a {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_5a6a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_5a6a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_5a6a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_5a6a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_5a6a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_5a6a),
}

unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_0(p0: *mut __shared_ptr_emplace_5a6a) {
    __shared_ptr_emplace_5a6a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_1(p0: *mut __shared_ptr_emplace_5a6a) {
    __shared_ptr_emplace_5a6a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_2(p0: *mut __shared_ptr_emplace_5a6a) {
    __shared_ptr_emplace_5a6a::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_3(
    p0: *const __shared_ptr_emplace_5a6a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_5a6a_VTABLE_4(p0: *mut __shared_ptr_emplace_5a6a) {
    __shared_ptr_emplace_5a6a::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_5a6a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_1e17 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceAction_fn_1e17_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1e17),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1e17),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1e17),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceAction_fn_1e17, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceAction_fn_1e17),
}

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
    __shared_ptr_emplace_OnceAction_fn_1e17::__on_zero_shared(p0)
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
    __shared_ptr_emplace_OnceAction_fn_1e17::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceAction_fn_1e17 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceImpl_usize_97bf {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_OnceImpl_usize_97bf_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceImpl_usize_97bf),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceImpl_usize_97bf),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceImpl_usize_97bf),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_OnceImpl_usize_97bf, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_OnceImpl_usize_97bf),
}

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
    __shared_ptr_emplace_OnceImpl_usize_97bf::__on_zero_shared(p0)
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
    __shared_ptr_emplace_OnceImpl_usize_97bf::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_OnceImpl_usize_97bf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DeleteNative_c9db {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DeleteNative_c9db_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteNative_c9db),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteNative_c9db),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteNative_c9db),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_DeleteNative_c9db, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteNative_c9db),
}

unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_0(p0: *mut __shared_ptr_emplace_DeleteNative_c9db) {
    __shared_ptr_emplace_DeleteNative_c9db::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_1(p0: *mut __shared_ptr_emplace_DeleteNative_c9db) {
    __shared_ptr_emplace_DeleteNative_c9db::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_2(p0: *mut __shared_ptr_emplace_DeleteNative_c9db) {
    __shared_ptr_emplace_DeleteNative_c9db::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_3(
    p0: *const __shared_ptr_emplace_DeleteNative_c9db,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteNative_c9db_VTABLE_4(p0: *mut __shared_ptr_emplace_DeleteNative_c9db) {
    __shared_ptr_emplace_DeleteNative_c9db::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_DeleteNative_c9db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_e102 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_e102_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_e102),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_e102),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_e102),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_e102, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_e102),
}

unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_0(p0: *mut __shared_ptr_emplace_e102) {
    __shared_ptr_emplace_e102::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_1(p0: *mut __shared_ptr_emplace_e102) {
    __shared_ptr_emplace_e102::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_2(p0: *mut __shared_ptr_emplace_e102) {
    __shared_ptr_emplace_e102::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_3(
    p0: *const __shared_ptr_emplace_e102,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_e102_VTABLE_4(p0: *mut __shared_ptr_emplace_e102) {
    __shared_ptr_emplace_e102::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_e102 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_f6a6 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_f6a6_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_f6a6),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_f6a6),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_f6a6),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_MockTaskRunner_f6a6, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_f6a6),
}

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_0(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
) {
    __shared_ptr_emplace_MockTaskRunner_f6a6::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_1(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
) {
    __shared_ptr_emplace_MockTaskRunner_f6a6::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_2(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
) {
    __shared_ptr_emplace_MockTaskRunner_f6a6::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_3(
    p0: *const __shared_ptr_emplace_MockTaskRunner_f6a6,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE_4(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
) {
    __shared_ptr_emplace_MockTaskRunner_f6a6::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_MockTaskRunner_f6a6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DeleteCounter_22f4 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DeleteCounter_22f4_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteCounter_22f4),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteCounter_22f4),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteCounter_22f4),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_DeleteCounter_22f4, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_DeleteCounter_22f4),
}

unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_0(
    p0: *mut __shared_ptr_emplace_DeleteCounter_22f4,
) {
    __shared_ptr_emplace_DeleteCounter_22f4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_1(
    p0: *mut __shared_ptr_emplace_DeleteCounter_22f4,
) {
    __shared_ptr_emplace_DeleteCounter_22f4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_2(
    p0: *mut __shared_ptr_emplace_DeleteCounter_22f4,
) {
    __shared_ptr_emplace_DeleteCounter_22f4::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_3(
    p0: *const __shared_ptr_emplace_DeleteCounter_22f4,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DeleteCounter_22f4_VTABLE_4(
    p0: *mut __shared_ptr_emplace_DeleteCounter_22f4,
) {
    __shared_ptr_emplace_DeleteCounter_22f4::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_DeleteCounter_22f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_2e6a {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_2e6a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_2e6a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_2e6a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_2e6a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_2e6a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_2e6a),
}

unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_0(p0: *mut __shared_ptr_emplace_2e6a) {
    __shared_ptr_emplace_2e6a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_1(p0: *mut __shared_ptr_emplace_2e6a) {
    __shared_ptr_emplace_2e6a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_2(p0: *mut __shared_ptr_emplace_2e6a) {
    __shared_ptr_emplace_2e6a::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_3(
    p0: *const __shared_ptr_emplace_2e6a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_2e6a_VTABLE_4(p0: *mut __shared_ptr_emplace_2e6a) {
    __shared_ptr_emplace_2e6a::__on_zero_shared_weak(p0)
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
        },
    },));

impl __shared_ptr_emplace_2e6a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_605d {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_605d_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_605d),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_605d),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_605d),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_MockTaskRunner_605d, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_605d),
}

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_0(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_605d,
) {
    __shared_ptr_emplace_MockTaskRunner_605d::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_1(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_605d,
) {
    __shared_ptr_emplace_MockTaskRunner_605d::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_2(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_605d,
) {
    __shared_ptr_emplace_MockTaskRunner_605d::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_3(
    p0: *const __shared_ptr_emplace_MockTaskRunner_605d,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_605d_VTABLE_4(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_605d,
) {
    __shared_ptr_emplace_MockTaskRunner_605d::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_MockTaskRunner_605d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_CompileResolver_b6fb {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_CompileResolver_b6fb_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_CompileResolver_b6fb),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_CompileResolver_b6fb),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_CompileResolver_b6fb),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_CompileResolver_b6fb, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_CompileResolver_b6fb),
}

unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_0(
    p0: *mut __shared_ptr_emplace_CompileResolver_b6fb,
) {
    __shared_ptr_emplace_CompileResolver_b6fb::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_1(
    p0: *mut __shared_ptr_emplace_CompileResolver_b6fb,
) {
    __shared_ptr_emplace_CompileResolver_b6fb::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_2(
    p0: *mut __shared_ptr_emplace_CompileResolver_b6fb,
) {
    __shared_ptr_emplace_CompileResolver_b6fb::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_3(
    p0: *const __shared_ptr_emplace_CompileResolver_b6fb,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_CompileResolver_b6fb_VTABLE_4(
    p0: *mut __shared_ptr_emplace_CompileResolver_b6fb,
) {
    __shared_ptr_emplace_CompileResolver_b6fb::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_CompileResolver_b6fb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_68a3 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 136],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_a44e {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_68a3_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_68a3),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_68a3),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_68a3),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_MockTaskRunner_68a3, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_68a3),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MockTaskRunner_a44e_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_a44e),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_a44e),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_a44e),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_MockTaskRunner_a44e, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_MockTaskRunner_a44e),
}

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_0(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
) {
    __shared_ptr_emplace_MockTaskRunner_68a3::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_1(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
) {
    __shared_ptr_emplace_MockTaskRunner_68a3::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_2(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
) {
    __shared_ptr_emplace_MockTaskRunner_68a3::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_3(
    p0: *const __shared_ptr_emplace_MockTaskRunner_68a3,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE_4(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
) {
    __shared_ptr_emplace_MockTaskRunner_68a3::__on_zero_shared_weak(p0)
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
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_0(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
) {
    __shared_ptr_emplace_MockTaskRunner_a44e::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_1(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
) {
    __shared_ptr_emplace_MockTaskRunner_a44e::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_2(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
) {
    __shared_ptr_emplace_MockTaskRunner_a44e::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_3(
    p0: *const __shared_ptr_emplace_MockTaskRunner_a44e,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE_4(
    p0: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
) {
    __shared_ptr_emplace_MockTaskRunner_a44e::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_MockTaskRunner_68a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_emplace_MockTaskRunner_a44e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_e693 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_86cc {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_86cc_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_86cc),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_86cc),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_86cc),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_TestResolver_86cc, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_86cc),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_e693_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_e693),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_e693),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_e693),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_TestResolver_e693, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_e693),
}

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_0(p0: *mut __shared_ptr_emplace_TestResolver_86cc) {
    __shared_ptr_emplace_TestResolver_86cc::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_1(p0: *mut __shared_ptr_emplace_TestResolver_86cc) {
    __shared_ptr_emplace_TestResolver_86cc::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_2(p0: *mut __shared_ptr_emplace_TestResolver_86cc) {
    __shared_ptr_emplace_TestResolver_86cc::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_3(
    p0: *const __shared_ptr_emplace_TestResolver_86cc,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_86cc_VTABLE_4(p0: *mut __shared_ptr_emplace_TestResolver_86cc) {
    __shared_ptr_emplace_TestResolver_86cc::__on_zero_shared_weak(p0)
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
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_0(p0: *mut __shared_ptr_emplace_TestResolver_e693) {
    __shared_ptr_emplace_TestResolver_e693::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_1(p0: *mut __shared_ptr_emplace_TestResolver_e693) {
    __shared_ptr_emplace_TestResolver_e693::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_2(p0: *mut __shared_ptr_emplace_TestResolver_e693) {
    __shared_ptr_emplace_TestResolver_e693::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_3(
    p0: *const __shared_ptr_emplace_TestResolver_e693,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_e693_VTABLE_4(p0: *mut __shared_ptr_emplace_TestResolver_e693) {
    __shared_ptr_emplace_TestResolver_e693::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_TestResolver_86cc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_emplace_TestResolver_e693 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_EmptyResolver_1b3a {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_EmptyResolver_1b3a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_EmptyResolver_1b3a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_EmptyResolver_1b3a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_EmptyResolver_1b3a),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_EmptyResolver_1b3a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_EmptyResolver_1b3a),
}

unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_0(
    p0: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
) {
    __shared_ptr_emplace_EmptyResolver_1b3a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_1(
    p0: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
) {
    __shared_ptr_emplace_EmptyResolver_1b3a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_2(
    p0: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
) {
    __shared_ptr_emplace_EmptyResolver_1b3a::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_3(
    p0: *const __shared_ptr_emplace_EmptyResolver_1b3a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE_4(
    p0: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
) {
    __shared_ptr_emplace_EmptyResolver_1b3a::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_EmptyResolver_1b3a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MetricsRecorder_be78 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 80],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_MetricsRecorder_be78_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_be78),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_be78),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_be78),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_MetricsRecorder_be78, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_MetricsRecorder_be78),
}

unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_0(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_be78,
) {
    __shared_ptr_emplace_MetricsRecorder_be78::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_1(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_be78,
) {
    __shared_ptr_emplace_MetricsRecorder_be78::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_2(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_be78,
) {
    __shared_ptr_emplace_MetricsRecorder_be78::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_3(
    p0: *const __shared_ptr_emplace_MetricsRecorder_be78,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_MetricsRecorder_be78_VTABLE_4(
    p0: *mut __shared_ptr_emplace_MetricsRecorder_be78,
) {
    __shared_ptr_emplace_MetricsRecorder_be78::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_MetricsRecorder_be78 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_8383 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestResolver_8383_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_8383),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_8383),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_8383),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_TestResolver_8383, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestResolver_8383),
}

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_0(p0: *mut __shared_ptr_emplace_TestResolver_8383) {
    __shared_ptr_emplace_TestResolver_8383::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_1(p0: *mut __shared_ptr_emplace_TestResolver_8383) {
    __shared_ptr_emplace_TestResolver_8383::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_2(p0: *mut __shared_ptr_emplace_TestResolver_8383) {
    __shared_ptr_emplace_TestResolver_8383::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_3(
    p0: *const __shared_ptr_emplace_TestResolver_8383,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_8383_VTABLE_4(p0: *mut __shared_ptr_emplace_TestResolver_8383) {
    __shared_ptr_emplace_TestResolver_8383::__on_zero_shared_weak(p0)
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
    },
},));

impl __shared_ptr_emplace_TestResolver_8383 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_9a196,
        __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c50e7.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_2406f::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_9a196),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_c4585,
        __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_22c96.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_22b2f::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_c4585),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_20cc3,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_23838.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_f22b6::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_20cc3),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_487b5,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_bc785.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_5fd26::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_487b5),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_8a9e9,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_ba98e.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_34722::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_8a9e9),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_90fbc,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d78dc.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_aeb85::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_90fbc),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_abe67,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_77217.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_e81a1::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_abe67),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_fea2d,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_c570f.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_88cc5::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_fea2d),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_81981,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_fdc84.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_cc5df::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_81981),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_e9ee4,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_b5093.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_c3131::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_e9ee4),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_790e4,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_da317.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_649e7::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_790e4),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_d9188,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_5cfdf.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_7be8f::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_d9188),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_fb430,
        __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_d4dff.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_3cb38::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_fb430),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        __a: __Cr_allocator_Lambda_fa120,
        __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_VTABLE_a08f7.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_Lambda_f72e0::construct_Lambda_Lambda_0(
            *(this as *mut __Cr_allocator_Lambda_fa120),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_TestPlatform_38ed {
    #[inline]
    pub unsafe fn ctor_04ed(
        this: *mut Self,
        __a: allocator_TestPlatform,
        __args: *mut unique_ptr_DelegatingTracingController,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestPlatform_38ed_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_TestPlatform::construct_TestPlatform_e2fe(
            *(this as *mut allocator_TestPlatform),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_tuple_bool_bool_299d {
    #[inline]
    pub unsafe fn ctor_bool_ref_bool_ref(
        this: *mut Self,
        __a: allocator_tuple_bool_bool,
        __args: bool,
        __args_3: bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_tuple_bool_bool_299d_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_tuple_bool_bool::construct_tuple_bool_bool_e185(
            *(this as *mut allocator_tuple_bool_bool),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_1b76 {
    #[inline]
    pub unsafe fn ctor_i32_ref_TestCaseData_ref(
        this: *mut Self,
        __a: allocator_tuple_i32_TestCaseData,
        __args: i32,
        __args_3: *const TestCaseData,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_1b76_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_tuple_i32_TestCaseData::construct_bc89(
            *(this as *mut allocator_tuple_i32_TestCaseData),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_b5db {
    #[inline]
    pub unsafe fn ctor_61a4(this: *mut Self, __a: allocator_c8d9, __args: MachineRepresentation, __args_3: tuple_016c) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_b5db_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_4ef2::construct_00a3(*(this as *mut allocator_c8d9), Self::__get_elem(this), __args, __args_3);
    }
}

impl __shared_ptr_emplace_4d27 {
    #[inline]
    pub unsafe fn ctor_c26a(
        this: *mut Self,
        __a: allocator_60f0,
        __args: MachineRepresentation,
        __args_3: MachineType,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_4d27_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_dc33::construct_a1dd(*(this as *mut allocator_60f0), Self::__get_elem(this), __args, __args_3);
    }
}

impl __shared_ptr_emplace_8bbb {
    #[inline]
    pub unsafe fn ctor_247e(
        this: *mut Self,
        __a: allocator_9f39,
        __args: MachineRepresentation,
        __args_3: WriteBarrierKind,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_8bbb_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_44ff::construct_de21(*(this as *mut allocator_9f39), Self::__get_elem(this), __args, __args_3);
    }
}

impl __shared_ptr_emplace_f34a {
    #[inline]
    pub unsafe fn ctor_ParameterType_ref_i32_ref(
        this: *mut Self,
        __a: allocator_tuple_ParameterType_i32,
        __args: ParameterType,
        __args_3: i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_f34a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_bc71::construct_1d0d(
            *(this as *mut allocator_tuple_ParameterType_i32),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_33cf {
    #[inline]
    pub unsafe fn ctor_ValueType_ref_ca5a(
        this: *mut Self,
        __a: allocator_tuple_ValueType_bool_SharedFlag,
        __args: ValueType,
        __args_3: bool,
        __args_4: SharedFlag,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_33cf_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_8407::construct_f2a4(
            *(this as *mut allocator_tuple_ValueType_bool_SharedFlag),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl __shared_ptr_emplace_9193 {
    #[inline]
    pub unsafe fn ctor_ValueType_ref_SharedFlag_ref(
        this: *mut Self,
        __a: allocator_tuple_ValueType_SharedFlag,
        __args: ValueType,
        __args_3: SharedFlag,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_9193_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_57b1::construct_3d3d(
            *(this as *mut allocator_tuple_ValueType_SharedFlag),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_61c0 {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_12dd2,
        __args: *mut testing_OnceAction_fn_b5201,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_61c0_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_3ca1b::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_12dd2),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_3e31 {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_01d1c,
        __args: *mut testing_OnceAction_fn_5842d,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_3e31_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_a5e62::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_01d1c),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_6654 {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_c1490,
        __args: *mut testing_OnceAction_fn_9f2f6,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_6654_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_551fb::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_c1490),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_e0c9 {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_9d6ef,
        __args: *mut testing_OnceAction_fn_0502b,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_e0c9_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_9d6ef),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_88de {
    #[inline]
    pub unsafe fn ctor_bda1(
        this: *mut Self,
        __a: allocator_4941,
        __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_88de_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_39ba::construct_ad04(*(this as *mut allocator_4941), Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1cdc {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_55b5d,
        __args: *mut testing_OnceAction_fn_4c147,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_1cdc_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_2695a::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_55b5d),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_c866 {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_545b0,
        __args: *mut testing_OnceAction_fn_4ad44,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_c866_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_51569::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_545b0),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_d780 {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_9b26a,
        __args: *mut testing_OnceAction_fn_a9deb,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_d780_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_75a5a::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_9b26a),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_5a6a {
    #[inline]
    pub unsafe fn ctor_ad8c(
        this: *mut Self,
        __a: allocator_e963,
        __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_5a6a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_4c9d::construct_6155(*(this as *mut allocator_e963), Self::__get_elem(this), __args);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1e17 {
    #[inline]
    pub unsafe fn ctor_OnceAction_fn(
        this: *mut Self,
        __a: __Cr_allocator_OnceAction_fn_8c7c9,
        __args: *mut testing_OnceAction_fn_b2a95,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceAction_fn_1e17_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_OnceAction_fn_054af::construct_OnceAction_fn_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_8c7c9),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_OnceImpl_usize_97bf {
    #[inline]
    pub unsafe fn ctor_OnceImpl_usize(
        this: *mut Self,
        __a: allocator_OnceImpl_usize,
        __args: ReturnAction_i32_OnceImpl_usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_OnceImpl_usize_97bf_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_OnceImpl_usize::construct_OnceImpl_usize_OnceImpl_usize_0(
            *(this as *mut allocator_OnceImpl_usize),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_DeleteNative_c9db {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_DeleteNative) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_DeleteNative_c9db_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DeleteNative::construct_DeleteNative_0(
            *(this as *mut allocator_DeleteNative),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_e102 {
    #[inline]
    pub unsafe fn ctor_MockPlatform_ptr(
        this: *mut Self,
        __a: allocator_MockForegroundTaskRunner,
        __args: *mut MockPlatform,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_e102_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_4dbe::construct_339a(
            *(this as *mut allocator_MockForegroundTaskRunner),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_MockTaskRunner_f6a6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_MockTaskRunner_f73bf) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_f6a6_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_MockTaskRunner_93998::construct_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_f73bf),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_DeleteCounter_22f4 {
    #[inline]
    pub unsafe fn ctor_i32_ptr(this: *mut Self, __a: allocator_DeleteCounter, __args: *mut i32) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DeleteCounter_22f4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DeleteCounter::construct_DeleteCounter_i32_ptr_0(
            *(this as *mut allocator_DeleteCounter),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_2e6a {
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, __a: allocator_WithSharedManagedTag, __args: i32) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_2e6a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_WithSharedManagedTag::construct_WithSharedManagedTag_i32_0(
            *(this as *mut allocator_WithSharedManagedTag),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_MockTaskRunner_605d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_MockTaskRunner_78e73) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_605d_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_MockTaskRunner_f4245::construct_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_78e73),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_CompileResolver_b6fb {
    #[inline]
    pub unsafe fn ctor_293e(
        this: *mut Self,
        __a: allocator_CompileResolver,
        __args: *mut CompilationStatus,
        __args_3: *mut string,
        __args_4: *mut Isolate,
        __args_5: *mut CppGCManaged_NativeModule_Ptr,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_CompileResolver_b6fb_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_CompileResolver::construct_CompileResolver_4337(
            *(this as *mut allocator_CompileResolver),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __shared_ptr_emplace_MockTaskRunner_68a3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_MockTaskRunner_dc469) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_68a3_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_MockTaskRunner_abf78::construct_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_dc469),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_MockTaskRunner_a44e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_MockTaskRunner_70191) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MockTaskRunner_a44e_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_MockTaskRunner_9e78e::construct_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_70191),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_TestResolver_e693 {
    #[inline]
    pub unsafe fn ctor_atomic_i32_ptr(
        this: *mut Self,
        __a: __Cr_allocator_TestResolver_e0773,
        __args: *mut atomic_i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_e693_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_TestResolver_9e8ce::construct_TestResolver_atomic_i32_ptr_0(
            *(this as *mut __Cr_allocator_TestResolver_e0773),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_TestResolver_86cc {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_396c(
        this: *mut Self,
        __a: __Cr_allocator_TestResolver_5deff,
        __args: *mut Isolate,
        __args_3: *mut CompilationState,
        __args_4: *mut string,
        __args_5: *mut Handle_WasmModuleObject,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_86cc_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_TestResolver_a7f2c::construct_TestResolver_aa03(
            *(this as *mut __Cr_allocator_TestResolver_5deff),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __shared_ptr_emplace_EmptyResolver_1b3a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_EmptyResolver) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_EmptyResolver_1b3a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_EmptyResolver::construct_EmptyResolver_0(
            *(this as *mut allocator_EmptyResolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_MetricsRecorder_be78 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_MetricsRecorder) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_MetricsRecorder_be78_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_MetricsRecorder::construct_MetricsRecorder_0(
            *(this as *mut allocator_MetricsRecorder),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_TestResolver_8383 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: __Cr_allocator_TestResolver_fa028) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_8383_VTABLE.0.0.slots as *const rt::Table;
        __Cr_allocator_traits_allocator_TestResolver_ddbe2::construct_TestResolver_0(
            *(this as *mut __Cr_allocator_TestResolver_fa028),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_DefaultJobState_f6ca {
    #[inline]
    pub unsafe fn ctor_c9b8(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_JobTest_9c28a,
        __args_4: *mut TaskPriority,
        __args_5: *const usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_618d(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn ctor_ff5b(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_JobTest_0eb16,
        __args_4: *mut TaskPriority,
        __args_5: *const usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_067b(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn ctor_96de(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_JobTest_61dc3,
        __args_4: *mut TaskPriority,
        __args_5: *const usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_d392(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn ctor_75e6(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_JobTest_dd431,
        __args_4: *mut TaskPriority,
        __args_5: *const usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_cfee(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn ctor_b11e(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_JobTest_276e7,
        __args_4: *mut TaskPriority,
        __args_5: *const usize,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_ec35(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn ctor_0c05(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_JobTest_7f568,
        __args_4: *mut TaskPriority,
        __args_5: *mut i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_fe66(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn ctor_6fd1(
        this: *mut Self,
        __a: allocator_DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_3: *mut __Cr_unique_ptr_JobTest_05ebb,
        __args_4: *mut TaskPriority,
        __args_5: *mut i32,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultJobState_f6ca_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultJobState::construct_DefaultJobState_7dbf(
            *(this as *mut allocator_DefaultJobState),
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda {
        &raw mut (*this).__buffer_ as *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda{
        &raw mut (*this).__buffer_ as *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445 {
        &raw mut (*this).__buffer_
            as *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445
    }
}

impl __shared_ptr_emplace_tuple_bool_bool_299d {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_bool_bool {
        &raw mut (*this).__buffer_ as *mut tuple_bool_bool
    }
}

impl __shared_ptr_emplace_1b76 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_i32_TestCaseData {
        &raw mut (*this).__buffer_ as *mut tuple_i32_TestCaseData
    }
}

impl __shared_ptr_emplace_b5db {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_d5eb { &raw mut (*this).__buffer_ as *mut tuple_d5eb }
}

impl __shared_ptr_emplace_4d27 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_ce01 { &raw mut (*this).__buffer_ as *mut tuple_ce01 }
}

impl __shared_ptr_emplace_8bbb {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_016c { &raw mut (*this).__buffer_ as *mut tuple_016c }
}

impl __shared_ptr_emplace_f34a {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_ParameterType_i32 {
        &raw mut (*this).__buffer_ as *mut tuple_ParameterType_i32
    }
}

impl __shared_ptr_emplace_33cf {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_ValueType_bool_SharedFlag {
        &raw mut (*this).__buffer_ as *mut tuple_ValueType_bool_SharedFlag
    }
}

impl __shared_ptr_emplace_9193 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut tuple_ValueType_SharedFlag {
        &raw mut (*this).__buffer_ as *mut tuple_ValueType_SharedFlag
    }
}

impl __shared_ptr_emplace_OnceAction_fn_61c0 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_b5201 {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_b5201
    }
}

impl __shared_ptr_emplace_OnceAction_fn_3e31 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_5842d {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_5842d
    }
}

impl __shared_ptr_emplace_OnceAction_fn_6654 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_9f2f6 {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_9f2f6
    }
}

impl __shared_ptr_emplace_OnceAction_fn_e0c9 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_0502b {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_0502b
    }
}

impl __shared_ptr_emplace_88de {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
        &raw mut (*this).__buffer_ as *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1cdc {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_4c147 {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_4c147
    }
}

impl __shared_ptr_emplace_OnceAction_fn_c866 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_4ad44 {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_4ad44
    }
}

impl __shared_ptr_emplace_OnceAction_fn_d780 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_a9deb {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_a9deb
    }
}

impl __shared_ptr_emplace_5a6a {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
        &raw mut (*this).__buffer_ as *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1e17 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut testing_OnceAction_fn_b2a95 {
        &raw mut (*this).__buffer_ as *mut testing_OnceAction_fn_b2a95
    }
}

impl __shared_ptr_emplace_OnceImpl_usize_97bf {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut ReturnAction_i32_OnceImpl_usize {
        &raw mut (*this).__buffer_ as *mut ReturnAction_i32_OnceImpl_usize
    }
}

impl __shared_ptr_emplace_DeleteNative_c9db {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DeleteNative { &raw mut (*this).__buffer_ as *mut DeleteNative }
}

impl __shared_ptr_emplace_e102 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut MockPlatform_MockForegroundTaskRunner {
        &raw mut (*this).__buffer_ as *mut MockPlatform_MockForegroundTaskRunner
    }
}

impl __shared_ptr_emplace_MockTaskRunner_f6a6 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner {
        &raw mut (*this).__buffer_ as *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner
    }
}

impl __shared_ptr_emplace_DeleteCounter_22f4 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DeleteCounter { &raw mut (*this).__buffer_ as *mut DeleteCounter }
}

impl __shared_ptr_emplace_2e6a {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WithSharedManagedTag {
        &raw mut (*this).__buffer_ as *mut WithSharedManagedTag
    }
}

impl __shared_ptr_emplace_MockTaskRunner_605d {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner {
        &raw mut (*this).__buffer_ as *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner
    }
}

impl __shared_ptr_emplace_CompileResolver_b6fb {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut CompileResolver {
        &raw mut (*this).__buffer_ as *mut CompileResolver
    }
}

impl __shared_ptr_emplace_MockTaskRunner_68a3 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut MockPlatform_MockTaskRunner {
        &raw mut (*this).__buffer_ as *mut MockPlatform_MockTaskRunner
    }
}

impl __shared_ptr_emplace_MockTaskRunner_a44e {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner {
        &raw mut (*this).__buffer_
            as *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner
    }
}

impl __shared_ptr_emplace_TestResolver_86cc {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut TestResolver { &raw mut (*this).__buffer_ as *mut TestResolver }
}

impl __shared_ptr_emplace_TestResolver_e693 {
    #[inline]
    pub unsafe fn __get_elem(
        this: *mut Self,
    ) -> *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver {
        &raw mut (*this).__buffer_ as *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver
    }
}

impl __shared_ptr_emplace_EmptyResolver_1b3a {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut EmptyResolver { &raw mut (*this).__buffer_ as *mut EmptyResolver }
}

impl __shared_ptr_emplace_MetricsRecorder_be78 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut MetricsRecorder {
        &raw mut (*this).__buffer_ as *mut MetricsRecorder
    }
}

impl __shared_ptr_emplace_TestResolver_8383 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut WasmCompileHelper_TestResolver {
        &raw mut (*this).__buffer_ as *mut WasmCompileHelper_TestResolver
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_tuple_bool_bool_299d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_1b76 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_b5db {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_4d27 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_8bbb {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_f34a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_33cf {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_9193 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_OnceAction_fn_61c0 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_3ca1b::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_12dd2),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_3e31 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_a5e62::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_01d1c),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_6654 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_551fb::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_c1490),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_e0c9 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_9d6ef),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_88de {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_39ba::destroy_f3ba(*(this as *mut allocator_4941), Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1cdc {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_2695a::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_55b5d),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_c866 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_51569::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_545b0),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OnceAction_fn_d780 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_75a5a::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_9b26a),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_5a6a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_4c9d::destroy_e0d8(*(this as *mut allocator_e963), Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1e17 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_OnceAction_fn_054af::destroy_OnceAction_fn_0(
            *(this as *mut __Cr_allocator_OnceAction_fn_8c7c9),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_OnceImpl_usize_97bf {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_OnceImpl_usize::destroy_OnceImpl_usize_0(
            *(this as *mut allocator_OnceImpl_usize),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_DeleteNative_c9db {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_e102 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_MockTaskRunner_f6a6 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_MockTaskRunner_93998::destroy_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_f73bf),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_DeleteCounter_22f4 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_DeleteCounter::destroy_DeleteCounter_0(
            *(this as *mut allocator_DeleteCounter),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_2e6a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {}
}

impl __shared_ptr_emplace_MockTaskRunner_605d {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_MockTaskRunner_f4245::destroy_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_78e73),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_CompileResolver_b6fb {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_CompileResolver::destroy_CompileResolver_0(
            *(this as *mut allocator_CompileResolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_MockTaskRunner_68a3 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_MockTaskRunner_abf78::destroy_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_dc469),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_MockTaskRunner_a44e {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_MockTaskRunner_9e78e::destroy_MockTaskRunner_0(
            *(this as *mut __Cr_allocator_MockTaskRunner_70191),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_TestResolver_86cc {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_TestResolver_a7f2c::destroy_TestResolver_0(
            *(this as *mut __Cr_allocator_TestResolver_5deff),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_TestResolver_e693 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_TestResolver_9e8ce::destroy_TestResolver_0(
            *(this as *mut __Cr_allocator_TestResolver_e0773),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_EmptyResolver_1b3a {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_EmptyResolver::destroy_EmptyResolver_0(
            *(this as *mut allocator_EmptyResolver),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_MetricsRecorder_be78 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_MetricsRecorder::destroy_MetricsRecorder_0(
            *(this as *mut allocator_MetricsRecorder),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_TestResolver_8383 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        __Cr_allocator_traits_allocator_TestResolver_ddbe2::destroy_TestResolver_0(
            *(this as *mut __Cr_allocator_TestResolver_fa028),
            Self::__get_elem(this),
        );
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_5460::new_Lambda(*(this as *mut __Cr_allocator_Lambda_9a196));
        allocator_traits_54bc::deallocate(&raw mut tmp, pointer_traits_b85f::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_9aa3::new_Lambda(*(this as *mut __Cr_allocator_Lambda_c4585));
        allocator_traits_5961::deallocate(&raw mut tmp, pointer_traits_f0a6::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_2638::new_Lambda(*(this as *mut __Cr_allocator_Lambda_20cc3));
        allocator_traits_c451::deallocate(&raw mut tmp, pointer_traits_c5cd::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_9c8f::new_Lambda(*(this as *mut __Cr_allocator_Lambda_487b5));
        allocator_traits_b6f3::deallocate(&raw mut tmp, pointer_traits_ba52::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_d865::new_Lambda(*(this as *mut __Cr_allocator_Lambda_8a9e9));
        allocator_traits_d0ed::deallocate(&raw mut tmp, pointer_traits_ccdc::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_af17::new_Lambda(*(this as *mut __Cr_allocator_Lambda_90fbc));
        allocator_traits_ea18::deallocate(&raw mut tmp, pointer_traits_2e52::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_f0f8::new_Lambda(*(this as *mut __Cr_allocator_Lambda_abe67));
        allocator_traits_797b::deallocate(&raw mut tmp, pointer_traits_c0e9::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_2d86::new_Lambda(*(this as *mut __Cr_allocator_Lambda_fea2d));
        allocator_traits_b9f6::deallocate(&raw mut tmp, pointer_traits_cf9f::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_df2f::new_Lambda(*(this as *mut __Cr_allocator_Lambda_81981));
        allocator_traits_dc1e::deallocate(&raw mut tmp, pointer_traits_8c7e::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_d2f0::new_Lambda(*(this as *mut __Cr_allocator_Lambda_e9ee4));
        allocator_traits_8c77::deallocate(&raw mut tmp, pointer_traits_61c1::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_2245::new_Lambda(*(this as *mut __Cr_allocator_Lambda_790e4));
        allocator_traits_76c6::deallocate(&raw mut tmp, pointer_traits_90b7::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_3b40::new_Lambda(*(this as *mut __Cr_allocator_Lambda_d9188));
        allocator_traits_691e::deallocate(&raw mut tmp, pointer_traits_332e::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_1d39::new_Lambda(*(this as *mut __Cr_allocator_Lambda_fb430));
        allocator_traits_3432::deallocate(&raw mut tmp, pointer_traits_bc26::pointer_to(this), 1);
    }
}

impl __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_a283::new_Lambda(*(this as *mut __Cr_allocator_Lambda_fa120));
        allocator_traits_6563::deallocate(&raw mut tmp, pointer_traits_0973::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_tuple_bool_bool_299d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_17cc::new_tuple_bool_bool(*(this as *mut allocator_tuple_bool_bool));
        allocator_traits_b4f9::deallocate(&raw mut tmp, pointer_traits_0335::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_1b76 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_208e::new_tuple_i32_TestCaseData(*(this as *mut allocator_tuple_i32_TestCaseData));
        allocator_traits_40c9::deallocate(&raw mut tmp, pointer_traits_0b74::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_b5db {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_baf7::new_a349(*(this as *mut allocator_c8d9));
        allocator_traits_233c::deallocate(&raw mut tmp, pointer_traits_f890::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_4d27 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_c6eb::new_c2c6(*(this as *mut allocator_60f0));
        allocator_traits_402f::deallocate(&raw mut tmp, pointer_traits_8180::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_8bbb {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_be62::new_ee30(*(this as *mut allocator_9f39));
        allocator_traits_6373::deallocate(&raw mut tmp, pointer_traits_85dd::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_f34a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_0c7a::new_tuple_ParameterType_i32(*(this as *mut allocator_tuple_ParameterType_i32));
        allocator_traits_bc3b::deallocate(&raw mut tmp, pointer_traits_73e9::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_33cf {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_4abd::new_tuple_ValueType_bool_SharedFlag(
            *(this as *mut allocator_tuple_ValueType_bool_SharedFlag),
        );
        allocator_traits_b14a::deallocate(&raw mut tmp, pointer_traits_5e57::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_9193 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp =
            allocator_6aba::new_tuple_ValueType_SharedFlag(*(this as *mut allocator_tuple_ValueType_SharedFlag));
        allocator_traits_31a6::deallocate(&raw mut tmp, pointer_traits_f53a::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_61c0 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_046f::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_12dd2));
        allocator_traits_4989::deallocate(&raw mut tmp, pointer_traits_5094::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_3e31 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_6132::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_01d1c));
        allocator_traits_1673::deallocate(&raw mut tmp, pointer_traits_bd35::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_6654 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_eeef::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_c1490));
        allocator_traits_5387::deallocate(&raw mut tmp, pointer_traits_e256::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_e0c9 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_1ae5::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_9d6ef));
        allocator_traits_b4df::deallocate(&raw mut tmp, pointer_traits_514b::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_88de {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_7986::new_96d7(*(this as *mut allocator_4941));
        allocator_traits_6824::deallocate(&raw mut tmp, pointer_traits_8204::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1cdc {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_641b::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_55b5d));
        allocator_traits_92be::deallocate(&raw mut tmp, pointer_traits_3116::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_c866 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_6e22::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_545b0));
        allocator_traits_16b3::deallocate(&raw mut tmp, pointer_traits_ef96::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_d780 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_b5bf::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_9b26a));
        allocator_traits_5b9b::deallocate(&raw mut tmp, pointer_traits_aec8::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_5a6a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_767c::new_2be2(*(this as *mut allocator_e963));
        allocator_traits_525b::deallocate(&raw mut tmp, pointer_traits_14c2::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceAction_fn_1e17 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_e2ac::new_OnceAction_fn(*(this as *mut __Cr_allocator_OnceAction_fn_8c7c9));
        allocator_traits_3816::deallocate(&raw mut tmp, pointer_traits_d1fd::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_OnceImpl_usize_97bf {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_4c58::new_OnceImpl_usize(*(this as *mut allocator_OnceImpl_usize));
        allocator_traits_d0fa::deallocate(&raw mut tmp, pointer_traits_20ed::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_DeleteNative_c9db {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_3cba::new_DeleteNative(*(this as *mut allocator_DeleteNative));
        allocator_traits_5f1b::deallocate(&raw mut tmp, pointer_traits_992a::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_e102 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_fdb8::new_MockForegroundTaskRunner(*(this as *mut allocator_MockForegroundTaskRunner));
        allocator_traits_2bea::deallocate(&raw mut tmp, pointer_traits_1d07::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_MockTaskRunner_f6a6 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_5bcc::new_MockTaskRunner(*(this as *mut __Cr_allocator_MockTaskRunner_f73bf));
        allocator_traits_37a4::deallocate(&raw mut tmp, pointer_traits_5d96::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_DeleteCounter_22f4 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_b431::new_DeleteCounter(*(this as *mut allocator_DeleteCounter));
        allocator_traits_139a::deallocate(&raw mut tmp, pointer_traits_1069::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_2e6a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_45a4::new_WithSharedManagedTag(*(this as *mut allocator_WithSharedManagedTag));
        allocator_traits_4f5f::deallocate(&raw mut tmp, pointer_traits_9ede::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_MockTaskRunner_605d {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_b53f::new_MockTaskRunner(*(this as *mut __Cr_allocator_MockTaskRunner_78e73));
        allocator_traits_c27a::deallocate(&raw mut tmp, pointer_traits_297b::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_CompileResolver_b6fb {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_f212::new_CompileResolver(*(this as *mut allocator_CompileResolver));
        allocator_traits_1e05::deallocate(&raw mut tmp, pointer_traits_94c2::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_MockTaskRunner_68a3 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_f5e3::new_MockTaskRunner(*(this as *mut __Cr_allocator_MockTaskRunner_dc469));
        allocator_traits_4cf6::deallocate(&raw mut tmp, pointer_traits_1ddb::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_MockTaskRunner_a44e {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_9669::new_MockTaskRunner(*(this as *mut __Cr_allocator_MockTaskRunner_70191));
        allocator_traits_2887::deallocate(&raw mut tmp, pointer_traits_793c::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_TestResolver_86cc {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_1844::new_TestResolver(*(this as *mut __Cr_allocator_TestResolver_5deff));
        allocator_traits_3aa8::deallocate(&raw mut tmp, pointer_traits_13ef::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_TestResolver_e693 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_2191::new_TestResolver(*(this as *mut __Cr_allocator_TestResolver_e0773));
        allocator_traits_4c40::deallocate(&raw mut tmp, pointer_traits_b9dc::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_EmptyResolver_1b3a {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_c329::new_EmptyResolver(*(this as *mut allocator_EmptyResolver));
        allocator_traits_4ef9::deallocate(&raw mut tmp, pointer_traits_649c::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_MetricsRecorder_be78 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_8335::new_MetricsRecorder(*(this as *mut allocator_MetricsRecorder));
        allocator_traits_9393::deallocate(&raw mut tmp, pointer_traits_46ba::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_TestResolver_8383 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_6712::new_TestResolver(*(this as *mut __Cr_allocator_TestResolver_fa028));
        allocator_traits_c2ce::deallocate(&raw mut tmp, pointer_traits_35ad::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_2806f {
    pub __ptr_: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_2806f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_2806f) { __Cr_shared_ptr_Lambda_2806f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_e9951 {
    pub __ptr_: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_e9951 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_e9951) { __Cr_shared_ptr_Lambda_e9951::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_7c17b {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_7c17b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_7c17b) { __Cr_shared_ptr_Lambda_7c17b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_79b59 {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_79b59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_79b59) { __Cr_shared_ptr_Lambda_79b59::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_d99cd {
    pub __ptr_:
        *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_d99cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_d99cd) { __Cr_shared_ptr_Lambda_d99cd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_8a747 {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_8a747 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_8a747) { __Cr_shared_ptr_Lambda_8a747::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_1161e {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_1161e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_1161e) { __Cr_shared_ptr_Lambda_1161e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_42247 {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_42247 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_42247) { __Cr_shared_ptr_Lambda_42247::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_87819 {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_87819 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_87819) { __Cr_shared_ptr_Lambda_87819::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_d9300 {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_d9300 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_d9300) { __Cr_shared_ptr_Lambda_d9300::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_9868a {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_9868a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_9868a) { __Cr_shared_ptr_Lambda_9868a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_d39f2 {
    pub __ptr_: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_d39f2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_d39f2) { __Cr_shared_ptr_Lambda_d39f2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_fffdc {
    pub __ptr_: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_fffdc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_fffdc) { __Cr_shared_ptr_Lambda_fffdc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_Lambda_4245a {
    pub __ptr_: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_Lambda_4245a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_Lambda_4245a) { __Cr_shared_ptr_Lambda_4245a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_e5d8 {
    pub __ptr_: *const flat_hash_map_string_f9bb,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_de95 {
    pub __ptr_: *const ParamGeneratorInterface_bool,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_0604 {
    pub __ptr_: *const ParamGeneratorInterface_i32,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_b022 {
    pub __ptr_: *const ParamGeneratorInterface_path,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_34b6 {
    pub __ptr_: *const ParamGeneratorInterface_tuple_bool_bool,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ef2c {
    pub __ptr_: *const ParamGeneratorInterface_tuple_i32_TestCaseData,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_9389 {
    pub __ptr_: *const ParamGeneratorInterface_8772,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_297a {
    pub __ptr_: *const ParamGeneratorInterface_99f5,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_db56 {
    pub __ptr_: *const ParamGeneratorInterface_9c79,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_49e9 {
    pub __ptr_: *const ParamGeneratorInterface_tuple_ParameterType_i32,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_0dfe {
    pub __ptr_: *const ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_fa03 {
    pub __ptr_: *const ParamGeneratorInterface_tuple_ValueType_SharedFlag,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_3b1c {
    pub __ptr_: *const ParamGeneratorInterface_SharedFlag,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_7843 {
    pub __ptr_: *const ParamGeneratorInterface_FlagAndName,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_e3c4 {
    pub __ptr_: *const ParamGeneratorInterface_MachineRepresentation,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_c78c {
    pub __ptr_: *const ParamGeneratorInterface_MachineType,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_f8e3 {
    pub __ptr_: *const ParamGeneratorInterface_MicrotaskQueueTestConfig,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_bd7d {
    pub __ptr_: *const ParamGeneratorInterface_FunctionId,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_344c {
    pub __ptr_: *const ParamGeneratorInterface_ParameterType,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_de19 {
    pub __ptr_: *const ParamGeneratorInterface_ElementAccess,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_f2db {
    pub __ptr_: *const ParamGeneratorInterface_WriteBarrierKind,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_4d50 {
    pub __ptr_: *const internal_ParamGeneratorInterface_SharedOperator_26c33,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_1b88 {
    pub __ptr_: *const internal_ParamGeneratorInterface_SharedOperator_799fb,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_af90 {
    pub __ptr_: *const ParamGeneratorInterface_PureOperator,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_93ed {
    pub __ptr_: *const ParamGeneratorInterface_BinaryOperation,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_c147 {
    pub __ptr_: *const ParamGeneratorInterface_LoadWithToInt64Extension,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_acf5 {
    pub __ptr_: *const ParamGeneratorInterface_MachInst2,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_aacc {
    pub __ptr_: *const ParamGeneratorInterface_MemoryAccess,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_6082 {
    pub __ptr_: *const ParamGeneratorInterface_AddOrSub128,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_7204 {
    pub __ptr_: *const ParamGeneratorInterface_ArchShuffle,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_5cdb {
    pub __ptr_: *const ParamGeneratorInterface_BoundedLoop,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_0fa3 {
    pub __ptr_: *const ParamGeneratorInterface_BoundedPartialLoop,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_d655 {
    pub __ptr_: *const ParamGeneratorInterface_OverflowBinopOp,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ccf1 {
    pub __ptr_: *const ParamGeneratorInterface_ShuffleWithZeroInput,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_5efa {
    pub __ptr_: *const ParamGeneratorInterface_SwizzleConstants,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_3c02 {
    pub __ptr_: *const ParamGeneratorInterface_TestCaseData,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_19b9 {
    pub __ptr_: *const ParamGeneratorInterface_AddressType,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_07b1 {
    pub __ptr_: *const ParamGeneratorInterface_CompileType,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_62b7 {
    pub __ptr_: *const ParamGeneratorInterface_TrapHandlerStyle,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_d886 {
    pub __ptr_: *const ParamGeneratorInterface_ValueType,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_RE {
    pub __ptr_: *const RE,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_i32 {
    pub __ptr_: *mut i32,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr___shared_imp {
    pub __ptr_: *mut recursive_directory_iterator___shared_imp,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_tuple_bool_bool {
    pub __ptr_: *mut tuple_bool_bool,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_tuple_bool_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_tuple_bool_bool) { shared_ptr_tuple_bool_bool::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_tuple_i32_TestCaseData {
    pub __ptr_: *mut tuple_i32_TestCaseData,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_tuple_i32_TestCaseData {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_tuple_i32_TestCaseData) { shared_ptr_tuple_i32_TestCaseData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_c3b4 {
    pub __ptr_: *mut tuple_d5eb,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_c3b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_c3b4) { shared_ptr_c3b4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_d5c5 {
    pub __ptr_: *mut tuple_ce01,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_d5c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_d5c5) { shared_ptr_d5c5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_be74 {
    pub __ptr_: *mut tuple_016c,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_be74 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_be74) { shared_ptr_be74::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_tuple_ParameterType_i32 {
    pub __ptr_: *mut tuple_ParameterType_i32,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_tuple_ParameterType_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_tuple_ParameterType_i32) { shared_ptr_tuple_ParameterType_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_tuple_ValueType_bool_SharedFlag {
    pub __ptr_: *mut tuple_ValueType_bool_SharedFlag,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_tuple_ValueType_bool_SharedFlag) {
        shared_ptr_tuple_ValueType_bool_SharedFlag::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_tuple_ValueType_SharedFlag {
    pub __ptr_: *mut tuple_ValueType_SharedFlag,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_tuple_ValueType_SharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_tuple_ValueType_SharedFlag) {
        shared_ptr_tuple_ValueType_SharedFlag::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_b79a1 {
    pub __ptr_: *mut testing_OnceAction_fn_b5201,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_b79a1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_b79a1) {
        __Cr_shared_ptr_OnceAction_fn_b79a1::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_f22f2 {
    pub __ptr_: *mut testing_OnceAction_fn_5842d,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_f22f2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_f22f2) {
        __Cr_shared_ptr_OnceAction_fn_f22f2::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_89df8 {
    pub __ptr_: *mut testing_OnceAction_fn_9f2f6,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_89df8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_89df8) {
        __Cr_shared_ptr_OnceAction_fn_89df8::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_027c {
    pub __ptr_: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_027c {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_027c) { shared_ptr_027c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_fc157 {
    pub __ptr_: *mut testing_OnceAction_fn_0502b,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_fc157 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_fc157) {
        __Cr_shared_ptr_OnceAction_fn_fc157::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_a7ddf {
    pub __ptr_: *mut testing_OnceAction_fn_4c147,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_a7ddf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_a7ddf) {
        __Cr_shared_ptr_OnceAction_fn_a7ddf::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_02670 {
    pub __ptr_: *mut testing_OnceAction_fn_4ad44,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_02670 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_02670) {
        __Cr_shared_ptr_OnceAction_fn_02670::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_a558 {
    pub __ptr_: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_a558 {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_a558) { shared_ptr_a558::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_b649f {
    pub __ptr_: *mut testing_OnceAction_fn_a9deb,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_b649f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_b649f) {
        __Cr_shared_ptr_OnceAction_fn_b649f::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_OnceAction_fn_5608c {
    pub __ptr_: *mut testing_OnceAction_fn_b2a95,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_OnceAction_fn_5608c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_OnceAction_fn_5608c) {
        __Cr_shared_ptr_OnceAction_fn_5608c::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_32115 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_48e9b {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_d072_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_a4087 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_ace03 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_e1c50 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_e090a {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_70141 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_d1edd {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_dd7a5 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_292c7 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_9591_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_b1149 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_58c94 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_cc61_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_47978 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_1ec9_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_a4fb9 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_f291_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_8fbc1 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_d5b8_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_acf37 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_e542_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_e733f {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_6b70_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_906d9 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_a031_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_36875 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_35d5_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_ac99e {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_86e2_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_d00de {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_ab71_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_03b8b {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_6818_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_f29e3 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_ee71_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_01db1 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_26190 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_99cfa {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_9090_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_9a36f {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_e22d_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_89a4d {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_8d2e_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_22a01 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_03b1_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_b693c {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_42626 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_b4c7_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_4a05c {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo_012c5 {
    pub __ptr_: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_State_6ec39 {
    pub __ptr_: *mut ReturnAction_i32_Impl_usize_State,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_OnceImpl_usize {
    pub __ptr_: *mut ReturnAction_i32_OnceImpl_usize,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_OnceImpl_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_OnceImpl_usize) { shared_ptr_OnceImpl_usize::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_State_48dc6 {
    pub __ptr_: *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_State_f7f5a {
    pub __ptr_: *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Maybe_u32 {
    pub __ptr_: *mut Maybe_u32,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DeleteNative {
    pub __ptr_: *mut DeleteNative,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DeleteNative {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DeleteNative) { shared_ptr_DeleteNative::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_MockForegroundTaskRunner {
    pub __ptr_: *mut MockPlatform_MockForegroundTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_MockForegroundTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_MockForegroundTaskRunner) {
        shared_ptr_MockForegroundTaskRunner::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner_2bf43 {
    pub __ptr_: *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_MockTaskRunner_2bf43 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_MockTaskRunner_2bf43) {
        __Cr_shared_ptr_MockTaskRunner_2bf43::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DeleteCounter {
    pub __ptr_: *mut DeleteCounter,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DeleteCounter {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DeleteCounter) { shared_ptr_DeleteCounter::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WithSharedManagedTag {
    pub __ptr_: *mut WithSharedManagedTag,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_WithSharedManagedTag {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_WithSharedManagedTag) { shared_ptr_WithSharedManagedTag::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Reduction {
    pub __ptr_: *mut Reduction,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner_afe52 {
    pub __ptr_: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_MockTaskRunner_afe52 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_MockTaskRunner_afe52) {
        __Cr_shared_ptr_MockTaskRunner_afe52::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_CompileResolver {
    pub __ptr_: *mut CompileResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_CompileResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_CompileResolver) { shared_ptr_CompileResolver::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner_6fa75 {
    pub __ptr_: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_MockTaskRunner_25db2 {
    pub __ptr_: *mut MockPlatform_MockTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_MockTaskRunner_25db2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_MockTaskRunner_25db2) {
        __Cr_shared_ptr_MockTaskRunner_25db2::dtor(this)
    }
}

impl rt::Destroy for __Cr_shared_ptr_MockTaskRunner_6fa75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_MockTaskRunner_6fa75) {
        __Cr_shared_ptr_MockTaskRunner_6fa75::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestResolver_242a3 {
    pub __ptr_: *mut TestResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestResolver_08547 {
    pub __ptr_: *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_TestResolver_08547 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_TestResolver_08547) { __Cr_shared_ptr_TestResolver_08547::dtor(this) }
}

impl rt::Destroy for __Cr_shared_ptr_TestResolver_242a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_TestResolver_242a3) { __Cr_shared_ptr_TestResolver_242a3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_EmptyResolver {
    pub __ptr_: *mut EmptyResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_EmptyResolver {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_EmptyResolver) { shared_ptr_EmptyResolver::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_MetricsRecorder {
    pub __ptr_: *mut MetricsRecorder,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_MetricsRecorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_MetricsRecorder) { shared_ptr_MetricsRecorder::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestResolver_e97b3 {
    pub __ptr_: *mut WasmCompileHelper_TestResolver,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for __Cr_shared_ptr_TestResolver_e97b3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_shared_ptr_TestResolver_e97b3) { __Cr_shared_ptr_TestResolver_e97b3::dtor(this) }
}

impl __Cr_shared_ptr_Lambda_2806f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_e9951 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_Lambda_7c17b {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>(
            ),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_79b59 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>(
            ),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_d99cd {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_8a747 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_1161e {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_42247 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_87819 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_d9300 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_9868a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_d39f2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_fffdc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_Lambda_4245a {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr___shared_imp {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<recursive_directory_iterator___shared_imp>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<tuple_bool_bool>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<tuple_i32_TestCaseData>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<tuple_d5eb>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<tuple_ce01>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<tuple_016c>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<tuple_ParameterType_i32>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<tuple_ValueType_bool_SharedFlag>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<tuple_ValueType_SharedFlag>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b79a1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_b5201>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_f22f2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_5842d>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_89df8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_9f2f6>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_027c {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_fc157 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_0502b>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_a7ddf {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_4c147>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_02670 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_4ad44>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_a558 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b649f {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_a9deb>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_5608c {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<testing_OnceAction_fn_b2a95>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_OnceImpl_usize {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<ReturnAction_i32_OnceImpl_usize>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DeleteNative {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<DeleteNative>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<MockPlatform_MockForegroundTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_2bf43 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<DeleteCounter>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_WithSharedManagedTag {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WithSharedManagedTag>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_afe52 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_CompileResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<CompileResolver>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_25db2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<MockPlatform_MockTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_6fa75 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<
                crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
            >(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_TestResolver_08547 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl __Cr_shared_ptr_TestResolver_242a3 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<TestResolver>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_EmptyResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<EmptyResolver>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<MetricsRecorder>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl __Cr_shared_ptr_TestResolver_e97b3 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<WasmCompileHelper_TestResolver>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_bool {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<bool>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_de95 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_bool_0(__p: *mut ParamGeneratorInterface_bool) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_bool::new_dabb(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_15a0>()) as *mut __shared_ptr_pointer_15a0,
                __shared_ptr_pointer_15a0::new(
                    __p,
                    rt::zeroed!(shared_ptr_de95___shared_ptr_default_delete_f507),
                    rt::zeroed!(allocator_ParamGeneratorInterface_bool),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_ParamGeneratorInterface_bool::release(&raw mut hold);
        this
    }
}

impl shared_ptr_0604 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_i32_0(__p: *mut ParamGeneratorInterface_i32) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_i32::new_7587(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_2e81>()) as *mut __shared_ptr_pointer_2e81,
                __shared_ptr_pointer_2e81::new(
                    __p,
                    rt::zeroed!(shared_ptr_0604___shared_ptr_default_delete_5967),
                    rt::zeroed!(allocator_ParamGeneratorInterface_i32),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_ParamGeneratorInterface_i32::release(&raw mut hold);
        this
    }
}

impl shared_ptr_b022 {
    #[inline]
    pub unsafe fn new_ParamGeneratorInterface_path_0(__p: *mut ParamGeneratorInterface_path) -> Self {
        let mut hold = unique_ptr_ParamGeneratorInterface_path::new_7a31(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_9dd7>()) as *mut __shared_ptr_pointer_9dd7,
                __shared_ptr_pointer_9dd7::new(
                    __p,
                    rt::zeroed!(shared_ptr_b022___shared_ptr_default_delete_3659),
                    rt::zeroed!(allocator_ParamGeneratorInterface_path),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_ParamGeneratorInterface_path::release(&raw mut hold);
        this
    }
}

impl shared_ptr_34b6 {
    #[inline]
    pub unsafe fn new_0013(__p: *mut ParamGeneratorInterface_tuple_bool_bool) -> Self {
        let mut hold = unique_ptr_83d7::new_afdf(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f210>()) as *mut __shared_ptr_pointer_f210,
                __shared_ptr_pointer_f210::new(
                    __p,
                    rt::zeroed!(shared_ptr_34b6___shared_ptr_default_delete_1a02),
                    rt::zeroed!(allocator_a495),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_83d7::release(&raw mut hold);
        this
    }
}

impl shared_ptr_ef2c {
    #[inline]
    pub unsafe fn new_bd9d(__p: *mut ParamGeneratorInterface_tuple_i32_TestCaseData) -> Self {
        let mut hold = unique_ptr_d017::new_2af6(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_aade>()) as *mut __shared_ptr_pointer_aade,
                __shared_ptr_pointer_aade::new(
                    __p,
                    rt::zeroed!(shared_ptr_ef2c___shared_ptr_default_delete_c0a8),
                    rt::zeroed!(allocator_b6b9),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_d017::release(&raw mut hold);
        this
    }
}

impl shared_ptr_9389 {
    #[inline]
    pub unsafe fn new_8891(__p: *mut ParamGeneratorInterface_8772) -> Self {
        let mut hold = unique_ptr_8381::new_0c9b(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f51d>()) as *mut __shared_ptr_pointer_f51d,
                __shared_ptr_pointer_f51d::new(
                    __p,
                    rt::zeroed!(shared_ptr_9389___shared_ptr_default_delete_5456),
                    rt::zeroed!(allocator_c01e),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_8381::release(&raw mut hold);
        this
    }
}

impl shared_ptr_297a {
    #[inline]
    pub unsafe fn new_cddc(__p: *mut ParamGeneratorInterface_99f5) -> Self {
        let mut hold = unique_ptr_495e::new_bbed(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5f8f>()) as *mut __shared_ptr_pointer_5f8f,
                __shared_ptr_pointer_5f8f::new(
                    __p,
                    rt::zeroed!(shared_ptr_297a___shared_ptr_default_delete_9fda),
                    rt::zeroed!(allocator_4d57),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_495e::release(&raw mut hold);
        this
    }
}

impl shared_ptr_db56 {
    #[inline]
    pub unsafe fn new_4349(__p: *mut ParamGeneratorInterface_9c79) -> Self {
        let mut hold = unique_ptr_fba2::new_479c(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_6c58>()) as *mut __shared_ptr_pointer_6c58,
                __shared_ptr_pointer_6c58::new(
                    __p,
                    rt::zeroed!(shared_ptr_db56___shared_ptr_default_delete_53e1),
                    rt::zeroed!(allocator_b4e5),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_fba2::release(&raw mut hold);
        this
    }
}

impl shared_ptr_49e9 {
    #[inline]
    pub unsafe fn new_8e9b(__p: *mut ParamGeneratorInterface_tuple_ParameterType_i32) -> Self {
        let mut hold = __Cr_unique_ptr_ffb4_cffb4::new_8623(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_cb1e>()) as *mut __shared_ptr_pointer_cb1e,
                __shared_ptr_pointer_cb1e::new(
                    __p,
                    rt::zeroed!(shared_ptr_49e9___shared_ptr_default_delete_3b5c),
                    rt::zeroed!(allocator_50fa),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_ffb4_cffb4::release(&raw mut hold);
        this
    }
}

impl shared_ptr_0dfe {
    #[inline]
    pub unsafe fn new_3f9f(__p: *mut ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag) -> Self {
        let mut hold = unique_ptr_8094::new_9893(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_62c3>()) as *mut __shared_ptr_pointer_62c3,
                __shared_ptr_pointer_62c3::new(
                    __p,
                    rt::zeroed!(shared_ptr_0dfe___shared_ptr_default_delete_a10e),
                    rt::zeroed!(allocator_964f),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_8094::release(&raw mut hold);
        this
    }
}

impl shared_ptr_fa03 {
    #[inline]
    pub unsafe fn new_3116(__p: *mut ParamGeneratorInterface_tuple_ValueType_SharedFlag) -> Self {
        let mut hold = unique_ptr_2f6e::new_fb80(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_56bf>()) as *mut __shared_ptr_pointer_56bf,
                __shared_ptr_pointer_56bf::new(
                    __p,
                    rt::zeroed!(shared_ptr_fa03___shared_ptr_default_delete_62c4),
                    rt::zeroed!(allocator_ab95),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_2f6e::release(&raw mut hold);
        this
    }
}

impl shared_ptr_3b1c {
    #[inline]
    pub unsafe fn new_7bf3(__p: *mut ParamGeneratorInterface_SharedFlag) -> Self {
        let mut hold = unique_ptr_9c50::new_8e24(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_bd4e>()) as *mut __shared_ptr_pointer_bd4e,
                __shared_ptr_pointer_bd4e::new(
                    __p,
                    rt::zeroed!(shared_ptr_3b1c___shared_ptr_default_delete_0dc2),
                    rt::zeroed!(allocator_e88a),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_9c50::release(&raw mut hold);
        this
    }
}

impl shared_ptr_7843 {
    #[inline]
    pub unsafe fn new_5af9(__p: *mut ParamGeneratorInterface_FlagAndName) -> Self {
        let mut hold = __Cr_unique_ptr_24bc_624bc::new_3f45(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_582a>()) as *mut __shared_ptr_pointer_582a,
                __shared_ptr_pointer_582a::new(
                    __p,
                    rt::zeroed!(shared_ptr_7843___shared_ptr_default_delete_4481),
                    rt::zeroed!(allocator_0846),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_24bc_624bc::release(&raw mut hold);
        this
    }
}

impl shared_ptr_e3c4 {
    #[inline]
    pub unsafe fn new_7af4(__p: *mut ParamGeneratorInterface_MachineRepresentation) -> Self {
        let mut hold = unique_ptr_40a8::new_a142(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b5dd>()) as *mut __shared_ptr_pointer_b5dd,
                __shared_ptr_pointer_b5dd::new(
                    __p,
                    rt::zeroed!(shared_ptr_e3c4___shared_ptr_default_delete_242e),
                    rt::zeroed!(allocator_3373),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_40a8::release(&raw mut hold);
        this
    }
}

impl shared_ptr_c78c {
    #[inline]
    pub unsafe fn new_a739(__p: *mut ParamGeneratorInterface_MachineType) -> Self {
        let mut hold = unique_ptr_213c::new_c3e6(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_11f5>()) as *mut __shared_ptr_pointer_11f5,
                __shared_ptr_pointer_11f5::new(
                    __p,
                    rt::zeroed!(shared_ptr_c78c___shared_ptr_default_delete_73ab),
                    rt::zeroed!(allocator_9db1),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_213c::release(&raw mut hold);
        this
    }
}

impl shared_ptr_f8e3 {
    #[inline]
    pub unsafe fn new_1612(__p: *mut ParamGeneratorInterface_MicrotaskQueueTestConfig) -> Self {
        let mut hold = unique_ptr_5558::new_ee9f(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_75da>()) as *mut __shared_ptr_pointer_75da,
                __shared_ptr_pointer_75da::new(
                    __p,
                    rt::zeroed!(shared_ptr_f8e3___shared_ptr_default_delete_2104),
                    rt::zeroed!(allocator_c466),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_5558::release(&raw mut hold);
        this
    }
}

impl shared_ptr_bd7d {
    #[inline]
    pub unsafe fn new_4027(__p: *mut ParamGeneratorInterface_FunctionId) -> Self {
        let mut hold = unique_ptr_cd97::new_0e0a(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b0ba>()) as *mut __shared_ptr_pointer_b0ba,
                __shared_ptr_pointer_b0ba::new(
                    __p,
                    rt::zeroed!(shared_ptr_bd7d___shared_ptr_default_delete_a659),
                    rt::zeroed!(allocator_5a0a),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_cd97::release(&raw mut hold);
        this
    }
}

impl shared_ptr_344c {
    #[inline]
    pub unsafe fn new_59ee(__p: *mut ParamGeneratorInterface_ParameterType) -> Self {
        let mut hold = unique_ptr_9512::new_d23c(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_fbee>()) as *mut __shared_ptr_pointer_fbee,
                __shared_ptr_pointer_fbee::new(
                    __p,
                    rt::zeroed!(shared_ptr_344c___shared_ptr_default_delete_76f6),
                    rt::zeroed!(allocator_54d0),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_9512::release(&raw mut hold);
        this
    }
}

impl shared_ptr_de19 {
    #[inline]
    pub unsafe fn new_98fd(__p: *mut ParamGeneratorInterface_ElementAccess) -> Self {
        let mut hold = unique_ptr_608a::new_e8e4(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1716>()) as *mut __shared_ptr_pointer_1716,
                __shared_ptr_pointer_1716::new(
                    __p,
                    rt::zeroed!(shared_ptr_de19___shared_ptr_default_delete_7034),
                    rt::zeroed!(allocator_b1c8),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_608a::release(&raw mut hold);
        this
    }
}

impl shared_ptr_f2db {
    #[inline]
    pub unsafe fn new_514f(__p: *mut ParamGeneratorInterface_WriteBarrierKind) -> Self {
        let mut hold = unique_ptr_9cf0::new_0b49(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_4200>()) as *mut __shared_ptr_pointer_4200,
                __shared_ptr_pointer_4200::new(
                    __p,
                    rt::zeroed!(shared_ptr_f2db___shared_ptr_default_delete_a147),
                    rt::zeroed!(allocator_71d5),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_9cf0::release(&raw mut hold);
        this
    }
}

impl shared_ptr_4d50 {
    #[inline]
    pub unsafe fn new_2196(__p: *mut internal_ParamGeneratorInterface_SharedOperator_26c33) -> Self {
        let mut hold = unique_ptr_1b04::new_3a27(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ab88>()) as *mut __shared_ptr_pointer_ab88,
                __shared_ptr_pointer_ab88::new(
                    __p,
                    rt::zeroed!(shared_ptr_4d50___shared_ptr_default_delete_c1ea),
                    rt::zeroed!(allocator_b298),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_1b04::release(&raw mut hold);
        this
    }
}

impl shared_ptr_1b88 {
    #[inline]
    pub unsafe fn new_dc2b(__p: *mut internal_ParamGeneratorInterface_SharedOperator_799fb) -> Self {
        let mut hold = unique_ptr_81af::new_2b69(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_46fa>()) as *mut __shared_ptr_pointer_46fa,
                __shared_ptr_pointer_46fa::new(
                    __p,
                    rt::zeroed!(shared_ptr_1b88___shared_ptr_default_delete_1ae4),
                    rt::zeroed!(allocator_183d),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_81af::release(&raw mut hold);
        this
    }
}

impl shared_ptr_af90 {
    #[inline]
    pub unsafe fn new_da01(__p: *mut ParamGeneratorInterface_PureOperator) -> Self {
        let mut hold = __Cr_unique_ptr_ec37_8ec37::new_19aa(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f97a>()) as *mut __shared_ptr_pointer_f97a,
                __shared_ptr_pointer_f97a::new(
                    __p,
                    rt::zeroed!(shared_ptr_af90___shared_ptr_default_delete_e9f0),
                    rt::zeroed!(allocator_7139),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_ec37_8ec37::release(&raw mut hold);
        this
    }
}

impl shared_ptr_93ed {
    #[inline]
    pub unsafe fn new_e300(__p: *mut ParamGeneratorInterface_BinaryOperation) -> Self {
        let mut hold = unique_ptr_b0b7::new_9bd8(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_85f1>()) as *mut __shared_ptr_pointer_85f1,
                __shared_ptr_pointer_85f1::new(
                    __p,
                    rt::zeroed!(shared_ptr_93ed___shared_ptr_default_delete_09ab),
                    rt::zeroed!(allocator_88b0),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_b0b7::release(&raw mut hold);
        this
    }
}

impl shared_ptr_c147 {
    #[inline]
    pub unsafe fn new_5b60(__p: *mut ParamGeneratorInterface_LoadWithToInt64Extension) -> Self {
        let mut hold = unique_ptr_d0aa::new_9483(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_0733>()) as *mut __shared_ptr_pointer_0733,
                __shared_ptr_pointer_0733::new(
                    __p,
                    rt::zeroed!(shared_ptr_c147___shared_ptr_default_delete_7fb2),
                    rt::zeroed!(allocator_286a),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_d0aa::release(&raw mut hold);
        this
    }
}

impl shared_ptr_acf5 {
    #[inline]
    pub unsafe fn new_7b50(__p: *mut ParamGeneratorInterface_MachInst2) -> Self {
        let mut hold = unique_ptr_db3b::new_b5d1(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1351>()) as *mut __shared_ptr_pointer_1351,
                __shared_ptr_pointer_1351::new(
                    __p,
                    rt::zeroed!(shared_ptr_acf5___shared_ptr_default_delete_1910),
                    rt::zeroed!(allocator_26d6),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_db3b::release(&raw mut hold);
        this
    }
}

impl shared_ptr_aacc {
    #[inline]
    pub unsafe fn new_33ee(__p: *mut ParamGeneratorInterface_MemoryAccess) -> Self {
        let mut hold = unique_ptr_7e0e::new_b020(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_39f7>()) as *mut __shared_ptr_pointer_39f7,
                __shared_ptr_pointer_39f7::new(
                    __p,
                    rt::zeroed!(shared_ptr_aacc___shared_ptr_default_delete_8c1a),
                    rt::zeroed!(allocator_a705),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_7e0e::release(&raw mut hold);
        this
    }
}

impl shared_ptr_6082 {
    #[inline]
    pub unsafe fn new_e724(__p: *mut ParamGeneratorInterface_AddOrSub128) -> Self {
        let mut hold = unique_ptr_7fa3::new_6797(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5d3c>()) as *mut __shared_ptr_pointer_5d3c,
                __shared_ptr_pointer_5d3c::new(
                    __p,
                    rt::zeroed!(shared_ptr_6082___shared_ptr_default_delete_b187),
                    rt::zeroed!(allocator_fcec),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_7fa3::release(&raw mut hold);
        this
    }
}

impl shared_ptr_7204 {
    #[inline]
    pub unsafe fn new_a860(__p: *mut ParamGeneratorInterface_ArchShuffle) -> Self {
        let mut hold = unique_ptr_e2bd::new_9727(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_eb79>()) as *mut __shared_ptr_pointer_eb79,
                __shared_ptr_pointer_eb79::new(
                    __p,
                    rt::zeroed!(shared_ptr_7204___shared_ptr_default_delete_017e),
                    rt::zeroed!(allocator_6970),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_e2bd::release(&raw mut hold);
        this
    }
}

impl shared_ptr_5cdb {
    #[inline]
    pub unsafe fn new_b510(__p: *mut ParamGeneratorInterface_BoundedLoop) -> Self {
        let mut hold = unique_ptr_0642::new_0b3b(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_a014>()) as *mut __shared_ptr_pointer_a014,
                __shared_ptr_pointer_a014::new(
                    __p,
                    rt::zeroed!(shared_ptr_5cdb___shared_ptr_default_delete_589e),
                    rt::zeroed!(allocator_d261),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_0642::release(&raw mut hold);
        this
    }
}

impl shared_ptr_0fa3 {
    #[inline]
    pub unsafe fn new_06e4(__p: *mut ParamGeneratorInterface_BoundedPartialLoop) -> Self {
        let mut hold = unique_ptr_6f3c::new_af74(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_83f6>()) as *mut __shared_ptr_pointer_83f6,
                __shared_ptr_pointer_83f6::new(
                    __p,
                    rt::zeroed!(shared_ptr_0fa3___shared_ptr_default_delete_4d07),
                    rt::zeroed!(allocator_060e),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_6f3c::release(&raw mut hold);
        this
    }
}

impl shared_ptr_d655 {
    #[inline]
    pub unsafe fn new_2f5c(__p: *mut ParamGeneratorInterface_OverflowBinopOp) -> Self {
        let mut hold = __Cr_unique_ptr_eb17_4eb17::new_efe2(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b49a>()) as *mut __shared_ptr_pointer_b49a,
                __shared_ptr_pointer_b49a::new(
                    __p,
                    rt::zeroed!(shared_ptr_d655___shared_ptr_default_delete_0d4d),
                    rt::zeroed!(allocator_2404),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_eb17_4eb17::release(&raw mut hold);
        this
    }
}

impl shared_ptr_ccf1 {
    #[inline]
    pub unsafe fn new_f7f1(__p: *mut ParamGeneratorInterface_ShuffleWithZeroInput) -> Self {
        let mut hold = unique_ptr_3f21::new_5ed4(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_6bd7>()) as *mut __shared_ptr_pointer_6bd7,
                __shared_ptr_pointer_6bd7::new(
                    __p,
                    rt::zeroed!(shared_ptr_ccf1___shared_ptr_default_delete_d73a),
                    rt::zeroed!(allocator_5698),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_3f21::release(&raw mut hold);
        this
    }
}

impl shared_ptr_5efa {
    #[inline]
    pub unsafe fn new_8abb(__p: *mut ParamGeneratorInterface_SwizzleConstants) -> Self {
        let mut hold = __Cr_unique_ptr_57f4_88a6613dd46d57f4::new_7cfe(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_0c07>()) as *mut __shared_ptr_pointer_0c07,
                __shared_ptr_pointer_0c07::new(
                    __p,
                    rt::zeroed!(shared_ptr_5efa___shared_ptr_default_delete_4919),
                    rt::zeroed!(allocator_ec32),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_57f4_88a6613dd46d57f4::release(&raw mut hold);
        this
    }
}

impl shared_ptr_3c02 {
    #[inline]
    pub unsafe fn new_d803(__p: *mut ParamGeneratorInterface_TestCaseData) -> Self {
        let mut hold = unique_ptr_a75f::new_c3ff(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_311e>()) as *mut __shared_ptr_pointer_311e,
                __shared_ptr_pointer_311e::new(
                    __p,
                    rt::zeroed!(shared_ptr_3c02___shared_ptr_default_delete_e22c),
                    rt::zeroed!(allocator_62ae),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_a75f::release(&raw mut hold);
        this
    }
}

impl shared_ptr_19b9 {
    #[inline]
    pub unsafe fn new_5374(__p: *mut ParamGeneratorInterface_AddressType) -> Self {
        let mut hold = __Cr_unique_ptr_7ec2_f7ec2::new_45c6(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5973>()) as *mut __shared_ptr_pointer_5973,
                __shared_ptr_pointer_5973::new(
                    __p,
                    rt::zeroed!(shared_ptr_19b9___shared_ptr_default_delete_1b18),
                    rt::zeroed!(allocator_f768),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_7ec2_f7ec2::release(&raw mut hold);
        this
    }
}

impl shared_ptr_07b1 {
    #[inline]
    pub unsafe fn new_68ab(__p: *mut ParamGeneratorInterface_CompileType) -> Self {
        let mut hold = __Cr_unique_ptr_9f94_99f94::new_6a14(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_7e9c>()) as *mut __shared_ptr_pointer_7e9c,
                __shared_ptr_pointer_7e9c::new(
                    __p,
                    rt::zeroed!(shared_ptr_07b1___shared_ptr_default_delete_676d),
                    rt::zeroed!(allocator_852a),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_9f94_99f94::release(&raw mut hold);
        this
    }
}

impl shared_ptr_62b7 {
    #[inline]
    pub unsafe fn new_920e(__p: *mut ParamGeneratorInterface_TrapHandlerStyle) -> Self {
        let mut hold = unique_ptr_83f7::new_d4be(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_d9f0>()) as *mut __shared_ptr_pointer_d9f0,
                __shared_ptr_pointer_d9f0::new(
                    __p,
                    rt::zeroed!(shared_ptr_62b7___shared_ptr_default_delete_996e),
                    rt::zeroed!(allocator_4188),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_83f7::release(&raw mut hold);
        this
    }
}

impl shared_ptr_d886 {
    #[inline]
    pub unsafe fn new_fabb(__p: *mut ParamGeneratorInterface_ValueType) -> Self {
        let mut hold = unique_ptr_7438::new_6786(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_a96f>()) as *mut __shared_ptr_pointer_a96f,
                __shared_ptr_pointer_a96f::new(
                    __p,
                    rt::zeroed!(shared_ptr_d886___shared_ptr_default_delete_f40d),
                    rt::zeroed!(allocator_4b01),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_7438::release(&raw mut hold);
        this
    }
}

impl shared_ptr_const_RE {
    #[inline]
    pub unsafe fn new_const_RE_0(__p: *const RE) -> Self {
        let mut hold = unique_ptr_const_RE::new_default_delete_const_RE_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_const_RE_ptr_636d>())
                    as *mut __shared_ptr_pointer_const_RE_ptr_636d,
                __shared_ptr_pointer_const_RE_ptr_636d::new(
                    __p,
                    rt::zeroed!(shared_ptr_const_RE___shared_ptr_default_delete_const_RE_const_RE),
                    rt::zeroed!(allocator_RE),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_const_RE::release(&raw mut hold);
        this
    }
}

impl shared_ptr_i32 {
    #[inline]
    pub unsafe fn new_i32_0(__p: *mut i32) -> Self {
        let mut hold = unique_ptr_i32::new_default_delete_i32_0_i32_ptr(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_i32_ptr_5ba0>())
                    as *mut __shared_ptr_pointer_i32_ptr_5ba0,
                __shared_ptr_pointer_i32_ptr_5ba0::new(
                    __p,
                    rt::zeroed!(shared_ptr_i32___shared_ptr_default_delete_i32_i32),
                    rt::zeroed!(allocator_i32),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_i32::release(&raw mut hold);
        this
    }
}

impl shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_ea49a(
        __p: *mut internal_TypedExpectation_fn_0a38c,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_efdd1::new_3d15(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f2a8>()) as *mut __shared_ptr_pointer_f2a8,
                __shared_ptr_pointer_f2a8::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_f206),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_27e00),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_efdd1::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_6bbcf(
        __p: *mut internal_TypedExpectation_fn_4ad7a,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_65219::new_e3bc(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5eb3>()) as *mut __shared_ptr_pointer_5eb3,
                __shared_ptr_pointer_5eb3::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_cbf0),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_7a145),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_65219::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_0f369(
        __p: *mut internal_TypedExpectation_fn_40b6e,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_736fd::new_8b3f(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ddd8>()) as *mut __shared_ptr_pointer_ddd8,
                __shared_ptr_pointer_ddd8::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_fd51),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_f31cb),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_736fd::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d4a18(
        __p: *mut internal_TypedExpectation_fn_bd0b6,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_6f48b::new_5e3b(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_848e>()) as *mut __shared_ptr_pointer_848e,
                __shared_ptr_pointer_848e::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_f22f),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_53ff9),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_6f48b::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_2a618(
        __p: *mut internal_TypedExpectation_fn_e88a1,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_f0b9c::new_c9e5(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_b9f4>()) as *mut __shared_ptr_pointer_b9f4,
                __shared_ptr_pointer_b9f4::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_9402),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_75531),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_f0b9c::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_b57d7(
        __p: *mut internal_TypedExpectation_fn_51e9f,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_8d3e7::new_685d(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_621a>()) as *mut __shared_ptr_pointer_621a,
                __shared_ptr_pointer_621a::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_526c),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_ae198),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_8d3e7::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_3f902(
        __p: *mut internal_TypedExpectation_fn_e2b09,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_977bf::new_c3bb(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_11b2>()) as *mut __shared_ptr_pointer_11b2,
                __shared_ptr_pointer_11b2::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_bb94),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_bf1f5),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_977bf::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_9d9b2(
        __p: *mut internal_TypedExpectation_fn_f1f5f,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_b38c9::new_3b84(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1927>()) as *mut __shared_ptr_pointer_1927,
                __shared_ptr_pointer_1927::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_9374),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_7c350),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_b38c9::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_20e5b(
        __p: *mut internal_TypedExpectation_fn_a107c,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_c0918::new_16ff(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_209e>()) as *mut __shared_ptr_pointer_209e,
                __shared_ptr_pointer_209e::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_5e0d),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_b1338),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_c0918::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_1388c(
        __p: *mut internal_TypedExpectation_fn_93854,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_c9c8d::new_0013(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_5204>()) as *mut __shared_ptr_pointer_5204,
                __shared_ptr_pointer_5204::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_339b),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_6ae94),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_c9c8d::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_7df42(
        __p: *mut internal_TypedExpectation_fn_288ca,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_81e51::new_55e9(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_71f7>()) as *mut __shared_ptr_pointer_71f7,
                __shared_ptr_pointer_71f7::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_48ca),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_e64dd),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_81e51::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_1da2f(
        __p: *mut internal_TypedExpectation_fn_94e9d,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_585c6::new_7830(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e97a>()) as *mut __shared_ptr_pointer_e97a,
                __shared_ptr_pointer_e97a::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_dd5e),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_48603),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_585c6::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_82c17(
        __p: *mut internal_TypedExpectation_fn_466db,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_88059::new_44f5(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_ef66>()) as *mut __shared_ptr_pointer_ef66,
                __shared_ptr_pointer_ef66::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_7f7e),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_397b6),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_88059::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d5b7f(
        __p: *mut internal_TypedExpectation_fn_d81f1,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_87738::new_2cf5(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e423>()) as *mut __shared_ptr_pointer_e423,
                __shared_ptr_pointer_e423::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_580b),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_bc516),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_87738::release(&raw mut hold);
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TypedExpectation_fn_0_TypedExpectation_fn_ptr_300_d54b2(
        __p: *mut internal_TypedExpectation_fn_2d598,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TypedExpectation_fn_b61f6::new_1329(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut ExpectationBase,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_52b6>()) as *mut __shared_ptr_pointer_52b6,
                __shared_ptr_pointer_52b6::new(
                    __p,
                    rt::zeroed!(shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_2a12),
                    rt::zeroed!(__Cr_allocator_TypedExpectation_fn_b0846),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TypedExpectation_fn_b61f6::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_32115 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_4372e::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_49c9>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_49c9,
                __shared_ptr_pointer_TestInfo_ptr_49c9::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873),
                    rt::zeroed!(__Cr_allocator_TestInfo_2a370),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_4372e::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_48e9b {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_d072_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_cd4a8::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_92c2>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_92c2,
                __shared_ptr_pointer_TestInfo_ptr_92c2::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b),
                    rt::zeroed!(__Cr_allocator_TestInfo_02f6d),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_cd4a8::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_a4087 {
    #[inline]
    pub unsafe fn new_TestInfo_0(
        __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_ae222::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_90b2>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_90b2,
                __shared_ptr_pointer_TestInfo_ptr_90b2::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145),
                    rt::zeroed!(__Cr_allocator_TestInfo_8421e),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_ae222::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_ace03 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_f13d2::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_82e9>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_82e9,
                __shared_ptr_pointer_TestInfo_ptr_82e9::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da),
                    rt::zeroed!(__Cr_allocator_TestInfo_5a27d),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_f13d2::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_e1c50 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a1bea::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_a2ec>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_a2ec,
                __shared_ptr_pointer_TestInfo_ptr_a2ec::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2),
                    rt::zeroed!(__Cr_allocator_TestInfo_f7635),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_a1bea::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_e090a {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_fbf14::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_ac00>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_ac00,
                __shared_ptr_pointer_TestInfo_ptr_ac00::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025),
                    rt::zeroed!(__Cr_allocator_TestInfo_e8c84),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_fbf14::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_70141 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_1f819::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_ba8d>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_ba8d,
                __shared_ptr_pointer_TestInfo_ptr_ba8d::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545),
                    rt::zeroed!(__Cr_allocator_TestInfo_c1c24),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_1f819::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_d1edd {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_8419b::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_cae9>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_cae9,
                __shared_ptr_pointer_TestInfo_ptr_cae9::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3),
                    rt::zeroed!(__Cr_allocator_TestInfo_03725),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_8419b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_dd7a5 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_65181::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_eab1>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_eab1,
                __shared_ptr_pointer_TestInfo_ptr_eab1::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d),
                    rt::zeroed!(__Cr_allocator_TestInfo_2e4cc),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_65181::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_292c7 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_9591_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_8fb1f::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_637c>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_637c,
                __shared_ptr_pointer_TestInfo_ptr_637c::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4),
                    rt::zeroed!(__Cr_allocator_TestInfo_68337),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_8fb1f::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_b1149 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_b95c4::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_9bae>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_9bae,
                __shared_ptr_pointer_TestInfo_ptr_9bae::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008),
                    rt::zeroed!(__Cr_allocator_TestInfo_ca397),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_b95c4::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_58c94 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_cc61_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_d7fbe::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_f89a>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_f89a,
                __shared_ptr_pointer_TestInfo_ptr_f89a::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38),
                    rt::zeroed!(__Cr_allocator_TestInfo_ef386),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_d7fbe::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_47978 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_1ec9_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_1a39f::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_21db>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_21db,
                __shared_ptr_pointer_TestInfo_ptr_21db::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1),
                    rt::zeroed!(__Cr_allocator_TestInfo_03bda),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_1a39f::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_a4fb9 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_f291_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_41a3f::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_dccc>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_dccc,
                __shared_ptr_pointer_TestInfo_ptr_dccc::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135),
                    rt::zeroed!(__Cr_allocator_TestInfo_a1017),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_41a3f::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_8fbc1 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_d5b8_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_3ec8e::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_f0fb>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_f0fb,
                __shared_ptr_pointer_TestInfo_ptr_f0fb::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99),
                    rt::zeroed!(__Cr_allocator_TestInfo_4c84b),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_3ec8e::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_acf37 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_e542_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_08f2b::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_a0ef>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_a0ef,
                __shared_ptr_pointer_TestInfo_ptr_a0ef::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173),
                    rt::zeroed!(__Cr_allocator_TestInfo_7b14f),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_08f2b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_e733f {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_6b70_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_929c2::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_6daa>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_6daa,
                __shared_ptr_pointer_TestInfo_ptr_6daa::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362),
                    rt::zeroed!(__Cr_allocator_TestInfo_6ec58),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_929c2::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_906d9 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_a031_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_eb06b::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_bd47>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_bd47,
                __shared_ptr_pointer_TestInfo_ptr_bd47::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a),
                    rt::zeroed!(__Cr_allocator_TestInfo_f2e39),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_eb06b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_36875 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_35d5_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_9208d::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_8405>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_8405,
                __shared_ptr_pointer_TestInfo_ptr_8405::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5),
                    rt::zeroed!(__Cr_allocator_TestInfo_a8881),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_9208d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_ac99e {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_86e2_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_ff92d::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_4a59>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_4a59,
                __shared_ptr_pointer_TestInfo_ptr_4a59::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96),
                    rt::zeroed!(__Cr_allocator_TestInfo_08381),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_ff92d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_d00de {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_ab71_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_577e4::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_4cf0>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_4cf0,
                __shared_ptr_pointer_TestInfo_ptr_4cf0::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f),
                    rt::zeroed!(__Cr_allocator_TestInfo_e2b66),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_577e4::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_03b8b {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_6818_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_57502::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_1177>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_1177,
                __shared_ptr_pointer_TestInfo_ptr_1177::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c),
                    rt::zeroed!(__Cr_allocator_TestInfo_29417),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_57502::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_f29e3 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_ee71_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a9c8d::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_b0f5>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_b0f5,
                __shared_ptr_pointer_TestInfo_ptr_b0f5::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b),
                    rt::zeroed!(__Cr_allocator_TestInfo_852db),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_a9c8d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_01db1 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a2019::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_db9a>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_db9a,
                __shared_ptr_pointer_TestInfo_ptr_db9a::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc),
                    rt::zeroed!(__Cr_allocator_TestInfo_1baa7),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_a2019::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_26190 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_6a64e::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_650d>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_650d,
                __shared_ptr_pointer_TestInfo_ptr_650d::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b),
                    rt::zeroed!(__Cr_allocator_TestInfo_16fe0),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_6a64e::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_99cfa {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_9090_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_b9bee::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_d24f>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_d24f,
                __shared_ptr_pointer_TestInfo_ptr_d24f::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c),
                    rt::zeroed!(__Cr_allocator_TestInfo_aa4be),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_b9bee::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_9a36f {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_e22d_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_baebe::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_e1ca>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_e1ca,
                __shared_ptr_pointer_TestInfo_ptr_e1ca::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7),
                    rt::zeroed!(__Cr_allocator_TestInfo_48c29),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_baebe::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_89a4d {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_8d2e_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_d7817::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_2235>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_2235,
                __shared_ptr_pointer_TestInfo_ptr_2235::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe),
                    rt::zeroed!(__Cr_allocator_TestInfo_57a7f),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_d7817::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_22a01 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_03b1_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_24e0d::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_6bc2>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_6bc2,
                __shared_ptr_pointer_TestInfo_ptr_6bc2::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128),
                    rt::zeroed!(__Cr_allocator_TestInfo_2bc8e),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_24e0d::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_b693c {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_a543b::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_fcda>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_fcda,
                __shared_ptr_pointer_TestInfo_ptr_fcda::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880),
                    rt::zeroed!(__Cr_allocator_TestInfo_2769f),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_a543b::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_42626 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_b4c7_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_da1af::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_7f04>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_7f04,
                __shared_ptr_pointer_TestInfo_ptr_7f04::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78),
                    rt::zeroed!(__Cr_allocator_TestInfo_d9e41),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_da1af::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_4a05c {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_fe9e9::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_3cc0>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_3cc0,
                __shared_ptr_pointer_TestInfo_ptr_3cc0::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22),
                    rt::zeroed!(__Cr_allocator_TestInfo_3aea8),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_fe9e9::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_TestInfo_012c5 {
    #[inline]
    pub unsafe fn new_TestInfo_0(__p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo) -> Self {
        let mut hold = __Cr_unique_ptr_TestInfo_d63e3::new_default_delete_TestInfo_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_TestInfo_ptr_c025>())
                    as *mut __shared_ptr_pointer_TestInfo_ptr_c025,
                __shared_ptr_pointer_TestInfo_ptr_c025::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6),
                    rt::zeroed!(__Cr_allocator_TestInfo_69acc),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_TestInfo_d63e3::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_State_6ec39 {
    #[inline]
    pub unsafe fn new_State_0(__p: *mut ReturnAction_i32_Impl_usize_State) -> Self {
        let mut hold = __Cr_unique_ptr_State_bca6a::new_default_delete_State_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_State_ptr_8c82>())
                    as *mut __shared_ptr_pointer_State_ptr_8c82,
                __shared_ptr_pointer_State_ptr_8c82::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_State___shared_ptr_default_delete_State_State_d59d9),
                    rt::zeroed!(__Cr_allocator_State_550f7),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_State_bca6a::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_State_48dc6 {
    #[inline]
    pub unsafe fn new_State_0(
        __p: *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
    ) -> Self {
        let mut hold = __Cr_unique_ptr_State_4e6ef::new_default_delete_State_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_State_ptr_c821>())
                    as *mut __shared_ptr_pointer_State_ptr_c821,
                __shared_ptr_pointer_State_ptr_c821::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_State___shared_ptr_default_delete_State_State_1f540),
                    rt::zeroed!(__Cr_allocator_State_fe3a6),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_State_4e6ef::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_State_f7f5a {
    #[inline]
    pub unsafe fn new_State_0(__p: *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State) -> Self {
        let mut hold = __Cr_unique_ptr_State_f982e::new_default_delete_State_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_State_ptr_272e>())
                    as *mut __shared_ptr_pointer_State_ptr_272e,
                __shared_ptr_pointer_State_ptr_272e::new(
                    __p,
                    rt::zeroed!(__Cr_shared_ptr_State___shared_ptr_default_delete_State_State_c1236),
                    rt::zeroed!(__Cr_allocator_State_b87d9),
                ),
            ) as *mut __shared_weak_count,
        };
        __Cr_unique_ptr_State_f982e::release(&raw mut hold);
        this
    }
}

impl shared_ptr_Maybe_u32 {
    #[inline]
    pub unsafe fn new_Maybe_u32_0(__p: *mut Maybe_u32) -> Self {
        let mut hold = unique_ptr_Maybe_u32::new_default_delete_Maybe_u32_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Maybe_u32_ptr_bf42>())
                    as *mut __shared_ptr_pointer_Maybe_u32_ptr_bf42,
                __shared_ptr_pointer_Maybe_u32_ptr_bf42::new(
                    __p,
                    rt::zeroed!(shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32),
                    rt::zeroed!(allocator_Maybe_u32),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_Maybe_u32::release(&raw mut hold);
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn new_MockTaskRunner_0(__p: *mut MockTaskRunner) -> Self {
        let mut hold = unique_ptr_MockTaskRunner::new_default_delete_MockTaskRunner_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p as *mut TaskRunner,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_1d1f>()) as *mut __shared_ptr_pointer_1d1f,
                __shared_ptr_pointer_1d1f::new(
                    __p,
                    rt::zeroed!(shared_ptr_TaskRunner___shared_ptr_default_delete_TaskRunner_MockTaskRunner),
                    rt::zeroed!(__Cr_allocator_MockTaskRunner_f667d),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_MockTaskRunner::release(&raw mut hold);
        this
    }
}

impl shared_ptr_Reduction {
    #[inline]
    pub unsafe fn new_Reduction_0(__p: *mut Reduction) -> Self {
        let mut hold = unique_ptr_Reduction::new_default_delete_Reduction_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Reduction_ptr_d69c>())
                    as *mut __shared_ptr_pointer_Reduction_ptr_d69c,
                __shared_ptr_pointer_Reduction_ptr_d69c::new(
                    __p,
                    rt::zeroed!(shared_ptr_Reduction___shared_ptr_default_delete_Reduction_Reduction),
                    rt::zeroed!(allocator_Reduction),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_Reduction::release(&raw mut hold);
        this
    }
}

impl shared_ptr_WasmModule {
    #[inline]
    pub unsafe fn new_WasmModule_0(__p: *mut WasmModule) -> Self {
        let mut hold = unique_ptr_WasmModule::new_default_delete_WasmModule_0_WasmModule_ptr(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_WasmModule_ptr_0e93>())
                    as *mut __shared_ptr_pointer_WasmModule_ptr_0e93,
                __shared_ptr_pointer_WasmModule_ptr_0e93::new(
                    __p,
                    rt::zeroed!(shared_ptr_WasmModule___shared_ptr_default_delete_WasmModule_WasmModule),
                    rt::zeroed!(allocator_WasmModule),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_WasmModule::release(&raw mut hold);
        this
    }
}

impl __Cr_shared_ptr_Lambda_2806f {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_695a7(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_e9951 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_5f5f0(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_7c17b {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_e21e1(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_79b59 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_9369a(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_d99cd {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_1f35d(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_8a747 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_8f2f0(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_1161e {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_65386(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_42247 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_cdd75(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_87819 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_9c1c4(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_d9300 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_3acf0(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_9868a {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_56eb1(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_d39f2 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_6b38c(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_fffdc {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_3b04b(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_4245a {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_693fa(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_e5d8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_e5d8_ref_ef71f(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_de95 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_0604 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_b022 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_db56 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_3b1c {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_e3c4 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_c78c {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_344c {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_de19 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_f2db {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_4d50 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_1b88 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_af90 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_93ed {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_c147 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_acf5 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_aacc {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_6082 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_7204 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_5cdb {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_0fa3 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_d655 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_ccf1 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_5efa {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_3c02 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_d886 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_const_RE {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_i32 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr___shared_imp {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr___shared_imp_ref_512d1(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_bool_bool_ref_29bc7(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_i32_TestCaseData_ref_c2646(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_c3b4_ref_a9731(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_d5c5_ref_13796(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_be74_ref_5c57d(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_ParameterType_i32_ref_4383e(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_ValueType_bool_SharedFlag_ref_4d83e(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_ValueType_SharedFlag_ref_b3939(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b79a1 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_b187e(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_f22f2 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_7b485(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_89df8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_9c803(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_027c {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_027c_ref_325ad(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_fc157 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_e1bcd(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_a7ddf {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_b5581(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_02670 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_f9c46(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_a558 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_a558_ref_407ea(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b649f {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_c6867(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_5608c {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_9f01f(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_State_6ec39 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_OnceImpl_usize {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceImpl_usize_ref_3c809(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_State_48dc6 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_State_f7f5a {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Maybe_u32 {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_DeleteCounter_ref_b9a83(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_WithSharedManagedTag {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WithSharedManagedTag_ref_81e6c(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Reduction {
    #[inline]
    pub unsafe fn new(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_TestResolver_08547 {
    #[inline]
    pub unsafe fn new_shared_ptr_TestResolver_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn new_TestPlatform_0(__r: shared_ptr_TestPlatform) -> Self {
        let this = Self { __ptr_: &raw mut (*__r.__ptr_).base.base, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_8d800(
        __r: __Cr_shared_ptr_MockTaskRunner_2bf43,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut TaskRunner, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_f7782(
        __r: __Cr_shared_ptr_MockTaskRunner_afe52,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut TaskRunner, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_3656b(
        __r: __Cr_shared_ptr_MockTaskRunner_25db2,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut TaskRunner, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_c02d4(
        __r: __Cr_shared_ptr_MockTaskRunner_6fa75,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut TaskRunner, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn __Cr_new_TestResolver_0_shared_ptr_TestResolver_ref_407_16cd8(
        __r: __Cr_shared_ptr_TestResolver_08547,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut CompilationResultResolver, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn new_EmptyResolver_0(__r: shared_ptr_EmptyResolver) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut CompilationResultResolver, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_TestResolver_0_shared_ptr_TestResolver_ref_407_1f644(
        __r: __Cr_shared_ptr_TestResolver_e97b3,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut CompilationResultResolver, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Recorder_1edf9 {
    #[inline]
    pub unsafe fn __Cr_new_MetricsRecorder_0_shared_ptr_MetricsRecorder_ref_407_62675(
        __r: shared_ptr_MetricsRecorder,
    ) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut Recorder, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl __Cr_shared_ptr_Lambda_2806f {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_7e270(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_e9951 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_4e3ee(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_7c17b {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_bbffb(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ =
            std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_79b59 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_5188d(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ =
            std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_d99cd {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_ea3cb(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        >();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_8a747 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_51999(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ =
            std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_1161e {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_33695(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ =
            std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_42247 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_fecf8(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ =
            std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_87819 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_dbe0d(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ =
            std::ptr::null_mut::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_d9300 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_40042(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        >();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_9868a {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_6fd93(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        >();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_d39f2 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_99b4a(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        >();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_fffdc {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_e1487(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        >();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Lambda_4245a {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Lambda_ref_06587(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        >();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_e5d8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_e5d8_ref_3a477(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<flat_hash_map_string_f9bb>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr___shared_imp {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr___shared_imp_ref_3b04e(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<recursive_directory_iterator___shared_imp>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_bool_bool_ref_51931(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_bool_bool>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_i32_TestCaseData_ref_7c9a6(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_i32_TestCaseData>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_c3b4_ref_769a7(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_d5eb>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_d5c5_ref_79ee3(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_ce01>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_be74_ref_72df3(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_016c>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_ParameterType_i32_ref_d9e1e(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_ParameterType_i32>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_ValueType_bool_SharedFlag_ref_6ce6d(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_ValueType_bool_SharedFlag>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_tuple_ValueType_SharedFlag_ref_84f85(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<tuple_ValueType_SharedFlag>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b79a1 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_00607(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_b5201>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_f22f2 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_3144c(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_5842d>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_89df8 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_71101(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_9f2f6>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_027c {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_027c_ref_943c8(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_fc157 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_dce88(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_0502b>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_a7ddf {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_a0c15(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_4c147>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_02670 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_c64e2(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_4ad44>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_a558 {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_a558_ref_fe96c(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b649f {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_88fe0(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_a9deb>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_OnceAction_fn_5608c {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceAction_fn_ref_f86a8(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<testing_OnceAction_fn_b2a95>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_OnceImpl_usize {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_OnceImpl_usize_ref_e014b(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ReturnAction_i32_OnceImpl_usize>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DeleteNative {
    #[inline]
    pub unsafe fn new_shared_ptr_DeleteNative_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DeleteNative>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_DeleteCounter_ref_6fd58(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DeleteCounter>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_WithSharedManagedTag {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_WithSharedManagedTag_ref_b8bf5(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<WithSharedManagedTag>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_StreamingDecoder_ref_5f0a8(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<StreamingDecoder>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn new_MockForegroundTaskRunner_0(__r: *mut shared_ptr_MockForegroundTaskRunner) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut TaskRunner, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<MockPlatform_MockForegroundTaskRunner>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn new_CompileResolver_0(__r: *mut shared_ptr_CompileResolver) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut CompilationResultResolver, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<CompileResolver>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn new_TestResolver_0_418(__r: *mut __Cr_shared_ptr_TestResolver_242a3) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut CompilationResultResolver, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<TestResolver>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_e5d8 {
    #[inline]
    pub unsafe fn new_83d8(__r: *mut __Cr_unique_ptr_3b85_73b85) -> Self {
        let mut this = Self { __ptr_: (*__r).get(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_e410>()) as *mut __shared_ptr_pointer_e410,
                __shared_ptr_pointer_e410::new(
                    (*__r).get(),
                    *__Cr_unique_ptr_3b85_73b85::get_deleter(__r),
                    rt::zeroed!(allocator_6599),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_e410>()
        } as *mut __shared_weak_count;
        __Cr_unique_ptr_3b85_73b85::release(__r);
        this
    }
}

impl shared_ptr_CompilationResultResolver {
    #[inline]
    pub unsafe fn new_e258(__r: *mut unique_ptr_MockCompilationResolver) -> Self {
        let mut this = Self {
            __ptr_: (*__r).get() as *mut CompilationResultResolver,
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        };
        this.__cntrl_ = if !this.__ptr_.is_null() {
            rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_83c7>()) as *mut __shared_ptr_pointer_83c7,
                __shared_ptr_pointer_83c7::new(
                    (*__r).get(),
                    *unique_ptr_MockCompilationResolver::get_deleter(__r),
                    rt::zeroed!(allocator_MockCompilationResolver),
                ),
            )
        } else {
            std::ptr::null_mut::<__shared_ptr_pointer_83c7>()
        } as *mut __shared_weak_count;
        unique_ptr_MockCompilationResolver::release(__r);
        this
    }
}

impl __Cr_shared_ptr_Lambda_2806f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_e9951 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_7c17b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_79b59 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_d99cd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_8a747 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_1161e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_42247 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_87819 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_d9300 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_9868a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_d39f2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_fffdc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_Lambda_4245a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_e5d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_de95 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_0604 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_b022 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_34b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_ef2c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_9389 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_297a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_db56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_49e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_0dfe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_fa03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_3b1c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_7843 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_e3c4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_c78c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_f8e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_bd7d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_344c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_de19 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_f2db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_4d50 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_1b88 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_af90 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_93ed {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_c147 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_acf5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_aacc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_6082 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_7204 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_5cdb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_0fa3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_d655 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_ccf1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_5efa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_3c02 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_19b9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_07b1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_62b7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_d886 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_RE {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr___shared_imp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b79a1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_f22f2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_89df8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_027c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_fc157 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_a7ddf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_02670 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_a558 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b649f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_OnceAction_fn_5608c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_32115 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_48e9b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_a4087 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_ace03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_e1c50 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_e090a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_70141 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_d1edd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_dd7a5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_292c7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_b1149 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_58c94 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_47978 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_a4fb9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_8fbc1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_acf37 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_e733f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_906d9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_36875 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_ac99e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_d00de {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_03b8b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_f29e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_01db1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_26190 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_99cfa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_9a36f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_89a4d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_22a01 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_b693c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_42626 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_4a05c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestInfo_012c5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_State_6ec39 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_OnceImpl_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_State_48dc6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_State_f7f5a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Maybe_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DeleteNative {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_2bf43 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_WithSharedManagedTag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Reduction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_afe52 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_CompileResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_25db2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_MockTaskRunner_6fa75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestResolver_08547 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestResolver_242a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_EmptyResolver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl __Cr_shared_ptr_TestResolver_e97b3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_tuple_bool_bool_ref_51931(__r)).0, this);
        this
    }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_tuple_i32_TestCaseData_ref_7c9a6(__r)).0, this);
        this
    }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_c3b4_ref_769a7(__r)).0, this);
        this
    }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_d5c5_ref_79ee3(__r)).0, this);
        this
    }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_be74_ref_72df3(__r)).0, this);
        this
    }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_tuple_ParameterType_i32_ref_d9e1e(__r)).0, this);
        this
    }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_tuple_ValueType_bool_SharedFlag_ref_6ce6d(__r)).0, this);
        this
    }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_tuple_ValueType_SharedFlag_ref_84f85(__r)).0, this);
        this
    }
}

impl shared_ptr_Coverage {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_Coverage_ref_27b0d(__r)).0, this);
        this
    }
}

impl shared_ptr_StreamingDecoder {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_StreamingDecoder_ref_5f0a8(__r)).0, this);
        this
    }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_tuple_bool_bool_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_tuple_i32_TestCaseData_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_9081(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_3b03(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_a111(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_tuple_ParameterType_i32_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_bfeb(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_tuple_ValueType_SharedFlag_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_Coverage {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_Coverage_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_DeleteCounter_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_NativeModule {
    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_TestPlatform {
    #[inline]
    pub unsafe fn get(self) -> *mut TestPlatform { self.__ptr_ }
}

impl shared_ptr___shared_imp {
    #[inline]
    pub unsafe fn get(self) -> *mut recursive_directory_iterator___shared_imp { self.__ptr_ }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_bool_bool { self.__ptr_ }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_i32_TestCaseData { self.__ptr_ }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_d5eb { self.__ptr_ }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_ce01 { self.__ptr_ }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_016c { self.__ptr_ }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_ParameterType_i32 { self.__ptr_ }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_ValueType_bool_SharedFlag { self.__ptr_ }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn get(self) -> *mut tuple_ValueType_SharedFlag { self.__ptr_ }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn get(self) -> *mut DeleteCounter { self.__ptr_ }
}

impl shared_ptr_WithSharedManagedTag {
    #[inline]
    pub unsafe fn get(self) -> *mut WithSharedManagedTag { self.__ptr_ }
}

impl __Cr_shared_ptr_Lambda_2806f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda { self.__ptr_ }
}

impl __Cr_shared_ptr_Lambda_e9951 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda{
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_7c17b {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_79b59 {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_d99cd {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_8a747 {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_1161e {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_42247 {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_87819 {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_d9300 {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_9868a {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_d39f2 {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_fffdc {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439 {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_Lambda_4245a {
    #[inline]
    pub unsafe fn op_deref(
        self,
    ) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445 {
        self.__ptr_
    }
}

impl shared_ptr_const_RE {
    #[inline]
    pub unsafe fn op_deref(self) -> *const RE { self.__ptr_ }
}

impl shared_ptr_const_WasmModule {
    #[inline]
    pub unsafe fn op_deref(self) -> *const WasmModule { self.__ptr_ }
}

impl shared_ptr_TestPlatform {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut TestPlatform { self.__ptr_ }
}

impl shared_ptr_i32 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i32 { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_b79a1 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_b5201 { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_f22f2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_5842d { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_89df8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_9f2f6 { self.__ptr_ }
}

impl shared_ptr_027c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_fc157 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_0502b { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_a7ddf {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_4c147 { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_02670 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_4ad44 { self.__ptr_ }
}

impl shared_ptr_a558 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_b649f {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_a9deb { self.__ptr_ }
}

impl __Cr_shared_ptr_OnceAction_fn_5608c {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut testing_OnceAction_fn_b2a95 { self.__ptr_ }
}

impl shared_ptr_OnceImpl_usize {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ReturnAction_i32_OnceImpl_usize { self.__ptr_ }
}

impl shared_ptr_Maybe_u32 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Maybe_u32 { self.__ptr_ }
}

impl shared_ptr_Reduction {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Reduction { self.__ptr_ }
}

impl shared_ptr_de95 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_bool { self.__ptr_ }
}

impl shared_ptr_0604 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_i32 { self.__ptr_ }
}

impl shared_ptr_b022 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_path { self.__ptr_ }
}

impl shared_ptr_34b6 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_tuple_bool_bool { self.__ptr_ }
}

impl shared_ptr_ef2c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_tuple_i32_TestCaseData { self.__ptr_ }
}

impl shared_ptr_9389 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_8772 { self.__ptr_ }
}

impl shared_ptr_297a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_99f5 { self.__ptr_ }
}

impl shared_ptr_db56 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_9c79 { self.__ptr_ }
}

impl shared_ptr_49e9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_tuple_ParameterType_i32 { self.__ptr_ }
}

impl shared_ptr_0dfe {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_tuple_ValueType_bool_SharedFlag { self.__ptr_ }
}

impl shared_ptr_fa03 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_tuple_ValueType_SharedFlag { self.__ptr_ }
}

impl shared_ptr_3b1c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_SharedFlag { self.__ptr_ }
}

impl shared_ptr_7843 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_FlagAndName { self.__ptr_ }
}

impl shared_ptr_e3c4 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_MachineRepresentation { self.__ptr_ }
}

impl shared_ptr_c78c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_MachineType { self.__ptr_ }
}

impl shared_ptr_f8e3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_MicrotaskQueueTestConfig { self.__ptr_ }
}

impl shared_ptr_bd7d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_FunctionId { self.__ptr_ }
}

impl shared_ptr_344c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_ParameterType { self.__ptr_ }
}

impl shared_ptr_de19 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_ElementAccess { self.__ptr_ }
}

impl shared_ptr_f2db {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_WriteBarrierKind { self.__ptr_ }
}

impl shared_ptr_4d50 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const internal_ParamGeneratorInterface_SharedOperator_26c33 { self.__ptr_ }
}

impl shared_ptr_1b88 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const internal_ParamGeneratorInterface_SharedOperator_799fb { self.__ptr_ }
}

impl shared_ptr_af90 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_PureOperator { self.__ptr_ }
}

impl shared_ptr_93ed {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_BinaryOperation { self.__ptr_ }
}

impl shared_ptr_c147 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_LoadWithToInt64Extension { self.__ptr_ }
}

impl shared_ptr_acf5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_MachInst2 { self.__ptr_ }
}

impl shared_ptr_aacc {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_MemoryAccess { self.__ptr_ }
}

impl shared_ptr_6082 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_AddOrSub128 { self.__ptr_ }
}

impl shared_ptr_7204 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_ArchShuffle { self.__ptr_ }
}

impl shared_ptr_5cdb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_BoundedLoop { self.__ptr_ }
}

impl shared_ptr_0fa3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_BoundedPartialLoop { self.__ptr_ }
}

impl shared_ptr_d655 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_OverflowBinopOp { self.__ptr_ }
}

impl shared_ptr_ccf1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_ShuffleWithZeroInput { self.__ptr_ }
}

impl shared_ptr_5efa {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_SwizzleConstants { self.__ptr_ }
}

impl shared_ptr_3c02 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_TestCaseData { self.__ptr_ }
}

impl shared_ptr_19b9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_AddressType { self.__ptr_ }
}

impl shared_ptr_07b1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_CompileType { self.__ptr_ }
}

impl shared_ptr_62b7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_TrapHandlerStyle { self.__ptr_ }
}

impl shared_ptr_d886 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const ParamGeneratorInterface_ValueType { self.__ptr_ }
}

impl shared_ptr_const_RE {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const RE { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_32115 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_48e9b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_d072_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_a4087 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_TestInfo_ace03 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_e1c50 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_e090a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_70141 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_d1edd {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_dd7a5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_292c7 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_9591_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_b1149 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_58c94 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_cc61_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_47978 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_1ec9_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_a4fb9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_f291_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_8fbc1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_d5b8_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_acf37 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_e542_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_e733f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_6b70_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_906d9 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_a031_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_36875 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_35d5_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_ac99e {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_86e2_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_d00de {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_ab71_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_03b8b {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_6818_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_f29e3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_ee71_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_01db1 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_26190 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_99cfa {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_9090_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_9a36f {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_e22d_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_89a4d {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_8d2e_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_22a01 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_03b1_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_b693c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_TestInfo_42626 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_b4c7_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_4a05c {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_TestInfo_012c5 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo { self.__ptr_ }
}

impl __Cr_shared_ptr_State_6ec39 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ReturnAction_i32_Impl_usize_State { self.__ptr_ }
}

impl __Cr_shared_ptr_State_48dc6 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_State_f7f5a {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State { self.__ptr_ }
}

impl __Cr_shared_ptr_MockTaskRunner_2bf43 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_MockTaskRunner_afe52 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_MockTaskRunner_6fa75 {
    #[inline]
    pub unsafe fn op_arrow(
        self,
    ) -> *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner {
        self.__ptr_
    }
}

impl __Cr_shared_ptr_MockTaskRunner_25db2 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MockPlatform_MockTaskRunner { self.__ptr_ }
}

impl __Cr_shared_ptr_TestResolver_08547 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver {
        self.__ptr_
    }
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut MetricsRecorder { self.__ptr_ }
}

impl __Cr_shared_ptr_TestResolver_e97b3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut WasmCompileHelper_TestResolver { self.__ptr_ }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn use_count(self) -> isize {
        if !self.__cntrl_.is_null() { __shared_weak_count::use_count(self.__cntrl_) } else { 0 }
    }
}

impl __Cr_shared_ptr_Lambda_2806f {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_49e3(
        __p: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_e9951 {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_6cfd(
        __p: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_7c17b {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_8f0c(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_79b59 {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_1b15(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_d99cd {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_b20c(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_8a747 {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_864f(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_1161e {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_4f55(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_42247 {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_91f4(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_87819 {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_48c9(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_d9300 {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_d9d6(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_9868a {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_f835(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_d39f2 {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_96c9(
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_fffdc {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_527e(
        __p: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_Lambda_4245a {
    #[inline]
    pub unsafe fn __create_with_control_block_Lambda_ca1f(
        __p: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        __cntrl: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_tuple_bool_bool {
    #[inline]
    pub unsafe fn __create_with_control_block_tuple_bool_bool_fe5a(
        __p: *mut tuple_bool_bool,
        __cntrl: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn __create_with_control_block_2e50(
        __p: *mut tuple_i32_TestCaseData,
        __cntrl: *mut __shared_ptr_emplace_1b76,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_c3b4 {
    #[inline]
    pub unsafe fn __create_with_control_block_3777(
        __p: *mut tuple_d5eb,
        __cntrl: *mut __shared_ptr_emplace_b5db,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_d5c5 {
    #[inline]
    pub unsafe fn __create_with_control_block_163b(
        __p: *mut tuple_ce01,
        __cntrl: *mut __shared_ptr_emplace_4d27,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_be74 {
    #[inline]
    pub unsafe fn __create_with_control_block_ab6b(
        __p: *mut tuple_016c,
        __cntrl: *mut __shared_ptr_emplace_8bbb,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_tuple_ParameterType_i32 {
    #[inline]
    pub unsafe fn __create_with_control_block_b41b(
        __p: *mut tuple_ParameterType_i32,
        __cntrl: *mut __shared_ptr_emplace_f34a,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn __create_with_control_block_cc5a(
        __p: *mut tuple_ValueType_bool_SharedFlag,
        __cntrl: *mut __shared_ptr_emplace_33cf,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn __create_with_control_block_f075(
        __p: *mut tuple_ValueType_SharedFlag,
        __cntrl: *mut __shared_ptr_emplace_9193,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b79a1 {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_41a6(
        __p: *mut testing_OnceAction_fn_b5201,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_61c0,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_f22f2 {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_e5f0(
        __p: *mut testing_OnceAction_fn_5842d,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_3e31,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_89df8 {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_54e4(
        __p: *mut testing_OnceAction_fn_9f2f6,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_6654,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_027c {
    #[inline]
    pub unsafe fn __create_with_control_block_16bb(
        __p: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
        __cntrl: *mut __shared_ptr_emplace_88de,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_fc157 {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_827b(
        __p: *mut testing_OnceAction_fn_0502b,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_e0c9,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_a7ddf {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_9bff(
        __p: *mut testing_OnceAction_fn_4c147,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_1cdc,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_02670 {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_0b82(
        __p: *mut testing_OnceAction_fn_4ad44,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_c866,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_a558 {
    #[inline]
    pub unsafe fn __create_with_control_block_69be(
        __p: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
        __cntrl: *mut __shared_ptr_emplace_5a6a,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_b649f {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_72d6(
        __p: *mut testing_OnceAction_fn_a9deb,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_d780,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_OnceAction_fn_5608c {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceAction_fn_148b(
        __p: *mut testing_OnceAction_fn_b2a95,
        __cntrl: *mut __shared_ptr_emplace_OnceAction_fn_1e17,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_OnceImpl_usize {
    #[inline]
    pub unsafe fn __create_with_control_block_OnceImpl_usize_f65a(
        __p: *mut ReturnAction_i32_OnceImpl_usize,
        __cntrl: *mut __shared_ptr_emplace_OnceImpl_usize_97bf,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_DeleteNative {
    #[inline]
    pub unsafe fn __create_with_control_block_DeleteNative_5e34(
        __p: *mut DeleteNative,
        __cntrl: *mut __shared_ptr_emplace_DeleteNative_c9db,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_MockForegroundTaskRunner {
    #[inline]
    pub unsafe fn __create_with_control_block_0aef(
        __p: *mut MockPlatform_MockForegroundTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_e102,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_MockTaskRunner_2bf43 {
    #[inline]
    pub unsafe fn __create_with_control_block_MockTaskRunner_d288(
        __p: *mut crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_MockTaskRunner_f6a6,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_DeleteCounter {
    #[inline]
    pub unsafe fn __create_with_control_block_DeleteCounter_7d11(
        __p: *mut DeleteCounter,
        __cntrl: *mut __shared_ptr_emplace_DeleteCounter_22f4,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_WithSharedManagedTag {
    #[inline]
    pub unsafe fn __create_with_control_block_9a75(
        __p: *mut WithSharedManagedTag,
        __cntrl: *mut __shared_ptr_emplace_2e6a,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_MockTaskRunner_afe52 {
    #[inline]
    pub unsafe fn __create_with_control_block_MockTaskRunner_d9ed(
        __p: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_MockTaskRunner_605d,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_CompileResolver {
    #[inline]
    pub unsafe fn __create_with_control_block_CompileResolver_09a1(
        __p: *mut CompileResolver,
        __cntrl: *mut __shared_ptr_emplace_CompileResolver_b6fb,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_MockTaskRunner_6fa75 {
    #[inline]
    pub unsafe fn __create_with_control_block_MockTaskRunner_3996(
        __p: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_MockTaskRunner_a44e,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_MockTaskRunner_25db2 {
    #[inline]
    pub unsafe fn __create_with_control_block_MockTaskRunner_697a(
        __p: *mut MockPlatform_MockTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_MockTaskRunner_68a3,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_TestResolver_242a3 {
    #[inline]
    pub unsafe fn __create_with_control_block_TestResolver_c6c5(
        __p: *mut TestResolver,
        __cntrl: *mut __shared_ptr_emplace_TestResolver_86cc,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_TestResolver_08547 {
    #[inline]
    pub unsafe fn __create_with_control_block_TestResolver_fc3d(
        __p: *mut crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver,
        __cntrl: *mut __shared_ptr_emplace_TestResolver_e693,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_EmptyResolver {
    #[inline]
    pub unsafe fn __create_with_control_block_EmptyResolver_c25f(
        __p: *mut EmptyResolver,
        __cntrl: *mut __shared_ptr_emplace_EmptyResolver_1b3a,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_MetricsRecorder {
    #[inline]
    pub unsafe fn __create_with_control_block_MetricsRecorder_343d(
        __p: *mut MetricsRecorder,
        __cntrl: *mut __shared_ptr_emplace_MetricsRecorder_be78,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl __Cr_shared_ptr_TestResolver_e97b3 {
    #[inline]
    pub unsafe fn __create_with_control_block_TestResolver_1e39(
        __p: *mut WasmCompileHelper_TestResolver,
        __cntrl: *mut __shared_ptr_emplace_TestResolver_8383,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_de95___shared_ptr_default_delete_f507 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_0604___shared_ptr_default_delete_5967 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_b022___shared_ptr_default_delete_3659 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_34b6___shared_ptr_default_delete_1a02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ef2c___shared_ptr_default_delete_c0a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_9389___shared_ptr_default_delete_5456 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_297a___shared_ptr_default_delete_9fda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_db56___shared_ptr_default_delete_53e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_49e9___shared_ptr_default_delete_3b5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_0dfe___shared_ptr_default_delete_a10e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_fa03___shared_ptr_default_delete_62c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_3b1c___shared_ptr_default_delete_0dc2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_7843___shared_ptr_default_delete_4481 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_e3c4___shared_ptr_default_delete_242e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_c78c___shared_ptr_default_delete_73ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_f8e3___shared_ptr_default_delete_2104 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_bd7d___shared_ptr_default_delete_a659 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_344c___shared_ptr_default_delete_76f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_de19___shared_ptr_default_delete_7034 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_f2db___shared_ptr_default_delete_a147 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_4d50___shared_ptr_default_delete_c1ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_1b88___shared_ptr_default_delete_1ae4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_af90___shared_ptr_default_delete_e9f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_93ed___shared_ptr_default_delete_09ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_c147___shared_ptr_default_delete_7fb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_acf5___shared_ptr_default_delete_1910 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_aacc___shared_ptr_default_delete_8c1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_6082___shared_ptr_default_delete_b187 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_7204___shared_ptr_default_delete_017e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_5cdb___shared_ptr_default_delete_589e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_0fa3___shared_ptr_default_delete_4d07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_d655___shared_ptr_default_delete_0d4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ccf1___shared_ptr_default_delete_d73a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_5efa___shared_ptr_default_delete_4919 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_3c02___shared_ptr_default_delete_e22c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_19b9___shared_ptr_default_delete_1b18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_07b1___shared_ptr_default_delete_676d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_62b7___shared_ptr_default_delete_996e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_d886___shared_ptr_default_delete_f40d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_RE___shared_ptr_default_delete_const_RE_const_RE {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_i32___shared_ptr_default_delete_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_f206 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_cbf0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_fd51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_f22f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_9402 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_526c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_bb94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_9374 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_5e0d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_339b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_48ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_dd5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_7f7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_580b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ExpectationBase___shared_ptr_default_delete_ExpectationBase_2a12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_96873 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e134b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_e4145 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa9da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b65e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_d7025 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_6b545 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_750f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_24a3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_78af4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_bf008 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a6d38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c42b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7f135 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_a2b99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_8b173 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_49362 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_88d1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_fd2e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_77e96 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_4ad1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_67a2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_b450b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_ea1cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_61f1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_c831c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_7e7b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_811fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_32128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_aa880 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_5ca78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_9cd22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_TestInfo___shared_ptr_default_delete_TestInfo_TestInfo_abad6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_State___shared_ptr_default_delete_State_State_d59d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_State___shared_ptr_default_delete_State_State_1f540 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_shared_ptr_State___shared_ptr_default_delete_State_State_c1236 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Maybe_u32___shared_ptr_default_delete_Maybe_u32_Maybe_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_TaskRunner___shared_ptr_default_delete_TaskRunner_MockTaskRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Reduction___shared_ptr_default_delete_Reduction_Reduction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_WasmModule___shared_ptr_default_delete_WasmModule_WasmModule {
    pub _empty: u8,
}

pub unsafe fn __allocate_shared_impl_de22(
    __alloc: *const __Cr_allocator_Lambda_9a196,
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_2806f {
    let mut guard = rt::room!(__allocation_guard_2592);
    __allocation_guard_2592::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_2592::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_2592::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_2806f::__create_with_control_block_Lambda_49e3(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b::__get_elem(control_block),
        __to_address_9d83(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_8651(
    __alloc: *const __Cr_allocator_Lambda_c4585,
    __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_e9951 {
    let mut guard = rt::room!(__allocation_guard_36f1);
    __allocation_guard_36f1::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_36f1::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_36f1::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_e9951::__create_with_control_block_Lambda_6cfd(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2::__get_elem(control_block),
        __to_address_cac7(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_0b24(
    __alloc: *const __Cr_allocator_Lambda_20cc3,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> __Cr_shared_ptr_Lambda_7c17b {
    let mut guard = rt::room!(__allocation_guard_f5bb);
    __allocation_guard_f5bb::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_f5bb::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_f5bb::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_7c17b::__create_with_control_block_Lambda_8f0c(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178::__get_elem(control_block),
        __to_address_c8b2(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_efad(
    __alloc: *const __Cr_allocator_Lambda_487b5,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> __Cr_shared_ptr_Lambda_79b59 {
    let mut guard = rt::room!(__allocation_guard_60c0);
    __allocation_guard_60c0::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_60c0::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_60c0::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_79b59::__create_with_control_block_Lambda_1b15(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe::__get_elem(control_block),
        __to_address_f36f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_ad4c(
    __alloc: *const __Cr_allocator_Lambda_8a9e9,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_d99cd {
    let mut guard = rt::room!(__allocation_guard_9742);
    __allocation_guard_9742::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_9742::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_9742::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_d99cd::__create_with_control_block_Lambda_b20c(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc::__get_elem(control_block),
        __to_address_86ab(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_422d(
    __alloc: *const __Cr_allocator_Lambda_90fbc,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> __Cr_shared_ptr_Lambda_8a747 {
    let mut guard = rt::room!(__allocation_guard_6162);
    __allocation_guard_6162::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_6162::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_6162::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_8a747::__create_with_control_block_Lambda_864f(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9::__get_elem(control_block),
        __to_address_cd6c(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_148d(
    __alloc: *const __Cr_allocator_Lambda_abe67,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> __Cr_shared_ptr_Lambda_1161e {
    let mut guard = rt::room!(__allocation_guard_67ea);
    __allocation_guard_67ea::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_67ea::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_67ea::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_1161e::__create_with_control_block_Lambda_4f55(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715::__get_elem(control_block),
        __to_address_2cdc(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_b16a(
    __alloc: *const __Cr_allocator_Lambda_fea2d,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> __Cr_shared_ptr_Lambda_42247 {
    let mut guard = rt::room!(__allocation_guard_5ef5);
    __allocation_guard_5ef5::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_5ef5::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_5ef5::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_42247::__create_with_control_block_Lambda_91f4(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0::__get_elem(control_block),
        __to_address_f3e5(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_6977(
    __alloc: *const __Cr_allocator_Lambda_81981,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> __Cr_shared_ptr_Lambda_87819 {
    let mut guard = rt::room!(__allocation_guard_7103);
    __allocation_guard_7103::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_7103::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_7103::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_87819::__create_with_control_block_Lambda_48c9(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c::__get_elem(control_block),
        __to_address_fca1(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_94ae(
    __alloc: *const __Cr_allocator_Lambda_e9ee4,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> __Cr_shared_ptr_Lambda_d9300 {
    let mut guard = rt::room!(__allocation_guard_e588);
    __allocation_guard_e588::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_e588::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_e588::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_d9300::__create_with_control_block_Lambda_d9d6(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779::__get_elem(control_block),
        __to_address_0d70(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_6d61(
    __alloc: *const __Cr_allocator_Lambda_790e4,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> __Cr_shared_ptr_Lambda_9868a {
    let mut guard = rt::room!(__allocation_guard_8f5b);
    __allocation_guard_8f5b::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_8f5b::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_8f5b::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_9868a::__create_with_control_block_Lambda_f835(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7::__get_elem(control_block),
        __to_address_51c1(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_bf21(
    __alloc: *const __Cr_allocator_Lambda_d9188,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> __Cr_shared_ptr_Lambda_d39f2 {
    let mut guard = rt::room!(__allocation_guard_3a6e);
    __allocation_guard_3a6e::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_3a6e::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_3a6e::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_d39f2::__create_with_control_block_Lambda_96c9(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df::__get_elem(control_block),
        __to_address_6f33(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_93ba(
    __alloc: *const __Cr_allocator_Lambda_fb430,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> __Cr_shared_ptr_Lambda_fffdc {
    let mut guard = rt::room!(__allocation_guard_1390);
    __allocation_guard_1390::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_1390::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_1390::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_fffdc::__create_with_control_block_Lambda_527e(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd::__get_elem(control_block),
        __to_address_82df(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_10c2(
    __alloc: *const __Cr_allocator_Lambda_fa120,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> __Cr_shared_ptr_Lambda_4245a {
    let mut guard = rt::room!(__allocation_guard_ca2b);
    __allocation_guard_ca2b::ctor_allocator_Lambda(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_ca2b::__get(&raw const guard);
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004::ctor_Lambda(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_ca2b::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_Lambda_4245a::__create_with_control_block_Lambda_ca1f(
        __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004::__get_elem(control_block),
        __to_address_ac46(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_45a3(
    __alloc: *const allocator_TestPlatform,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> shared_ptr_TestPlatform {
    let mut guard = rt::room!(__allocation_guard_f11e);
    __allocation_guard_f11e::ctor_allocator_TestPlatform(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_f11e::__get(&raw const guard);
    __shared_ptr_emplace_TestPlatform_38ed::ctor_04ed(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_f11e::__release_ptr(&raw mut guard);
    shared_ptr_TestPlatform::__create_with_control_block_TestPlatform_896b(
        __shared_ptr_emplace_TestPlatform_38ed::__get_elem(control_block),
        __to_address_fee9(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_b5b5(
    __alloc: *const allocator_tuple_bool_bool,
    __args: *const bool,
    __args_3: *const bool,
) -> shared_ptr_tuple_bool_bool {
    let mut guard = rt::room!(__allocation_guard_dc65);
    __allocation_guard_dc65::ctor_allocator_tuple_bool_bool(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_dc65::__get(&raw const guard);
    __shared_ptr_emplace_tuple_bool_bool_299d::ctor_bool_ref_bool_ref(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_dc65::__release_ptr(&raw mut guard);
    shared_ptr_tuple_bool_bool::__create_with_control_block_tuple_bool_bool_fe5a(
        __shared_ptr_emplace_tuple_bool_bool_299d::__get_elem(control_block),
        __to_address_a3a3(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_2eb1(
    __alloc: *const allocator_tuple_i32_TestCaseData,
    __args: *const i32,
    __args_3: *const TestCaseData,
) -> shared_ptr_tuple_i32_TestCaseData {
    let mut guard = rt::room!(__allocation_guard_5a9d);
    __allocation_guard_5a9d::ctor_allocator_tuple_i32_TestCaseData(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_5a9d::__get(&raw const guard);
    __shared_ptr_emplace_1b76::ctor_i32_ref_TestCaseData_ref(p_1, *__alloc, *__args, __args_3);
    p_1;
    let control_block = __allocation_guard_5a9d::__release_ptr(&raw mut guard);
    shared_ptr_tuple_i32_TestCaseData::__create_with_control_block_2e50(
        __shared_ptr_emplace_1b76::__get_elem(control_block),
        __to_address_c836(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_a0c4(
    __alloc: *const allocator_c8d9,
    __args: *const MachineRepresentation,
    __args_3: *const tuple_016c,
) -> shared_ptr_c3b4 {
    let mut guard = rt::room!(__allocation_guard_2ebe);
    __allocation_guard_2ebe::ctor_db5d(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_2ebe::__get(&raw const guard);
    __shared_ptr_emplace_b5db::ctor_61a4(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_2ebe::__release_ptr(&raw mut guard);
    shared_ptr_c3b4::__create_with_control_block_3777(
        __shared_ptr_emplace_b5db::__get_elem(control_block),
        __to_address_51c7(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_03a4(
    __alloc: *const allocator_60f0,
    __args: *const MachineRepresentation,
    __args_3: *const MachineType,
) -> shared_ptr_d5c5 {
    let mut guard = rt::room!(__allocation_guard_721c);
    __allocation_guard_721c::ctor_09f4(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_721c::__get(&raw const guard);
    __shared_ptr_emplace_4d27::ctor_c26a(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_721c::__release_ptr(&raw mut guard);
    shared_ptr_d5c5::__create_with_control_block_163b(
        __shared_ptr_emplace_4d27::__get_elem(control_block),
        __to_address_5e5e(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_57eb(
    __alloc: *const allocator_9f39,
    __args: *const MachineRepresentation,
    __args_3: *const WriteBarrierKind,
) -> shared_ptr_be74 {
    let mut guard = rt::room!(__allocation_guard_bddf);
    __allocation_guard_bddf::ctor_0164(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_bddf::__get(&raw const guard);
    __shared_ptr_emplace_8bbb::ctor_247e(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_bddf::__release_ptr(&raw mut guard);
    shared_ptr_be74::__create_with_control_block_ab6b(
        __shared_ptr_emplace_8bbb::__get_elem(control_block),
        __to_address_7574(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_c43d(
    __alloc: *const allocator_tuple_ParameterType_i32,
    __args: *const ParameterType,
    __args_3: *const i32,
) -> shared_ptr_tuple_ParameterType_i32 {
    let mut guard = rt::room!(__allocation_guard_ad58);
    __allocation_guard_ad58::ctor_48d5(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_ad58::__get(&raw const guard);
    __shared_ptr_emplace_f34a::ctor_ParameterType_ref_i32_ref(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_ad58::__release_ptr(&raw mut guard);
    shared_ptr_tuple_ParameterType_i32::__create_with_control_block_b41b(
        __shared_ptr_emplace_f34a::__get_elem(control_block),
        __to_address_0373(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_8e55(
    __alloc: *const allocator_tuple_ValueType_bool_SharedFlag,
    __args: *const ValueType,
    __args_3: *const bool,
    __args_4: *const SharedFlag,
) -> shared_ptr_tuple_ValueType_bool_SharedFlag {
    let mut guard = rt::room!(__allocation_guard_83c1);
    __allocation_guard_83c1::ctor_1051(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_83c1::__get(&raw const guard);
    __shared_ptr_emplace_33cf::ctor_ValueType_ref_ca5a(p_1, *__alloc, *__args, *__args_3, *__args_4);
    p_1;
    let control_block = __allocation_guard_83c1::__release_ptr(&raw mut guard);
    shared_ptr_tuple_ValueType_bool_SharedFlag::__create_with_control_block_cc5a(
        __shared_ptr_emplace_33cf::__get_elem(control_block),
        __to_address_7032(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_209b(
    __alloc: *const allocator_tuple_ValueType_SharedFlag,
    __args: *const ValueType,
    __args_3: *const SharedFlag,
) -> shared_ptr_tuple_ValueType_SharedFlag {
    let mut guard = rt::room!(__allocation_guard_629d);
    __allocation_guard_629d::ctor_5186(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_629d::__get(&raw const guard);
    __shared_ptr_emplace_9193::ctor_ValueType_ref_SharedFlag_ref(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_629d::__release_ptr(&raw mut guard);
    shared_ptr_tuple_ValueType_SharedFlag::__create_with_control_block_f075(
        __shared_ptr_emplace_9193::__get_elem(control_block),
        __to_address_e2a4(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_4443(
    __alloc: *const __Cr_allocator_OnceAction_fn_12dd2,
    __args: *mut testing_OnceAction_fn_b5201,
) -> __Cr_shared_ptr_OnceAction_fn_b79a1 {
    let mut guard = rt::room!(__allocation_guard_3fd7);
    __allocation_guard_3fd7::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_3fd7::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_61c0::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_3fd7::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_b79a1::__create_with_control_block_OnceAction_fn_41a6(
        __shared_ptr_emplace_OnceAction_fn_61c0::__get_elem(control_block),
        __to_address_770c(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_991e(
    __alloc: *const __Cr_allocator_OnceAction_fn_01d1c,
    __args: *mut testing_OnceAction_fn_5842d,
) -> __Cr_shared_ptr_OnceAction_fn_f22f2 {
    let mut guard = rt::room!(__allocation_guard_5775);
    __allocation_guard_5775::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_5775::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_3e31::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_5775::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_f22f2::__create_with_control_block_OnceAction_fn_e5f0(
        __shared_ptr_emplace_OnceAction_fn_3e31::__get_elem(control_block),
        __to_address_badd(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_026c(
    __alloc: *const __Cr_allocator_OnceAction_fn_c1490,
    __args: *mut testing_OnceAction_fn_9f2f6,
) -> __Cr_shared_ptr_OnceAction_fn_89df8 {
    let mut guard = rt::room!(__allocation_guard_f3a7);
    __allocation_guard_f3a7::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_f3a7::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_6654::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_f3a7::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_89df8::__create_with_control_block_OnceAction_fn_54e4(
        __shared_ptr_emplace_OnceAction_fn_6654::__get_elem(control_block),
        __to_address_a6cc(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_d402(
    __alloc: *const __Cr_allocator_OnceAction_fn_9d6ef,
    __args: *mut testing_OnceAction_fn_0502b,
) -> __Cr_shared_ptr_OnceAction_fn_fc157 {
    let mut guard = rt::room!(__allocation_guard_a0ea);
    __allocation_guard_a0ea::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_a0ea::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_e0c9::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_a0ea::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_fc157::__create_with_control_block_OnceAction_fn_827b(
        __shared_ptr_emplace_OnceAction_fn_e0c9::__get_elem(control_block),
        __to_address_bdfd(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_379d(
    __alloc: *const allocator_4941,
    __args: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
) -> shared_ptr_027c {
    let mut guard = rt::room!(__allocation_guard_c509);
    __allocation_guard_c509::ctor_f241(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_c509::__get(&raw const guard);
    __shared_ptr_emplace_88de::ctor_bda1(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_c509::__release_ptr(&raw mut guard);
    shared_ptr_027c::__create_with_control_block_16bb(
        __shared_ptr_emplace_88de::__get_elem(control_block),
        __to_address_870e(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_0d1e(
    __alloc: *const __Cr_allocator_OnceAction_fn_55b5d,
    __args: *mut testing_OnceAction_fn_4c147,
) -> __Cr_shared_ptr_OnceAction_fn_a7ddf {
    let mut guard = rt::room!(__allocation_guard_5fde);
    __allocation_guard_5fde::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_5fde::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_1cdc::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_5fde::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_a7ddf::__create_with_control_block_OnceAction_fn_9bff(
        __shared_ptr_emplace_OnceAction_fn_1cdc::__get_elem(control_block),
        __to_address_9f3f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_3cea(
    __alloc: *const __Cr_allocator_OnceAction_fn_545b0,
    __args: *mut testing_OnceAction_fn_4ad44,
) -> __Cr_shared_ptr_OnceAction_fn_02670 {
    let mut guard = rt::room!(__allocation_guard_8683);
    __allocation_guard_8683::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_8683::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_c866::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_8683::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_02670::__create_with_control_block_OnceAction_fn_0b82(
        __shared_ptr_emplace_OnceAction_fn_c866::__get_elem(control_block),
        __to_address_e3c6(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_9308(
    __alloc: *const __Cr_allocator_OnceAction_fn_9b26a,
    __args: *mut testing_OnceAction_fn_a9deb,
) -> __Cr_shared_ptr_OnceAction_fn_b649f {
    let mut guard = rt::room!(__allocation_guard_1e33);
    __allocation_guard_1e33::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_1e33::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_d780::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_1e33::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_b649f::__create_with_control_block_OnceAction_fn_72d6(
        __shared_ptr_emplace_OnceAction_fn_d780::__get_elem(control_block),
        __to_address_ee33(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_6a00(
    __alloc: *const allocator_e963,
    __args: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> shared_ptr_a558 {
    let mut guard = rt::room!(__allocation_guard_5102);
    __allocation_guard_5102::ctor_ca55(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_5102::__get(&raw const guard);
    __shared_ptr_emplace_5a6a::ctor_ad8c(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_5102::__release_ptr(&raw mut guard);
    shared_ptr_a558::__create_with_control_block_69be(
        __shared_ptr_emplace_5a6a::__get_elem(control_block),
        __to_address_d190(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_557b(
    __alloc: *const __Cr_allocator_OnceAction_fn_8c7c9,
    __args: *mut testing_OnceAction_fn_b2a95,
) -> __Cr_shared_ptr_OnceAction_fn_5608c {
    let mut guard = rt::room!(__allocation_guard_1b70);
    __allocation_guard_1b70::ctor_allocator_OnceAction_fn(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_1b70::__get(&raw const guard);
    __shared_ptr_emplace_OnceAction_fn_1e17::ctor_OnceAction_fn(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_1b70::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_OnceAction_fn_5608c::__create_with_control_block_OnceAction_fn_148b(
        __shared_ptr_emplace_OnceAction_fn_1e17::__get_elem(control_block),
        __to_address_80fd(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_b6cf(
    __alloc: *const allocator_OnceImpl_usize,
    __args: *mut ReturnAction_i32_OnceImpl_usize,
) -> shared_ptr_OnceImpl_usize {
    let mut guard = rt::room!(__allocation_guard_02d3);
    __allocation_guard_02d3::ctor_allocator_OnceImpl_usize(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_02d3::__get(&raw const guard);
    __shared_ptr_emplace_OnceImpl_usize_97bf::ctor_OnceImpl_usize(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_02d3::__release_ptr(&raw mut guard);
    shared_ptr_OnceImpl_usize::__create_with_control_block_OnceImpl_usize_f65a(
        __shared_ptr_emplace_OnceImpl_usize_97bf::__get_elem(control_block),
        __to_address_4f1f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_125b(__alloc: *const allocator_DeleteNative) -> shared_ptr_DeleteNative {
    let mut guard = rt::room!(__allocation_guard_ddb3);
    __allocation_guard_ddb3::ctor_allocator_DeleteNative(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_ddb3::__get(&raw const guard);
    __shared_ptr_emplace_DeleteNative_c9db::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_ddb3::__release_ptr(&raw mut guard);
    shared_ptr_DeleteNative::__create_with_control_block_DeleteNative_5e34(
        __shared_ptr_emplace_DeleteNative_c9db::__get_elem(control_block),
        __to_address_7311(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_aa4b(
    __alloc: *const allocator_MockForegroundTaskRunner,
    __args: *mut *mut MockPlatform,
) -> shared_ptr_MockForegroundTaskRunner {
    let mut guard = rt::room!(__allocation_guard_f984);
    __allocation_guard_f984::ctor_4388(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_f984::__get(&raw const guard);
    __shared_ptr_emplace_e102::ctor_MockPlatform_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_f984::__release_ptr(&raw mut guard);
    shared_ptr_MockForegroundTaskRunner::__create_with_control_block_0aef(
        __shared_ptr_emplace_e102::__get_elem(control_block),
        __to_address_d993(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_637b(
    __alloc: *const __Cr_allocator_MockTaskRunner_f73bf,
) -> __Cr_shared_ptr_MockTaskRunner_2bf43 {
    let mut guard = rt::room!(__allocation_guard_6f6c);
    __allocation_guard_6f6c::ctor_allocator_MockTaskRunner(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_6f6c::__get(&raw const guard);
    __shared_ptr_emplace_MockTaskRunner_f6a6::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_6f6c::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_MockTaskRunner_2bf43::__create_with_control_block_MockTaskRunner_d288(
        __shared_ptr_emplace_MockTaskRunner_f6a6::__get_elem(control_block),
        __to_address_8d04(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_05fb(
    __alloc: *const allocator_DeleteCounter,
    __args: *mut *mut i32,
) -> shared_ptr_DeleteCounter {
    let mut guard = rt::room!(__allocation_guard_9072);
    __allocation_guard_9072::ctor_allocator_DeleteCounter(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_9072::__get(&raw const guard);
    __shared_ptr_emplace_DeleteCounter_22f4::ctor_i32_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_9072::__release_ptr(&raw mut guard);
    shared_ptr_DeleteCounter::__create_with_control_block_DeleteCounter_7d11(
        __shared_ptr_emplace_DeleteCounter_22f4::__get_elem(control_block),
        __to_address_c8fb(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_f968(
    __alloc: *const allocator_WithSharedManagedTag,
    __args: *mut i32,
) -> shared_ptr_WithSharedManagedTag {
    let mut guard = rt::room!(__allocation_guard_007f);
    __allocation_guard_007f::ctor_allocator_WithSharedManagedTag(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_007f::__get(&raw const guard);
    __shared_ptr_emplace_2e6a::ctor_i32(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_007f::__release_ptr(&raw mut guard);
    shared_ptr_WithSharedManagedTag::__create_with_control_block_9a75(
        __shared_ptr_emplace_2e6a::__get_elem(control_block),
        __to_address_6586(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_d16f(
    __alloc: *const __Cr_allocator_MockTaskRunner_78e73,
) -> __Cr_shared_ptr_MockTaskRunner_afe52 {
    let mut guard = rt::room!(__allocation_guard_7354);
    __allocation_guard_7354::ctor_allocator_MockTaskRunner(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_7354::__get(&raw const guard);
    __shared_ptr_emplace_MockTaskRunner_605d::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_7354::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_MockTaskRunner_afe52::__create_with_control_block_MockTaskRunner_d9ed(
        __shared_ptr_emplace_MockTaskRunner_605d::__get_elem(control_block),
        __to_address_e4de(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_56f5(
    __alloc: *const allocator_CompileResolver,
    __args: *mut *mut CompilationStatus,
    __args_3: *mut *mut string,
    __args_4: *mut *mut Isolate,
    __args_5: *mut *mut CppGCManaged_NativeModule_Ptr,
) -> shared_ptr_CompileResolver {
    let mut guard = rt::room!(__allocation_guard_a1df);
    __allocation_guard_a1df::ctor_allocator_CompileResolver(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_a1df::__get(&raw const guard);
    __shared_ptr_emplace_CompileResolver_b6fb::ctor_293e(p_1, *__alloc, *__args, *__args_3, *__args_4, *__args_5);
    p_1;
    let control_block = __allocation_guard_a1df::__release_ptr(&raw mut guard);
    shared_ptr_CompileResolver::__create_with_control_block_CompileResolver_09a1(
        __shared_ptr_emplace_CompileResolver_b6fb::__get_elem(control_block),
        __to_address_d4e8(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_9922(
    __alloc: *const __Cr_allocator_MockTaskRunner_dc469,
) -> __Cr_shared_ptr_MockTaskRunner_25db2 {
    let mut guard = rt::room!(__allocation_guard_c7dc);
    __allocation_guard_c7dc::ctor_allocator_MockTaskRunner(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_c7dc::__get(&raw const guard);
    __shared_ptr_emplace_MockTaskRunner_68a3::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_c7dc::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_MockTaskRunner_25db2::__create_with_control_block_MockTaskRunner_697a(
        __shared_ptr_emplace_MockTaskRunner_68a3::__get_elem(control_block),
        __to_address_9bed(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_4321(
    __alloc: *const __Cr_allocator_MockTaskRunner_70191,
) -> __Cr_shared_ptr_MockTaskRunner_6fa75 {
    let mut guard = rt::room!(__allocation_guard_78d4);
    __allocation_guard_78d4::ctor_allocator_MockTaskRunner(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_78d4::__get(&raw const guard);
    __shared_ptr_emplace_MockTaskRunner_a44e::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_78d4::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_MockTaskRunner_6fa75::__create_with_control_block_MockTaskRunner_3996(
        __shared_ptr_emplace_MockTaskRunner_a44e::__get_elem(control_block),
        __to_address_34ea(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_68e8(
    __alloc: *const __Cr_allocator_TestResolver_e0773,
    __args: *mut *mut atomic_i32,
) -> __Cr_shared_ptr_TestResolver_08547 {
    let mut guard = rt::room!(__allocation_guard_bf4b);
    __allocation_guard_bf4b::ctor_allocator_TestResolver(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_bf4b::__get(&raw const guard);
    __shared_ptr_emplace_TestResolver_e693::ctor_atomic_i32_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_bf4b::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_TestResolver_08547::__create_with_control_block_TestResolver_fc3d(
        __shared_ptr_emplace_TestResolver_e693::__get_elem(control_block),
        __to_address_6441(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_a792(
    __alloc: *const __Cr_allocator_TestResolver_5deff,
    __args: *mut *mut Isolate,
    __args_3: *mut *mut CompilationState,
    __args_4: *mut *mut string,
    __args_5: *mut *mut Handle_WasmModuleObject,
) -> __Cr_shared_ptr_TestResolver_242a3 {
    let mut guard = rt::room!(__allocation_guard_6f9e);
    __allocation_guard_6f9e::ctor_allocator_TestResolver(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_6f9e::__get(&raw const guard);
    __shared_ptr_emplace_TestResolver_86cc::ctor_Isolate_ptr_ref_396c(
        p_1, *__alloc, *__args, *__args_3, *__args_4, *__args_5,
    );
    p_1;
    let control_block = __allocation_guard_6f9e::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_TestResolver_242a3::__create_with_control_block_TestResolver_c6c5(
        __shared_ptr_emplace_TestResolver_86cc::__get_elem(control_block),
        __to_address_8d45(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_c0b8(__alloc: *const allocator_EmptyResolver) -> shared_ptr_EmptyResolver {
    let mut guard = rt::room!(__allocation_guard_7fe7);
    __allocation_guard_7fe7::ctor_allocator_EmptyResolver(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_7fe7::__get(&raw const guard);
    __shared_ptr_emplace_EmptyResolver_1b3a::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_7fe7::__release_ptr(&raw mut guard);
    shared_ptr_EmptyResolver::__create_with_control_block_EmptyResolver_c25f(
        __shared_ptr_emplace_EmptyResolver_1b3a::__get_elem(control_block),
        __to_address_d7f5(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_7cc3(__alloc: *const allocator_MetricsRecorder) -> shared_ptr_MetricsRecorder {
    let mut guard = rt::room!(__allocation_guard_a792);
    __allocation_guard_a792::ctor_allocator_MetricsRecorder(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_a792::__get(&raw const guard);
    __shared_ptr_emplace_MetricsRecorder_be78::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_a792::__release_ptr(&raw mut guard);
    shared_ptr_MetricsRecorder::__create_with_control_block_MetricsRecorder_343d(
        __shared_ptr_emplace_MetricsRecorder_be78::__get_elem(control_block),
        __to_address_3d90(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_4c10(
    __alloc: *const __Cr_allocator_TestResolver_fa028,
) -> __Cr_shared_ptr_TestResolver_e97b3 {
    let mut guard = rt::room!(__allocation_guard_11cd);
    __allocation_guard_11cd::ctor_allocator_TestResolver(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_11cd::__get(&raw const guard);
    __shared_ptr_emplace_TestResolver_8383::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_11cd::__release_ptr(&raw mut guard);
    __Cr_shared_ptr_TestResolver_e97b3::__create_with_control_block_TestResolver_1e39(
        __shared_ptr_emplace_TestResolver_8383::__get_elem(control_block),
        __to_address_2824(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_2aba(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_9c28a,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_c9b8(p_1, *__alloc, *__args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_98df(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_0eb16,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_ff5b(p_1, *__alloc, *__args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_ef6d(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_61dc3,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_96de(p_1, *__alloc, *__args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_68c6(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_dd431,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_75e6(p_1, *__alloc, *__args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_a930(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_276e7,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_b11e(p_1, *__alloc, *__args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_a01d(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_7f568,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_0c05(p_1, *__alloc, *__args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_4873(
    __alloc: *const allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_05ebb,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> shared_ptr_DefaultJobState {
    let mut guard = rt::room!(__allocation_guard_fa51);
    __allocation_guard_fa51::ctor_allocator_DefaultJobState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_fa51::__get(&raw const guard);
    __shared_ptr_emplace_DefaultJobState_f6ca::ctor_6fd1(p_1, *__alloc, *__args, __args_3, __args_4, __args_5);
    p_1;
    let control_block = __allocation_guard_fa51::__release_ptr(&raw mut guard);
    shared_ptr_DefaultJobState::__create_with_control_block_DefaultJobState_99a1(
        __shared_ptr_emplace_DefaultJobState_f6ca::__get_elem(control_block),
        __to_address_700f(control_block),
    )
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_20378(
    __a: __Cr_allocator_Lambda_9a196,
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_2806f {
    __allocate_shared_impl_de22(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_a00e6(
    __a: __Cr_allocator_Lambda_c4585,
    __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_e9951 {
    __allocate_shared_impl_8651(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_2164c(
    __a: __Cr_allocator_Lambda_20cc3,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> __Cr_shared_ptr_Lambda_7c17b {
    __allocate_shared_impl_0b24(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_65be4(
    __a: __Cr_allocator_Lambda_487b5,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> __Cr_shared_ptr_Lambda_79b59 {
    __allocate_shared_impl_efad(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_ce95e(
    __a: __Cr_allocator_Lambda_8a9e9,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_d99cd {
    __allocate_shared_impl_ad4c(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_e122f(
    __a: __Cr_allocator_Lambda_90fbc,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> __Cr_shared_ptr_Lambda_8a747 {
    __allocate_shared_impl_422d(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_87955(
    __a: __Cr_allocator_Lambda_abe67,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> __Cr_shared_ptr_Lambda_1161e {
    __allocate_shared_impl_148d(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_3fde8(
    __a: __Cr_allocator_Lambda_fea2d,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> __Cr_shared_ptr_Lambda_42247 {
    __allocate_shared_impl_b16a(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_1d3a3(
    __a: __Cr_allocator_Lambda_81981,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> __Cr_shared_ptr_Lambda_87819 {
    __allocate_shared_impl_6977(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_59adf(
    __a: __Cr_allocator_Lambda_e9ee4,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> __Cr_shared_ptr_Lambda_d9300 {
    __allocate_shared_impl_94ae(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_721a3(
    __a: __Cr_allocator_Lambda_790e4,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> __Cr_shared_ptr_Lambda_9868a {
    __allocate_shared_impl_6d61(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_7c91a(
    __a: __Cr_allocator_Lambda_d9188,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> __Cr_shared_ptr_Lambda_d39f2 {
    __allocate_shared_impl_bf21(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_c3456(
    __a: __Cr_allocator_Lambda_fb430,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> __Cr_shared_ptr_Lambda_fffdc {
    __allocate_shared_impl_93ba(&{ __a }, __args)
}

pub unsafe fn __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_38912(
    __a: __Cr_allocator_Lambda_fa120,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> __Cr_shared_ptr_Lambda_4245a {
    __allocate_shared_impl_10c2(&{ __a }, __args)
}

pub unsafe fn allocate_shared_TestPlatform_93e6(
    __a: allocator_TestPlatform,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> shared_ptr_TestPlatform {
    __allocate_shared_impl_45a3(&{ __a }, __args)
}

pub unsafe fn allocate_shared_tuple_bool_bool_c288(
    __a: allocator_tuple_bool_bool,
    __args: *const bool,
    __args_3: *const bool,
) -> shared_ptr_tuple_bool_bool {
    __allocate_shared_impl_b5b5(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_dadd(
    __a: allocator_tuple_i32_TestCaseData,
    __args: *const i32,
    __args_3: *const TestCaseData,
) -> shared_ptr_tuple_i32_TestCaseData {
    __allocate_shared_impl_2eb1(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_b111(
    __a: allocator_c8d9,
    __args: *const MachineRepresentation,
    __args_3: *const tuple_016c,
) -> shared_ptr_c3b4 {
    __allocate_shared_impl_a0c4(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_65d6(
    __a: allocator_60f0,
    __args: *const MachineRepresentation,
    __args_3: *const MachineType,
) -> shared_ptr_d5c5 {
    __allocate_shared_impl_03a4(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_128c(
    __a: allocator_9f39,
    __args: *const MachineRepresentation,
    __args_3: *const WriteBarrierKind,
) -> shared_ptr_be74 {
    __allocate_shared_impl_57eb(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_e2d1(
    __a: allocator_tuple_ParameterType_i32,
    __args: *const ParameterType,
    __args_3: *const i32,
) -> shared_ptr_tuple_ParameterType_i32 {
    __allocate_shared_impl_c43d(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_532f(
    __a: allocator_tuple_ValueType_bool_SharedFlag,
    __args: *const ValueType,
    __args_3: *const bool,
    __args_4: *const SharedFlag,
) -> shared_ptr_tuple_ValueType_bool_SharedFlag {
    __allocate_shared_impl_8e55(&{ __a }, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_c9af(
    __a: allocator_tuple_ValueType_SharedFlag,
    __args: *const ValueType,
    __args_3: *const SharedFlag,
) -> shared_ptr_tuple_ValueType_SharedFlag {
    __allocate_shared_impl_209b(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_OnceAction_fn_7e5a(
    __a: __Cr_allocator_OnceAction_fn_12dd2,
    __args: *mut testing_OnceAction_fn_b5201,
) -> __Cr_shared_ptr_OnceAction_fn_b79a1 {
    __allocate_shared_impl_4443(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_8604(
    __a: __Cr_allocator_OnceAction_fn_01d1c,
    __args: *mut testing_OnceAction_fn_5842d,
) -> __Cr_shared_ptr_OnceAction_fn_f22f2 {
    __allocate_shared_impl_991e(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_9616(
    __a: __Cr_allocator_OnceAction_fn_c1490,
    __args: *mut testing_OnceAction_fn_9f2f6,
) -> __Cr_shared_ptr_OnceAction_fn_89df8 {
    __allocate_shared_impl_026c(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_d057(
    __a: __Cr_allocator_OnceAction_fn_9d6ef,
    __args: *mut testing_OnceAction_fn_0502b,
) -> __Cr_shared_ptr_OnceAction_fn_fc157 {
    __allocate_shared_impl_d402(&{ __a }, __args)
}

pub unsafe fn allocate_shared_0a97(
    __a: allocator_4941,
    __args: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
) -> shared_ptr_027c {
    __allocate_shared_impl_379d(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_4db1(
    __a: __Cr_allocator_OnceAction_fn_55b5d,
    __args: *mut testing_OnceAction_fn_4c147,
) -> __Cr_shared_ptr_OnceAction_fn_a7ddf {
    __allocate_shared_impl_0d1e(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_2d80(
    __a: __Cr_allocator_OnceAction_fn_545b0,
    __args: *mut testing_OnceAction_fn_4ad44,
) -> __Cr_shared_ptr_OnceAction_fn_02670 {
    __allocate_shared_impl_3cea(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_e9e0(
    __a: __Cr_allocator_OnceAction_fn_9b26a,
    __args: *mut testing_OnceAction_fn_a9deb,
) -> __Cr_shared_ptr_OnceAction_fn_b649f {
    __allocate_shared_impl_9308(&{ __a }, __args)
}

pub unsafe fn allocate_shared_17da(
    __a: allocator_e963,
    __args: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> shared_ptr_a558 {
    __allocate_shared_impl_6a00(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceAction_fn_2470(
    __a: __Cr_allocator_OnceAction_fn_8c7c9,
    __args: *mut testing_OnceAction_fn_b2a95,
) -> __Cr_shared_ptr_OnceAction_fn_5608c {
    __allocate_shared_impl_557b(&{ __a }, __args)
}

pub unsafe fn allocate_shared_OnceImpl_usize_5ada(
    __a: allocator_OnceImpl_usize,
    __args: *mut ReturnAction_i32_OnceImpl_usize,
) -> shared_ptr_OnceImpl_usize {
    __allocate_shared_impl_b6cf(&{ __a }, __args)
}

pub unsafe fn allocate_shared_DeleteNative_fb0c(__a: allocator_DeleteNative) -> shared_ptr_DeleteNative {
    __allocate_shared_impl_125b(&{ __a })
}

pub unsafe fn allocate_shared_a87c(
    __a: allocator_MockForegroundTaskRunner,
    __args: *mut *mut MockPlatform,
) -> shared_ptr_MockForegroundTaskRunner {
    __allocate_shared_impl_aa4b(&{ __a }, __args)
}

pub unsafe fn allocate_shared_MockTaskRunner_d34b(
    __a: __Cr_allocator_MockTaskRunner_f73bf,
) -> __Cr_shared_ptr_MockTaskRunner_2bf43 {
    __allocate_shared_impl_637b(&{ __a })
}

pub unsafe fn allocate_shared_DeleteCounter_2c95(
    __a: allocator_DeleteCounter,
    __args: *mut *mut i32,
) -> shared_ptr_DeleteCounter {
    __allocate_shared_impl_05fb(&{ __a }, __args)
}

pub unsafe fn allocate_shared_7157(
    __a: allocator_WithSharedManagedTag,
    __args: *mut i32,
) -> shared_ptr_WithSharedManagedTag {
    __allocate_shared_impl_f968(&{ __a }, __args)
}

pub unsafe fn allocate_shared_MockTaskRunner_6849(
    __a: __Cr_allocator_MockTaskRunner_78e73,
) -> __Cr_shared_ptr_MockTaskRunner_afe52 {
    __allocate_shared_impl_d16f(&{ __a })
}

pub unsafe fn allocate_shared_CompileResolver_1fd3(
    __a: allocator_CompileResolver,
    __args: *mut *mut CompilationStatus,
    __args_3: *mut *mut string,
    __args_4: *mut *mut Isolate,
    __args_5: *mut *mut CppGCManaged_NativeModule_Ptr,
) -> shared_ptr_CompileResolver {
    __allocate_shared_impl_56f5(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_MockTaskRunner_221a(
    __a: __Cr_allocator_MockTaskRunner_dc469,
) -> __Cr_shared_ptr_MockTaskRunner_25db2 {
    __allocate_shared_impl_9922(&{ __a })
}

pub unsafe fn allocate_shared_MockTaskRunner_8209(
    __a: __Cr_allocator_MockTaskRunner_70191,
) -> __Cr_shared_ptr_MockTaskRunner_6fa75 {
    __allocate_shared_impl_4321(&{ __a })
}

pub unsafe fn allocate_shared_TestResolver_a795(
    __a: __Cr_allocator_TestResolver_e0773,
    __args: *mut *mut atomic_i32,
) -> __Cr_shared_ptr_TestResolver_08547 {
    __allocate_shared_impl_68e8(&{ __a }, __args)
}

pub unsafe fn allocate_shared_TestResolver_d474(
    __a: __Cr_allocator_TestResolver_5deff,
    __args: *mut *mut Isolate,
    __args_3: *mut *mut CompilationState,
    __args_4: *mut *mut string,
    __args_5: *mut *mut Handle_WasmModuleObject,
) -> __Cr_shared_ptr_TestResolver_242a3 {
    __allocate_shared_impl_a792(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_EmptyResolver_efc5(__a: allocator_EmptyResolver) -> shared_ptr_EmptyResolver {
    __allocate_shared_impl_c0b8(&{ __a })
}

pub unsafe fn allocate_shared_MetricsRecorder_d7cf(__a: allocator_MetricsRecorder) -> shared_ptr_MetricsRecorder {
    __allocate_shared_impl_7cc3(&{ __a })
}

pub unsafe fn allocate_shared_TestResolver_dd45(
    __a: __Cr_allocator_TestResolver_fa028,
) -> __Cr_shared_ptr_TestResolver_e97b3 {
    __allocate_shared_impl_4c10(&{ __a })
}

pub unsafe fn allocate_shared_DefaultJobState_1437(
    __a: allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_9c28a,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_2aba(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_DefaultJobState_bc14(
    __a: allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_0eb16,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_98df(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_DefaultJobState_b142(
    __a: allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_61dc3,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_ef6d(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_DefaultJobState_d48b(
    __a: allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_dd431,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_68c6(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_DefaultJobState_4fde(
    __a: allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_276e7,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_a930(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_DefaultJobState_5ac3(
    __a: allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_7f568,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_a01d(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_DefaultJobState_296e(
    __a: allocator_DefaultJobState,
    __args: *mut *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_05ebb,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> shared_ptr_DefaultJobState {
    __allocate_shared_impl_4873(&{ __a }, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f55b4(
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_2806f {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_20378(
        rt::zeroed!(__Cr_allocator_Lambda_9a196),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a37f9(
    __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_e9951 {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_a00e6(
        rt::zeroed!(__Cr_allocator_Lambda_c4585),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_2294f(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> __Cr_shared_ptr_Lambda_7c17b {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_2164c(
        rt::zeroed!(__Cr_allocator_Lambda_20cc3),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f6e3c(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> __Cr_shared_ptr_Lambda_79b59 {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_65be4(
        rt::zeroed!(__Cr_allocator_Lambda_487b5),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f4422(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> __Cr_shared_ptr_Lambda_d99cd {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_ce95e(
        rt::zeroed!(__Cr_allocator_Lambda_8a9e9),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_45cfc(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> __Cr_shared_ptr_Lambda_8a747 {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_e122f(
        rt::zeroed!(__Cr_allocator_Lambda_90fbc),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_48b18(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> __Cr_shared_ptr_Lambda_1161e {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_87955(
        rt::zeroed!(__Cr_allocator_Lambda_abe67),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a8166(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> __Cr_shared_ptr_Lambda_42247 {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_3fde8(
        rt::zeroed!(__Cr_allocator_Lambda_fea2d),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_e9cbb(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> __Cr_shared_ptr_Lambda_87819 {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_1d3a3(
        rt::zeroed!(__Cr_allocator_Lambda_81981),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_5ae7f(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> __Cr_shared_ptr_Lambda_d9300 {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_59adf(
        rt::zeroed!(__Cr_allocator_Lambda_e9ee4),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8d3f0(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> __Cr_shared_ptr_Lambda_9868a {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_721a3(
        rt::zeroed!(__Cr_allocator_Lambda_790e4),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_9eec4(
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> __Cr_shared_ptr_Lambda_d39f2 {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_7c91a(
        rt::zeroed!(__Cr_allocator_Lambda_d9188),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_11a94(
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> __Cr_shared_ptr_Lambda_fffdc {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_c3456(
        rt::zeroed!(__Cr_allocator_Lambda_fb430),
        __args,
    )
}

pub unsafe fn __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8b61c(
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> __Cr_shared_ptr_Lambda_4245a {
    __Cr_allocate_shared_Lambda_allocator_Lambda_Lambda_0_allocator_Lambda_ref_Lambda_ref_677_38912(
        rt::zeroed!(__Cr_allocator_Lambda_fa120),
        __args,
    )
}

pub unsafe fn make_shared_TestPlatform_8e3f(
    __args: *mut unique_ptr_DelegatingTracingController,
) -> shared_ptr_TestPlatform {
    allocate_shared_TestPlatform_93e6(rt::zeroed!(allocator_TestPlatform), __args)
}

pub unsafe fn make_shared_tuple_bool_bool_3c83(
    __args: *const bool,
    __args_2: *const bool,
) -> shared_ptr_tuple_bool_bool {
    allocate_shared_tuple_bool_bool_c288(rt::zeroed!(allocator_tuple_bool_bool), __args, __args_2)
}

pub unsafe fn make_shared_b728(__args: *const i32, __args_2: *const TestCaseData) -> shared_ptr_tuple_i32_TestCaseData {
    allocate_shared_dadd(rt::zeroed!(allocator_tuple_i32_TestCaseData), __args, __args_2)
}

pub unsafe fn make_shared_e200(__args: *const MachineRepresentation, __args_2: *const tuple_016c) -> shared_ptr_c3b4 {
    allocate_shared_b111(rt::zeroed!(allocator_c8d9), __args, __args_2)
}

pub unsafe fn make_shared_1a42(__args: *const MachineRepresentation, __args_2: *const MachineType) -> shared_ptr_d5c5 {
    allocate_shared_65d6(rt::zeroed!(allocator_60f0), __args, __args_2)
}

pub unsafe fn make_shared_1013(
    __args: *const MachineRepresentation,
    __args_2: *const WriteBarrierKind,
) -> shared_ptr_be74 {
    allocate_shared_128c(rt::zeroed!(allocator_9f39), __args, __args_2)
}

pub unsafe fn make_shared_d826(
    __args: *const ParameterType,
    __args_2: *const i32,
) -> shared_ptr_tuple_ParameterType_i32 {
    allocate_shared_e2d1(rt::zeroed!(allocator_tuple_ParameterType_i32), __args, __args_2)
}

pub unsafe fn make_shared_4538(
    __args: *const ValueType,
    __args_2: *const bool,
    __args_3: *const SharedFlag,
) -> shared_ptr_tuple_ValueType_bool_SharedFlag {
    allocate_shared_532f(rt::zeroed!(allocator_tuple_ValueType_bool_SharedFlag), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_f24d(
    __args: *const ValueType,
    __args_2: *const SharedFlag,
) -> shared_ptr_tuple_ValueType_SharedFlag {
    allocate_shared_c9af(rt::zeroed!(allocator_tuple_ValueType_SharedFlag), __args, __args_2)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_946b0(
    __args: *mut testing_OnceAction_fn_b5201,
) -> __Cr_shared_ptr_OnceAction_fn_b79a1 {
    allocate_shared_OnceAction_fn_7e5a(rt::zeroed!(__Cr_allocator_OnceAction_fn_12dd2), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_4b418(
    __args: *mut testing_OnceAction_fn_5842d,
) -> __Cr_shared_ptr_OnceAction_fn_f22f2 {
    allocate_shared_OnceAction_fn_8604(rt::zeroed!(__Cr_allocator_OnceAction_fn_01d1c), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_44c25(
    __args: *mut testing_OnceAction_fn_9f2f6,
) -> __Cr_shared_ptr_OnceAction_fn_89df8 {
    allocate_shared_OnceAction_fn_9616(rt::zeroed!(__Cr_allocator_OnceAction_fn_c1490), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_45348(
    __args: *mut testing_OnceAction_fn_0502b,
) -> __Cr_shared_ptr_OnceAction_fn_fc157 {
    allocate_shared_OnceAction_fn_d057(rt::zeroed!(__Cr_allocator_OnceAction_fn_9d6ef), __args)
}

pub unsafe fn make_shared_eb84(
    __args: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
) -> shared_ptr_027c {
    allocate_shared_0a97(rt::zeroed!(allocator_4941), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ef07c(
    __args: *mut testing_OnceAction_fn_4c147,
) -> __Cr_shared_ptr_OnceAction_fn_a7ddf {
    allocate_shared_OnceAction_fn_4db1(rt::zeroed!(__Cr_allocator_OnceAction_fn_55b5d), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_a3b1e(
    __args: *mut testing_OnceAction_fn_4ad44,
) -> __Cr_shared_ptr_OnceAction_fn_02670 {
    allocate_shared_OnceAction_fn_2d80(rt::zeroed!(__Cr_allocator_OnceAction_fn_545b0), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_ed03a(
    __args: *mut testing_OnceAction_fn_a9deb,
) -> __Cr_shared_ptr_OnceAction_fn_b649f {
    allocate_shared_OnceAction_fn_e9e0(rt::zeroed!(__Cr_allocator_OnceAction_fn_9b26a), __args)
}

pub unsafe fn make_shared_71e9(
    __args: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> shared_ptr_a558 {
    allocate_shared_17da(rt::zeroed!(allocator_e963), __args)
}

pub unsafe fn __Cr_make_shared_OnceAction_fn_OnceAction_fn_0_OnceAction_fn_ref_684_2be08(
    __args: *mut testing_OnceAction_fn_b2a95,
) -> __Cr_shared_ptr_OnceAction_fn_5608c {
    allocate_shared_OnceAction_fn_2470(rt::zeroed!(__Cr_allocator_OnceAction_fn_8c7c9), __args)
}

pub unsafe fn make_shared_OnceImpl_usize_OnceImpl_usize_0(
    __args: *mut ReturnAction_i32_OnceImpl_usize,
) -> shared_ptr_OnceImpl_usize {
    allocate_shared_OnceImpl_usize_5ada(rt::zeroed!(allocator_OnceImpl_usize), __args)
}

pub unsafe fn make_shared_DeleteNative_0() -> shared_ptr_DeleteNative {
    allocate_shared_DeleteNative_fb0c(rt::zeroed!(allocator_DeleteNative))
}

pub unsafe fn make_shared_1d71(__args: *mut *mut MockPlatform) -> shared_ptr_MockForegroundTaskRunner {
    allocate_shared_a87c(rt::zeroed!(allocator_MockForegroundTaskRunner), __args)
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_eb3eb() -> __Cr_shared_ptr_MockTaskRunner_2bf43 {
    allocate_shared_MockTaskRunner_d34b(rt::zeroed!(__Cr_allocator_MockTaskRunner_f73bf))
}

pub unsafe fn make_shared_DeleteCounter_i32_ptr_0(__args: *mut *mut i32) -> shared_ptr_DeleteCounter {
    allocate_shared_DeleteCounter_2c95(rt::zeroed!(allocator_DeleteCounter), __args)
}

pub unsafe fn make_shared_WithSharedManagedTag_i32_0(__args: *mut i32) -> shared_ptr_WithSharedManagedTag {
    allocate_shared_7157(rt::zeroed!(allocator_WithSharedManagedTag), __args)
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_d0799() -> __Cr_shared_ptr_MockTaskRunner_afe52 {
    allocate_shared_MockTaskRunner_6849(rt::zeroed!(__Cr_allocator_MockTaskRunner_78e73))
}

pub unsafe fn make_shared_CompileResolver_d169(
    __args: *mut *mut CompilationStatus,
    __args_2: *mut *mut string,
    __args_3: *mut *mut Isolate,
    __args_4: *mut *mut CppGCManaged_NativeModule_Ptr,
) -> shared_ptr_CompileResolver {
    allocate_shared_CompileResolver_1fd3(rt::zeroed!(allocator_CompileResolver), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_faca2() -> __Cr_shared_ptr_MockTaskRunner_25db2 {
    allocate_shared_MockTaskRunner_221a(rt::zeroed!(__Cr_allocator_MockTaskRunner_dc469))
}

pub unsafe fn __Cr_make_shared_MockTaskRunner_0_684_9262b() -> __Cr_shared_ptr_MockTaskRunner_6fa75 {
    allocate_shared_MockTaskRunner_8209(rt::zeroed!(__Cr_allocator_MockTaskRunner_70191))
}

pub unsafe fn make_shared_TestResolver_atomic_i32_ptr_0(
    __args: *mut *mut atomic_i32,
) -> __Cr_shared_ptr_TestResolver_08547 {
    allocate_shared_TestResolver_a795(rt::zeroed!(__Cr_allocator_TestResolver_e0773), __args)
}

pub unsafe fn make_shared_TestResolver_8dca(
    __args: *mut *mut Isolate,
    __args_2: *mut *mut CompilationState,
    __args_3: *mut *mut string,
    __args_4: *mut *mut Handle_WasmModuleObject,
) -> __Cr_shared_ptr_TestResolver_242a3 {
    allocate_shared_TestResolver_d474(
        rt::zeroed!(__Cr_allocator_TestResolver_5deff),
        __args,
        __args_2,
        __args_3,
        __args_4,
    )
}

pub unsafe fn make_shared_EmptyResolver_0() -> shared_ptr_EmptyResolver {
    allocate_shared_EmptyResolver_efc5(rt::zeroed!(allocator_EmptyResolver))
}

pub unsafe fn make_shared_MetricsRecorder_0() -> shared_ptr_MetricsRecorder {
    allocate_shared_MetricsRecorder_d7cf(rt::zeroed!(allocator_MetricsRecorder))
}

pub unsafe fn make_shared_TestResolver_0() -> __Cr_shared_ptr_TestResolver_e97b3 {
    allocate_shared_TestResolver_dd45(rt::zeroed!(__Cr_allocator_TestResolver_fa028))
}

pub unsafe fn make_shared_DefaultJobState_c79a(
    __args: *mut *mut DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_JobTest_9c28a,
    __args_3: *mut TaskPriority,
    __args_4: *const usize,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_1437(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_DefaultJobState_6919(
    __args: *mut *mut DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_JobTest_0eb16,
    __args_3: *mut TaskPriority,
    __args_4: *const usize,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_bc14(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_DefaultJobState_d39a(
    __args: *mut *mut DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_JobTest_61dc3,
    __args_3: *mut TaskPriority,
    __args_4: *const usize,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_b142(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_DefaultJobState_b1f5(
    __args: *mut *mut DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_JobTest_dd431,
    __args_3: *mut TaskPriority,
    __args_4: *const usize,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_d48b(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_DefaultJobState_f8fa(
    __args: *mut *mut DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_JobTest_276e7,
    __args_3: *mut TaskPriority,
    __args_4: *const usize,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_4fde(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_DefaultJobState_a1bd(
    __args: *mut *mut DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_JobTest_7f568,
    __args_3: *mut TaskPriority,
    __args_4: *mut i32,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_5ac3(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_DefaultJobState_45f6(
    __args: *mut *mut DefaultPlatform,
    __args_2: *mut __Cr_unique_ptr_JobTest_05ebb,
    __args_3: *mut TaskPriority,
    __args_4: *mut i32,
) -> shared_ptr_DefaultJobState {
    allocate_shared_DefaultJobState_296e(rt::zeroed!(allocator_DefaultJobState), __args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn op_eq___shared_imp___shared_imp(__x: shared_ptr___shared_imp, __y: shared_ptr___shared_imp) -> bool {
    __x.get() == __y.get()
}

#[inline]
pub unsafe fn op_eq_const_WasmModule(__x: shared_ptr_const_WasmModule, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_WasmStreaming(__x: shared_ptr_WasmStreaming, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_WasmWrapperHandle(__x: shared_ptr_WasmWrapperHandle, p2: *mut rt::c_void) -> bool { !__x.to_bool() }
