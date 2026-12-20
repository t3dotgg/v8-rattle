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

use crate::lib::absl::functional::function_ref::{FunctionRef, FunctionRef_3, FunctionRef_4};
use crate::lib::absl::functional::internal::function_ref::VoidPtr;
use crate::lib::string_view::string_view;
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::api::api::RetryCustomAllocateClosure;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::CreateArgumentsType;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::WaitUntilCompilationJobsDoneClosure;
use crate::src::copies::lib::absl::functional::internal::function_ref::{
    invoke_object_plain_allocate_external_backing_store_closure, invoke_object_plain_allocate_raw_slow_path_closure,
    invoke_object_plain_base_page, invoke_object_plain_block_index,
    invoke_object_plain_build_call_known_js_function_closure,
    invoke_object_plain_build_call_known_js_function_closure_2,
    invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_branch_result,
    invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_reduce_result,
    invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_reduce_result_2,
    invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_branch_result,
    invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_reduce_result,
    invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_reduce_result_2,
    invoke_object_plain_build_float64_sign_closure, invoke_object_plain_build_float64_sign_closure_2,
    invoke_object_plain_build_float64_sign_closure_3, invoke_object_plain_build_float64_sign_closure_4,
    invoke_object_plain_build_float64_sign_closure_5, invoke_object_plain_build_float64_sign_closure_6,
    invoke_object_plain_build_float64_sign_closure_7, invoke_object_plain_build_float64_sign_closure_8,
    invoke_object_plain_build_for_of_next_fallback_closure_branch_result,
    invoke_object_plain_build_for_of_next_fallback_closure_reduce_result,
    invoke_object_plain_build_for_of_next_fallback_closure_reduce_result_2,
    invoke_object_plain_build_int32_max_closure, invoke_object_plain_build_int32_max_closure_2,
    invoke_object_plain_build_int32_max_closure_3, invoke_object_plain_build_int32_max_closure_4,
    invoke_object_plain_build_int32_min_closure, invoke_object_plain_build_int32_min_closure_2,
    invoke_object_plain_build_int32_min_closure_3, invoke_object_plain_build_int32_min_closure_4,
    invoke_object_plain_build_int32_sign_closure, invoke_object_plain_build_int32_sign_closure_2,
    invoke_object_plain_build_int32_sign_closure_3, invoke_object_plain_build_int32_sign_closure_4,
    invoke_object_plain_build_int32_sign_closure_5, invoke_object_plain_build_int32_sign_closure_6,
    invoke_object_plain_build_int32_sign_closure_7, invoke_object_plain_build_int32_sign_closure_8,
    invoke_object_plain_build_virtual_arguments_object_closure_branch_result,
    invoke_object_plain_build_virtual_arguments_object_closure_branch_result_2,
    invoke_object_plain_build_virtual_arguments_object_closure_branch_result_3,
    invoke_object_plain_build_virtual_arguments_object_closure_reduce_result,
    invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_2,
    invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_3,
    invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_4,
    invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_5,
    invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_6,
    invoke_object_plain_build_wasm_stack_entry_wrapper_closure,
    invoke_object_plain_build_wasm_stack_entry_wrapper_closure_2, invoke_object_plain_collect_garbage_closure,
    invoke_object_plain_collect_garbage_for_testing_closure, invoke_object_plain_collect_garbage_with_retry_closure,
    invoke_object_plain_cont_bind_closure, invoke_object_plain_erase_if_closure,
    invoke_object_plain_execute_background_thread_while_parked_closure,
    invoke_object_plain_execute_background_thread_while_parked_closure_2,
    invoke_object_plain_execute_main_thread_while_parked_closure,
    invoke_object_plain_execute_main_thread_while_parked_closure_2,
    invoke_object_plain_execute_main_thread_while_parked_closure_3,
    invoke_object_plain_execute_main_thread_while_parked_closure_4, invoke_object_plain_execute_while_parked_closure,
    invoke_object_plain_execute_while_parked_closure_2, invoke_object_plain_execute_while_parked_closure_3,
    invoke_object_plain_execute_while_parked_closure_4, invoke_object_plain_execute_while_parked_closure_5,
    invoke_object_plain_execute_while_parked_closure_6, invoke_object_plain_execute_while_parked_closure_7,
    invoke_object_plain_execute_while_parked_closure_8, invoke_object_plain_finalize_garbage_collection_closure,
    invoke_object_plain_get_buffer_size_and_alignment_for_closure,
    invoke_object_plain_get_buffer_size_and_alignment_for_closure_2, invoke_object_plain_hash_eq_hash,
    invoke_object_plain_hash_eq_hash_10, invoke_object_plain_hash_eq_hash_100, invoke_object_plain_hash_eq_hash_101,
    invoke_object_plain_hash_eq_hash_102, invoke_object_plain_hash_eq_hash_103, invoke_object_plain_hash_eq_hash_104,
    invoke_object_plain_hash_eq_hash_105, invoke_object_plain_hash_eq_hash_106, invoke_object_plain_hash_eq_hash_107,
    invoke_object_plain_hash_eq_hash_108, invoke_object_plain_hash_eq_hash_109, invoke_object_plain_hash_eq_hash_11,
    invoke_object_plain_hash_eq_hash_110, invoke_object_plain_hash_eq_hash_111, invoke_object_plain_hash_eq_hash_112,
    invoke_object_plain_hash_eq_hash_113, invoke_object_plain_hash_eq_hash_114, invoke_object_plain_hash_eq_hash_115,
    invoke_object_plain_hash_eq_hash_116, invoke_object_plain_hash_eq_hash_117, invoke_object_plain_hash_eq_hash_118,
    invoke_object_plain_hash_eq_hash_119, invoke_object_plain_hash_eq_hash_12, invoke_object_plain_hash_eq_hash_120,
    invoke_object_plain_hash_eq_hash_121, invoke_object_plain_hash_eq_hash_122, invoke_object_plain_hash_eq_hash_123,
    invoke_object_plain_hash_eq_hash_124, invoke_object_plain_hash_eq_hash_125, invoke_object_plain_hash_eq_hash_126,
    invoke_object_plain_hash_eq_hash_127, invoke_object_plain_hash_eq_hash_128, invoke_object_plain_hash_eq_hash_129,
    invoke_object_plain_hash_eq_hash_13, invoke_object_plain_hash_eq_hash_130, invoke_object_plain_hash_eq_hash_131,
    invoke_object_plain_hash_eq_hash_132, invoke_object_plain_hash_eq_hash_133, invoke_object_plain_hash_eq_hash_134,
    invoke_object_plain_hash_eq_hash_135, invoke_object_plain_hash_eq_hash_136, invoke_object_plain_hash_eq_hash_137,
    invoke_object_plain_hash_eq_hash_138, invoke_object_plain_hash_eq_hash_139, invoke_object_plain_hash_eq_hash_14,
    invoke_object_plain_hash_eq_hash_140, invoke_object_plain_hash_eq_hash_141, invoke_object_plain_hash_eq_hash_142,
    invoke_object_plain_hash_eq_hash_143, invoke_object_plain_hash_eq_hash_144, invoke_object_plain_hash_eq_hash_145,
    invoke_object_plain_hash_eq_hash_146, invoke_object_plain_hash_eq_hash_147, invoke_object_plain_hash_eq_hash_148,
    invoke_object_plain_hash_eq_hash_149, invoke_object_plain_hash_eq_hash_15, invoke_object_plain_hash_eq_hash_150,
    invoke_object_plain_hash_eq_hash_151, invoke_object_plain_hash_eq_hash_152, invoke_object_plain_hash_eq_hash_153,
    invoke_object_plain_hash_eq_hash_154, invoke_object_plain_hash_eq_hash_155, invoke_object_plain_hash_eq_hash_156,
    invoke_object_plain_hash_eq_hash_157, invoke_object_plain_hash_eq_hash_158, invoke_object_plain_hash_eq_hash_159,
    invoke_object_plain_hash_eq_hash_16, invoke_object_plain_hash_eq_hash_160, invoke_object_plain_hash_eq_hash_161,
    invoke_object_plain_hash_eq_hash_162, invoke_object_plain_hash_eq_hash_163, invoke_object_plain_hash_eq_hash_164,
    invoke_object_plain_hash_eq_hash_165, invoke_object_plain_hash_eq_hash_166, invoke_object_plain_hash_eq_hash_167,
    invoke_object_plain_hash_eq_hash_168, invoke_object_plain_hash_eq_hash_169, invoke_object_plain_hash_eq_hash_17,
    invoke_object_plain_hash_eq_hash_170, invoke_object_plain_hash_eq_hash_171, invoke_object_plain_hash_eq_hash_172,
    invoke_object_plain_hash_eq_hash_173, invoke_object_plain_hash_eq_hash_174, invoke_object_plain_hash_eq_hash_175,
    invoke_object_plain_hash_eq_hash_176, invoke_object_plain_hash_eq_hash_177, invoke_object_plain_hash_eq_hash_178,
    invoke_object_plain_hash_eq_hash_179, invoke_object_plain_hash_eq_hash_18, invoke_object_plain_hash_eq_hash_180,
    invoke_object_plain_hash_eq_hash_181, invoke_object_plain_hash_eq_hash_182, invoke_object_plain_hash_eq_hash_183,
    invoke_object_plain_hash_eq_hash_184, invoke_object_plain_hash_eq_hash_185, invoke_object_plain_hash_eq_hash_186,
    invoke_object_plain_hash_eq_hash_187, invoke_object_plain_hash_eq_hash_188, invoke_object_plain_hash_eq_hash_189,
    invoke_object_plain_hash_eq_hash_19, invoke_object_plain_hash_eq_hash_190, invoke_object_plain_hash_eq_hash_191,
    invoke_object_plain_hash_eq_hash_192, invoke_object_plain_hash_eq_hash_193, invoke_object_plain_hash_eq_hash_194,
    invoke_object_plain_hash_eq_hash_195, invoke_object_plain_hash_eq_hash_196, invoke_object_plain_hash_eq_hash_197,
    invoke_object_plain_hash_eq_hash_198, invoke_object_plain_hash_eq_hash_199, invoke_object_plain_hash_eq_hash_2,
    invoke_object_plain_hash_eq_hash_20, invoke_object_plain_hash_eq_hash_200, invoke_object_plain_hash_eq_hash_201,
    invoke_object_plain_hash_eq_hash_202, invoke_object_plain_hash_eq_hash_203, invoke_object_plain_hash_eq_hash_204,
    invoke_object_plain_hash_eq_hash_205, invoke_object_plain_hash_eq_hash_206, invoke_object_plain_hash_eq_hash_207,
    invoke_object_plain_hash_eq_hash_208, invoke_object_plain_hash_eq_hash_209, invoke_object_plain_hash_eq_hash_21,
    invoke_object_plain_hash_eq_hash_210, invoke_object_plain_hash_eq_hash_211, invoke_object_plain_hash_eq_hash_212,
    invoke_object_plain_hash_eq_hash_213, invoke_object_plain_hash_eq_hash_214, invoke_object_plain_hash_eq_hash_215,
    invoke_object_plain_hash_eq_hash_216, invoke_object_plain_hash_eq_hash_217, invoke_object_plain_hash_eq_hash_218,
    invoke_object_plain_hash_eq_hash_219, invoke_object_plain_hash_eq_hash_22, invoke_object_plain_hash_eq_hash_220,
    invoke_object_plain_hash_eq_hash_221, invoke_object_plain_hash_eq_hash_222, invoke_object_plain_hash_eq_hash_223,
    invoke_object_plain_hash_eq_hash_224, invoke_object_plain_hash_eq_hash_225, invoke_object_plain_hash_eq_hash_226,
    invoke_object_plain_hash_eq_hash_227, invoke_object_plain_hash_eq_hash_228, invoke_object_plain_hash_eq_hash_229,
    invoke_object_plain_hash_eq_hash_23, invoke_object_plain_hash_eq_hash_230, invoke_object_plain_hash_eq_hash_231,
    invoke_object_plain_hash_eq_hash_232, invoke_object_plain_hash_eq_hash_233, invoke_object_plain_hash_eq_hash_234,
    invoke_object_plain_hash_eq_hash_235, invoke_object_plain_hash_eq_hash_236, invoke_object_plain_hash_eq_hash_237,
    invoke_object_plain_hash_eq_hash_238, invoke_object_plain_hash_eq_hash_239, invoke_object_plain_hash_eq_hash_24,
    invoke_object_plain_hash_eq_hash_240, invoke_object_plain_hash_eq_hash_241, invoke_object_plain_hash_eq_hash_242,
    invoke_object_plain_hash_eq_hash_243, invoke_object_plain_hash_eq_hash_244, invoke_object_plain_hash_eq_hash_245,
    invoke_object_plain_hash_eq_hash_246, invoke_object_plain_hash_eq_hash_247, invoke_object_plain_hash_eq_hash_248,
    invoke_object_plain_hash_eq_hash_249, invoke_object_plain_hash_eq_hash_25, invoke_object_plain_hash_eq_hash_250,
    invoke_object_plain_hash_eq_hash_251, invoke_object_plain_hash_eq_hash_252, invoke_object_plain_hash_eq_hash_253,
    invoke_object_plain_hash_eq_hash_254, invoke_object_plain_hash_eq_hash_255, invoke_object_plain_hash_eq_hash_256,
    invoke_object_plain_hash_eq_hash_257, invoke_object_plain_hash_eq_hash_258, invoke_object_plain_hash_eq_hash_259,
    invoke_object_plain_hash_eq_hash_26, invoke_object_plain_hash_eq_hash_260, invoke_object_plain_hash_eq_hash_261,
    invoke_object_plain_hash_eq_hash_262, invoke_object_plain_hash_eq_hash_263, invoke_object_plain_hash_eq_hash_264,
    invoke_object_plain_hash_eq_hash_265, invoke_object_plain_hash_eq_hash_266, invoke_object_plain_hash_eq_hash_267,
    invoke_object_plain_hash_eq_hash_268, invoke_object_plain_hash_eq_hash_269, invoke_object_plain_hash_eq_hash_27,
    invoke_object_plain_hash_eq_hash_270, invoke_object_plain_hash_eq_hash_271, invoke_object_plain_hash_eq_hash_272,
    invoke_object_plain_hash_eq_hash_273, invoke_object_plain_hash_eq_hash_274, invoke_object_plain_hash_eq_hash_275,
    invoke_object_plain_hash_eq_hash_276, invoke_object_plain_hash_eq_hash_277, invoke_object_plain_hash_eq_hash_278,
    invoke_object_plain_hash_eq_hash_279, invoke_object_plain_hash_eq_hash_28, invoke_object_plain_hash_eq_hash_280,
    invoke_object_plain_hash_eq_hash_281, invoke_object_plain_hash_eq_hash_282, invoke_object_plain_hash_eq_hash_283,
    invoke_object_plain_hash_eq_hash_284, invoke_object_plain_hash_eq_hash_285, invoke_object_plain_hash_eq_hash_286,
    invoke_object_plain_hash_eq_hash_287, invoke_object_plain_hash_eq_hash_288, invoke_object_plain_hash_eq_hash_289,
    invoke_object_plain_hash_eq_hash_29, invoke_object_plain_hash_eq_hash_290, invoke_object_plain_hash_eq_hash_291,
    invoke_object_plain_hash_eq_hash_292, invoke_object_plain_hash_eq_hash_293, invoke_object_plain_hash_eq_hash_294,
    invoke_object_plain_hash_eq_hash_295, invoke_object_plain_hash_eq_hash_296, invoke_object_plain_hash_eq_hash_297,
    invoke_object_plain_hash_eq_hash_298, invoke_object_plain_hash_eq_hash_299, invoke_object_plain_hash_eq_hash_3,
    invoke_object_plain_hash_eq_hash_30, invoke_object_plain_hash_eq_hash_300, invoke_object_plain_hash_eq_hash_301,
    invoke_object_plain_hash_eq_hash_302, invoke_object_plain_hash_eq_hash_303, invoke_object_plain_hash_eq_hash_304,
    invoke_object_plain_hash_eq_hash_305, invoke_object_plain_hash_eq_hash_306, invoke_object_plain_hash_eq_hash_307,
    invoke_object_plain_hash_eq_hash_308, invoke_object_plain_hash_eq_hash_309, invoke_object_plain_hash_eq_hash_31,
    invoke_object_plain_hash_eq_hash_310, invoke_object_plain_hash_eq_hash_311, invoke_object_plain_hash_eq_hash_312,
    invoke_object_plain_hash_eq_hash_313, invoke_object_plain_hash_eq_hash_314, invoke_object_plain_hash_eq_hash_315,
    invoke_object_plain_hash_eq_hash_316, invoke_object_plain_hash_eq_hash_317, invoke_object_plain_hash_eq_hash_318,
    invoke_object_plain_hash_eq_hash_319, invoke_object_plain_hash_eq_hash_32, invoke_object_plain_hash_eq_hash_320,
    invoke_object_plain_hash_eq_hash_321, invoke_object_plain_hash_eq_hash_322, invoke_object_plain_hash_eq_hash_323,
    invoke_object_plain_hash_eq_hash_324, invoke_object_plain_hash_eq_hash_325, invoke_object_plain_hash_eq_hash_326,
    invoke_object_plain_hash_eq_hash_327, invoke_object_plain_hash_eq_hash_328, invoke_object_plain_hash_eq_hash_329,
    invoke_object_plain_hash_eq_hash_33, invoke_object_plain_hash_eq_hash_330, invoke_object_plain_hash_eq_hash_331,
    invoke_object_plain_hash_eq_hash_332, invoke_object_plain_hash_eq_hash_333, invoke_object_plain_hash_eq_hash_334,
    invoke_object_plain_hash_eq_hash_335, invoke_object_plain_hash_eq_hash_336, invoke_object_plain_hash_eq_hash_337,
    invoke_object_plain_hash_eq_hash_338, invoke_object_plain_hash_eq_hash_339, invoke_object_plain_hash_eq_hash_34,
    invoke_object_plain_hash_eq_hash_340, invoke_object_plain_hash_eq_hash_341, invoke_object_plain_hash_eq_hash_342,
    invoke_object_plain_hash_eq_hash_343, invoke_object_plain_hash_eq_hash_344, invoke_object_plain_hash_eq_hash_345,
    invoke_object_plain_hash_eq_hash_346, invoke_object_plain_hash_eq_hash_347, invoke_object_plain_hash_eq_hash_348,
    invoke_object_plain_hash_eq_hash_349, invoke_object_plain_hash_eq_hash_35, invoke_object_plain_hash_eq_hash_350,
    invoke_object_plain_hash_eq_hash_351, invoke_object_plain_hash_eq_hash_352, invoke_object_plain_hash_eq_hash_353,
    invoke_object_plain_hash_eq_hash_354, invoke_object_plain_hash_eq_hash_355, invoke_object_plain_hash_eq_hash_356,
    invoke_object_plain_hash_eq_hash_357, invoke_object_plain_hash_eq_hash_358, invoke_object_plain_hash_eq_hash_359,
    invoke_object_plain_hash_eq_hash_36, invoke_object_plain_hash_eq_hash_360, invoke_object_plain_hash_eq_hash_361,
    invoke_object_plain_hash_eq_hash_362, invoke_object_plain_hash_eq_hash_363, invoke_object_plain_hash_eq_hash_364,
    invoke_object_plain_hash_eq_hash_365, invoke_object_plain_hash_eq_hash_366, invoke_object_plain_hash_eq_hash_367,
    invoke_object_plain_hash_eq_hash_368, invoke_object_plain_hash_eq_hash_369, invoke_object_plain_hash_eq_hash_37,
    invoke_object_plain_hash_eq_hash_370, invoke_object_plain_hash_eq_hash_371, invoke_object_plain_hash_eq_hash_372,
    invoke_object_plain_hash_eq_hash_373, invoke_object_plain_hash_eq_hash_374, invoke_object_plain_hash_eq_hash_375,
    invoke_object_plain_hash_eq_hash_376, invoke_object_plain_hash_eq_hash_377, invoke_object_plain_hash_eq_hash_378,
    invoke_object_plain_hash_eq_hash_379, invoke_object_plain_hash_eq_hash_38, invoke_object_plain_hash_eq_hash_380,
    invoke_object_plain_hash_eq_hash_381, invoke_object_plain_hash_eq_hash_382, invoke_object_plain_hash_eq_hash_383,
    invoke_object_plain_hash_eq_hash_384, invoke_object_plain_hash_eq_hash_385, invoke_object_plain_hash_eq_hash_386,
    invoke_object_plain_hash_eq_hash_387, invoke_object_plain_hash_eq_hash_388, invoke_object_plain_hash_eq_hash_389,
    invoke_object_plain_hash_eq_hash_39, invoke_object_plain_hash_eq_hash_390, invoke_object_plain_hash_eq_hash_391,
    invoke_object_plain_hash_eq_hash_392, invoke_object_plain_hash_eq_hash_393, invoke_object_plain_hash_eq_hash_394,
    invoke_object_plain_hash_eq_hash_395, invoke_object_plain_hash_eq_hash_396, invoke_object_plain_hash_eq_hash_397,
    invoke_object_plain_hash_eq_hash_398, invoke_object_plain_hash_eq_hash_399, invoke_object_plain_hash_eq_hash_4,
    invoke_object_plain_hash_eq_hash_40, invoke_object_plain_hash_eq_hash_41, invoke_object_plain_hash_eq_hash_42,
    invoke_object_plain_hash_eq_hash_43, invoke_object_plain_hash_eq_hash_44, invoke_object_plain_hash_eq_hash_45,
    invoke_object_plain_hash_eq_hash_46, invoke_object_plain_hash_eq_hash_47, invoke_object_plain_hash_eq_hash_48,
    invoke_object_plain_hash_eq_hash_49, invoke_object_plain_hash_eq_hash_5, invoke_object_plain_hash_eq_hash_50,
    invoke_object_plain_hash_eq_hash_51, invoke_object_plain_hash_eq_hash_52, invoke_object_plain_hash_eq_hash_53,
    invoke_object_plain_hash_eq_hash_54, invoke_object_plain_hash_eq_hash_55, invoke_object_plain_hash_eq_hash_56,
    invoke_object_plain_hash_eq_hash_57, invoke_object_plain_hash_eq_hash_58, invoke_object_plain_hash_eq_hash_59,
    invoke_object_plain_hash_eq_hash_6, invoke_object_plain_hash_eq_hash_60, invoke_object_plain_hash_eq_hash_61,
    invoke_object_plain_hash_eq_hash_62, invoke_object_plain_hash_eq_hash_63, invoke_object_plain_hash_eq_hash_64,
    invoke_object_plain_hash_eq_hash_65, invoke_object_plain_hash_eq_hash_66, invoke_object_plain_hash_eq_hash_67,
    invoke_object_plain_hash_eq_hash_68, invoke_object_plain_hash_eq_hash_69, invoke_object_plain_hash_eq_hash_7,
    invoke_object_plain_hash_eq_hash_70, invoke_object_plain_hash_eq_hash_71, invoke_object_plain_hash_eq_hash_72,
    invoke_object_plain_hash_eq_hash_73, invoke_object_plain_hash_eq_hash_74, invoke_object_plain_hash_eq_hash_75,
    invoke_object_plain_hash_eq_hash_76, invoke_object_plain_hash_eq_hash_77, invoke_object_plain_hash_eq_hash_78,
    invoke_object_plain_hash_eq_hash_79, invoke_object_plain_hash_eq_hash_8, invoke_object_plain_hash_eq_hash_80,
    invoke_object_plain_hash_eq_hash_81, invoke_object_plain_hash_eq_hash_82, invoke_object_plain_hash_eq_hash_83,
    invoke_object_plain_hash_eq_hash_84, invoke_object_plain_hash_eq_hash_85, invoke_object_plain_hash_eq_hash_86,
    invoke_object_plain_hash_eq_hash_87, invoke_object_plain_hash_eq_hash_88, invoke_object_plain_hash_eq_hash_89,
    invoke_object_plain_hash_eq_hash_9, invoke_object_plain_hash_eq_hash_90, invoke_object_plain_hash_eq_hash_91,
    invoke_object_plain_hash_eq_hash_92, invoke_object_plain_hash_eq_hash_93, invoke_object_plain_hash_eq_hash_94,
    invoke_object_plain_hash_eq_hash_95, invoke_object_plain_hash_eq_hash_96, invoke_object_plain_hash_eq_hash_97,
    invoke_object_plain_hash_eq_hash_98, invoke_object_plain_hash_eq_hash_99, invoke_object_plain_i32,
    invoke_object_plain_iterate_pointers_for_testing_closure, invoke_object_plain_iterate_wasm_fx_roots_closure,
    invoke_object_plain_maglev_graph_builder_closure, invoke_object_plain_maglev_graph_builder_closure_2,
    invoke_object_plain_mark_reachable_objects_closure, invoke_object_plain_memory_address,
    invoke_object_plain_mutable_page, invoke_object_plain_new_js_dispatch_handle_closure,
    invoke_object_plain_new_js_dispatch_handle_closure_2, invoke_object_plain_new_native_module_closure,
    invoke_object_plain_none, invoke_object_plain_object_field, invoke_object_plain_object_hasher,
    invoke_object_plain_object_hasher_2, invoke_object_plain_object_hasher_3, invoke_object_plain_object_hasher_4,
    invoke_object_plain_object_hasher_5, invoke_object_plain_object_hasher_6, invoke_object_plain_op_index_hash,
    invoke_object_plain_op_index_pair, invoke_object_plain_out_of_line_allocate_impl_closure,
    invoke_object_plain_out_of_line_allocate_impl_closure_2, invoke_object_plain_query_objects_closure,
    invoke_object_plain_remove_peeled_body_values_from_backedge_knas_closure, invoke_object_plain_resume_closure,
    invoke_object_plain_resume_handler_closure, invoke_object_plain_retry_custom_allocate_closure,
    invoke_object_plain_skip_until_bit_in_table_closure, invoke_object_plain_skip_until_one_of_masked3_closure,
    invoke_object_plain_sleep_in_safepoint_closure, invoke_object_plain_string, invoke_object_plain_string_hash,
    invoke_object_plain_suspend_closure, invoke_object_plain_suspend_closure_2, invoke_object_plain_switch_closure,
    invoke_object_plain_take_snapshot_closure, invoke_object_plain_try_allocate_and_partially_commit_memory_closure,
    invoke_object_plain_try_allocate_and_partially_commit_memory_closure_2,
    invoke_object_plain_try_build_element_access_on_string_closure_branch_result,
    invoke_object_plain_try_build_element_access_on_string_closure_reduce_result,
    invoke_object_plain_try_build_element_access_on_string_closure_reduce_result_2,
    invoke_object_plain_try_build_element_access_on_typed_array_closure_branch_result,
    invoke_object_plain_try_build_element_access_on_typed_array_closure_reduce_result,
    invoke_object_plain_try_build_element_access_on_typed_array_closure_reduce_result_2,
    invoke_object_plain_try_build_named_access_closure, invoke_object_plain_try_build_named_access_closure_2,
    invoke_object_plain_try_build_named_access_closure_3, invoke_object_plain_try_build_named_access_closure_4,
    invoke_object_plain_try_build_named_access_closure_5, invoke_object_plain_try_build_named_access_closure_6,
    invoke_object_plain_try_build_named_access_closure_7,
    invoke_object_plain_try_build_new_cons_string_closure_branch_result,
    invoke_object_plain_try_build_new_cons_string_closure_branch_result_2,
    invoke_object_plain_try_build_new_cons_string_closure_reduce_result,
    invoke_object_plain_try_build_new_cons_string_closure_reduce_result_2,
    invoke_object_plain_try_build_new_cons_string_closure_reduce_result_3,
    invoke_object_plain_try_build_new_cons_string_closure_reduce_result_4,
    invoke_object_plain_try_build_proxy_property_access_closure_branch_result,
    invoke_object_plain_try_build_proxy_property_access_closure_branch_result_2,
    invoke_object_plain_try_build_proxy_property_access_closure_branch_result_3,
    invoke_object_plain_try_build_proxy_property_access_closure_reduce_result,
    invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_2,
    invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_3,
    invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_4,
    invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_5,
    invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_6,
    invoke_object_plain_try_reduce_array_for_each_closure_eager_deopt_frame_scope,
    invoke_object_plain_try_reduce_array_for_each_closure_lazy_deopt_frame_scope,
    invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_branch_result,
    invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_reduce_result,
    invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_reduce_result_2,
    invoke_object_plain_try_reduce_array_map_closure_eager_deopt_frame_scope,
    invoke_object_plain_try_reduce_array_map_closure_lazy_deopt_frame_scope,
    invoke_object_plain_try_reduce_array_map_closure_reduce_result_value_node,
    invoke_object_plain_try_reduce_array_map_closure_reduce_result_void_ptr,
    invoke_object_plain_try_reduce_array_prototype_at_closure,
    invoke_object_plain_try_reduce_array_prototype_at_closure_10,
    invoke_object_plain_try_reduce_array_prototype_at_closure_11,
    invoke_object_plain_try_reduce_array_prototype_at_closure_12,
    invoke_object_plain_try_reduce_array_prototype_at_closure_2,
    invoke_object_plain_try_reduce_array_prototype_at_closure_3,
    invoke_object_plain_try_reduce_array_prototype_at_closure_4,
    invoke_object_plain_try_reduce_array_prototype_at_closure_5,
    invoke_object_plain_try_reduce_array_prototype_at_closure_6,
    invoke_object_plain_try_reduce_array_prototype_at_closure_7,
    invoke_object_plain_try_reduce_array_prototype_at_closure_8,
    invoke_object_plain_try_reduce_array_prototype_at_closure_9,
    invoke_object_plain_try_reduce_collection_iterator_prototype_next_closure,
    invoke_object_plain_try_reduce_construct_array_constructor_closure_branch_result,
    invoke_object_plain_try_reduce_construct_array_constructor_closure_reduce_result,
    invoke_object_plain_try_reduce_construct_array_constructor_closure_reduce_result_2,
    invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_branch_result,
    invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_reduce_result,
    invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_reduce_result_2,
    invoke_object_plain_try_reduce_get_iterator_closure_branch_result,
    invoke_object_plain_try_reduce_get_iterator_closure_branch_result_2,
    invoke_object_plain_try_reduce_get_iterator_closure_reduce_result,
    invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_2,
    invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_3,
    invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_4,
    invoke_object_plain_try_reduce_reflect_get_closure_branch_result,
    invoke_object_plain_try_reduce_reflect_get_closure_reduce_result,
    invoke_object_plain_try_reduce_reflect_get_closure_reduce_result_2,
    invoke_object_plain_try_reduce_reflect_has_closure_branch_result,
    invoke_object_plain_try_reduce_reflect_has_closure_reduce_result,
    invoke_object_plain_try_reduce_reflect_has_closure_reduce_result_2,
    invoke_object_plain_try_reduce_string_prototype_char_at_closure,
    invoke_object_plain_try_reduce_string_prototype_char_at_closure_2,
    invoke_object_plain_try_reduce_string_prototype_char_at_closure_3,
    invoke_object_plain_try_reduce_string_prototype_char_at_closure_4,
    invoke_object_plain_try_reduce_string_prototype_char_code_at_closure,
    invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_2,
    invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_3,
    invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_4,
    invoke_object_plain_try_reduce_string_prototype_code_point_at_closure,
    invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_2,
    invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_3,
    invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_4,
    invoke_object_plain_try_reduce_string_prototype_slice_closure,
    invoke_object_plain_try_reduce_string_prototype_slice_closure_2,
    invoke_object_plain_try_reduce_string_prototype_slice_closure_3,
    invoke_object_plain_try_reduce_string_prototype_slice_closure_4,
    invoke_object_plain_try_reduce_type_of_closure_branch_result,
    invoke_object_plain_try_reduce_type_of_closure_reduce_result,
    invoke_object_plain_try_reduce_type_of_closure_reduce_result_2,
    invoke_object_plain_try_with_array_iteration_args_closure,
    invoke_object_plain_try_with_array_iteration_args_closure_2,
    invoke_object_plain_try_with_array_iteration_args_closure_3,
    invoke_object_plain_try_with_array_iteration_args_closure_4,
    invoke_object_plain_try_with_array_iteration_args_closure_5,
    invoke_object_plain_try_with_array_iteration_args_closure_6,
    invoke_object_plain_try_with_array_iteration_args_closure_7,
    invoke_object_plain_try_with_array_iteration_args_closure_8, invoke_object_plain_u32,
    invoke_object_plain_unpack_resume_returns_closure, invoke_object_plain_usize,
    invoke_object_plain_visit_call_closure, invoke_object_plain_visit_define_keyed_own_property_closure,
    invoke_object_plain_visit_local_roots_closure, invoke_object_plain_visit_set_keyed_property_closure,
    invoke_object_plain_visit_set_private_field_closure, invoke_object_plain_wasm_code_pointer,
    invoke_object_plain_write_snapshot_to_disk_after_gc_closure,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccessEraseIfClosure;
use crate::src::execution::isolate::DeinitClosure;
use crate::src::heap::base::stack::IteratePointersForTestingClosure;
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
use crate::src::heap::cppgc_internal::heap::FinalizeGarbageCollectionClosure;
use crate::src::heap::cppgc_internal::marker::VisitLocalRootsClosure;
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocatorOutOfLineAllocateImplClosure, ObjectAllocatorOutOfLineAllocateImplClosure_2,
};
use crate::src::heap::cppgc_js::cpp_heap::CollectGarbageForTestingClosure;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::NewJSDispatchHandleClosure;
use crate::src::heap::heap::{
    AllocateExternalBackingStoreClosure, CollectGarbageWithRetryClosure, HeapCollectGarbageClosure,
    MarkReachableObjectsClosure,
};
use crate::src::heap::heap_allocator::AllocateRawSlowPathClosure;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::local_heap::{
    ExecuteBackgroundThreadWhileParkedClosure, ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure,
    SleepInSafepointClosure,
};
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::parked_scope::{
    ParkedJoinClosure, ParkedMutexGuardClosure, ParkedMutexGuardIfClosure, ParkedWaitClosure,
};
use crate::src::heap::safepoint::{EnterGlobalSafepointScopeClosure, LockMutexClosure};
use crate::src::interpreter::interpreter::ExecuteJobImplClosure;
use crate::src::maglev::maglev_concurrent_dispatcher::AwaitCompileJobsClosure;
use crate::src::maglev::maglev_graph_builder::{
    BuildForOfNextFallbackClosure, BuildForOfNextFallbackClosure_2, BuildForOfNextFallbackClosure_3,
    MaglevGraphBuilder, MaglevGraphBuilderBuildCallKnownJSFunctionClosure,
    MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
    MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2,
    MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure, MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2,
    MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3, MaglevGraphBuilderClosure, MaglevGraphBuilderClosure_2,
    MaglevGraphBuilderTryBuildElementAccessOnStringClosure, MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2,
    MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2,
    MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3, MaglevGraphBuilderTryBuildNewConsStringClosure,
    MaglevGraphBuilderTryBuildNewConsStringClosure_2, MaglevGraphBuilderTryBuildNewConsStringClosure_3,
    MaglevGraphBuilderTryBuildNewConsStringClosure_4, MaglevGraphBuilderTryBuildNewConsStringClosure_5,
    MaglevGraphBuilderTryBuildNewConsStringClosure_6, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    MaglevGraphBuilderTryReduceArrayForEachClosure, MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure, MaglevGraphBuilderTryReduceArrayMapClosure_2,
    MaglevGraphBuilderTryReduceArrayMapClosure_3, MaglevGraphBuilderTryReduceArrayMapClosure_4,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2,
    MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2,
    MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
    MaglevGraphBuilderTryReduceGetIteratorClosure, MaglevGraphBuilderTryReduceGetIteratorClosure_2,
    MaglevGraphBuilderTryReduceGetIteratorClosure_3, MaglevGraphBuilderTryReduceGetIteratorClosure_4,
    MaglevGraphBuilderTryReduceGetIteratorClosure_5, MaglevGraphBuilderTryReduceGetIteratorClosure_6,
    MaglevGraphBuilderTryReduceReflectGetClosure, MaglevGraphBuilderTryReduceReflectGetClosure_2,
    MaglevGraphBuilderTryReduceReflectGetClosure_3, MaglevGraphBuilderTryReduceReflectHasClosure,
    MaglevGraphBuilderTryReduceReflectHasClosure_2, MaglevGraphBuilderTryReduceReflectHasClosure_3,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3, TryBuildNamedAccessClosure,
    TryReduceArrayIteratorForOfNextClosure, TryReduceArrayIteratorForOfNextClosure_2,
    TryReduceArrayIteratorForOfNextClosure_3, TryReduceCollectionIteratorPrototypeNextClosure,
    VisitDefineKeyedOwnPropertyClosure, VisitSetKeyedPropertyClosure, VisitSetPrivateFieldClosure,
};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer, VisitCallClosure};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_loop_peeler::RemovePeeledBodyValuesFromBackedgeKNAsClosure;
use crate::src::maglev::maglev_reducer::{
    BranchBuilder, BranchResult, MaglevReducerBuildFloat64SignClosure, MaglevReducerBuildFloat64SignClosure_2,
    MaglevReducerBuildFloat64SignClosure_3, MaglevReducerBuildFloat64SignClosure_4, MaglevReducerBuildInt32MaxClosure,
    MaglevReducerBuildInt32MaxClosure_2, MaglevReducerBuildInt32MinClosure, MaglevReducerBuildInt32MinClosure_2,
    MaglevReducerBuildInt32SignClosure, MaglevReducerBuildInt32SignClosure_2, MaglevReducerBuildInt32SignClosure_3,
    MaglevReducerBuildInt32SignClosure_4, MaglevReducerTryReduceArrayPrototypeAtClosure,
    MaglevReducerTryReduceArrayPrototypeAtClosure_2, MaglevReducerTryReduceArrayPrototypeAtClosure_3,
    MaglevReducerTryReduceArrayPrototypeAtClosure_4, MaglevReducerTryReduceArrayPrototypeAtClosure_5,
    MaglevReducerTryReduceArrayPrototypeAtClosure_6, MaglevReducerTryReduceStringPrototypeCharAtClosure,
    MaglevReducerTryReduceStringPrototypeCharAtClosure_2, MaglevReducerTryReduceStringPrototypeCharCodeAtClosure,
    MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2, MaglevReducerTryReduceStringPrototypeCodePointAtClosure,
    MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2, MaglevReducerTryReduceStringPrototypeSliceClosure,
    MaglevReducerTryReduceStringPrototypeSliceClosure_2, ReduceResult, TryWithArrayIterationArgsClosure,
    TryWithArrayIterationArgsClosure_2,
};
use crate::src::objects::backing_store::{
    BackingStoreTryAllocateAndPartiallyCommitMemoryClosure, BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
};
use crate::src::objects::objects::ObjectHasher;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::parsing::parser::ParseOnBackgroundClosure;
use crate::src::profiler::heap_profiler::{QueryObjectsClosure, TakeSnapshotClosure, WriteSnapshotToDiskAfterGCClosure};
use crate::src::regexp::x64::regexp_macro_assembler_x64::{SkipUntilBitInTableClosure, SkipUntilOneOfMasked3Closure};
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
use crate::src::snapshot::snapshot::SerializeDeserializeAndVerifyForTestingClosure;
use crate::src::wasm::stacks::{GetBufferSizeAndAlignmentForClosure, IterateWasmFXRootsClosure};
use crate::src::wasm::turboshaft_graph_interface::{
    ContBindClosure, ResumeClosure, ResumeHandlerClosure, TurboshaftGraphBuildingInterfaceSuspendClosure,
    TurboshaftGraphBuildingInterfaceSuspendClosure_2, TurboshaftGraphBuildingInterfaceSwitchClosure,
    UnpackResumeReturnsClosure,
};
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::NewNativeModuleClosure;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey, HashKeyAbort, HashKeyAllocateElementsArray, HashKeyAllocateOp, HashKeyAllocationBlock,
    HashKeyArgumentsElements, HashKeyArgumentsLength, HashKeyAssertInt32, HashKeyAssertPeeled,
    HashKeyAssertRangeFloat64, HashKeyAssertRangeInt32, HashKeyAssumeMap, HashKeyAssumeType, HashKeyAstRawString,
    HashKeyBasePage, HashKeyBasicBlock, HashKeyBasicBlock_2, HashKeyBigIntBinaryOperation, HashKeyBigIntCompare,
    HashKeyBigIntNegate, HashKeyBlock, HashKeyBlockIndex, HashKeyBranchIfFloat64Compare, HashKeyBranchIfFloat64IsHole,
    HashKeyBranchIfFloat64IsUndefinedOrHole, HashKeyBranchIfFloat64ToBooleanTrue,
    HashKeyBranchIfHoleyFloat64ToBooleanTrue, HashKeyBranchIfInt32BitwiseAndNonZero, HashKeyBranchIfInt32Compare,
    HashKeyBranchIfInt32ToBooleanTrue, HashKeyBranchIfIntPtrToBooleanTrue, HashKeyBranchIfJSReceiver,
    HashKeyBranchIfReferenceEqual, HashKeyBranchIfRootConstant, HashKeyBranchIfSmi, HashKeyBranchIfToBooleanTrue,
    HashKeyBranchIfTypedArrayBounds, HashKeyBranchIfUint32Compare, HashKeyBranchIfUndefinedOrNull,
    HashKeyBranchIfUndetectable, HashKeyBuiltinStringFromCharCode, HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt,
    HashKeyCall, HashKeyCallBuiltin, HashKeyCallForwardVarargs, HashKeyCallKnownApiFunction, HashKeyCallKnownBuiltin,
    HashKeyCallKnownJSFunction, HashKeyCallRuntime, HashKeyCallSelf, HashKeyCallWithArrayLike, HashKeyCallWithSpread,
    HashKeyChangeFloat64ToHoleyFloat64, HashKeyChangeInt32ToFloat64, HashKeyChangeInt32ToHoleyFloat64,
    HashKeyChangeIntPtrToFloat64, HashKeyChangeUint32ToFloat64, HashKeyChangeUint32ToHoleyFloat64,
    HashKeyCheckCacheIndicesNotCleared, HashKeyCheckConstructResult, HashKeyCheckDerivedConstructResult,
    HashKeyCheckDetectableCallable, HashKeyCheckDynamicValue, HashKeyCheckFloat64IsSmi, HashKeyCheckFloat64SameValue,
    HashKeyCheckHeapObject, HashKeyCheckHoleyFloat64IsSmi, HashKeyCheckHoleyFloat64NotHoleOrUndefined,
    HashKeyCheckHomomorphicMap, HashKeyCheckInstanceType, HashKeyCheckInt32Condition, HashKeyCheckInt32IsSmi,
    HashKeyCheckIntPtrIsSmi, HashKeyCheckJSDataViewBounds, HashKeyCheckJSReceiverOrNullOrUndefined,
    HashKeyCheckMaglevType, HashKeyCheckMaps, HashKeyCheckMapsWithAlreadyLoadedMap, HashKeyCheckMapsWithMigration,
    HashKeyCheckMapsWithMigrationAndDeopt, HashKeyCheckNotHole, HashKeyCheckNotUndefined, HashKeyCheckNumber,
    HashKeyCheckSmi, HashKeyCheckString, HashKeyCheckStringOrOddball, HashKeyCheckStringOrStringWrapper,
    HashKeyCheckSymbol, HashKeyCheckTypedArrayBounds, HashKeyCheckTypedArrayValid, HashKeyCheckUint32IsSmi,
    HashKeyCheckValue, HashKeyCheckValueEqualsInt32, HashKeyCheckValueEqualsString, HashKeyCheckedFloat64ToInt32,
    HashKeyCheckedFloat64ToSmiSizedInt32, HashKeyCheckedFloat64ToUint32, HashKeyCheckedHoleyFloat64ToFloat64,
    HashKeyCheckedHoleyFloat64ToInt32, HashKeyCheckedHoleyFloat64ToSmiSizedInt32, HashKeyCheckedHoleyFloat64ToUint32,
    HashKeyCheckedInt32ToUint32, HashKeyCheckedIntPtrToInt32, HashKeyCheckedIntPtrToUint32,
    HashKeyCheckedInternalizedString, HashKeyCheckedNumberOrOddballToFloat64,
    HashKeyCheckedNumberOrOddballToHoleyFloat64, HashKeyCheckedNumberOrOddballToUint8Clamped,
    HashKeyCheckedNumberToFloat64, HashKeyCheckedNumberToInt32, HashKeyCheckedObjectToIndex,
    HashKeyCheckedSmiDecrement, HashKeyCheckedSmiIncrement, HashKeyCheckedSmiSizedInt32, HashKeyCheckedSmiTagFloat64,
    HashKeyCheckedSmiTagHoleyFloat64, HashKeyCheckedSmiTagInt32, HashKeyCheckedSmiTagIntPtr,
    HashKeyCheckedSmiTagUint32, HashKeyCheckedSmiUntag, HashKeyCheckedUint32ToInt32, HashKeyCheckpointedJump,
    HashKeyConsStringMap, HashKeyConstantGapMove, HashKeyConstruct, HashKeyConstructForwardVarargs,
    HashKeyConstructWithSpread, HashKeyConvertHoleToUndefined, HashKeyConvertReceiver, HashKeyCppGCManagedBase,
    HashKeyCppHeapExternalObject, HashKeyCreateArrayLiteral, HashKeyCreateClosure, HashKeyCreateFastArrayElements,
    HashKeyCreateFunctionContext, HashKeyCreateObjectLiteral, HashKeyCreateRegExpLiteral,
    HashKeyCreateShallowArrayLiteral, HashKeyCreateShallowObjectLiteral, HashKeyDead, HashKeyDeadValue,
    HashKeyDebugBreak, HashKeyDefineKeyedOwnGeneric, HashKeyDefineNamedOwnGeneric, HashKeyDeleteProperty, HashKeyDeopt,
    HashKeyDeoptFrame, HashKeyEnsureWritableFastElements, HashKeyExtendPropertiesBackingStore, HashKeyExternalString,
    HashKeyFastCreateClosure, HashKeyFloat64Abs, HashKeyFloat64Add, HashKeyFloat64Compare, HashKeyFloat64Constant,
    HashKeyFloat64CountLeadingZeros, HashKeyFloat64Divide, HashKeyFloat64Exponentiate, HashKeyFloat64Ieee754Binary,
    HashKeyFloat64Ieee754Unary, HashKeyFloat64Max, HashKeyFloat64Min, HashKeyFloat64Modulus, HashKeyFloat64Multiply,
    HashKeyFloat64Negate, HashKeyFloat64Round, HashKeyFloat64RoundToFloat32, HashKeyFloat64SameValue,
    HashKeyFloat64SpeculateSafeAdd, HashKeyFloat64Sqrt, HashKeyFloat64Subtract, HashKeyFloat64ToBoolean,
    HashKeyFloat64ToSilencedFloat64, HashKeyFloat64ToString, HashKeyFloat64ToTagged, HashKeyFloat64ToUint8Clamped,
    HashKeyForInNext, HashKeyForInPrepare, HashKeyFulfillPromise, HashKeyFunctionEntryStackCheck, HashKeyGapMove,
    HashKeyGeneratorRestoreRegister, HashKeyGeneratorStore, HashKeyGenericAdd, HashKeyGenericBitwiseAnd,
    HashKeyGenericBitwiseNot, HashKeyGenericBitwiseOr, HashKeyGenericBitwiseXor, HashKeyGenericDecrement,
    HashKeyGenericDivide, HashKeyGenericEqual, HashKeyGenericExponentiate, HashKeyGenericGreaterThan,
    HashKeyGenericGreaterThanOrEqual, HashKeyGenericIncrement, HashKeyGenericLessThan, HashKeyGenericLessThanOrEqual,
    HashKeyGenericModulus, HashKeyGenericMultiply, HashKeyGenericNegate, HashKeyGenericShiftLeft,
    HashKeyGenericShiftRight, HashKeyGenericShiftRightLogical, HashKeyGenericStrictEqual, HashKeyGenericSubtract,
    HashKeyGetContinuationPreservedEmbedderData, HashKeyGetIterator, HashKeyGetKeyedGeneric,
    HashKeyGetSecondReturnedValue, HashKeyGetTemplateObject, HashKeyHandleNoHeapWritesInterrupt,
    HashKeyHasInPrototypeChain, HashKeyHeapConstant, HashKeyHeapObjectHeader, HashKeyHeapObjectHeader_2,
    HashKeyHeapObjectHeader_3, HashKeyHoleyFloat64Constant, HashKeyHoleyFloat64IsUndefinedOrHole,
    HashKeyHoleyFloat64ToTagged, HashKeyI32I32, HashKeyIdentity, HashKeyInitialValue, HashKeyInlinedAllocation,
    HashKeyInstruction, HashKeyInt32AbsWithOverflow, HashKeyInt32Add, HashKeyInt32AddWithOverflow,
    HashKeyInt32BitwiseAnd, HashKeyInt32BitwiseNot, HashKeyInt32BitwiseOr, HashKeyInt32BitwiseXor, HashKeyInt32Compare,
    HashKeyInt32Constant, HashKeyInt32CountLeadingZeros, HashKeyInt32Decrement, HashKeyInt32DecrementWithOverflow,
    HashKeyInt32Divide, HashKeyInt32DivideWithOverflow, HashKeyInt32Increment, HashKeyInt32IncrementWithOverflow,
    HashKeyInt32ModulusWithOverflow, HashKeyInt32Multiply, HashKeyInt32MultiplyOverflownBits,
    HashKeyInt32MultiplyWithOverflow, HashKeyInt32NegateWithOverflow, HashKeyInt32ShiftLeft, HashKeyInt32ShiftRight,
    HashKeyInt32ShiftRightLogical, HashKeyInt32Subtract, HashKeyInt32SubtractWithOverflow, HashKeyInt32ToBoolean,
    HashKeyInt32ToNumber, HashKeyInt32ToString, HashKeyInt32ToUint8Clamped, HashKeyIntPtrConstant,
    HashKeyIntPtrToBoolean, HashKeyIntPtrToNumber, HashKeyIsolate, HashKeyJSObject, HashKeyJump, HashKeyJumpLoop,
    HashKeyLoadContextSlot, HashKeyLoadContextSlotNoCells, HashKeyLoadDataViewByteLength,
    HashKeyLoadDataViewDataPointer, HashKeyLoadDictionaryField, HashKeyLoadDoubleConstantTypedArrayElement,
    HashKeyLoadDoubleDataViewElement, HashKeyLoadDoubleTypedArrayElement, HashKeyLoadEnumCacheLength,
    HashKeyLoadFixedArrayElement, HashKeyLoadFixedDoubleArrayElement, HashKeyLoadFloat64, HashKeyLoadGlobal,
    HashKeyLoadHoleyFixedDoubleArrayElement, HashKeyLoadInt32, HashKeyLoadInt32DataViewElement,
    HashKeyLoadNamedFromSuperGeneric, HashKeyLoadNamedGeneric, HashKeyLoadSignedIntConstantTypedArrayElement,
    HashKeyLoadSignedIntTypedArrayElement, HashKeyLoadTaggedField, HashKeyLoadTaggedFieldByFieldIndex,
    HashKeyLoadTaggedField_2, HashKeyLoadTypedArrayLength, HashKeyLoadUint32DataViewElement,
    HashKeyLoadUnsignedIntConstantTypedArrayElement, HashKeyLoadUnsignedIntTypedArrayElement, HashKeyLogicalNot,
    HashKeyMajorGCForCompilerTesting, HashKeyMapPrototypeGet, HashKeyMapPrototypeGetInt32Key,
    HashKeyMaybeGrowFastElements, HashKeyMemoryAddress, HashKeyMigrateMapIfNeeded, HashKeyNewConsString,
    HashKeyNodeBase, HashKeyNone, HashKeyNormalPage, HashKeyNumberToString, HashKeyObjectField, HashKeyObjectIsArray,
    HashKeyOpIndex, HashKeyOpIndexPair, HashKeyPackNode, HashKeyPhi, HashKeyPhi_2, HashKeyProcessWasmArgument,
    HashKeyReduceInterruptBudgetForLoop, HashKeyReduceInterruptBudgetForReturn, HashKeyRegisterInput,
    HashKeyRestLength, HashKeyRetain, HashKeyReturn, HashKeyReturnedValue, HashKeyRootConstant,
    HashKeySetContinuationPreservedEmbedderData, HashKeySetKeyedGeneric, HashKeySetNamedGeneric,
    HashKeySetPendingMessage, HashKeySetPrototypeHas, HashKeySmiConstant, HashKeySmiToString,
    HashKeyStoreContextSlotWithWriteBarrier, HashKeyStoreDoubleConstantTypedArrayElement,
    HashKeyStoreDoubleDataViewElement, HashKeyStoreDoubleTypedArrayElement,
    HashKeyStoreFixedArrayElementNoWriteBarrier, HashKeyStoreFixedArrayElementWithWriteBarrier,
    HashKeyStoreFixedDoubleArrayElement, HashKeyStoreFixedDoubleArrayHole, HashKeyStoreFixedHoleyDoubleArrayElement,
    HashKeyStoreFloat64, HashKeyStoreFloat64ContextCell, HashKeyStoreGlobal, HashKeyStoreInArrayLiteralGeneric,
    HashKeyStoreInt32, HashKeyStoreInt32ContextCell, HashKeyStoreInt32DataViewElement,
    HashKeyStoreIntConstantTypedArrayElement, HashKeyStoreIntTypedArrayElement, HashKeyStoreMap,
    HashKeyStoreSmiContextCell, HashKeyStoreTaggedFieldNoWriteBarrier, HashKeyStoreTaggedFieldWithWriteBarrier,
    HashKeyStoreTrustedPointerFieldWithWriteBarrier, HashKeyStringAt, HashKeyStringConcat, HashKeyStringEqual,
    HashKeyStringIndexOf, HashKeyStringLength, HashKeyStringLocaleCompareIntl, HashKeyStringSlice,
    HashKeyStringSubstring, HashKeyStringTagged, HashKeyStringV, HashKeySwitch, HashKeyTaggedCountLeadingZeros,
    HashKeyTaggedEqual, HashKeyTaggedIndexConstant, HashKeyTaggedNotEqual, HashKeyTestInstanceOf, HashKeyTestTypeOf,
    HashKeyTestUndetectable, HashKeyThrow, HashKeyThrowIfNotCallable, HashKeyThrowIfNotSuperConstructor,
    HashKeyThrowReferenceErrorIfTdzHole, HashKeyThrowSuperAlreadyCalledIfNotTdzHole,
    HashKeyThrowSuperNotCalledIfTdzHole, HashKeyToBoolean, HashKeyToBooleanLogicalNot, HashKeyToName,
    HashKeyToNumberOrNumeric, HashKeyToObject, HashKeyToString, HashKeyTransitionAndStoreArrayElement,
    HashKeyTransitionElementsKind, HashKeyTransitionElementsKindOrCheckMap, HashKeyTrap,
    HashKeyTruncateCheckedNumberAsSafeIntToInt32, HashKeyTruncateCheckedNumberOrOddballToInt32,
    HashKeyTruncateFloat64AsSafeIntToInt32, HashKeyTruncateFloat64ToInt32, HashKeyTruncateHoleyFloat64AsSafeIntToInt32,
    HashKeyTruncateHoleyFloat64ToInt32, HashKeyTruncateUint32ToInt32, HashKeyTruncateUnsafeNumberAsSafeIntToInt32,
    HashKeyTruncateUnsafeNumberOrOddballToInt32, HashKeyTrustedConstant, HashKeyTurbofanStaticAssert, HashKeyU32,
    HashKeyUint32Constant, HashKeyUint32ToNumber, HashKeyUint32ToUint8Clamped, HashKeyUnsafeFloat64ToHoleyFloat64,
    HashKeyUnsafeFloat64ToInt32, HashKeyUnsafeHoleyFloat64ToFloat64, HashKeyUnsafeHoleyFloat64ToInt32,
    HashKeyUnsafeInt32ToUint32, HashKeyUnsafeNumberOrOddballToFloat64, HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    HashKeyUnsafeNumberToFloat64, HashKeyUnsafeSmiTagFloat64, HashKeyUnsafeSmiTagHoleyFloat64,
    HashKeyUnsafeSmiTagInt32, HashKeyUnsafeSmiTagIntPtr, HashKeyUnsafeSmiTagUint32, HashKeyUnsafeSmiUntag,
    HashKeyUnwrapStringWrapper, HashKeyUpdateJSArrayLength, HashKeyUsize, HashKeyValueNode, HashKeyVirtualObject,
    HashKeyVirtualObject_2, HashKeyWasmCodePointer, HashKeyWeakMapPrototypeGet,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;

impl FunctionRef<unsafe fn(usize) -> bool> {
    /// Internal constructor to supersede the copying constructor
    #[inline]
    pub unsafe fn new_in_place_t_retry_custom_allocate_closure(
        p1: in_place_t,
        f: *const RetryCustomAllocateClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_retry_custom_allocate_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_out_of_line_allocate_impl_closure(
        p1: in_place_t,
        f: *const ObjectAllocatorOutOfLineAllocateImplClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_out_of_line_allocate_impl_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_out_of_line_allocate_impl_closure_2(
        p1: in_place_t,
        f: *const ObjectAllocatorOutOfLineAllocateImplClosure_2,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_out_of_line_allocate_impl_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_new_js_dispatch_handle_closure_2(
        p1: in_place_t,
        f: *const NewJSDispatchHandleClosure<LocalFactory>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_new_js_dispatch_handle_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_new_js_dispatch_handle_closure(
        p1: in_place_t,
        f: *const NewJSDispatchHandleClosure<Factory>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_new_js_dispatch_handle_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_allocate_raw_slow_path_closure(
        p1: in_place_t,
        f: *const AllocateRawSlowPathClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_allocate_raw_slow_path_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_collect_garbage_with_retry_closure(
        p1: in_place_t,
        f: *const CollectGarbageWithRetryClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_collect_garbage_with_retry_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_allocate_external_backing_store_closure(
        p1: in_place_t,
        f: *const AllocateExternalBackingStoreClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_allocate_external_backing_store_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_allocate_and_partially_commit_memory_closure(
        p1: in_place_t,
        f: *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_allocate_and_partially_commit_memory_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_allocate_and_partially_commit_memory_closure_2(
        p1: in_place_t,
        f: *const BackingStoreTryAllocateAndPartiallyCommitMemoryClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_allocate_and_partially_commit_memory_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_new_native_module_closure(p1: in_place_t, f: *const NewNativeModuleClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_new_native_module_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool> {
    #[inline]
    pub unsafe fn new_in_place_t_remove_peeled_body_values_from_backedge_knas_closure(
        p1: in_place_t,
        f: *const RemovePeeledBodyValuesFromBackedgeKNAsClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_remove_peeled_body_values_from_backedge_knas_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, usize) -> usize> {
    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash(p1: in_place_t, f: *mut HashKeyHeapObjectHeader) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_2(p1: in_place_t, f: *mut HashKeyHeapObjectHeader_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_5(p1: in_place_t, f: *mut HashKeyAstRawString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_6(p1: in_place_t, f: *mut HashKeyInstruction) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_7(p1: in_place_t, f: *mut HashKeyAllocateOp) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_8(p1: in_place_t, f: *mut HashKeyPackNode) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_9(p1: in_place_t, f: *mut HashKeyBasicBlock) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_10(p1: in_place_t, f: *mut HashKeyNodeBase) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_8) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_11(p1: in_place_t, f: *mut HashKeyHeapObjectHeader_3) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_9) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_16(p1: in_place_t, f: *mut HashKeyIsolate) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_10) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_17(p1: in_place_t, f: *mut HashKeyNormalPage) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_11) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_18(p1: in_place_t, f: *mut HashKeyBlock) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_12) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_19(p1: in_place_t, f: *mut HashKeyBasicBlock_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_13) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_20(p1: in_place_t, f: *mut HashKeyDeoptFrame) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_14) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_21(p1: in_place_t, f: *mut HashKeyInlinedAllocation) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_15) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_22(p1: in_place_t, f: *mut HashKeyLoadTaggedField) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_16) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_23(p1: in_place_t, f: *mut HashKeyAbort) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_17) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_24(p1: in_place_t, f: *mut HashKeyAllocateElementsArray) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_18) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_25(p1: in_place_t, f: *mut HashKeyAllocationBlock) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_19) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_26(p1: in_place_t, f: *mut HashKeyArgumentsElements) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_20) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_27(p1: in_place_t, f: *mut HashKeyArgumentsLength) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_21) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_28(p1: in_place_t, f: *mut HashKeyAssertInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_22) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_29(p1: in_place_t, f: *mut HashKeyAssertPeeled) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_23) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_30(p1: in_place_t, f: *mut HashKeyAssertRangeFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_24) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_31(p1: in_place_t, f: *mut HashKeyAssertRangeInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_25) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_32(p1: in_place_t, f: *mut HashKeyAssumeMap) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_26) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_33(p1: in_place_t, f: *mut HashKeyAssumeType) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_27) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_34(p1: in_place_t, f: *mut HashKeyBigIntBinaryOperation) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_28) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_35(p1: in_place_t, f: *mut HashKeyBigIntCompare) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_29) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_36(p1: in_place_t, f: *mut HashKeyBigIntNegate) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_30) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_37(p1: in_place_t, f: *mut HashKeyBranchIfFloat64Compare) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_31) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_38(p1: in_place_t, f: *mut HashKeyBranchIfFloat64IsHole) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_39(
        p1: in_place_t,
        f: *mut HashKeyBranchIfFloat64IsUndefinedOrHole,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_33) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_40(p1: in_place_t, f: *mut HashKeyBranchIfFloat64ToBooleanTrue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_34) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_41(
        p1: in_place_t,
        f: *mut HashKeyBranchIfHoleyFloat64ToBooleanTrue,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_35) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_42(
        p1: in_place_t,
        f: *mut HashKeyBranchIfInt32BitwiseAndNonZero,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_36) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_43(p1: in_place_t, f: *mut HashKeyBranchIfInt32Compare) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_37) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_44(p1: in_place_t, f: *mut HashKeyBranchIfInt32ToBooleanTrue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_38) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_45(p1: in_place_t, f: *mut HashKeyBranchIfIntPtrToBooleanTrue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_39) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_46(p1: in_place_t, f: *mut HashKeyBranchIfJSReceiver) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_40) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_47(p1: in_place_t, f: *mut HashKeyBranchIfReferenceEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_41) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_48(p1: in_place_t, f: *mut HashKeyBranchIfRootConstant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_42) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_49(p1: in_place_t, f: *mut HashKeyBranchIfSmi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_43) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_50(p1: in_place_t, f: *mut HashKeyBranchIfToBooleanTrue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_44) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_51(p1: in_place_t, f: *mut HashKeyBranchIfTypedArrayBounds) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_45) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_52(p1: in_place_t, f: *mut HashKeyBranchIfUint32Compare) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_46) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_53(p1: in_place_t, f: *mut HashKeyBranchIfUndefinedOrNull) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_47) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_54(p1: in_place_t, f: *mut HashKeyBranchIfUndetectable) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_48) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_55(p1: in_place_t, f: *mut HashKeyBuiltinStringFromCharCode) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_49) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_56(
        p1: in_place_t,
        f: *mut HashKeyBuiltinStringPrototypeCharCodeOrCodePointAt,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_50) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_57(p1: in_place_t, f: *mut HashKeyCall) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_51) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_58(p1: in_place_t, f: *mut HashKeyCallBuiltin) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_52) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_59(p1: in_place_t, f: *mut HashKeyCallForwardVarargs) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_53) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_60(p1: in_place_t, f: *mut HashKeyCallKnownApiFunction) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_54) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_61(p1: in_place_t, f: *mut HashKeyCallKnownBuiltin) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_55) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_62(p1: in_place_t, f: *mut HashKeyCallKnownJSFunction) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_56) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_63(p1: in_place_t, f: *mut HashKeyCallRuntime) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_57) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_64(p1: in_place_t, f: *mut HashKeyCallSelf) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_58) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_65(p1: in_place_t, f: *mut HashKeyCallWithArrayLike) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_59) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_66(p1: in_place_t, f: *mut HashKeyCallWithSpread) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_60) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_67(p1: in_place_t, f: *mut HashKeyChangeFloat64ToHoleyFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_61) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_68(p1: in_place_t, f: *mut HashKeyChangeInt32ToFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_62) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_69(p1: in_place_t, f: *mut HashKeyChangeInt32ToHoleyFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_63) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_70(p1: in_place_t, f: *mut HashKeyChangeIntPtrToFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_64) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_71(p1: in_place_t, f: *mut HashKeyChangeUint32ToFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_65) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_72(p1: in_place_t, f: *mut HashKeyChangeUint32ToHoleyFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_66) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_73(p1: in_place_t, f: *mut HashKeyCheckCacheIndicesNotCleared) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_67) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_74(p1: in_place_t, f: *mut HashKeyCheckConstructResult) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_68) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_75(p1: in_place_t, f: *mut HashKeyCheckDerivedConstructResult) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_69) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_76(p1: in_place_t, f: *mut HashKeyCheckDetectableCallable) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_70) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_77(p1: in_place_t, f: *mut HashKeyCheckDynamicValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_71) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_78(p1: in_place_t, f: *mut HashKeyCheckFloat64IsSmi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_72) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_79(p1: in_place_t, f: *mut HashKeyCheckFloat64SameValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_73) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_80(p1: in_place_t, f: *mut HashKeyCheckHeapObject) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_74) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_81(p1: in_place_t, f: *mut HashKeyCheckHoleyFloat64IsSmi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_75) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_82(
        p1: in_place_t,
        f: *mut HashKeyCheckHoleyFloat64NotHoleOrUndefined,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_76) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_83(p1: in_place_t, f: *mut HashKeyCheckHomomorphicMap) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_77) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_84(p1: in_place_t, f: *mut HashKeyCheckInstanceType) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_78) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_85(p1: in_place_t, f: *mut HashKeyCheckInt32Condition) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_79) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_86(p1: in_place_t, f: *mut HashKeyCheckInt32IsSmi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_80) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_87(p1: in_place_t, f: *mut HashKeyCheckIntPtrIsSmi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_81) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_88(p1: in_place_t, f: *mut HashKeyCheckJSDataViewBounds) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_82) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_89(
        p1: in_place_t,
        f: *mut HashKeyCheckJSReceiverOrNullOrUndefined,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_83) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_90(p1: in_place_t, f: *mut HashKeyCheckMaglevType) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_84) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_91(p1: in_place_t, f: *mut HashKeyCheckMaps) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_85) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_92(p1: in_place_t, f: *mut HashKeyCheckMapsWithAlreadyLoadedMap) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_86) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_93(p1: in_place_t, f: *mut HashKeyCheckMapsWithMigration) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_87) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_94(
        p1: in_place_t,
        f: *mut HashKeyCheckMapsWithMigrationAndDeopt,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_88) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_95(p1: in_place_t, f: *mut HashKeyCheckNotHole) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_89) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_96(p1: in_place_t, f: *mut HashKeyCheckNotUndefined) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_90) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_97(p1: in_place_t, f: *mut HashKeyCheckNumber) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_91) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_98(p1: in_place_t, f: *mut HashKeyCheckSmi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_92) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_99(p1: in_place_t, f: *mut HashKeyCheckString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_93) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_100(p1: in_place_t, f: *mut HashKeyCheckStringOrOddball) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_94) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_101(p1: in_place_t, f: *mut HashKeyCheckStringOrStringWrapper) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_95) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_102(p1: in_place_t, f: *mut HashKeyCheckSymbol) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_96) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_103(p1: in_place_t, f: *mut HashKeyCheckTypedArrayBounds) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_97) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_104(p1: in_place_t, f: *mut HashKeyCheckTypedArrayValid) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_98) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_105(p1: in_place_t, f: *mut HashKeyCheckUint32IsSmi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_99) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_106(p1: in_place_t, f: *mut HashKeyCheckValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_100) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_107(p1: in_place_t, f: *mut HashKeyCheckValueEqualsInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_101) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_108(p1: in_place_t, f: *mut HashKeyCheckValueEqualsString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_102) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_109(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_103) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_110(
        p1: in_place_t,
        f: *mut HashKeyCheckedFloat64ToSmiSizedInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_104) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_111(p1: in_place_t, f: *mut HashKeyCheckedFloat64ToUint32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_105) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_112(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_106) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_113(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_107) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_114(
        p1: in_place_t,
        f: *mut HashKeyCheckedHoleyFloat64ToSmiSizedInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_108) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_115(p1: in_place_t, f: *mut HashKeyCheckedHoleyFloat64ToUint32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_109) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_116(p1: in_place_t, f: *mut HashKeyCheckedInt32ToUint32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_110) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_117(p1: in_place_t, f: *mut HashKeyCheckedIntPtrToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_111) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_118(p1: in_place_t, f: *mut HashKeyCheckedIntPtrToUint32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_112) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_119(p1: in_place_t, f: *mut HashKeyCheckedInternalizedString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_113) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_120(
        p1: in_place_t,
        f: *mut HashKeyCheckedNumberOrOddballToFloat64,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_114) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_121(
        p1: in_place_t,
        f: *mut HashKeyCheckedNumberOrOddballToHoleyFloat64,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_115) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_122(
        p1: in_place_t,
        f: *mut HashKeyCheckedNumberOrOddballToUint8Clamped,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_116) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_123(p1: in_place_t, f: *mut HashKeyCheckedNumberToFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_117) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_124(p1: in_place_t, f: *mut HashKeyCheckedNumberToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_118) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_125(p1: in_place_t, f: *mut HashKeyCheckedObjectToIndex) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_119) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_126(p1: in_place_t, f: *mut HashKeyCheckedSmiDecrement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_120) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_127(p1: in_place_t, f: *mut HashKeyCheckedSmiIncrement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_121) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_128(p1: in_place_t, f: *mut HashKeyCheckedSmiSizedInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_122) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_129(p1: in_place_t, f: *mut HashKeyCheckedSmiTagFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_123) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_130(p1: in_place_t, f: *mut HashKeyCheckedSmiTagHoleyFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_124) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_131(p1: in_place_t, f: *mut HashKeyCheckedSmiTagInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_125) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_132(p1: in_place_t, f: *mut HashKeyCheckedSmiTagIntPtr) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_126) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_133(p1: in_place_t, f: *mut HashKeyCheckedSmiTagUint32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_127) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_134(p1: in_place_t, f: *mut HashKeyCheckedSmiUntag) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_128) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_135(p1: in_place_t, f: *mut HashKeyCheckedUint32ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_129) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_136(p1: in_place_t, f: *mut HashKeyCheckpointedJump) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_130) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_137(p1: in_place_t, f: *mut HashKeyConsStringMap) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_131) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_138(p1: in_place_t, f: *mut HashKeyConstantGapMove) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_132) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_139(p1: in_place_t, f: *mut HashKeyConstruct) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_133) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_140(p1: in_place_t, f: *mut HashKeyConstructForwardVarargs) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_134) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_141(p1: in_place_t, f: *mut HashKeyConstructWithSpread) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_135) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_142(p1: in_place_t, f: *mut HashKeyConvertHoleToUndefined) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_136) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_143(p1: in_place_t, f: *mut HashKeyConvertReceiver) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_137) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_144(p1: in_place_t, f: *mut HashKeyCreateArrayLiteral) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_138) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_145(p1: in_place_t, f: *mut HashKeyCreateClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_139) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_146(p1: in_place_t, f: *mut HashKeyCreateFastArrayElements) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_140) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_147(p1: in_place_t, f: *mut HashKeyCreateFunctionContext) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_141) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_148(p1: in_place_t, f: *mut HashKeyCreateObjectLiteral) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_142) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_149(p1: in_place_t, f: *mut HashKeyCreateRegExpLiteral) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_143) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_150(p1: in_place_t, f: *mut HashKeyCreateShallowArrayLiteral) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_144) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_151(p1: in_place_t, f: *mut HashKeyCreateShallowObjectLiteral) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_145) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_152(p1: in_place_t, f: *mut HashKeyDead) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_146) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_153(p1: in_place_t, f: *mut HashKeyDeadValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_147) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_154(p1: in_place_t, f: *mut HashKeyDebugBreak) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_148) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_155(p1: in_place_t, f: *mut HashKeyDefineKeyedOwnGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_149) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_156(p1: in_place_t, f: *mut HashKeyDefineNamedOwnGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_150) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_157(p1: in_place_t, f: *mut HashKeyDeleteProperty) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_151) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_158(p1: in_place_t, f: *mut HashKeyDeopt) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_152) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_159(p1: in_place_t, f: *mut HashKeyEnsureWritableFastElements) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_153) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_160(p1: in_place_t, f: *mut HashKeyExtendPropertiesBackingStore) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_154) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_161(p1: in_place_t, f: *mut HashKeyFastCreateClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_155) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_162(p1: in_place_t, f: *mut HashKeyFloat64Abs) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_156) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_163(p1: in_place_t, f: *mut HashKeyFloat64Add) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_157) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_164(p1: in_place_t, f: *mut HashKeyFloat64Compare) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_158) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_165(p1: in_place_t, f: *mut HashKeyFloat64Constant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_159) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_166(p1: in_place_t, f: *mut HashKeyFloat64CountLeadingZeros) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_160) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_167(p1: in_place_t, f: *mut HashKeyFloat64Divide) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_161) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_168(p1: in_place_t, f: *mut HashKeyFloat64Exponentiate) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_162) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_169(p1: in_place_t, f: *mut HashKeyFloat64Ieee754Binary) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_163) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_170(p1: in_place_t, f: *mut HashKeyFloat64Ieee754Unary) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_164) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_171(p1: in_place_t, f: *mut HashKeyFloat64Max) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_165) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_172(p1: in_place_t, f: *mut HashKeyFloat64Min) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_166) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_173(p1: in_place_t, f: *mut HashKeyFloat64Modulus) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_167) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_174(p1: in_place_t, f: *mut HashKeyFloat64Multiply) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_168) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_175(p1: in_place_t, f: *mut HashKeyFloat64Negate) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_169) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_176(p1: in_place_t, f: *mut HashKeyFloat64Round) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_170) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_177(p1: in_place_t, f: *mut HashKeyFloat64RoundToFloat32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_171) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_178(p1: in_place_t, f: *mut HashKeyFloat64SameValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_172) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_179(p1: in_place_t, f: *mut HashKeyFloat64SpeculateSafeAdd) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_173) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_180(p1: in_place_t, f: *mut HashKeyFloat64Sqrt) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_174) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_181(p1: in_place_t, f: *mut HashKeyFloat64Subtract) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_175) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_182(p1: in_place_t, f: *mut HashKeyFloat64ToBoolean) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_176) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_183(p1: in_place_t, f: *mut HashKeyFloat64ToSilencedFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_177) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_184(p1: in_place_t, f: *mut HashKeyFloat64ToString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_178) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_185(p1: in_place_t, f: *mut HashKeyFloat64ToTagged) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_179) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_186(p1: in_place_t, f: *mut HashKeyFloat64ToUint8Clamped) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_180) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_187(p1: in_place_t, f: *mut HashKeyForInNext) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_181) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_188(p1: in_place_t, f: *mut HashKeyForInPrepare) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_182) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_189(p1: in_place_t, f: *mut HashKeyFulfillPromise) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_183) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_190(p1: in_place_t, f: *mut HashKeyFunctionEntryStackCheck) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_184) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_191(p1: in_place_t, f: *mut HashKeyGapMove) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_185) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_192(p1: in_place_t, f: *mut HashKeyGeneratorRestoreRegister) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_186) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_193(p1: in_place_t, f: *mut HashKeyGeneratorStore) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_187) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_194(p1: in_place_t, f: *mut HashKeyGenericAdd) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_188) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_195(p1: in_place_t, f: *mut HashKeyGenericBitwiseAnd) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_189) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_196(p1: in_place_t, f: *mut HashKeyGenericBitwiseNot) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_190) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_197(p1: in_place_t, f: *mut HashKeyGenericBitwiseOr) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_191) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_198(p1: in_place_t, f: *mut HashKeyGenericBitwiseXor) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_192) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_199(p1: in_place_t, f: *mut HashKeyGenericDecrement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_193) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_200(p1: in_place_t, f: *mut HashKeyGenericDivide) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_194) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_201(p1: in_place_t, f: *mut HashKeyGenericEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_195) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_202(p1: in_place_t, f: *mut HashKeyGenericExponentiate) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_196) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_203(p1: in_place_t, f: *mut HashKeyGenericGreaterThan) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_197) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_204(p1: in_place_t, f: *mut HashKeyGenericGreaterThanOrEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_198) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_205(p1: in_place_t, f: *mut HashKeyGenericIncrement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_199) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_206(p1: in_place_t, f: *mut HashKeyGenericLessThan) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_200) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_207(p1: in_place_t, f: *mut HashKeyGenericLessThanOrEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_201) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_208(p1: in_place_t, f: *mut HashKeyGenericModulus) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_202) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_209(p1: in_place_t, f: *mut HashKeyGenericMultiply) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_203) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_210(p1: in_place_t, f: *mut HashKeyGenericNegate) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_204) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_211(p1: in_place_t, f: *mut HashKeyGenericShiftLeft) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_205) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_212(p1: in_place_t, f: *mut HashKeyGenericShiftRight) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_206) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_213(p1: in_place_t, f: *mut HashKeyGenericShiftRightLogical) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_207) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_214(p1: in_place_t, f: *mut HashKeyGenericStrictEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_208) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_215(p1: in_place_t, f: *mut HashKeyGenericSubtract) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_209) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_216(
        p1: in_place_t,
        f: *mut HashKeyGetContinuationPreservedEmbedderData,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_210) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_217(p1: in_place_t, f: *mut HashKeyGetIterator) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_211) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_218(p1: in_place_t, f: *mut HashKeyGetKeyedGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_212) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_219(p1: in_place_t, f: *mut HashKeyGetSecondReturnedValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_213) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_220(p1: in_place_t, f: *mut HashKeyGetTemplateObject) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_214) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_221(p1: in_place_t, f: *mut HashKeyHandleNoHeapWritesInterrupt) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_215) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_222(p1: in_place_t, f: *mut HashKeyHasInPrototypeChain) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_216) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_223(p1: in_place_t, f: *mut HashKeyHeapConstant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_217) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_224(p1: in_place_t, f: *mut HashKeyHoleyFloat64Constant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_218) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_225(
        p1: in_place_t,
        f: *mut HashKeyHoleyFloat64IsUndefinedOrHole,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_219) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_226(p1: in_place_t, f: *mut HashKeyHoleyFloat64ToTagged) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_220) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_227(p1: in_place_t, f: *mut HashKeyIdentity) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_221) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_228(p1: in_place_t, f: *mut HashKeyInitialValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_222) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_229(p1: in_place_t, f: *mut HashKeyInt32AbsWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_223) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_230(p1: in_place_t, f: *mut HashKeyInt32Add) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_224) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_231(p1: in_place_t, f: *mut HashKeyInt32AddWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_225) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_232(p1: in_place_t, f: *mut HashKeyInt32BitwiseAnd) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_226) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_233(p1: in_place_t, f: *mut HashKeyInt32BitwiseNot) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_227) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_234(p1: in_place_t, f: *mut HashKeyInt32BitwiseOr) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_228) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_235(p1: in_place_t, f: *mut HashKeyInt32BitwiseXor) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_229) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_236(p1: in_place_t, f: *mut HashKeyInt32Compare) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_230) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_237(p1: in_place_t, f: *mut HashKeyInt32Constant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_231) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_238(p1: in_place_t, f: *mut HashKeyInt32CountLeadingZeros) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_232) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_239(p1: in_place_t, f: *mut HashKeyInt32Decrement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_233) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_240(p1: in_place_t, f: *mut HashKeyInt32DecrementWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_234) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_241(p1: in_place_t, f: *mut HashKeyInt32Divide) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_235) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_242(p1: in_place_t, f: *mut HashKeyInt32DivideWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_236) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_243(p1: in_place_t, f: *mut HashKeyInt32Increment) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_237) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_244(p1: in_place_t, f: *mut HashKeyInt32IncrementWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_238) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_245(p1: in_place_t, f: *mut HashKeyInt32ModulusWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_239) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_246(p1: in_place_t, f: *mut HashKeyInt32Multiply) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_240) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_247(p1: in_place_t, f: *mut HashKeyInt32MultiplyOverflownBits) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_241) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_248(p1: in_place_t, f: *mut HashKeyInt32MultiplyWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_242) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_249(p1: in_place_t, f: *mut HashKeyInt32NegateWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_243) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_250(p1: in_place_t, f: *mut HashKeyInt32ShiftLeft) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_244) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_251(p1: in_place_t, f: *mut HashKeyInt32ShiftRight) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_245) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_252(p1: in_place_t, f: *mut HashKeyInt32ShiftRightLogical) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_246) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_253(p1: in_place_t, f: *mut HashKeyInt32Subtract) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_247) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_254(p1: in_place_t, f: *mut HashKeyInt32SubtractWithOverflow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_248) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_255(p1: in_place_t, f: *mut HashKeyInt32ToBoolean) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_249) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_256(p1: in_place_t, f: *mut HashKeyInt32ToNumber) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_250) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_257(p1: in_place_t, f: *mut HashKeyInt32ToString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_251) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_258(p1: in_place_t, f: *mut HashKeyInt32ToUint8Clamped) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_252) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_259(p1: in_place_t, f: *mut HashKeyIntPtrConstant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_253) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_260(p1: in_place_t, f: *mut HashKeyIntPtrToBoolean) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_254) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_261(p1: in_place_t, f: *mut HashKeyIntPtrToNumber) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_255) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_262(p1: in_place_t, f: *mut HashKeyJump) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_256) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_263(p1: in_place_t, f: *mut HashKeyJumpLoop) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_257) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_264(p1: in_place_t, f: *mut HashKeyLoadContextSlot) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_258) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_265(p1: in_place_t, f: *mut HashKeyLoadContextSlotNoCells) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_259) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_266(p1: in_place_t, f: *mut HashKeyLoadDataViewByteLength) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_260) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_267(p1: in_place_t, f: *mut HashKeyLoadDataViewDataPointer) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_261) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_268(p1: in_place_t, f: *mut HashKeyLoadDictionaryField) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_262) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_269(
        p1: in_place_t,
        f: *mut HashKeyLoadDoubleConstantTypedArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_263) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_270(p1: in_place_t, f: *mut HashKeyLoadDoubleDataViewElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_264) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_271(p1: in_place_t, f: *mut HashKeyLoadDoubleTypedArrayElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_265) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_272(p1: in_place_t, f: *mut HashKeyLoadEnumCacheLength) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_266) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_273(p1: in_place_t, f: *mut HashKeyLoadFixedArrayElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_267) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_274(p1: in_place_t, f: *mut HashKeyLoadFixedDoubleArrayElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_268) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_275(p1: in_place_t, f: *mut HashKeyLoadFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_269) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_276(p1: in_place_t, f: *mut HashKeyLoadGlobal) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_270) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_277(
        p1: in_place_t,
        f: *mut HashKeyLoadHoleyFixedDoubleArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_271) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_278(p1: in_place_t, f: *mut HashKeyLoadInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_272) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_279(p1: in_place_t, f: *mut HashKeyLoadInt32DataViewElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_273) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_280(p1: in_place_t, f: *mut HashKeyLoadNamedFromSuperGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_274) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_281(p1: in_place_t, f: *mut HashKeyLoadNamedGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_275) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_282(
        p1: in_place_t,
        f: *mut HashKeyLoadSignedIntConstantTypedArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_276) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_283(
        p1: in_place_t,
        f: *mut HashKeyLoadSignedIntTypedArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_277) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_284(p1: in_place_t, f: *mut HashKeyLoadTaggedField_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_278) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_285(p1: in_place_t, f: *mut HashKeyLoadTaggedFieldByFieldIndex) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_279) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_286(p1: in_place_t, f: *mut HashKeyLoadTypedArrayLength) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_280) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_287(p1: in_place_t, f: *mut HashKeyLoadUint32DataViewElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_281) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_288(
        p1: in_place_t,
        f: *mut HashKeyLoadUnsignedIntConstantTypedArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_282) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_289(
        p1: in_place_t,
        f: *mut HashKeyLoadUnsignedIntTypedArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_283) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_290(p1: in_place_t, f: *mut HashKeyLogicalNot) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_284) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_291(p1: in_place_t, f: *mut HashKeyMajorGCForCompilerTesting) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_285) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_292(p1: in_place_t, f: *mut HashKeyMapPrototypeGet) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_286) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_293(p1: in_place_t, f: *mut HashKeyMapPrototypeGetInt32Key) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_287) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_294(p1: in_place_t, f: *mut HashKeyMaybeGrowFastElements) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_288) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_295(p1: in_place_t, f: *mut HashKeyMigrateMapIfNeeded) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_289) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_296(p1: in_place_t, f: *mut HashKeyNewConsString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_290) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_297(p1: in_place_t, f: *mut HashKeyNumberToString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_291) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_298(p1: in_place_t, f: *mut HashKeyObjectIsArray) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_292) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_299(p1: in_place_t, f: *mut HashKeyProcessWasmArgument) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_293) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_300(p1: in_place_t, f: *mut HashKeyReduceInterruptBudgetForLoop) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_294) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_301(
        p1: in_place_t,
        f: *mut HashKeyReduceInterruptBudgetForReturn,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_295) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_302(p1: in_place_t, f: *mut HashKeyRegisterInput) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_296) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_303(p1: in_place_t, f: *mut HashKeyRestLength) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_297) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_304(p1: in_place_t, f: *mut HashKeyRetain) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_298) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_305(p1: in_place_t, f: *mut HashKeyReturn) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_299) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_306(p1: in_place_t, f: *mut HashKeyReturnedValue) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_300) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_307(p1: in_place_t, f: *mut HashKeyRootConstant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_301) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_308(
        p1: in_place_t,
        f: *mut HashKeySetContinuationPreservedEmbedderData,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_302) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_309(p1: in_place_t, f: *mut HashKeySetKeyedGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_303) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_310(p1: in_place_t, f: *mut HashKeySetNamedGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_304) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_311(p1: in_place_t, f: *mut HashKeySetPendingMessage) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_305) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_312(p1: in_place_t, f: *mut HashKeySetPrototypeHas) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_306) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_313(p1: in_place_t, f: *mut HashKeySmiConstant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_307) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_314(p1: in_place_t, f: *mut HashKeySmiToString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_308) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_315(
        p1: in_place_t,
        f: *mut HashKeyStoreContextSlotWithWriteBarrier,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_309) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_316(
        p1: in_place_t,
        f: *mut HashKeyStoreDoubleConstantTypedArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_310) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_317(p1: in_place_t, f: *mut HashKeyStoreDoubleDataViewElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_311) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_318(p1: in_place_t, f: *mut HashKeyStoreDoubleTypedArrayElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_312) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_319(
        p1: in_place_t,
        f: *mut HashKeyStoreFixedArrayElementNoWriteBarrier,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_313) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_320(
        p1: in_place_t,
        f: *mut HashKeyStoreFixedArrayElementWithWriteBarrier,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_314) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_321(p1: in_place_t, f: *mut HashKeyStoreFixedDoubleArrayElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_315) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_322(p1: in_place_t, f: *mut HashKeyStoreFixedDoubleArrayHole) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_316) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_323(
        p1: in_place_t,
        f: *mut HashKeyStoreFixedHoleyDoubleArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_317) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_324(p1: in_place_t, f: *mut HashKeyStoreFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_318) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_325(p1: in_place_t, f: *mut HashKeyStoreFloat64ContextCell) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_319) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_326(p1: in_place_t, f: *mut HashKeyStoreGlobal) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_320) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_327(p1: in_place_t, f: *mut HashKeyStoreInArrayLiteralGeneric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_321) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_328(p1: in_place_t, f: *mut HashKeyStoreInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_322) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_329(p1: in_place_t, f: *mut HashKeyStoreInt32ContextCell) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_323) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_330(p1: in_place_t, f: *mut HashKeyStoreInt32DataViewElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_324) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_331(
        p1: in_place_t,
        f: *mut HashKeyStoreIntConstantTypedArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_325) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_332(p1: in_place_t, f: *mut HashKeyStoreIntTypedArrayElement) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_326) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_333(p1: in_place_t, f: *mut HashKeyStoreMap) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_327) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_334(p1: in_place_t, f: *mut HashKeyStoreSmiContextCell) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_328) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_335(
        p1: in_place_t,
        f: *mut HashKeyStoreTaggedFieldNoWriteBarrier,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_329) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_336(
        p1: in_place_t,
        f: *mut HashKeyStoreTaggedFieldWithWriteBarrier,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_330) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_337(
        p1: in_place_t,
        f: *mut HashKeyStoreTrustedPointerFieldWithWriteBarrier,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_331) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_338(p1: in_place_t, f: *mut HashKeyStringAt) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_332) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_339(p1: in_place_t, f: *mut HashKeyStringConcat) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_333) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_340(p1: in_place_t, f: *mut HashKeyStringEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_334) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_341(p1: in_place_t, f: *mut HashKeyStringIndexOf) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_335) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_342(p1: in_place_t, f: *mut HashKeyStringLength) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_336) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_343(p1: in_place_t, f: *mut HashKeyStringLocaleCompareIntl) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_337) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_344(p1: in_place_t, f: *mut HashKeyStringSlice) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_338) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_345(p1: in_place_t, f: *mut HashKeyStringSubstring) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_339) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_346(p1: in_place_t, f: *mut HashKeySwitch) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_340) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_347(p1: in_place_t, f: *mut HashKeyTaggedCountLeadingZeros) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_341) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_348(p1: in_place_t, f: *mut HashKeyTaggedEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_342) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_349(p1: in_place_t, f: *mut HashKeyTaggedIndexConstant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_343) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_350(p1: in_place_t, f: *mut HashKeyTaggedNotEqual) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_344) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_351(p1: in_place_t, f: *mut HashKeyTestInstanceOf) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_345) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_352(p1: in_place_t, f: *mut HashKeyTestTypeOf) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_346) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_353(p1: in_place_t, f: *mut HashKeyTestUndetectable) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_347) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_354(p1: in_place_t, f: *mut HashKeyThrow) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_348) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_355(p1: in_place_t, f: *mut HashKeyThrowIfNotCallable) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_349) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_356(p1: in_place_t, f: *mut HashKeyThrowIfNotSuperConstructor) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_350) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_357(p1: in_place_t, f: *mut HashKeyThrowReferenceErrorIfTdzHole) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_351) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_358(
        p1: in_place_t,
        f: *mut HashKeyThrowSuperAlreadyCalledIfNotTdzHole,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_352) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_359(p1: in_place_t, f: *mut HashKeyThrowSuperNotCalledIfTdzHole) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_353) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_360(p1: in_place_t, f: *mut HashKeyToBoolean) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_354) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_361(p1: in_place_t, f: *mut HashKeyToBooleanLogicalNot) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_355) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_362(p1: in_place_t, f: *mut HashKeyToName) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_356) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_363(p1: in_place_t, f: *mut HashKeyToNumberOrNumeric) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_357) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_364(p1: in_place_t, f: *mut HashKeyToObject) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_358) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_365(p1: in_place_t, f: *mut HashKeyToString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_359) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_366(
        p1: in_place_t,
        f: *mut HashKeyTransitionAndStoreArrayElement,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_360) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_367(p1: in_place_t, f: *mut HashKeyTransitionElementsKind) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_361) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_368(
        p1: in_place_t,
        f: *mut HashKeyTransitionElementsKindOrCheckMap,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_362) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_369(p1: in_place_t, f: *mut HashKeyTrap) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_363) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_370(
        p1: in_place_t,
        f: *mut HashKeyTruncateCheckedNumberAsSafeIntToInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_364) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_371(
        p1: in_place_t,
        f: *mut HashKeyTruncateCheckedNumberOrOddballToInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_365) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_372(
        p1: in_place_t,
        f: *mut HashKeyTruncateFloat64AsSafeIntToInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_366) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_373(p1: in_place_t, f: *mut HashKeyTruncateFloat64ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_367) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_374(
        p1: in_place_t,
        f: *mut HashKeyTruncateHoleyFloat64AsSafeIntToInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_368) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_375(p1: in_place_t, f: *mut HashKeyTruncateHoleyFloat64ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_369) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_376(p1: in_place_t, f: *mut HashKeyTruncateUint32ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_370) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_377(
        p1: in_place_t,
        f: *mut HashKeyTruncateUnsafeNumberAsSafeIntToInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_371) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_378(
        p1: in_place_t,
        f: *mut HashKeyTruncateUnsafeNumberOrOddballToInt32,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_372) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_379(p1: in_place_t, f: *mut HashKeyTrustedConstant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_373) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_380(p1: in_place_t, f: *mut HashKeyTurbofanStaticAssert) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_374) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_381(p1: in_place_t, f: *mut HashKeyUint32Constant) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_375) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_382(p1: in_place_t, f: *mut HashKeyUint32ToNumber) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_376) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_383(p1: in_place_t, f: *mut HashKeyUint32ToUint8Clamped) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_377) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_384(p1: in_place_t, f: *mut HashKeyUnsafeFloat64ToHoleyFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_378) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_385(p1: in_place_t, f: *mut HashKeyUnsafeFloat64ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_379) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_386(p1: in_place_t, f: *mut HashKeyUnsafeHoleyFloat64ToFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_380) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_387(p1: in_place_t, f: *mut HashKeyUnsafeHoleyFloat64ToInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_381) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_388(p1: in_place_t, f: *mut HashKeyUnsafeInt32ToUint32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_382) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_389(
        p1: in_place_t,
        f: *mut HashKeyUnsafeNumberOrOddballToFloat64,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_383) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_390(
        p1: in_place_t,
        f: *mut HashKeyUnsafeNumberOrOddballToHoleyFloat64,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_384) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_391(p1: in_place_t, f: *mut HashKeyUnsafeNumberToFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_385) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_392(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_386) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_393(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagHoleyFloat64) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_387) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_394(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagInt32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_388) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_395(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagIntPtr) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_389) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_396(p1: in_place_t, f: *mut HashKeyUnsafeSmiTagUint32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_390) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_397(p1: in_place_t, f: *mut HashKeyUnsafeSmiUntag) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_391) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_398(p1: in_place_t, f: *mut HashKeyUnwrapStringWrapper) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_392) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_399(p1: in_place_t, f: *mut HashKeyUpdateJSArrayLength) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_393) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_400(p1: in_place_t, f: *mut HashKeyVirtualObject) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_394) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_401(p1: in_place_t, f: *mut HashKeyWeakMapPrototypeGet) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_395) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_402(p1: in_place_t, f: *mut HashKeyPhi) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_396) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_403(p1: in_place_t, f: *mut HashKeyPhi_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_397) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_404(p1: in_place_t, f: *mut HashKeyValueNode) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_398) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_hash_eq_hash_405(p1: in_place_t, f: *mut HashKeyVirtualObject_2) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_hash_eq_hash_399) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_string_hash(
        p1: in_place_t,
        f: *mut HashKey<StringHash, string_view, true, 0>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_string_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_i32_hash(p1: in_place_t, f: *mut HashKeyI32I32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_i32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_op_index_pair(p1: in_place_t, f: *mut HashKeyOpIndexPair) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_op_index_pair) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_u32_2(p1: in_place_t, f: *mut HashKeyU32) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_u32) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_usize_hash(p1: in_place_t, f: *mut HashKeyUsize) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_usize) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_wasm_code_pointer(p1: in_place_t, f: *mut HashKeyWasmCodePointer) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_wasm_code_pointer) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_block_index(p1: in_place_t, f: *mut HashKeyBlockIndex) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_block_index) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_memory_address(p1: in_place_t, f: *mut HashKeyMemoryAddress) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_memory_address) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_op_index_hash(p1: in_place_t, f: *mut HashKeyOpIndex) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_op_index_hash) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_string(p1: in_place_t, f: *mut HashKeyStringV) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_string) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_none(p1: in_place_t, f: *mut HashKeyNone) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_none) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_object_field(p1: in_place_t, f: *mut HashKeyObjectField) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_object_field) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_base_page(p1: in_place_t, f: *mut HashKeyBasePage) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_base_page) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_mutable_page(
        p1: in_place_t,
        f: *mut HashKey<HashMutablePage, *mut MutablePage, false, 8>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_mutable_page) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_object_hasher(p1: in_place_t, f: *mut HashKeyCppGCManagedBase) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_object_hasher) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_object_hasher_2(p1: in_place_t, f: *mut HashKeyCppHeapExternalObject) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_object_hasher_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_object_hasher_3(p1: in_place_t, f: *mut HashKeyExternalString) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_object_hasher_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_object_hasher_4(
        p1: in_place_t,
        f: *mut HashKey<ObjectHasher, TaggedHeapObject, false, 8>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_object_hasher_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_object_hasher_5(p1: in_place_t, f: *mut HashKeyJSObject) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_object_hasher_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_object_hasher_6(p1: in_place_t, f: *mut HashKeyStringTagged) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_object_hasher_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> {
    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_reflect_get_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceReflectGetClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_reflect_get_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_reflect_has_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceReflectHasClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_reflect_has_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_check_internalized_string_value_or_by_reference_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(
                invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_branch_result,
            ),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(
                invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_branch_result,
            ),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_construct_array_constructor_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_construct_array_constructor_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::MappedArguments as u8 }>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_branch_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<
            { CreateArgumentsType::UnmappedArguments as u8 },
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_branch_result_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure<{ CreateArgumentsType::RestParameter as u8 }>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_get_iterator_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_5,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_get_iterator_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_get_iterator_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_6,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_get_iterator_closure_branch_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_iterator_for_of_next_closure(
        p1: in_place_t,
        f: *const TryReduceArrayIteratorForOfNextClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_for_of_next_fallback_closure(
        p1: in_place_t,
        f: *const BuildForOfNextFallbackClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_for_of_next_fallback_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_new_cons_string_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_4,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_new_cons_string_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_new_cons_string_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_6,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_new_cons_string_closure_branch_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_type_of_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_type_of_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_element_access_on_string_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_element_access_on_string_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_element_access_on_typed_array_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_element_access_on_typed_array_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_element_load_on_js_array_or_js_object_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_branch_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_branch_result_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_branch_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    /// Constructs a FunctionRef from any invocable type.
    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure(
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    ) -> Self {
        Self::new_in_place_t_try_build_proxy_property_access_closure_2(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_2(
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    ) -> Self {
        Self::new_in_place_t_try_build_proxy_property_access_closure_3(IN_PLACE, f)
    }

    /// Call the underlying object.
    #[inline]
    pub unsafe fn call_branch_builder(self, args: *mut BranchBuilder<MaglevGraphBuilder>) -> BranchResult {
        BranchResult::from_raw(rt::known(self.invoker)(rt::same_bytes(self.ptr), args))
    }
}

impl FunctionRef_3 {
    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_for_each_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceArrayForEachClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_for_each_closure_eager_deopt_frame_scope),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_map_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceArrayMapClosure_4,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_map_closure_eager_deopt_frame_scope),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef_4 {
    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_for_each_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceArrayForEachClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_for_each_closure_lazy_deopt_frame_scope),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_map_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceArrayMapClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_map_closure_lazy_deopt_frame_scope),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize) -> ReduceResult> {
    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_reflect_get_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceReflectGetClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_reflect_get_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_reflect_get_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceReflectGetClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_reflect_get_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_reflect_has_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceReflectHasClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_reflect_has_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_reflect_has_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceReflectHasClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_reflect_has_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_check_internalized_string_value_or_by_reference_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(
                invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_reduce_result,
            ),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_check_internalized_string_value_or_by_reference_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCheckInternalizedStringValueOrByReferenceClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(
                invoke_object_plain_build_check_internalized_string_value_or_by_reference_closure_reduce_result_2,
            ),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(
                invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_reduce_result,
            ),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_function_prototype_apply_call_with_receiver_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceFunctionPrototypeApplyCallWithReceiverClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(
                invoke_object_plain_try_reduce_function_prototype_apply_call_with_receiver_closure_reduce_result_2,
            ),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_construct_array_constructor_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_construct_array_constructor_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_construct_array_constructor_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceConstructArrayConstructorClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_construct_array_constructor_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_5(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<
            { CreateArgumentsType::UnmappedArguments as u8 },
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_6(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<{ CreateArgumentsType::RestParameter as u8 }>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_4(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_3<
            { CreateArgumentsType::MappedArguments as u8 },
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_7(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<
            { CreateArgumentsType::MappedArguments as u8 },
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_6),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_9(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<{ CreateArgumentsType::RestParameter as u8 }>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_virtual_arguments_object_closure_8(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildVirtualArgumentsObjectClosure_2<
            { CreateArgumentsType::UnmappedArguments as u8 },
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_virtual_arguments_object_closure_reduce_result_5),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_get_iterator_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_get_iterator_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_get_iterator_closure_4(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceGetIteratorClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_get_iterator_closure_5(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_4,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_get_iterator_closure_6(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceGetIteratorClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_get_iterator_closure_reduce_result_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_iterator_for_of_next_closure_3(
        p1: in_place_t,
        f: *const TryReduceArrayIteratorForOfNextClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_iterator_for_of_next_closure_2(
        p1: in_place_t,
        f: *const TryReduceArrayIteratorForOfNextClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_iterator_for_of_next_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_for_of_next_fallback_closure_3(
        p1: in_place_t,
        f: *const BuildForOfNextFallbackClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_for_of_next_fallback_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_for_of_next_fallback_closure_2(
        p1: in_place_t,
        f: *const BuildForOfNextFallbackClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_for_of_next_fallback_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_new_cons_string_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNewConsStringClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_new_cons_string_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_new_cons_string_closure_4(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_5,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_new_cons_string_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_new_cons_string_closure_5(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_new_cons_string_closure_reduce_result_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_new_cons_string_closure_6(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildNewConsStringClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_new_cons_string_closure_reduce_result_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_type_of_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_type_of_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_type_of_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceTypeOfClosureTryReduceTypeOfClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_type_of_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_named_access_closure(
        p1: in_place_t,
        f: *const TryBuildNamedAccessClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_build_named_access_closure_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_named_access_closure_2(
        p1: in_place_t,
        f: *const TryBuildNamedAccessClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_build_named_access_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_named_access_closure_3(
        p1: in_place_t,
        f: *const TryBuildNamedAccessClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_build_named_access_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_named_access_closure_6(
        p1: in_place_t,
        f: *const TryBuildNamedAccessClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_build_named_access_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_named_access_closure_5(
        p1: in_place_t,
        f: *const TryBuildNamedAccessClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_build_named_access_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_named_access_closure_7(
        p1: in_place_t,
        f: *const TryBuildNamedAccessClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_build_named_access_closure_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_named_access_closure_4(
        p1: in_place_t,
        f: *const TryBuildNamedAccessClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_build_named_access_closure_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_element_access_on_string_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_element_access_on_string_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_element_access_on_string_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildElementAccessOnStringClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_element_access_on_string_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_element_access_on_typed_array_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_element_access_on_typed_array_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_element_access_on_typed_array_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildElementAccessOnTypedArrayClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_element_access_on_typed_array_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_element_load_on_js_array_or_js_object_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_element_load_on_js_array_or_js_object_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildElementLoadOnJSArrayOrJSObjectClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_element_load_on_js_array_or_js_object_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_5(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_4(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_6(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_reduce_result),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_7(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_9(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_6),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_build_proxy_property_access_closure_8(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_build_proxy_property_access_closure_reduce_result_5),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_visit_set_private_field_closure(
        p1: in_place_t,
        f: *const VisitSetPrivateFieldClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_visit_set_private_field_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_visit_set_keyed_property_closure(
        p1: in_place_t,
        f: *const VisitSetKeyedPropertyClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_visit_set_keyed_property_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_visit_define_keyed_own_property_closure(
        p1: in_place_t,
        f: *const VisitDefineKeyedOwnPropertyClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_visit_define_keyed_own_property_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure_3(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure_6),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure_8(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure_6(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure_7),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure_5(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure_7(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure_4(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure_5),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_with_array_iteration_args_closure_2(
        p1: in_place_t,
        f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_with_array_iteration_args_closure_8),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_4<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_3<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_5(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_5),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_6(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_5<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_6),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_8(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_8),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_7(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_7),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_10(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_10),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_9(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_9),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_12(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_11),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_prototype_at_closure_11(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceArrayPrototypeAtClosure_6<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_prototype_at_closure_12),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_max_closure(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MaxClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_max_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_max_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MaxClosure<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_max_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_max_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_max_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_max_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MaxClosure_2<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_max_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_min_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MinClosure<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_min_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_min_closure(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MinClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_min_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_min_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_min_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_min_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32MinClosure_2<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_min_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_3<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_4<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure_6(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure_5(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure_7(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_int32_sign_closure_8(
        p1: in_place_t,
        f: *const MaglevReducerBuildInt32SignClosure_2<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_int32_sign_closure_8) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_3<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_4<MaglevGraphBuilder>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure_5(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure_6(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure_8(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphOptimizer>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure_8) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_float64_sign_closure_7(
        p1: in_place_t,
        f: *const MaglevReducerBuildFloat64SignClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_float64_sign_closure_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_at_closure(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_at_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_at_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_at_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_at_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_at_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_at_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_at_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_code_at_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_code_at_closure(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_code_at_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_code_at_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_char_code_at_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCharCodeAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_char_code_at_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_code_point_at_closure(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_code_point_at_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_code_point_at_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_code_point_at_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_code_point_at_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeCodePointAtClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_code_point_at_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_slice_closure_2(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_slice_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_slice_closure(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_slice_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_slice_closure_3(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_slice_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_string_prototype_slice_closure_4(
        p1: in_place_t,
        f: *const MaglevReducerTryReduceStringPrototypeSliceClosure_2<
            MaglevGraphOptimizer,
            SubgraphMaglevGraphOptimizer,
        >,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_string_prototype_slice_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_maglev_graph_builder_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_maglev_graph_builder_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_maglev_graph_builder_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderClosure_2,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_maglev_graph_builder_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure(f: *const TryBuildNamedAccessClosure) -> Self {
        Self::new_in_place_t_try_build_named_access_closure_2(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_2(f: *const TryBuildNamedAccessClosure) -> Self {
        Self::new_in_place_t_try_build_named_access_closure_3(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_5(f: *const TryBuildNamedAccessClosure) -> Self {
        Self::new_in_place_t_try_build_named_access_closure_6(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_4(f: *const TryBuildNamedAccessClosure) -> Self {
        Self::new_in_place_t_try_build_named_access_closure_5(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_6(f: *const TryBuildNamedAccessClosure) -> Self {
        Self::new_in_place_t_try_build_named_access_closure_7(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_3(f: *const TryBuildNamedAccessClosure) -> Self {
        Self::new_in_place_t_try_build_named_access_closure_4(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_3(
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2,
    ) -> Self {
        Self::new_in_place_t_try_build_proxy_property_access_closure_4(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_4(
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2,
    ) -> Self {
        Self::new_in_place_t_try_build_proxy_property_access_closure_6(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_6(
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    ) -> Self {
        Self::new_in_place_t_try_build_proxy_property_access_closure_9(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_5(
        f: *const MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    ) -> Self {
        Self::new_in_place_t_try_build_proxy_property_access_closure_8(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure_2(
        f: *const TryWithArrayIterationArgsClosure<MaglevGraphBuilder>,
    ) -> Self {
        Self::new_in_place_t_try_with_array_iteration_args_closure_3(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure_3(
        f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>,
    ) -> Self {
        Self::new_in_place_t_try_with_array_iteration_args_closure_6(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure_4(
        f: *const TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>,
    ) -> Self {
        Self::new_in_place_t_try_with_array_iteration_args_closure_7(IN_PLACE, f)
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure(
        f: *const TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>,
    ) -> Self {
        Self::new_in_place_t_try_with_array_iteration_args_closure_2(IN_PLACE, f)
    }
}

impl FunctionRef<unsafe fn(usize, i32) -> ReduceResult> {
    #[inline]
    pub unsafe fn new_in_place_t_build_call_known_js_function_closure(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_call_known_js_function_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_call_known_js_function_closure_2(
        p1: in_place_t,
        f: *const MaglevGraphBuilderBuildCallKnownJSFunctionClosure_2,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_call_known_js_function_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_visit_call_closure(p1: in_place_t, f: *const VisitCallClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_visit_call_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult> {
    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_map_closure_3(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceArrayMapClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_map_closure_reduce_result_void_ptr),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult> {
    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_array_map_closure_4(
        p1: in_place_t,
        f: *const MaglevGraphBuilderTryReduceArrayMapClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_array_map_closure_reduce_result_value_node),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_try_reduce_collection_iterator_prototype_next_closure(
        p1: in_place_t,
        f: *const TryReduceCollectionIteratorPrototypeNextClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_try_reduce_collection_iterator_prototype_next_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_value_node_fn(self, args: *mut ValueNode, args_2: *mut ValueNode) -> ReduceResult {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), args, args_2)
    }
}

impl FunctionRef<unsafe fn(usize)> {
    #[inline]
    pub unsafe fn new_in_place_t_iterate_pointers_for_testing_closure(
        p1: in_place_t,
        f: *mut IteratePointersForTestingClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_iterate_pointers_for_testing_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_finalize_garbage_collection_closure(
        p1: in_place_t,
        f: *mut FinalizeGarbageCollectionClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_finalize_garbage_collection_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_visit_local_roots_closure(p1: in_place_t, f: *mut VisitLocalRootsClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_visit_local_roots_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_collect_garbage_for_testing_closure(
        p1: in_place_t,
        f: *mut CollectGarbageForTestingClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_collect_garbage_for_testing_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_collect_garbage_closure(p1: in_place_t, f: *mut HeapCollectGarbageClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_collect_garbage_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_mark_reachable_objects_closure(
        p1: in_place_t,
        f: *mut MarkReachableObjectsClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_mark_reachable_objects_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_background_thread_while_parked_closure_2(
        p1: in_place_t,
        f: *mut ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_background_thread_while_parked_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_background_thread_while_parked_closure(
        p1: in_place_t,
        f: *mut ExecuteBackgroundThreadWhileParkedClosure<ExecuteJobImplClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_background_thread_while_parked_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_3(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<LockMutexClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_6) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_7(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ParkedJoinClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_4) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_6(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_5) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_12(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_7) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_9(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ParkedWaitClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_10(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<EnterGlobalSafepointScopeClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_5(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<ParkedMutexGuardClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_3) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_while_parked_closure_13(
        p1: in_place_t,
        f: *mut ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_execute_while_parked_closure_8) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_2(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<DeinitClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_8(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_3),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_22(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_4),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_execute_main_thread_while_parked_closure_3(
        p1: in_place_t,
        f: *mut ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_execute_main_thread_while_parked_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_sleep_in_safepoint_closure(p1: in_place_t, f: *mut SleepInSafepointClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_sleep_in_safepoint_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_take_snapshot_closure(p1: in_place_t, f: *mut TakeSnapshotClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_take_snapshot_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_write_snapshot_to_disk_after_gc_closure(
        p1: in_place_t,
        f: *mut WriteSnapshotToDiskAfterGCClosure,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_write_snapshot_to_disk_after_gc_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_query_objects_closure(p1: in_place_t, f: *mut QueryObjectsClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_query_objects_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_fn(self) { rt::known(self.invoker)(rt::same_bytes(self.ptr)); }
}

impl FunctionRef<unsafe fn(usize, *const ctrl_t, *mut rt::c_void)> {
    #[inline]
    pub unsafe fn new_in_place_t_erase_if_closure(
        p1: in_place_t,
        f: *mut HashtableFreeFunctionsAccessEraseIfClosure,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_erase_if_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, usize, i32)> {
    #[inline]
    pub unsafe fn new_in_place_t_build_wasm_stack_entry_wrapper_closure(
        p1: in_place_t,
        f: *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_build_wasm_stack_entry_wrapper_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_build_wasm_stack_entry_wrapper_closure_2(
        p1: in_place_t,
        f: *const WasmWrapperTSGraphBuilderBuildWasmStackEntryWrapperClosure_2,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_build_wasm_stack_entry_wrapper_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_iterate_wasm_fx_roots_closure(
        p1: in_place_t,
        f: *const IterateWasmFXRootsClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_iterate_wasm_fx_roots_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_get_buffer_size_and_alignment_for_closure_2(
        p1: in_place_t,
        f: *const GetBufferSizeAndAlignmentForClosure<CanonicalValueType>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_get_buffer_size_and_alignment_for_closure_2),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_get_buffer_size_and_alignment_for_closure(
        p1: in_place_t,
        f: *const GetBufferSizeAndAlignmentForClosure<ValueType>,
    ) -> Self {
        let mut this = Self {
            ptr: rt::room!(VoidPtr),
            invoker: Some(invoke_object_plain_get_buffer_size_and_alignment_for_closure),
        };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_cont_bind_closure(p1: in_place_t, f: *const ContBindClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_cont_bind_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_unpack_resume_returns_closure(
        p1: in_place_t,
        f: *const UnpackResumeReturnsClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_unpack_resume_returns_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_resume_closure(p1: in_place_t, f: *const ResumeClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_resume_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_resume_handler_closure(p1: in_place_t, f: *const ResumeHandlerClosure) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_resume_handler_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_switch_closure(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterfaceSwitchClosure,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_switch_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_suspend_closure(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterfaceSuspendClosure,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_suspend_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_suspend_closure_2(
        p1: in_place_t,
        f: *const TurboshaftGraphBuildingInterfaceSuspendClosure_2,
    ) -> Self {
        let mut this = Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_suspend_closure_2) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }
}

impl FunctionRef<unsafe fn(usize, u8, u8)> {
    #[inline]
    pub unsafe fn new_in_place_t_skip_until_one_of_masked3_closure(
        p1: in_place_t,
        f: *const SkipUntilOneOfMasked3Closure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_skip_until_one_of_masked3_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn new_in_place_t_skip_until_bit_in_table_closure(
        p1: in_place_t,
        f: *const SkipUntilBitInTableClosure,
    ) -> Self {
        let mut this =
            Self { ptr: rt::room!(VoidPtr), invoker: Some(invoke_object_plain_skip_until_bit_in_table_closure) };
        this.ptr.obj = f as *const rt::c_void;
        this
    }

    #[inline]
    pub unsafe fn call_register(self, args: Register, args_2: Register) {
        rt::known(self.invoker)(rt::same_bytes(self.ptr), rt::same_bytes(args), rt::same_bytes(args_2));
    }
}
