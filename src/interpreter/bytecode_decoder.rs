// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-decoder.cc, src/interpreter/bytecode-decoder.h

use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{dec_plain, hex_plain, ios, ios_base};
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::string::string;
use crate::src::base::logging::unreachable;
use crate::src::base::memory::read_unaligned_value;
use crate::src::codegen::bailout_reason::{AbortReason, get_abort_reason};
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedbackTypeIndex, CompareOperationFeedback,
    CompareOperationFeedbackTypeIndex,
};
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandSize, OperandType, operand_scale};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::interpreter::interpreter_intrinsics::{IntrinsicId, IntrinsicsHelper};
use crate::src::objects::casting::{CastTraitsImpl, try_cast};
use crate::src::objects::contexts::ContextField;
use crate::src::objects::fixed_array::TrustedFixedArray;
use crate::src::objects::heap_object::CastTraitsString;
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeDecoder {
    pub _empty: u8,
}

impl BytecodeDecoder {
    /// Decodes a register operand in a byte array.
    pub unsafe fn decode_register_operand(
        operand_start: usize,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> Register {
        rt::dcheck!(Bytecodes::is_register_operand_type(operand_type));
        let operand = Self::decode_signed_operand(operand_start, operand_type, operand_scale);
        Register::from_operand(operand)
    }

    /// Decodes a register list operand in a byte array.
    pub unsafe fn decode_register_list_operand(
        operand_start: usize,
        count: u32,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> RegisterList {
        let first_reg = Self::decode_register_operand(operand_start, operand_type, operand_scale);
        RegisterList::with_first_reg_index(first_reg.index(), count as i32)
    }

    /// Decodes a signed operand in a byte array.
    pub unsafe fn decode_signed_operand(
        operand_start: usize,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> i32 {
        rt::dcheck!(!Bytecodes::is_unsigned_operand_type(operand_type));
        match Bytecodes::size_of_operand(operand_type, operand_scale) {
            OperandSize::Byte => *Ptr::new(operand_start as *mut i8) as i32,
            OperandSize::Short => read_unaligned_value::<u16>(operand_start) as i16 as i32,
            OperandSize::Quad => read_unaligned_value::<u32>(operand_start) as i32,
            OperandSize::None => unreachable!(),
        }
    }

    /// Decodes an unsigned operand in a byte array.
    pub unsafe fn decode_unsigned_operand(
        operand_start: usize,
        operand_type: OperandType,
        operand_scale: OperandScale,
    ) -> u32 {
        rt::dcheck!(Bytecodes::is_unsigned_operand_type(operand_type));
        match Bytecodes::size_of_operand(operand_type, operand_scale) {
            OperandSize::Byte => *Ptr::new(operand_start as *mut u8) as u32,
            OperandSize::Short => read_unaligned_value::<u16>(operand_start) as u32,
            OperandSize::Quad => read_unaligned_value::<u32>(operand_start),
            OperandSize::None => unreachable!(),
        }
    }

    /// Separate function for racy embedded feedback value read, so that we can
    /// explicitly suppress TSAN check. Concurrent compilers promise that
    /// this race is benign (as the worst-case outcome is a deoptimization).
    pub unsafe fn racy_decode_embedded_feedback(operand_start: usize) -> u8 { *Ptr::new(operand_start as *mut u8) }
}

pub unsafe fn name_for_runtime_id(idx: FunctionId) -> Ptr<i8> { Runtime::function_for_id(idx).name }

pub unsafe fn name_for_native_context_index(idx: u32) -> Ptr<i8> {
    match ContextField::try_from_raw(idx) {
        Some(ContextField::GLOBAL_PROXY_INDEX) => c"global_proxy_object".p(),
        Some(ContextField::EMBEDDER_DATA_INDEX) => c"embedder_data".p(),
        Some(ContextField::CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX) => c"continuation_preserved_embedder_data".p(),
        Some(ContextField::GENERATOR_NEXT_INTERNAL) => c"generator_next_internal".p(),
        Some(ContextField::ASYNC_MODULE_EVALUATE_INTERNAL) => c"async_module_evaluate_internal".p(),
        Some(ContextField::REFLECT_APPLY_INDEX) => c"reflect_apply".p(),
        Some(ContextField::REFLECT_CONSTRUCT_INDEX) => c"reflect_construct".p(),
        Some(ContextField::PERFORM_PROMISE_THEN_INDEX) => c"perform_promise_then".p(),
        Some(ContextField::PROMISE_THEN_INDEX) => c"promise_then".p(),
        Some(ContextField::PROMISE_RESOLVE_INDEX) => c"promise_resolve".p(),
        Some(ContextField::FUNCTION_PROTOTYPE_APPLY_INDEX) => c"function_prototype_apply".p(),
        Some(ContextField::UINT8_ARRAY_FUN_INDEX) => c"uint8_array_fun".p(),
        Some(ContextField::INT8_ARRAY_FUN_INDEX) => c"int8_array_fun".p(),
        Some(ContextField::UINT16_ARRAY_FUN_INDEX) => c"uint16_array_fun".p(),
        Some(ContextField::INT16_ARRAY_FUN_INDEX) => c"int16_array_fun".p(),
        Some(ContextField::UINT32_ARRAY_FUN_INDEX) => c"uint32_array_fun".p(),
        Some(ContextField::INT32_ARRAY_FUN_INDEX) => c"int32_array_fun".p(),
        Some(ContextField::BIGUINT64_ARRAY_FUN_INDEX) => c"biguint64_array_fun".p(),
        Some(ContextField::BIGINT64_ARRAY_FUN_INDEX) => c"bigint64_array_fun".p(),
        Some(ContextField::UINT8_CLAMPED_ARRAY_FUN_INDEX) => c"uint8_clamped_array_fun".p(),
        Some(ContextField::FLOAT32_ARRAY_FUN_INDEX) => c"float32_array_fun".p(),
        Some(ContextField::FLOAT64_ARRAY_FUN_INDEX) => c"float64_array_fun".p(),
        Some(ContextField::FLOAT16_ARRAY_FUN_INDEX) => c"float16_array_fun".p(),
        Some(ContextField::RAB_GSAB_UINT8_ARRAY_MAP_INDEX) => c"rab_gsab_uint8_array_map".p(),
        Some(ContextField::RAB_GSAB_INT8_ARRAY_MAP_INDEX) => c"rab_gsab_int8_array_map".p(),
        Some(ContextField::RAB_GSAB_UINT16_ARRAY_MAP_INDEX) => c"rab_gsab_uint16_array_map".p(),
        Some(ContextField::RAB_GSAB_INT16_ARRAY_MAP_INDEX) => c"rab_gsab_int16_array_map".p(),
        Some(ContextField::RAB_GSAB_UINT32_ARRAY_MAP_INDEX) => c"rab_gsab_uint32_array_map".p(),
        Some(ContextField::RAB_GSAB_INT32_ARRAY_MAP_INDEX) => c"rab_gsab_int32_array_map".p(),
        Some(ContextField::RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX) => c"rab_gsab_biguint64_array_map".p(),
        Some(ContextField::RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX) => c"rab_gsab_bigint64_array_map".p(),
        Some(ContextField::RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX) => c"rab_gsab_uint8_clamped_array_map".p(),
        Some(ContextField::RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX) => c"rab_gsab_float32_array_map".p(),
        Some(ContextField::RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX) => c"rab_gsab_float64_array_map".p(),
        Some(ContextField::RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX) => c"rab_gsab_float16_array_map".p(),
        Some(ContextField::ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX) => c"abstract_module_source_function".p(),
        Some(ContextField::ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX) => c"abstract_module_source_prototype".p(),
        Some(ContextField::ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX) => c"accessor_property_descriptor_map".p(),
        Some(ContextField::ALLOW_CODE_GEN_FROM_STRINGS_INDEX) => c"allow_code_gen_from_strings".p(),
        Some(ContextField::ARRAY_BUFFER_FUN_INDEX) => c"array_buffer_fun".p(),
        Some(ContextField::ARRAY_BUFFER_MAP_INDEX) => c"array_buffer_map".p(),
        Some(ContextField::ARRAY_BUFFER_NOINIT_FUN_INDEX) => c"array_buffer_noinit_fun".p(),
        Some(ContextField::ARRAY_FUNCTION_INDEX) => c"array_function".p(),
        Some(ContextField::ARRAY_JOIN_STACK_INDEX) => c"array_join_stack".p(),
        Some(ContextField::ARRAY_FROM_ASYNC_INDEX) => c"from_async".p(),
        Some(ContextField::ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX) => c"async_from_sync_iterator_map".p(),
        Some(ContextField::ASYNC_FUNCTION_FUNCTION_INDEX) => c"async_function_constructor".p(),
        Some(ContextField::ASYNC_FUNCTION_OBJECT_MAP_INDEX) => c"async_function_object_map".p(),
        Some(ContextField::ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX) => c"async_generator_function_function".p(),
        Some(ContextField::BIGINT_FUNCTION_INDEX) => c"bigint_function".p(),
        Some(ContextField::BOOLEAN_FUNCTION_INDEX) => c"boolean_function".p(),
        Some(ContextField::BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX) => c"bound_function_with_constructor_map".p(),
        Some(ContextField::BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX) => {
            c"bound_function_without_constructor_map".p()
        }
        Some(ContextField::CALL_AS_CONSTRUCTOR_DELEGATE_INDEX) => c"call_as_constructor_delegate".p(),
        Some(ContextField::CALL_AS_FUNCTION_DELEGATE_INDEX) => c"call_as_function_delegate".p(),
        Some(ContextField::CALLSITE_FUNCTION_INDEX) => c"callsite_function".p(),
        Some(ContextField::CONTEXT_EXTENSION_FUNCTION_INDEX) => c"context_extension_function".p(),
        Some(ContextField::DATA_PROPERTY_DESCRIPTOR_MAP_INDEX) => c"data_property_descriptor_map".p(),
        Some(ContextField::DATA_VIEW_FUN_INDEX) => c"data_view_fun".p(),
        Some(ContextField::DATE_FUNCTION_INDEX) => c"date_function".p(),
        Some(ContextField::DEBUG_CONTEXT_ID_INDEX) => c"debug_context_id".p(),
        Some(ContextField::EMPTY_FUNCTION_INDEX) => c"empty_function".p(),
        Some(ContextField::ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX) => {
            c"error_message_for_code_gen_from_strings".p()
        }
        Some(ContextField::ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX) => c"error_message_for_wasm_code_gen".p(),
        Some(ContextField::ERRORS_THROWN_INDEX) => c"errors_thrown".p(),
        Some(ContextField::EXTRAS_BINDING_OBJECT_INDEX) => c"extras_binding_object".p(),
        Some(ContextField::FAST_ALIASED_ARGUMENTS_MAP_INDEX) => c"fast_aliased_arguments_map".p(),
        Some(ContextField::FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX) => c"fast_template_instantiations_cache".p(),
        Some(ContextField::FUNCTION_FUNCTION_INDEX) => c"function_function".p(),
        Some(ContextField::FUNCTION_PROTOTYPE_INDEX) => c"function_prototype".p(),
        Some(ContextField::GENERATOR_FUNCTION_FUNCTION_INDEX) => c"generator_function_function".p(),
        Some(ContextField::GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX) => c"generator_object_prototype_map".p(),
        Some(ContextField::ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX) => c"async_generator_object_prototype_map".p(),
        Some(ContextField::INITIAL_ARRAY_ITERATOR_MAP_INDEX) => c"initial_array_iterator_map".p(),
        Some(ContextField::INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX) => c"initial_array_iterator_prototype".p(),
        Some(ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX) => c"initial_array_prototype".p(),
        Some(ContextField::INITIAL_ERROR_PROTOTYPE_INDEX) => c"initial_error_prototype".p(),
        Some(ContextField::INITIAL_GENERATOR_PROTOTYPE_INDEX) => c"initial_generator_prototype".p(),
        Some(ContextField::INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX) => c"initial_async_iterator_prototype".p(),
        Some(ContextField::INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX) => c"initial_async_generator_prototype".p(),
        Some(ContextField::INITIAL_ITERATOR_FUNCTION_INDEX) => c"initial_iterator_function".p(),
        Some(ContextField::INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX) => c"initial_iterator_helper_prototype".p(),
        Some(ContextField::INITIAL_ITERATOR_PROTOTYPE_INDEX) => c"initial_iterator_prototype".p(),
        Some(ContextField::INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX) => c"initial_disposable_stack_prototype".p(),
        Some(ContextField::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX) => c"initial_map_iterator_prototype".p(),
        Some(ContextField::INITIAL_MAP_PROTOTYPE_MAP_INDEX) => c"initial_map_prototype_map".p(),
        Some(ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX) => c"initial_object_prototype".p(),
        Some(ContextField::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX) => c"initial_set_iterator_prototype".p(),
        Some(ContextField::INITIAL_SET_PROTOTYPE_INDEX) => c"initial_set_prototype".p(),
        Some(ContextField::INITIAL_SET_PROTOTYPE_MAP_INDEX) => c"initial_set_prototype_map".p(),
        Some(ContextField::INITIAL_STRING_ITERATOR_MAP_INDEX) => c"initial_string_iterator_map".p(),
        Some(ContextField::INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX) => c"initial_string_iterator_prototype".p(),
        Some(ContextField::INITIAL_STRING_PROTOTYPE_INDEX) => c"initial_string_prototype".p(),
        Some(ContextField::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX) => c"initial_weakmap_prototype_map".p(),
        Some(ContextField::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX) => c"initial_weakset_prototype_map".p(),
        Some(ContextField::INTL_COLLATOR_FUNCTION_INDEX) => c"intl_collator_function".p(),
        Some(ContextField::INTL_DATE_TIME_FORMAT_FUNCTION_INDEX) => c"intl_date_time_format_function".p(),
        Some(ContextField::INTL_DISPLAY_NAMES_FUNCTION_INDEX) => c"intl_display_names_function".p(),
        Some(ContextField::INTL_DURATION_FORMAT_FUNCTION_INDEX) => c"intl_duration_format_function".p(),
        Some(ContextField::INTL_NUMBER_FORMAT_FUNCTION_INDEX) => c"intl_number_format_function".p(),
        Some(ContextField::INTL_LOCALE_FUNCTION_INDEX) => c"intl_locale_function".p(),
        Some(ContextField::INTL_LIST_FORMAT_FUNCTION_INDEX) => c"intl_list_format_function".p(),
        Some(ContextField::INTL_PLURAL_RULES_FUNCTION_INDEX) => c"intl_plural_rules_function".p(),
        Some(ContextField::INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX) => c"intl_relative_time_format_function".p(),
        Some(ContextField::INTL_SEGMENTER_FUNCTION_INDEX) => c"intl_segmenter_function".p(),
        Some(ContextField::INTL_SEGMENTS_MAP_INDEX) => c"intl_segments_map".p(),
        Some(ContextField::INTL_SEGMENT_DATA_OBJECT_MAP_INDEX) => c"intl_segment_data_object_map".p(),
        Some(ContextField::INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX) => c"intl_segment_data_object_wordlike_map".p(),
        Some(ContextField::INTL_SEGMENT_ITERATOR_MAP_INDEX) => c"intl_segment_iterator_map".p(),
        Some(ContextField::ITERATOR_FILTER_HELPER_MAP_INDEX) => c"iterator_filter_helper_map".p(),
        Some(ContextField::ITERATOR_MAP_HELPER_MAP_INDEX) => c"iterator_map_helper_map".p(),
        Some(ContextField::ITERATOR_TAKE_HELPER_MAP_INDEX) => c"iterator_take_helper_map".p(),
        Some(ContextField::ITERATOR_DROP_HELPER_MAP_INDEX) => c"iterator_drop_helper_map".p(),
        Some(ContextField::ITERATOR_FLAT_MAP_HELPER_MAP_INDEX) => c"iterator_flatMap_helper_map".p(),
        Some(ContextField::ITERATOR_CONCAT_HELPER_MAP_INDEX) => c"iterator_concat_helper_map".p(),
        Some(ContextField::ITERATOR_ZIP_HELPER_MAP_INDEX) => c"iterator_zip_helper_map".p(),
        Some(ContextField::ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX) => c"iterator_zip_keyed_helper_map".p(),
        Some(ContextField::ITERATOR_FUNCTION_INDEX) => c"iterator_function".p(),
        Some(ContextField::VALID_ITERATOR_WRAPPER_MAP_INDEX) => c"valid_iterator_wrapper_map".p(),
        Some(ContextField::ITERATOR_RESULT_MAP_INDEX) => c"iterator_result_map".p(),
        Some(ContextField::JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX) => c"js_array_packed_smi_elements_map".p(),
        Some(ContextField::JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX) => c"js_array_holey_smi_elements_map".p(),
        Some(ContextField::JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX) => c"js_array_packed_elements_map".p(),
        Some(ContextField::JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX) => c"js_array_holey_elements_map".p(),
        Some(ContextField::JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX) => c"js_array_packed_double_elements_map".p(),
        Some(ContextField::JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX) => c"js_array_holey_double_elements_map".p(),
        Some(ContextField::JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP) => c"js_array_template_literal_object_map".p(),
        Some(ContextField::JS_DISPOSABLE_STACK_FUNCTION_INDEX) => c"js_disposable_stack_function".p(),
        Some(ContextField::JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX) => c"js_async_disposable_stack_function".p(),
        Some(ContextField::JS_DISPOSABLE_STACK_MAP_INDEX) => c"js_disposable_stack_map".p(),
        Some(ContextField::JS_MAP_FUN_INDEX) => c"js_map_fun".p(),
        Some(ContextField::JS_MAP_MAP_INDEX) => c"js_map_map".p(),
        Some(ContextField::JS_MODULE_NAMESPACE_MAP) => c"js_module_namespace_map".p(),
        Some(ContextField::JS_DEFERRED_MODULE_NAMESPACE_MAP) => c"js_deferred_module_namespace_map".p(),
        Some(ContextField::JS_RAW_JSON_MAP) => c"js_raw_json_map".p(),
        Some(ContextField::JS_SET_FUN_INDEX) => c"js_set_fun".p(),
        Some(ContextField::JS_SET_MAP_INDEX) => c"js_set_map".p(),
        Some(ContextField::JS_WEAK_MAP_FUN_INDEX) => c"js_weak_map_fun".p(),
        Some(ContextField::JS_WEAK_SET_FUN_INDEX) => c"js_weak_set_fun".p(),
        Some(ContextField::JS_WEAK_REF_FUNCTION_INDEX) => c"js_weak_ref_fun".p(),
        Some(ContextField::JS_FINALIZATION_REGISTRY_FUNCTION_INDEX) => c"js_finalization_registry_fun".p(),
        Some(ContextField::JSON_OBJECT) => c"json_object".p(),
        Some(ContextField::PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX) => c"promise_withresolvers_result_map".p(),
        Some(ContextField::META_MAP_INDEX) => c"meta_map".p(),
        Some(ContextField::FUNCTION_CONTEXT_MAP_INDEX) => c"function_context_map".p(),
        Some(ContextField::MODULE_CONTEXT_MAP_INDEX) => c"module_context_map".p(),
        Some(ContextField::EVAL_CONTEXT_MAP_INDEX) => c"eval_context_map".p(),
        Some(ContextField::SCRIPT_CONTEXT_MAP_INDEX) => c"script_context_map".p(),
        Some(ContextField::AWAIT_CONTEXT_MAP_INDEX) => c"await_context_map".p(),
        Some(ContextField::BLOCK_CONTEXT_MAP_INDEX) => c"block_context_map".p(),
        Some(ContextField::CATCH_CONTEXT_MAP_INDEX) => c"catch_context_map".p(),
        Some(ContextField::WITH_CONTEXT_MAP_INDEX) => c"with_context_map".p(),
        Some(ContextField::DEBUG_EVALUATE_CONTEXT_MAP_INDEX) => c"debug_evaluate_context_map".p(),
        Some(ContextField::JS_RAB_GSAB_DATA_VIEW_MAP_INDEX) => c"js_rab_gsab_data_view_map".p(),
        Some(ContextField::JSON_MAP_CACHE_INDEX) => c"json_map_cache".p(),
        Some(ContextField::MAP_CACHE_INDEX) => c"map_cache".p(),
        Some(ContextField::MAP_KEY_ITERATOR_MAP_INDEX) => c"map_key_iterator_map".p(),
        Some(ContextField::MAP_KEY_VALUE_ITERATOR_MAP_INDEX) => c"map_key_value_iterator_map".p(),
        Some(ContextField::MAP_VALUE_ITERATOR_MAP_INDEX) => c"map_value_iterator_map".p(),
        Some(ContextField::MATH_RANDOM_INDEX_INDEX) => c"math_random_index".p(),
        Some(ContextField::MATH_RANDOM_STATE_INDEX) => c"math_random_state".p(),
        Some(ContextField::MATH_RANDOM_CACHE_INDEX) => c"math_random_cache".p(),
        Some(ContextField::NORMALIZED_MAP_CACHE_INDEX) => c"normalized_map_cache".p(),
        Some(ContextField::NUMBER_FUNCTION_INDEX) => c"number_function".p(),
        Some(ContextField::OBJECT_FUNCTION_INDEX) => c"object_function".p(),
        Some(ContextField::OBJECT_FUNCTION_PROTOTYPE_INDEX) => c"object_function_prototype".p(),
        Some(ContextField::OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX) => c"object_function_prototype_map".p(),
        Some(ContextField::PROMISE_HOOK_INIT_FUNCTION_INDEX) => c"promise_hook_init_function".p(),
        Some(ContextField::PROMISE_HOOK_BEFORE_FUNCTION_INDEX) => c"promise_hook_before_function".p(),
        Some(ContextField::PROMISE_HOOK_AFTER_FUNCTION_INDEX) => c"promise_hook_after_function".p(),
        Some(ContextField::PROMISE_HOOK_RESOLVE_FUNCTION_INDEX) => c"promise_hook_resolve_function".p(),
        Some(ContextField::PROXY_CALLABLE_MAP_INDEX) => c"proxy_callable_map".p(),
        Some(ContextField::PROXY_CONSTRUCTOR_MAP_INDEX) => c"proxy_constructor_map".p(),
        Some(ContextField::PROXY_FUNCTION_INDEX) => c"proxy_function".p(),
        Some(ContextField::PROXY_MAP_INDEX) => c"proxy_map".p(),
        Some(ContextField::PROXY_REVOCABLE_RESULT_MAP_INDEX) => c"proxy_revocable_result_map".p(),
        Some(ContextField::PROMISE_PROTOTYPE_INDEX) => c"promise_prototype".p(),
        Some(ContextField::RECORDER_CONTEXT_ID) => c"recorder_context_id".p(),
        Some(ContextField::REGEXP_EXEC_FUNCTION_INDEX) => c"regexp_exec_function".p(),
        Some(ContextField::REGEXP_FUNCTION_INDEX) => c"regexp_function".p(),
        Some(ContextField::REGEXP_LAST_MATCH_INFO_INDEX) => c"regexp_last_match_info".p(),
        Some(ContextField::REGEXP_MATCH_ALL_FUNCTION_INDEX) => c"regexp_match_all_function".p(),
        Some(ContextField::REGEXP_MATCH_FUNCTION_INDEX) => c"regexp_match_function".p(),
        Some(ContextField::REGEXP_PROTOTYPE_INDEX) => c"regexp_prototype".p(),
        Some(ContextField::REGEXP_PROTOTYPE_MAP_INDEX) => c"regexp_prototype_map".p(),
        Some(ContextField::REGEXP_REPLACE_FUNCTION_INDEX) => c"regexp_replace_function".p(),
        Some(ContextField::REGEXP_RESULT_MAP_INDEX) => c"regexp_result_map".p(),
        Some(ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX) => c"regexp_result_with_indices_map".p(),
        Some(ContextField::REGEXP_RESULT_INDICES_MAP_INDEX) => c"regexp_result_indices_map".p(),
        Some(ContextField::REGEXP_SEARCH_FUNCTION_INDEX) => c"regexp_search_function".p(),
        Some(ContextField::REGEXP_SPLIT_FUNCTION_INDEX) => c"regexp_split_function".p(),
        Some(ContextField::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX) => {
            c"initial_regexp_string_iterator_prototype_map".p()
        }
        Some(ContextField::SCRIPT_CONTEXT_TABLE_INDEX) => c"script_context_table".p(),
        Some(ContextField::SCRIPT_EXECUTION_CALLBACK_INDEX) => c"script_execution_callback".p(),
        Some(ContextField::TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX) => {
            c"temporal_get_epoch_nanoseconds_callback".p()
        }
        Some(ContextField::SECURITY_TOKEN_INDEX) => c"security_token".p(),
        Some(ContextField::SERIALIZED_OBJECTS) => c"serialized_objects".p(),
        Some(ContextField::SET_VALUE_ITERATOR_MAP_INDEX) => c"set_value_iterator_map".p(),
        Some(ContextField::SET_KEY_VALUE_ITERATOR_MAP_INDEX) => c"set_key_value_iterator_map".p(),
        Some(ContextField::SHARED_ARRAY_BUFFER_FUN_INDEX) => c"shared_array_buffer_fun".p(),
        Some(ContextField::SLOPPY_ARGUMENTS_MAP_INDEX) => c"sloppy_arguments_map".p(),
        Some(ContextField::SLOW_ALIASED_ARGUMENTS_MAP_INDEX) => c"slow_aliased_arguments_map".p(),
        Some(ContextField::STRICT_ARGUMENTS_MAP_INDEX) => c"strict_arguments_map".p(),
        Some(ContextField::SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP) => c"slow_object_with_null_prototype_map".p(),
        Some(ContextField::SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP) => c"slow_object_with_object_prototype_map".p(),
        Some(ContextField::SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX) => c"slow_template_instantiations_cache".p(),
        Some(ContextField::ATOMICS_WAITASYNC_PROMISES) => c"atomics_waitasync_promises".p(),
        Some(ContextField::SET_UINT8_ARRAY_RESULT_MAP) => c"set_unit8_array_result_map".p(),
        Some(ContextField::WASM_DEBUG_MAPS) => c"wasm_debug_maps".p(),
        Some(ContextField::INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX) => c"initial_array_prototype_validity_cell".p(),
        Some(ContextField::FUNCTION_MAP_INDEX) => c"function_map".p(),
        Some(ContextField::FUNCTION_WITH_NAME_MAP_INDEX) => c"function_with_name_map".p(),
        Some(ContextField::FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX) => c"function_without_prototype_map".p(),
        Some(ContextField::METHOD_WITH_NAME_MAP_INDEX) => c"method_with_name_map".p(),
        Some(ContextField::FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX) => c"function_with_readonly_prototype_map".p(),
        Some(ContextField::ASYNC_FUNCTION_MAP_INDEX) => c"async_function_map".p(),
        Some(ContextField::ASYNC_FUNCTION_WITH_NAME_MAP_INDEX) => c"async_function_with_name_map".p(),
        Some(ContextField::GENERATOR_FUNCTION_MAP_INDEX) => c"generator_function_map".p(),
        Some(ContextField::GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX) => c"generator_function_with_name_map".p(),
        Some(ContextField::ASYNC_GENERATOR_FUNCTION_MAP_INDEX) => c"async_generator_function_map".p(),
        Some(ContextField::ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX) => {
            c"async_generator_function_with_name_map".p()
        }
        Some(ContextField::CLASS_FUNCTION_MAP_INDEX) => c"class_function_map".p(),
        Some(ContextField::STRING_FUNCTION_INDEX) => c"string_function".p(),
        Some(ContextField::STRING_FUNCTION_PROTOTYPE_MAP_INDEX) => c"string_function_prototype_map".p(),
        Some(ContextField::SYMBOL_FUNCTION_INDEX) => c"symbol_function".p(),
        Some(ContextField::IS_WASM_JS_INSTALLED_INDEX) => c"is_wasm_js_installed".p(),
        Some(ContextField::IS_WASM_JSPI_INSTALLED_INDEX) => c"is_wasm_jspi_installed".p(),
        Some(ContextField::WASM_WEBASSEMBLY_OBJECT_INDEX) => c"wasm_webassembly_object".p(),
        Some(ContextField::WASM_EXPORTED_FUNCTION_MAP_INDEX) => c"wasm_exported_function_map".p(),
        Some(ContextField::WASM_TAG_CONSTRUCTOR_INDEX) => c"wasm_tag_constructor".p(),
        Some(ContextField::WASM_EXCEPTION_CONSTRUCTOR_INDEX) => c"wasm_exception_constructor".p(),
        Some(ContextField::WASM_GLOBAL_CONSTRUCTOR_INDEX) => c"wasm_global_constructor".p(),
        Some(ContextField::WASM_INSTANCE_CONSTRUCTOR_INDEX) => c"wasm_instance_constructor".p(),
        Some(ContextField::WASM_JS_TAG_INDEX) => c"wasm_js_tag".p(),
        Some(ContextField::WASM_MEMORY_CONSTRUCTOR_INDEX) => c"wasm_memory_constructor".p(),
        Some(ContextField::WASM_MODULE_CONSTRUCTOR_INDEX) => c"wasm_module_constructor".p(),
        Some(ContextField::WASM_TABLE_CONSTRUCTOR_INDEX) => c"wasm_table_constructor".p(),
        Some(ContextField::WASM_SUSPENDING_CONSTRUCTOR_INDEX) => c"wasm_suspending_constructor".p(),
        Some(ContextField::WASM_SUSPENDER_CONSTRUCTOR_INDEX) => c"wasm_suspender_constructor".p(),
        Some(ContextField::WASM_SUSPENDING_MAP) => c"wasm_suspending_map".p(),
        Some(ContextField::WASM_SUSPENDING_PROTOTYPE) => c"wasm_suspending_prototype".p(),
        Some(ContextField::WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX) => c"wasm_memory_map_descriptor_template".p(),
        Some(ContextField::WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX) => {
            c"wasm_memory_map_descriptor_constructor".p()
        }
        Some(ContextField::TEMPLATE_WEAKMAP_INDEX) => c"template_weakmap".p(),
        Some(ContextField::TYPED_ARRAY_FUN_INDEX) => c"typed_array_function".p(),
        Some(ContextField::TYPED_ARRAY_PROTOTYPE_INDEX) => c"typed_array_prototype".p(),
        Some(ContextField::ARRAY_ENTRIES_ITERATOR_INDEX) => c"array_entries_iterator".p(),
        Some(ContextField::ARRAY_FOR_EACH_ITERATOR_INDEX) => c"array_for_each_iterator".p(),
        Some(ContextField::ARRAY_KEYS_ITERATOR_INDEX) => c"array_keys_iterator".p(),
        Some(ContextField::ARRAY_VALUES_ITERATOR_INDEX) => c"array_values_iterator".p(),
        Some(ContextField::ERROR_FUNCTION_INDEX) => c"error_function".p(),
        Some(ContextField::ERROR_TO_STRING) => c"error_to_string".p(),
        Some(ContextField::EVAL_ERROR_FUNCTION_INDEX) => c"eval_error_function".p(),
        Some(ContextField::AGGREGATE_ERROR_FUNCTION_INDEX) => c"aggregate_error_function".p(),
        Some(ContextField::GLOBAL_EVAL_FUN_INDEX) => c"global_eval_fun".p(),
        Some(ContextField::GLOBAL_PARSE_FLOAT_FUN_INDEX) => c"global_parse_float_fun".p(),
        Some(ContextField::GLOBAL_PARSE_INT_FUN_INDEX) => c"global_parse_int_fun".p(),
        Some(ContextField::GLOBAL_PROXY_FUNCTION_INDEX) => c"global_proxy_function".p(),
        Some(ContextField::MAP_DELETE_INDEX) => c"map_delete".p(),
        Some(ContextField::MAP_GET_INDEX) => c"map_get".p(),
        Some(ContextField::MAP_HAS_INDEX) => c"map_has".p(),
        Some(ContextField::MAP_SET_INDEX) => c"map_set".p(),
        Some(ContextField::FUNCTION_HAS_INSTANCE_INDEX) => c"function_has_instance".p(),
        Some(ContextField::FUNCTION_TO_STRING_INDEX) => c"function_to_string".p(),
        Some(ContextField::OBJECT_TO_STRING) => c"object_to_string".p(),
        Some(ContextField::OBJECT_VALUE_OF_FUNCTION_INDEX) => c"object_value_of_function".p(),
        Some(ContextField::PROMISE_ALL_INDEX) => c"promise_all".p(),
        Some(ContextField::PROMISE_ALL_SETTLED_INDEX) => c"promise_all_settled".p(),
        Some(ContextField::PROMISE_ANY_INDEX) => c"promise_any".p(),
        Some(ContextField::PROMISE_FUNCTION_INDEX) => c"promise_function".p(),
        Some(ContextField::RANGE_ERROR_FUNCTION_INDEX) => c"range_error_function".p(),
        Some(ContextField::REFERENCE_ERROR_FUNCTION_INDEX) => c"reference_error_function".p(),
        Some(ContextField::SET_ADD_INDEX) => c"set_add".p(),
        Some(ContextField::SET_DELETE_INDEX) => c"set_delete".p(),
        Some(ContextField::SET_HAS_INDEX) => c"set_has".p(),
        Some(ContextField::SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX) => c"shadow_realm_import_value_rejected".p(),
        Some(ContextField::SUPPRESSED_ERROR_FUNCTION_INDEX) => c"suppressed_error_function".p(),
        Some(ContextField::SYNTAX_ERROR_FUNCTION_INDEX) => c"syntax_error_function".p(),
        Some(ContextField::TYPE_ERROR_FUNCTION_INDEX) => c"type_error_function".p(),
        Some(ContextField::URI_ERROR_FUNCTION_INDEX) => c"uri_error_function".p(),
        Some(ContextField::WASM_COMPILE_ERROR_FUNCTION_INDEX) => c"wasm_compile_error_function".p(),
        Some(ContextField::WASM_LINK_ERROR_FUNCTION_INDEX) => c"wasm_link_error_function".p(),
        Some(ContextField::WASM_SUSPEND_ERROR_FUNCTION_INDEX) => c"wasm_suspend_error_function".p(),
        Some(ContextField::WASM_RUNTIME_ERROR_FUNCTION_INDEX) => c"wasm_runtime_error_function".p(),
        Some(ContextField::WEAKMAP_SET_INDEX) => c"weakmap_set".p(),
        Some(ContextField::WEAKMAP_GET_INDEX) => c"weakmap_get".p(),
        Some(ContextField::WEAKMAP_DELETE_INDEX) => c"weakmap_delete".p(),
        Some(ContextField::WEAKSET_ADD_INDEX) => c"weakset_add".p(),
        Some(ContextField::WRAPPED_FUNCTION_MAP_INDEX) => c"wrapped_function_map".p(),
        Some(ContextField::RETAINED_MAPS) => c"retained_maps".p(),
        Some(ContextField::JS_TEMPORAL_DURATION_FUNCTION_INDEX) => c"temporal_duration_function".p(),
        Some(ContextField::JS_TEMPORAL_INSTANT_FUNCTION_INDEX) => c"temporal_instant_function".p(),
        Some(ContextField::JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX) => c"temporal_plain_date_function".p(),
        Some(ContextField::JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX) => c"temporal_plain_date_time_function".p(),
        Some(ContextField::JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX) => c"temporal_plain_month_day_function".p(),
        Some(ContextField::JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX) => c"temporal_plain_time_function".p(),
        Some(ContextField::JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX) => c"temporal_plain_year_month_function".p(),
        Some(ContextField::JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX) => c"temporal_time_zone_function".p(),
        Some(ContextField::JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX) => c"temporal_zoned_date_time_function".p(),
        Some(ContextField::TEMPORAL_OBJECT_INDEX) => c"temporal_object".p(),
        _ => unreachable!(),
    }
}

impl BytecodeDecoder {
    /// Decode a single bytecode and operands to |os|.
    pub unsafe fn decode(
        os: Ptr<ostream>,
        bytecode_start: Ptr<u8>,
        constant_pool: Tagged<TrustedFixedArray>,
        with_hex: bool,
    ) -> Ptr<ostream> {
        let mut bytecode = Bytecodes::from_byte(*bytecode_start.add(0));
        let mut prefix_offset: i32 = 0;
        let mut operand_scale = operand_scale::SINGLE;
        if Bytecodes::is_prefix_scaling_bytecode(bytecode) {
            prefix_offset = 1;
            operand_scale = Bytecodes::prefix_bytecode_to_operand_scale(bytecode);
            bytecode = Bytecodes::from_byte(*bytecode_start.add(1));
        }
        // Prepare to print bytecode and operands as hex digits.
        if with_hex {
            rt::object!(saved_format = ios::construct_with_sb(Ptr::null()));
            saved_format.copyfmt(saved_format);
            rt::virtual_base::<ostream, ios>(os, -3).fill_with_ch(b'0' as i8);
            rt::virtual_base::<ostream, ios_base>(os, -3).flags_with_fmtfl(ios_base::HEX);
            let bytecode_size = Bytecodes::size(bytecode, operand_scale);
            for i in 0..prefix_offset.wrapping_add(bytecode_size) {
                print_i8(print___iom_t6(os, setw(2)).shl_u32(*bytecode_start.offset(i as isize) as u32), b' ' as i8);
            }
            rt::virtual_base::<ostream, ios>(os, -3).copyfmt(saved_format);
            let bytecode_column_size = Bytecodes::MAX_OPERANDS + 1;
            for _ in prefix_offset.wrapping_add(bytecode_size)..bytecode_column_size {
                print_str(os, c"   ".p());
            }
        }
        {
            rt::object!(string, t = Bytecodes::to_string_with_operand_scale(bytecode, operand_scale, c".".p()));
            print_string(os, t);
        }
        // Operands for the debug break are from the original instruction.
        if Bytecodes::is_debug_break(bytecode) {
            return os;
        }
        let number_of_operands = Bytecodes::number_of_operands(bytecode);
        if number_of_operands > 0 {
            print_str(os, c" ".p());
        }
        let mut i: i32 = 0;
        while i < number_of_operands {
            let op_type = Bytecodes::get_operand_type(bytecode, i);
            let operand_offset = Bytecodes::get_operand_offset(bytecode, i, operand_scale);
            let operand_start =
                bytecode_start.offset(prefix_offset.wrapping_add(operand_offset) as isize).raw() as usize;
            match op_type {
                OperandType::ConstantPoolIndex => {
                    let idx = Self::decode_unsigned_operand(operand_start, op_type, operand_scale);
                    let obj = constant_pool.get(idx);
                    print_str(print_str(os, c"[".p()).shl_u32(idx), c":".p());
                    let mut string = <Tagged<String>>::new();
                    if try_cast::<
                        String,
                        Object,
                        _,
                        _,
                        CastTraitsImpl<String>,
                        CastTraitsString,
                        (),
                        _,
                        CastTraitsString,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(obj, string.p())
                    {
                        print_i8(os, b'"' as i8);
                        if string.length() > String::MAX_SHORT_PRINT_LENGTH {
                            string.print_uc16(os, 0, (String::MAX_SHORT_PRINT_LENGTH - 3) as i32);
                            print_str(os, c"...".p());
                        } else {
                            string.print_uc16(os, 0, -1);
                        }
                        print_i8(os, b'"' as i8);
                    } else {
                        print_brief(os, Ptr::to(&mut Brief::new(obj.base)));
                    }
                    print_str(os, c"]".p());
                }
                OperandType::FeedbackSlot => {
                    // TODO(leszeks): If we had the feedback metadata here, we could print
                    // the feedback slot type -- or with the feedback vector we could even
                    // print the feedback itself inline.
                    print_str(
                        print_str(os, c"FBV[".p()).shl_u32(Self::decode_unsigned_operand(
                            operand_start,
                            op_type,
                            operand_scale,
                        )),
                        c"]".p(),
                    );
                }
                OperandType::EmbeddedFeedback => {
                    let feedback = Self::racy_decode_embedded_feedback(operand_start);
                    print_str(os, c"EmbeddedFeedback[".p());
                    if Bytecodes::is_binary_op_with_embedded_feedback(bytecode)
                        || Bytecodes::is_unary_op_with_embedded_feedback(bytecode)
                    {
                        print_str(
                            os,
                            BinaryOperationFeedback::type_index_to_string(BinaryOperationFeedbackTypeIndex::from_raw(
                                feedback,
                            )),
                        );
                    } else if Bytecodes::is_compare_with_embedded_feedback(bytecode) {
                        print_str(
                            os,
                            CompareOperationFeedback::type_index_to_string(
                                CompareOperationFeedbackTypeIndex::from_raw(feedback),
                            ),
                        );
                    } else {
                        os.shl_u32(feedback as u32);
                    }
                    print_str(os, c"]".p());
                }
                // TODO(leszeks): If we had the Context here we could print the context
                // contents.
                // TODO(leszeks): We should add a ContextDepth type and print that
                // combined with the context slot similar to RegList.
                OperandType::ContextSlot | OperandType::CoverageSlot | OperandType::UImm => {
                    print_str(
                        print_str(os, c"[".p()).shl_u32(Self::decode_unsigned_operand(
                            operand_start,
                            op_type,
                            operand_scale,
                        )),
                        c"]".p(),
                    );
                }
                OperandType::IntrinsicId => {
                    let id = IntrinsicId::from_raw(
                        Self::decode_unsigned_operand(operand_start, op_type, operand_scale) as i32,
                    );
                    print_str(
                        print_str(print_str(os, c"[".p()), name_for_runtime_id(IntrinsicsHelper::to_runtime_id(id))),
                        c"]".p(),
                    );
                }
                OperandType::NativeContextIndex => {
                    let id = Self::decode_unsigned_operand(operand_start, op_type, operand_scale);
                    print_str(print_str(print_str(os, c"[".p()), name_for_native_context_index(id)), c"]".p());
                }
                OperandType::RuntimeId => {
                    print_str(
                        print_str(
                            print_str(os, c"[".p()),
                            name_for_runtime_id(FunctionId::from_raw(Self::decode_unsigned_operand(
                                operand_start,
                                op_type,
                                operand_scale,
                            ) as i32)),
                        ),
                        c"]".p(),
                    );
                }
                OperandType::AbortReason => {
                    print_str(
                        print_str(
                            print_str(os, c"[".p()),
                            get_abort_reason(AbortReason::from_raw(Self::decode_unsigned_operand(
                                operand_start,
                                op_type,
                                operand_scale,
                            ) as u8)),
                        ),
                        c"]".p(),
                    );
                }
                OperandType::Imm => {
                    print_str(
                        print_str(os, c"[".p()).shl_i32(Self::decode_signed_operand(
                            operand_start,
                            op_type,
                            operand_scale,
                        )),
                        c"]".p(),
                    );
                }
                OperandType::Flag8 | OperandType::Flag16 => {
                    print_str(os, c"#".p())
                        .shl_2(Some(hex_plain))
                        .shl_u32(Self::decode_unsigned_operand(operand_start, op_type, operand_scale))
                        .shl_2(Some(dec_plain));
                }
                OperandType::Reg | OperandType::RegOut | OperandType::RegInOut => {
                    let reg = Self::decode_register_operand(operand_start, op_type, operand_scale);
                    rt::object!(string, t = reg.to_string());
                    print_string(os, t);
                }
                OperandType::RegOutTriple => {
                    let reg_list = Self::decode_register_list_operand(operand_start, 3, op_type, operand_scale);
                    rt::object!(string, t = reg_list.first_register().to_string());
                    let a = print_str(print_string(os, t), c"-".p());
                    rt::object!(string, t_2 = reg_list.last_register().to_string());
                    print_string(a, t_2);
                }
                OperandType::RegOutPair | OperandType::RegPair => {
                    let reg_list = Self::decode_register_list_operand(operand_start, 2, op_type, operand_scale);
                    rt::object!(string, t = reg_list.first_register().to_string());
                    let a = print_str(print_string(os, t), c"-".p());
                    rt::object!(string, t_2 = reg_list.last_register().to_string());
                    print_string(a, t_2);
                }
                OperandType::RegOutList | OperandType::RegList => {
                    rt::dcheck!(i < number_of_operands - 1);
                    rt::dcheck!(matches!(
                        Bytecodes::get_operand_type(bytecode, i.wrapping_add(1)),
                        OperandType::RegCount
                    ));
                    let reg_count_offset = Bytecodes::get_operand_offset(bytecode, i.wrapping_add(1), operand_scale);
                    let reg_count_operand =
                        bytecode_start.offset(prefix_offset.wrapping_add(reg_count_offset) as isize).raw() as usize;
                    let count = Self::decode_unsigned_operand(reg_count_operand, OperandType::RegCount, operand_scale);
                    let reg_list = Self::decode_register_list_operand(operand_start, count, op_type, operand_scale);
                    {
                        rt::object!(string, t = reg_list.first_register().to_string());
                        let a = print_str(print_string(os, t), c"-".p());
                        rt::object!(string, t_2 = reg_list.last_register().to_string());
                        print_string(a, t_2);
                    }
                    i += 1; // Skip RegCount.
                }
                // Dealt with in RegList.
                OperandType::None | OperandType::RegCount => {
                    unreachable!();
                }
            }
            if i != number_of_operands - 1 {
                print_str(os, c", ".p());
            }
            i = i.wrapping_add(1);
        }
        os
    }
}
