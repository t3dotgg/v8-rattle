// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-decoder.cc, src/interpreter/bytecode-decoder.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::ios::{dec, hex, ios, ios_base};
use crate::lib::streambuf::streambuf;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::base_ReadUnalignedValue_usize_28_77a81;
use crate::src::codegen::bailout_reason::{AbortReason, GetAbortReason};
use crate::src::common::globals::{BinaryOperationFeedback, CompareOperationFeedback};
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandType, operand_scale, operand_size, operand_type};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::interpreter::interpreter_intrinsics::{IntrinsicsHelper, IntrinsicsHelper_IntrinsicId};
use crate::src::objects::casting::TryCast_String__Object_Tagged;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{TaggedArrayBase_bb52, TrustedFixedArray};
use crate::src::objects::objects::{Brief, op_shl};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};

impl BytecodeDecoder {
    /// Decodes a register operand in a byte array.
    pub unsafe fn DecodeRegisterOperand(
        operand_start: usize,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> Register {
        let operand = Self::DecodeSignedOperand(operand_start, operand_type, operand_scale);
        Register::FromOperand(operand)
    }

    /// Decodes a register list operand in a byte array.
    pub unsafe fn DecodeRegisterListOperand(
        operand_start: usize,
        count: u32,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> RegisterList {
        let first_reg = Self::DecodeRegisterOperand(operand_start, operand_type, operand_scale);
        RegisterList::new_i32(first_reg.index(), count as i32)
    }

    /// Decodes a signed operand in a byte array.
    pub unsafe fn DecodeSignedOperand(
        operand_start: usize,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> i32 {
        match Bytecodes::SizeOfOperand(operand_type, operand_scale) {
            operand_size::kByte => return *(operand_start as *const i8) as i32,
            operand_size::kShort => return base_ReadUnalignedValue_usize_28_77a81::<u16>(operand_start) as i16 as i32,
            operand_size::kQuad => return base_ReadUnalignedValue_usize_28_77a81::<u32>(operand_start) as i32,
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        0
    }

    /// Decodes an unsigned operand in a byte array.
    pub unsafe fn DecodeUnsignedOperand(
        operand_start: usize,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> u32 {
        match Bytecodes::SizeOfOperand(operand_type, operand_scale) {
            operand_size::kByte => return *(operand_start as *const u8) as u32,
            operand_size::kShort => return base_ReadUnalignedValue_usize_28_77a81::<u16>(operand_start) as u32,
            operand_size::kQuad => return base_ReadUnalignedValue_usize_28_77a81::<u32>(operand_start),
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        0
    }

    /// Separate function for racy embedded feedback value read, so that we can
    /// explicitly suppress TSAN check. Concurrent compilers promise that
    /// this race is benign (as the worst-case outcome is a deoptimization).
    pub unsafe fn RacyDecodeEmbeddedFeedback(operand_start: usize) -> u8 { *(operand_start as *const u8) }
}

pub unsafe fn NameForRuntimeId(idx: Runtime_FunctionId) -> *const i8 { (*Runtime::FunctionForId(idx)).name }

pub unsafe fn NameForNativeContextIndex(idx: u32) -> *const i8 {
    match idx {
        Context::GLOBAL_PROXY_INDEX => c"global_proxy_object".as_ptr(),
        Context::EMBEDDER_DATA_INDEX => c"embedder_data".as_ptr(),
        Context::CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX => c"continuation_preserved_embedder_data".as_ptr(),
        Context::GENERATOR_NEXT_INTERNAL => c"generator_next_internal".as_ptr(),
        Context::ASYNC_MODULE_EVALUATE_INTERNAL => c"async_module_evaluate_internal".as_ptr(),
        Context::REFLECT_APPLY_INDEX => c"reflect_apply".as_ptr(),
        Context::REFLECT_CONSTRUCT_INDEX => c"reflect_construct".as_ptr(),
        Context::PERFORM_PROMISE_THEN_INDEX => c"perform_promise_then".as_ptr(),
        Context::PROMISE_THEN_INDEX => c"promise_then".as_ptr(),
        Context::PROMISE_RESOLVE_INDEX => c"promise_resolve".as_ptr(),
        Context::FUNCTION_PROTOTYPE_APPLY_INDEX => c"function_prototype_apply".as_ptr(),
        Context::UINT8_ARRAY_FUN_INDEX => c"uint8_array_fun".as_ptr(),
        Context::INT8_ARRAY_FUN_INDEX => c"int8_array_fun".as_ptr(),
        Context::UINT16_ARRAY_FUN_INDEX => c"uint16_array_fun".as_ptr(),
        Context::INT16_ARRAY_FUN_INDEX => c"int16_array_fun".as_ptr(),
        Context::UINT32_ARRAY_FUN_INDEX => c"uint32_array_fun".as_ptr(),
        Context::INT32_ARRAY_FUN_INDEX => c"int32_array_fun".as_ptr(),
        Context::BIGUINT64_ARRAY_FUN_INDEX => c"biguint64_array_fun".as_ptr(),
        Context::BIGINT64_ARRAY_FUN_INDEX => c"bigint64_array_fun".as_ptr(),
        Context::UINT8_CLAMPED_ARRAY_FUN_INDEX => c"uint8_clamped_array_fun".as_ptr(),
        Context::FLOAT32_ARRAY_FUN_INDEX => c"float32_array_fun".as_ptr(),
        Context::FLOAT64_ARRAY_FUN_INDEX => c"float64_array_fun".as_ptr(),
        Context::FLOAT16_ARRAY_FUN_INDEX => c"float16_array_fun".as_ptr(),
        Context::RAB_GSAB_UINT8_ARRAY_MAP_INDEX => c"rab_gsab_uint8_array_map".as_ptr(),
        Context::RAB_GSAB_INT8_ARRAY_MAP_INDEX => c"rab_gsab_int8_array_map".as_ptr(),
        Context::RAB_GSAB_UINT16_ARRAY_MAP_INDEX => c"rab_gsab_uint16_array_map".as_ptr(),
        Context::RAB_GSAB_INT16_ARRAY_MAP_INDEX => c"rab_gsab_int16_array_map".as_ptr(),
        Context::RAB_GSAB_UINT32_ARRAY_MAP_INDEX => c"rab_gsab_uint32_array_map".as_ptr(),
        Context::RAB_GSAB_INT32_ARRAY_MAP_INDEX => c"rab_gsab_int32_array_map".as_ptr(),
        Context::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX => c"rab_gsab_biguint64_array_map".as_ptr(),
        Context::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX => c"rab_gsab_bigint64_array_map".as_ptr(),
        Context::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX => c"rab_gsab_uint8_clamped_array_map".as_ptr(),
        Context::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX => c"rab_gsab_float32_array_map".as_ptr(),
        Context::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX => c"rab_gsab_float64_array_map".as_ptr(),
        Context::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX => c"rab_gsab_float16_array_map".as_ptr(),
        Context::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX => c"abstract_module_source_function".as_ptr(),
        Context::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX => c"abstract_module_source_prototype".as_ptr(),
        Context::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX => c"accessor_property_descriptor_map".as_ptr(),
        Context::ALLOW_CODE_GEN_FROM_STRINGS_INDEX => c"allow_code_gen_from_strings".as_ptr(),
        Context::ARRAY_BUFFER_FUN_INDEX => c"array_buffer_fun".as_ptr(),
        Context::ARRAY_BUFFER_MAP_INDEX => c"array_buffer_map".as_ptr(),
        Context::ARRAY_BUFFER_NOINIT_FUN_INDEX => c"array_buffer_noinit_fun".as_ptr(),
        Context::ARRAY_FUNCTION_INDEX => c"array_function".as_ptr(),
        Context::ARRAY_JOIN_STACK_INDEX => c"array_join_stack".as_ptr(),
        Context::ARRAY_FROM_ASYNC_INDEX => c"from_async".as_ptr(),
        Context::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX => c"async_from_sync_iterator_map".as_ptr(),
        Context::ASYNC_FUNCTION_FUNCTION_INDEX => c"async_function_constructor".as_ptr(),
        Context::ASYNC_FUNCTION_OBJECT_MAP_INDEX => c"async_function_object_map".as_ptr(),
        Context::ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX => c"async_generator_function_function".as_ptr(),
        Context::BIGINT_FUNCTION_INDEX => c"bigint_function".as_ptr(),
        Context::BOOLEAN_FUNCTION_INDEX => c"boolean_function".as_ptr(),
        Context::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX => c"bound_function_with_constructor_map".as_ptr(),
        Context::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX => c"bound_function_without_constructor_map".as_ptr(),
        Context::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX => c"call_as_constructor_delegate".as_ptr(),
        Context::CALL_AS_FUNCTION_DELEGATE_INDEX => c"call_as_function_delegate".as_ptr(),
        Context::CALLSITE_FUNCTION_INDEX => c"callsite_function".as_ptr(),
        Context::CONTEXT_EXTENSION_FUNCTION_INDEX => c"context_extension_function".as_ptr(),
        Context::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX => c"data_property_descriptor_map".as_ptr(),
        Context::DATA_VIEW_FUN_INDEX => c"data_view_fun".as_ptr(),
        Context::DATE_FUNCTION_INDEX => c"date_function".as_ptr(),
        Context::DEBUG_CONTEXT_ID_INDEX => c"debug_context_id".as_ptr(),
        Context::EMPTY_FUNCTION_INDEX => c"empty_function".as_ptr(),
        Context::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX => c"error_message_for_code_gen_from_strings".as_ptr(),
        Context::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX => c"error_message_for_wasm_code_gen".as_ptr(),
        Context::ERRORS_THROWN_INDEX => c"errors_thrown".as_ptr(),
        Context::EXTRAS_BINDING_OBJECT_INDEX => c"extras_binding_object".as_ptr(),
        Context::FAST_ALIASED_ARGUMENTS_MAP_INDEX => c"fast_aliased_arguments_map".as_ptr(),
        Context::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX => c"fast_template_instantiations_cache".as_ptr(),
        Context::FUNCTION_FUNCTION_INDEX => c"function_function".as_ptr(),
        Context::FUNCTION_PROTOTYPE_INDEX => c"function_prototype".as_ptr(),
        Context::GENERATOR_FUNCTION_FUNCTION_INDEX => c"generator_function_function".as_ptr(),
        Context::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX => c"generator_object_prototype_map".as_ptr(),
        Context::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX => c"async_generator_object_prototype_map".as_ptr(),
        Context::INITIAL_ARRAY_ITERATOR_MAP_INDEX => c"initial_array_iterator_map".as_ptr(),
        Context::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX => c"initial_array_iterator_prototype".as_ptr(),
        Context::INITIAL_ARRAY_PROTOTYPE_INDEX => c"initial_array_prototype".as_ptr(),
        Context::INITIAL_ERROR_PROTOTYPE_INDEX => c"initial_error_prototype".as_ptr(),
        Context::INITIAL_GENERATOR_PROTOTYPE_INDEX => c"initial_generator_prototype".as_ptr(),
        Context::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX => c"initial_async_iterator_prototype".as_ptr(),
        Context::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX => c"initial_async_generator_prototype".as_ptr(),
        Context::INITIAL_ITERATOR_FUNCTION_INDEX => c"initial_iterator_function".as_ptr(),
        Context::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX => c"initial_iterator_helper_prototype".as_ptr(),
        Context::INITIAL_ITERATOR_PROTOTYPE_INDEX => c"initial_iterator_prototype".as_ptr(),
        Context::INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX => c"initial_disposable_stack_prototype".as_ptr(),
        Context::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX => c"initial_map_iterator_prototype".as_ptr(),
        Context::INITIAL_MAP_PROTOTYPE_MAP_INDEX => c"initial_map_prototype_map".as_ptr(),
        Context::INITIAL_OBJECT_PROTOTYPE_INDEX => c"initial_object_prototype".as_ptr(),
        Context::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX => c"initial_set_iterator_prototype".as_ptr(),
        Context::INITIAL_SET_PROTOTYPE_INDEX => c"initial_set_prototype".as_ptr(),
        Context::INITIAL_SET_PROTOTYPE_MAP_INDEX => c"initial_set_prototype_map".as_ptr(),
        Context::INITIAL_STRING_ITERATOR_MAP_INDEX => c"initial_string_iterator_map".as_ptr(),
        Context::INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX => c"initial_string_iterator_prototype".as_ptr(),
        Context::INITIAL_STRING_PROTOTYPE_INDEX => c"initial_string_prototype".as_ptr(),
        Context::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX => c"initial_weakmap_prototype_map".as_ptr(),
        Context::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX => c"initial_weakset_prototype_map".as_ptr(),
        Context::INTL_COLLATOR_FUNCTION_INDEX => c"intl_collator_function".as_ptr(),
        Context::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX => c"intl_date_time_format_function".as_ptr(),
        Context::INTL_DISPLAY_NAMES_FUNCTION_INDEX => c"intl_display_names_function".as_ptr(),
        Context::INTL_DURATION_FORMAT_FUNCTION_INDEX => c"intl_duration_format_function".as_ptr(),
        Context::INTL_NUMBER_FORMAT_FUNCTION_INDEX => c"intl_number_format_function".as_ptr(),
        Context::INTL_LOCALE_FUNCTION_INDEX => c"intl_locale_function".as_ptr(),
        Context::INTL_LIST_FORMAT_FUNCTION_INDEX => c"intl_list_format_function".as_ptr(),
        Context::INTL_PLURAL_RULES_FUNCTION_INDEX => c"intl_plural_rules_function".as_ptr(),
        Context::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX => c"intl_relative_time_format_function".as_ptr(),
        Context::INTL_SEGMENTER_FUNCTION_INDEX => c"intl_segmenter_function".as_ptr(),
        Context::INTL_SEGMENTS_MAP_INDEX => c"intl_segments_map".as_ptr(),
        Context::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX => c"intl_segment_data_object_map".as_ptr(),
        Context::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX => c"intl_segment_data_object_wordlike_map".as_ptr(),
        Context::INTL_SEGMENT_ITERATOR_MAP_INDEX => c"intl_segment_iterator_map".as_ptr(),
        Context::ITERATOR_FILTER_HELPER_MAP_INDEX => c"iterator_filter_helper_map".as_ptr(),
        Context::ITERATOR_MAP_HELPER_MAP_INDEX => c"iterator_map_helper_map".as_ptr(),
        Context::ITERATOR_TAKE_HELPER_MAP_INDEX => c"iterator_take_helper_map".as_ptr(),
        Context::ITERATOR_DROP_HELPER_MAP_INDEX => c"iterator_drop_helper_map".as_ptr(),
        Context::ITERATOR_FLAT_MAP_HELPER_MAP_INDEX => c"iterator_flatMap_helper_map".as_ptr(),
        Context::ITERATOR_CONCAT_HELPER_MAP_INDEX => c"iterator_concat_helper_map".as_ptr(),
        Context::ITERATOR_ZIP_HELPER_MAP_INDEX => c"iterator_zip_helper_map".as_ptr(),
        Context::ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX => c"iterator_zip_keyed_helper_map".as_ptr(),
        Context::ITERATOR_FUNCTION_INDEX => c"iterator_function".as_ptr(),
        Context::VALID_ITERATOR_WRAPPER_MAP_INDEX => c"valid_iterator_wrapper_map".as_ptr(),
        Context::ITERATOR_RESULT_MAP_INDEX => c"iterator_result_map".as_ptr(),
        Context::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX => c"js_array_packed_smi_elements_map".as_ptr(),
        Context::JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX => c"js_array_holey_smi_elements_map".as_ptr(),
        Context::JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX => c"js_array_packed_elements_map".as_ptr(),
        Context::JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX => c"js_array_holey_elements_map".as_ptr(),
        Context::JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX => c"js_array_packed_double_elements_map".as_ptr(),
        Context::JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX => c"js_array_holey_double_elements_map".as_ptr(),
        Context::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP => c"js_array_template_literal_object_map".as_ptr(),
        Context::JS_DISPOSABLE_STACK_FUNCTION_INDEX => c"js_disposable_stack_function".as_ptr(),
        Context::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX => c"js_async_disposable_stack_function".as_ptr(),
        Context::JS_DISPOSABLE_STACK_MAP_INDEX => c"js_disposable_stack_map".as_ptr(),
        Context::JS_MAP_FUN_INDEX => c"js_map_fun".as_ptr(),
        Context::JS_MAP_MAP_INDEX => c"js_map_map".as_ptr(),
        Context::JS_MODULE_NAMESPACE_MAP => c"js_module_namespace_map".as_ptr(),
        Context::JS_DEFERRED_MODULE_NAMESPACE_MAP => c"js_deferred_module_namespace_map".as_ptr(),
        Context::JS_RAW_JSON_MAP => c"js_raw_json_map".as_ptr(),
        Context::JS_SET_FUN_INDEX => c"js_set_fun".as_ptr(),
        Context::JS_SET_MAP_INDEX => c"js_set_map".as_ptr(),
        Context::JS_WEAK_MAP_FUN_INDEX => c"js_weak_map_fun".as_ptr(),
        Context::JS_WEAK_SET_FUN_INDEX => c"js_weak_set_fun".as_ptr(),
        Context::JS_WEAK_REF_FUNCTION_INDEX => c"js_weak_ref_fun".as_ptr(),
        Context::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX => c"js_finalization_registry_fun".as_ptr(),
        Context::JSON_OBJECT => c"json_object".as_ptr(),
        Context::PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX => c"promise_withresolvers_result_map".as_ptr(),
        Context::META_MAP_INDEX => c"meta_map".as_ptr(),
        Context::FUNCTION_CONTEXT_MAP_INDEX => c"function_context_map".as_ptr(),
        Context::MODULE_CONTEXT_MAP_INDEX => c"module_context_map".as_ptr(),
        Context::EVAL_CONTEXT_MAP_INDEX => c"eval_context_map".as_ptr(),
        Context::SCRIPT_CONTEXT_MAP_INDEX => c"script_context_map".as_ptr(),
        Context::AWAIT_CONTEXT_MAP_INDEX => c"await_context_map".as_ptr(),
        Context::BLOCK_CONTEXT_MAP_INDEX => c"block_context_map".as_ptr(),
        Context::CATCH_CONTEXT_MAP_INDEX => c"catch_context_map".as_ptr(),
        Context::WITH_CONTEXT_MAP_INDEX => c"with_context_map".as_ptr(),
        Context::DEBUG_EVALUATE_CONTEXT_MAP_INDEX => c"debug_evaluate_context_map".as_ptr(),
        Context::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX => c"js_rab_gsab_data_view_map".as_ptr(),
        Context::MAP_CACHE_INDEX => c"map_cache".as_ptr(),
        Context::MAP_KEY_ITERATOR_MAP_INDEX => c"map_key_iterator_map".as_ptr(),
        Context::MAP_KEY_VALUE_ITERATOR_MAP_INDEX => c"map_key_value_iterator_map".as_ptr(),
        Context::MAP_VALUE_ITERATOR_MAP_INDEX => c"map_value_iterator_map".as_ptr(),
        Context::MATH_RANDOM_INDEX_INDEX => c"math_random_index".as_ptr(),
        Context::MATH_RANDOM_STATE_INDEX => c"math_random_state".as_ptr(),
        Context::MATH_RANDOM_CACHE_INDEX => c"math_random_cache".as_ptr(),
        Context::NORMALIZED_MAP_CACHE_INDEX => c"normalized_map_cache".as_ptr(),
        Context::NUMBER_FUNCTION_INDEX => c"number_function".as_ptr(),
        Context::OBJECT_FUNCTION_INDEX => c"object_function".as_ptr(),
        Context::OBJECT_FUNCTION_PROTOTYPE_INDEX => c"object_function_prototype".as_ptr(),
        Context::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX => c"object_function_prototype_map".as_ptr(),
        Context::PROMISE_HOOK_INIT_FUNCTION_INDEX => c"promise_hook_init_function".as_ptr(),
        Context::PROMISE_HOOK_BEFORE_FUNCTION_INDEX => c"promise_hook_before_function".as_ptr(),
        Context::PROMISE_HOOK_AFTER_FUNCTION_INDEX => c"promise_hook_after_function".as_ptr(),
        Context::PROMISE_HOOK_RESOLVE_FUNCTION_INDEX => c"promise_hook_resolve_function".as_ptr(),
        Context::PROXY_CALLABLE_MAP_INDEX => c"proxy_callable_map".as_ptr(),
        Context::PROXY_CONSTRUCTOR_MAP_INDEX => c"proxy_constructor_map".as_ptr(),
        Context::PROXY_FUNCTION_INDEX => c"proxy_function".as_ptr(),
        Context::PROXY_MAP_INDEX => c"proxy_map".as_ptr(),
        Context::PROXY_REVOCABLE_RESULT_MAP_INDEX => c"proxy_revocable_result_map".as_ptr(),
        Context::PROMISE_PROTOTYPE_INDEX => c"promise_prototype".as_ptr(),
        Context::RECORDER_CONTEXT_ID => c"recorder_context_id".as_ptr(),
        Context::REGEXP_EXEC_FUNCTION_INDEX => c"regexp_exec_function".as_ptr(),
        Context::REGEXP_FUNCTION_INDEX => c"regexp_function".as_ptr(),
        Context::REGEXP_LAST_MATCH_INFO_INDEX => c"regexp_last_match_info".as_ptr(),
        Context::REGEXP_MATCH_ALL_FUNCTION_INDEX => c"regexp_match_all_function".as_ptr(),
        Context::REGEXP_MATCH_FUNCTION_INDEX => c"regexp_match_function".as_ptr(),
        Context::REGEXP_PROTOTYPE_INDEX => c"regexp_prototype".as_ptr(),
        Context::REGEXP_PROTOTYPE_MAP_INDEX => c"regexp_prototype_map".as_ptr(),
        Context::REGEXP_REPLACE_FUNCTION_INDEX => c"regexp_replace_function".as_ptr(),
        Context::REGEXP_RESULT_MAP_INDEX => c"regexp_result_map".as_ptr(),
        Context::REGEXP_RESULT_WITH_INDICES_MAP_INDEX => c"regexp_result_with_indices_map".as_ptr(),
        Context::REGEXP_RESULT_INDICES_MAP_INDEX => c"regexp_result_indices_map".as_ptr(),
        Context::REGEXP_SEARCH_FUNCTION_INDEX => c"regexp_search_function".as_ptr(),
        Context::REGEXP_SPLIT_FUNCTION_INDEX => c"regexp_split_function".as_ptr(),
        Context::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX => {
            c"initial_regexp_string_iterator_prototype_map".as_ptr()
        }
        Context::SCRIPT_CONTEXT_TABLE_INDEX => c"script_context_table".as_ptr(),
        Context::SCRIPT_EXECUTION_CALLBACK_INDEX => c"script_execution_callback".as_ptr(),
        Context::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX => c"temporal_get_epoch_nanoseconds_callback".as_ptr(),
        Context::SECURITY_TOKEN_INDEX => c"security_token".as_ptr(),
        Context::SERIALIZED_OBJECTS => c"serialized_objects".as_ptr(),
        Context::SET_VALUE_ITERATOR_MAP_INDEX => c"set_value_iterator_map".as_ptr(),
        Context::SET_KEY_VALUE_ITERATOR_MAP_INDEX => c"set_key_value_iterator_map".as_ptr(),
        Context::SHARED_ARRAY_BUFFER_FUN_INDEX => c"shared_array_buffer_fun".as_ptr(),
        Context::SLOPPY_ARGUMENTS_MAP_INDEX => c"sloppy_arguments_map".as_ptr(),
        Context::SLOW_ALIASED_ARGUMENTS_MAP_INDEX => c"slow_aliased_arguments_map".as_ptr(),
        Context::STRICT_ARGUMENTS_MAP_INDEX => c"strict_arguments_map".as_ptr(),
        Context::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP => c"slow_object_with_null_prototype_map".as_ptr(),
        Context::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP => c"slow_object_with_object_prototype_map".as_ptr(),
        Context::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX => c"slow_template_instantiations_cache".as_ptr(),
        Context::ATOMICS_WAITASYNC_PROMISES => c"atomics_waitasync_promises".as_ptr(),
        Context::SET_UINT8_ARRAY_RESULT_MAP => c"set_unit8_array_result_map".as_ptr(),
        Context::WASM_DEBUG_MAPS => c"wasm_debug_maps".as_ptr(),
        Context::INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX => c"initial_array_prototype_validity_cell".as_ptr(),
        Context::FUNCTION_MAP_INDEX => c"function_map".as_ptr(),
        Context::FUNCTION_WITH_NAME_MAP_INDEX => c"function_with_name_map".as_ptr(),
        Context::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX => c"function_without_prototype_map".as_ptr(),
        Context::METHOD_WITH_NAME_MAP_INDEX => c"method_with_name_map".as_ptr(),
        Context::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX => c"function_with_readonly_prototype_map".as_ptr(),
        Context::ASYNC_FUNCTION_MAP_INDEX => c"async_function_map".as_ptr(),
        Context::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX => c"async_function_with_name_map".as_ptr(),
        Context::GENERATOR_FUNCTION_MAP_INDEX => c"generator_function_map".as_ptr(),
        Context::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX => c"generator_function_with_name_map".as_ptr(),
        Context::ASYNC_GENERATOR_FUNCTION_MAP_INDEX => c"async_generator_function_map".as_ptr(),
        Context::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX => c"async_generator_function_with_name_map".as_ptr(),
        Context::CLASS_FUNCTION_MAP_INDEX => c"class_function_map".as_ptr(),
        Context::STRING_FUNCTION_INDEX => c"string_function".as_ptr(),
        Context::STRING_FUNCTION_PROTOTYPE_MAP_INDEX => c"string_function_prototype_map".as_ptr(),
        Context::SYMBOL_FUNCTION_INDEX => c"symbol_function".as_ptr(),
        Context::IS_WASM_JS_INSTALLED_INDEX => c"is_wasm_js_installed".as_ptr(),
        Context::IS_WASM_JSPI_INSTALLED_INDEX => c"is_wasm_jspi_installed".as_ptr(),
        Context::WASM_WEBASSEMBLY_OBJECT_INDEX => c"wasm_webassembly_object".as_ptr(),
        Context::WASM_EXPORTED_FUNCTION_MAP_INDEX => c"wasm_exported_function_map".as_ptr(),
        Context::WASM_TAG_CONSTRUCTOR_INDEX => c"wasm_tag_constructor".as_ptr(),
        Context::WASM_EXCEPTION_CONSTRUCTOR_INDEX => c"wasm_exception_constructor".as_ptr(),
        Context::WASM_GLOBAL_CONSTRUCTOR_INDEX => c"wasm_global_constructor".as_ptr(),
        Context::WASM_INSTANCE_CONSTRUCTOR_INDEX => c"wasm_instance_constructor".as_ptr(),
        Context::WASM_JS_TAG_INDEX => c"wasm_js_tag".as_ptr(),
        Context::WASM_MEMORY_CONSTRUCTOR_INDEX => c"wasm_memory_constructor".as_ptr(),
        Context::WASM_MODULE_CONSTRUCTOR_INDEX => c"wasm_module_constructor".as_ptr(),
        Context::WASM_TABLE_CONSTRUCTOR_INDEX => c"wasm_table_constructor".as_ptr(),
        Context::WASM_SUSPENDING_CONSTRUCTOR_INDEX => c"wasm_suspending_constructor".as_ptr(),
        Context::WASM_SUSPENDER_CONSTRUCTOR_INDEX => c"wasm_suspender_constructor".as_ptr(),
        Context::WASM_SUSPENDING_MAP => c"wasm_suspending_map".as_ptr(),
        Context::WASM_SUSPENDING_PROTOTYPE => c"wasm_suspending_prototype".as_ptr(),
        Context::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX => c"wasm_memory_map_descriptor_template".as_ptr(),
        Context::WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX => c"wasm_memory_map_descriptor_constructor".as_ptr(),
        Context::TEMPLATE_WEAKMAP_INDEX => c"template_weakmap".as_ptr(),
        Context::TYPED_ARRAY_FUN_INDEX => c"typed_array_function".as_ptr(),
        Context::TYPED_ARRAY_PROTOTYPE_INDEX => c"typed_array_prototype".as_ptr(),
        Context::ARRAY_ENTRIES_ITERATOR_INDEX => c"array_entries_iterator".as_ptr(),
        Context::ARRAY_FOR_EACH_ITERATOR_INDEX => c"array_for_each_iterator".as_ptr(),
        Context::ARRAY_KEYS_ITERATOR_INDEX => c"array_keys_iterator".as_ptr(),
        Context::ARRAY_VALUES_ITERATOR_INDEX => c"array_values_iterator".as_ptr(),
        Context::ERROR_FUNCTION_INDEX => c"error_function".as_ptr(),
        Context::ERROR_TO_STRING => c"error_to_string".as_ptr(),
        Context::EVAL_ERROR_FUNCTION_INDEX => c"eval_error_function".as_ptr(),
        Context::AGGREGATE_ERROR_FUNCTION_INDEX => c"aggregate_error_function".as_ptr(),
        Context::GLOBAL_EVAL_FUN_INDEX => c"global_eval_fun".as_ptr(),
        Context::GLOBAL_PARSE_FLOAT_FUN_INDEX => c"global_parse_float_fun".as_ptr(),
        Context::GLOBAL_PARSE_INT_FUN_INDEX => c"global_parse_int_fun".as_ptr(),
        Context::GLOBAL_PROXY_FUNCTION_INDEX => c"global_proxy_function".as_ptr(),
        Context::MAP_DELETE_INDEX => c"map_delete".as_ptr(),
        Context::MAP_GET_INDEX => c"map_get".as_ptr(),
        Context::MAP_HAS_INDEX => c"map_has".as_ptr(),
        Context::MAP_SET_INDEX => c"map_set".as_ptr(),
        Context::FUNCTION_HAS_INSTANCE_INDEX => c"function_has_instance".as_ptr(),
        Context::FUNCTION_TO_STRING_INDEX => c"function_to_string".as_ptr(),
        Context::OBJECT_TO_STRING => c"object_to_string".as_ptr(),
        Context::OBJECT_VALUE_OF_FUNCTION_INDEX => c"object_value_of_function".as_ptr(),
        Context::PROMISE_ALL_INDEX => c"promise_all".as_ptr(),
        Context::PROMISE_ALL_SETTLED_INDEX => c"promise_all_settled".as_ptr(),
        Context::PROMISE_ANY_INDEX => c"promise_any".as_ptr(),
        Context::PROMISE_FUNCTION_INDEX => c"promise_function".as_ptr(),
        Context::RANGE_ERROR_FUNCTION_INDEX => c"range_error_function".as_ptr(),
        Context::REFERENCE_ERROR_FUNCTION_INDEX => c"reference_error_function".as_ptr(),
        Context::SET_ADD_INDEX => c"set_add".as_ptr(),
        Context::SET_DELETE_INDEX => c"set_delete".as_ptr(),
        Context::SET_HAS_INDEX => c"set_has".as_ptr(),
        Context::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX => c"shadow_realm_import_value_rejected".as_ptr(),
        Context::SUPPRESSED_ERROR_FUNCTION_INDEX => c"suppressed_error_function".as_ptr(),
        Context::SYNTAX_ERROR_FUNCTION_INDEX => c"syntax_error_function".as_ptr(),
        Context::TYPE_ERROR_FUNCTION_INDEX => c"type_error_function".as_ptr(),
        Context::URI_ERROR_FUNCTION_INDEX => c"uri_error_function".as_ptr(),
        Context::WASM_COMPILE_ERROR_FUNCTION_INDEX => c"wasm_compile_error_function".as_ptr(),
        Context::WASM_LINK_ERROR_FUNCTION_INDEX => c"wasm_link_error_function".as_ptr(),
        Context::WASM_SUSPEND_ERROR_FUNCTION_INDEX => c"wasm_suspend_error_function".as_ptr(),
        Context::WASM_RUNTIME_ERROR_FUNCTION_INDEX => c"wasm_runtime_error_function".as_ptr(),
        Context::WEAKMAP_SET_INDEX => c"weakmap_set".as_ptr(),
        Context::WEAKMAP_GET_INDEX => c"weakmap_get".as_ptr(),
        Context::WEAKMAP_DELETE_INDEX => c"weakmap_delete".as_ptr(),
        Context::WEAKSET_ADD_INDEX => c"weakset_add".as_ptr(),
        Context::WRAPPED_FUNCTION_MAP_INDEX => c"wrapped_function_map".as_ptr(),
        Context::RETAINED_MAPS => c"retained_maps".as_ptr(),
        Context::JS_TEMPORAL_DURATION_FUNCTION_INDEX => c"temporal_duration_function".as_ptr(),
        Context::JS_TEMPORAL_INSTANT_FUNCTION_INDEX => c"temporal_instant_function".as_ptr(),
        Context::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX => c"temporal_plain_date_function".as_ptr(),
        Context::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX => c"temporal_plain_date_time_function".as_ptr(),
        Context::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX => c"temporal_plain_month_day_function".as_ptr(),
        Context::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX => c"temporal_plain_time_function".as_ptr(),
        Context::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX => c"temporal_plain_year_month_function".as_ptr(),
        Context::JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX => c"temporal_time_zone_function".as_ptr(),
        Context::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX => c"temporal_zoned_date_time_function".as_ptr(),
        Context::TEMPORAL_OBJECT_INDEX => c"temporal_object".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl BytecodeDecoder {
    /// Decode a single bytecode and operands to |os|.
    pub unsafe fn Decode(
        os: *mut ostream,
        bytecode_start: *const u8,
        constant_pool: internal_Tagged_c3d49<TrustedFixedArray>,
        with_hex: bool,
    ) -> *mut ostream {
        let mut bytecode = Bytecodes::FromByte(*bytecode_start.add(0));
        let mut prefix_offset: i32 = 0;
        let mut operand_scale = operand_scale::kSingle;
        if Bytecodes::IsPrefixScalingBytecode(bytecode) {
            prefix_offset = 1;
            operand_scale = Bytecodes::PrefixBytecodeToOperandScale(bytecode);
            bytecode = Bytecodes::FromByte(*bytecode_start.add(1));
        }
        // Prepare to print bytecode and operands as hex digits.
        if with_hex {
            rt::local!(saved_format, ios);
            ios::ctor_streambuf_ptr(saved_format, std::ptr::null_mut::<streambuf>());
            let _saved_format = rt::guard(saved_format);
            ios::copyfmt(saved_format, saved_format);
            ios::fill(rt::virtual_base::<ostream, ios>(os, -3), b'0' as i8);
            ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), ios_base::hex);
            let bytecode_size = Bytecodes::Size(bytecode, operand_scale);
            for i in 0..prefix_offset.wrapping_add(bytecode_size) {
                op_shl_char_traits_i8(
                    ostream::op_shl_u32(
                        op_shl_i8_char_traits_i8(os, setw(2)),
                        *bytecode_start.offset(i as isize) as u32,
                    ),
                    b' ' as i8,
                );
            }
            ios::copyfmt(rt::virtual_base::<ostream, ios>(os, -3), saved_format);
            let kBytecodeColumnSize = Bytecodes::kMaxOperands + 1;
            for _ in prefix_offset.wrapping_add(bytecode_size)..kBytecodeColumnSize {
                op_shl_char_traits_i8_i8_ptr(os, c"   ".as_ptr());
            }
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            Bytecodes::ToString_OperandScale(t_1.p(), bytecode, operand_scale, c".".as_ptr());
            op_shl_i8_char_traits_i8_allocator_i8(os, t_1.live());
        }
        // Operands for the debug break are from the original instruction.
        if Bytecodes::IsDebugBreak(bytecode) {
            return os;
        }
        let number_of_operands = Bytecodes::NumberOfOperands(bytecode);
        if number_of_operands > 0 {
            op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr());
        }
        let mut i: i32 = 0;
        while i < number_of_operands {
            let op_type = Bytecodes::GetOperandType(bytecode, i);
            let operand_offset = Bytecodes::GetOperandOffset(bytecode, i, operand_scale);
            let operand_start = bytecode_start.offset(prefix_offset.wrapping_add(operand_offset) as isize) as usize;
            match op_type {
                operand_type::kConstantPoolIndex => {
                    let idx = Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale);
                    let obj = TaggedArrayBase_bb52::internal_get_u32_const_83419(
                        constant_pool.op_arrow() as *const TaggedArrayBase_bb52,
                        idx,
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), idx),
                        c":".as_ptr(),
                    );
                    let mut string = <internal_Tagged_c3d49<String_>>::new();
                    if TryCast_String__Object_Tagged(obj, &raw mut string) {
                        op_shl_char_traits_i8(os, b'"' as i8);
                        if String_::length(string.op_arrow()) > String_::kMaxShortPrintLength {
                            String_::PrintUC16(string.op_arrow(), os, 0, (String_::kMaxShortPrintLength - 3) as i32);
                            op_shl_char_traits_i8_i8_ptr(os, c"...".as_ptr());
                        } else {
                            String_::PrintUC16(string.op_arrow(), os, 0, -1);
                        }
                        op_shl_char_traits_i8(os, b'"' as i8);
                    } else {
                        op_shl(os, &Brief::new::<1>(obj.base));
                    }
                    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
                }
                operand_type::kFeedbackSlot => {
                    // TODO(leszeks): If we had the feedback metadata here, we could print
                    // the feedback slot type -- or with the feedback vector we could even
                    // print the feedback itself inline.
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(os, c"FBV[".as_ptr()),
                            Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale),
                        ),
                        c"]".as_ptr(),
                    );
                }
                operand_type::kEmbeddedFeedback => {
                    let feedback = Self::RacyDecodeEmbeddedFeedback(operand_start);
                    op_shl_char_traits_i8_i8_ptr(os, c"EmbeddedFeedback[".as_ptr());
                    if Bytecodes::IsBinaryOpWithEmbeddedFeedback(bytecode)
                        || Bytecodes::IsUnaryOpWithEmbeddedFeedback(bytecode)
                    {
                        op_shl_char_traits_i8_i8_ptr(os, BinaryOperationFeedback::TypeIndexToString(feedback));
                    } else if Bytecodes::IsCompareWithEmbeddedFeedback(bytecode) {
                        op_shl_char_traits_i8_i8_ptr(os, CompareOperationFeedback::TypeIndexToString(feedback));
                    } else {
                        ostream::op_shl_u32(os, feedback as u32);
                    }
                    op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
                }
                // TODO(leszeks): If we had the Context here we could print the context
                // contents.
                // TODO(leszeks): We should add a ContextDepth type and print that
                // combined with the context slot similar to RegList.
                operand_type::kContextSlot | operand_type::kCoverageSlot | operand_type::kUImm => {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                            Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale),
                        ),
                        c"]".as_ptr(),
                    );
                }
                operand_type::kIntrinsicId => {
                    let id = Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale)
                        as IntrinsicsHelper_IntrinsicId;
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                            NameForRuntimeId(IntrinsicsHelper::ToRuntimeId(id)),
                        ),
                        c"]".as_ptr(),
                    );
                }
                operand_type::kNativeContextIndex => {
                    let id = Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                            NameForNativeContextIndex(id),
                        ),
                        c"]".as_ptr(),
                    );
                }
                operand_type::kRuntimeId => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                            NameForRuntimeId(Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale)
                                as Runtime_FunctionId),
                        ),
                        c"]".as_ptr(),
                    );
                }
                operand_type::kAbortReason => {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                            GetAbortReason(
                                Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale) as AbortReason
                            ),
                        ),
                        c"]".as_ptr(),
                    );
                }
                operand_type::kImm => {
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                            Self::DecodeSignedOperand(operand_start, op_type, operand_scale),
                        ),
                        c"]".as_ptr(),
                    );
                }
                operand_type::kFlag8 | operand_type::kFlag16 => {
                    ostream::__Cr_op_shl_fn_912af(
                        ostream::op_shl_u32(
                            ostream::__Cr_op_shl_fn_912af(op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()), Some(hex)),
                            Self::DecodeUnsignedOperand(operand_start, op_type, operand_scale),
                        ),
                        Some(dec),
                    );
                }
                operand_type::kReg | operand_type::kRegOut | operand_type::kRegInOut => {
                    let reg = Self::DecodeRegisterOperand(operand_start, op_type, operand_scale);
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        Register::ToString(t_2.p(), &raw const reg);
                        op_shl_i8_char_traits_i8_allocator_i8(os, t_2.live());
                    }
                }
                operand_type::kRegOutTriple => {
                    let reg_list = Self::DecodeRegisterListOperand(operand_start, 3, op_type, operand_scale);
                    {
                        let mut t_5 = rt::room!(Register);
                        rt::temp!(t_3, basic_string<i8>);
                        let mut t_6 = rt::room!(Register);
                        rt::temp!(t_4, basic_string<i8>);
                        Register::ToString(t_3.p(), {
                            t_5 = reg_list.first_register();
                            &raw const t_5
                        });
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(os, t_3.live()),
                                c"-".as_ptr(),
                            ),
                            {
                                Register::ToString(t_4.p(), {
                                    t_6 = reg_list.last_register();
                                    &raw const t_6
                                });
                                t_4.live()
                            },
                        );
                    }
                }
                operand_type::kRegOutPair | operand_type::kRegPair => {
                    let reg_list = Self::DecodeRegisterListOperand(operand_start, 2, op_type, operand_scale);
                    {
                        let mut t_9 = rt::room!(Register);
                        rt::temp!(t_7, basic_string<i8>);
                        let mut t_10 = rt::room!(Register);
                        rt::temp!(t_8, basic_string<i8>);
                        Register::ToString(t_7.p(), {
                            t_9 = reg_list.first_register();
                            &raw const t_9
                        });
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(os, t_7.live()),
                                c"-".as_ptr(),
                            ),
                            {
                                Register::ToString(t_8.p(), {
                                    t_10 = reg_list.last_register();
                                    &raw const t_10
                                });
                                t_8.live()
                            },
                        );
                    }
                }
                operand_type::kRegOutList | operand_type::kRegList => {
                    let reg_count_offset = Bytecodes::GetOperandOffset(bytecode, i.wrapping_add(1), operand_scale);
                    let reg_count_operand =
                        bytecode_start.offset(prefix_offset.wrapping_add(reg_count_offset) as isize) as usize;
                    let count = Self::DecodeUnsignedOperand(reg_count_operand, operand_type::kRegCount, operand_scale);
                    let reg_list = Self::DecodeRegisterListOperand(operand_start, count, op_type, operand_scale);
                    {
                        let mut t_13 = rt::room!(Register);
                        rt::temp!(t_11, basic_string<i8>);
                        let mut t_14 = rt::room!(Register);
                        rt::temp!(t_12, basic_string<i8>);
                        Register::ToString(t_11.p(), {
                            t_13 = reg_list.first_register();
                            &raw const t_13
                        });
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(os, t_11.live()),
                                c"-".as_ptr(),
                            ),
                            {
                                Register::ToString(t_12.p(), {
                                    t_14 = reg_list.last_register();
                                    &raw const t_14
                                });
                                t_12.live()
                            },
                        );
                    }
                    i = i.wrapping_add(1); // Skip kRegCount.
                }
                // Dealt with in kRegList.
                operand_type::kNone | operand_type::kRegCount => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            if i != number_of_operands.wrapping_sub(1) {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            i = i.wrapping_add(1);
        }
        os
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoder {
    pub _empty: u8,
}
