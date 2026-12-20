// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-decoder.cc, src/interpreter/bytecode-decoder.h

use crate::lib::iomanip::{print___iom_t6, setw};
use crate::lib::ios::{basic_ios, dec, hex, ios_base};
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::streambuf::basic_streambuf;
use crate::lib::string::basic_string;
use crate::src::base::logging::unreachable;
use crate::src::base::memory::read_unaligned_value;
use crate::src::codegen::bailout_reason::{AbortReason, get_abort_reason};
use crate::src::common::globals::{
    BinaryOperationFeedback, BinaryOperationFeedbackTypeIndex, CompareOperationFeedback,
    CompareOperationFeedbackTypeIndex, HeapObjectReferenceType,
};
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandSize, OperandType, operand_scale};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecodes::Bytecodes;
use crate::src::interpreter::interpreter_intrinsics::{IntrinsicId, IntrinsicsHelper};
use crate::src::objects::casting::try_cast;
use crate::src::objects::fixed_array::{TaggedArrayBaseTrustedFixedArray, TrustedFixedArray};
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::runtime::runtime::{FunctionId, Runtime};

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
        match Bytecodes::size_of_operand(operand_type, operand_scale) {
            OperandSize::Byte => *(operand_start as *const i8) as i32,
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
        match Bytecodes::size_of_operand(operand_type, operand_scale) {
            OperandSize::Byte => *(operand_start as *const u8) as u32,
            OperandSize::Short => read_unaligned_value::<u16>(operand_start) as u32,
            OperandSize::Quad => read_unaligned_value::<u32>(operand_start),
            OperandSize::None => unreachable!(),
        }
    }

    /// Separate function for racy embedded feedback value read, so that we can
    /// explicitly suppress TSAN check. Concurrent compilers promise that
    /// this race is benign (as the worst-case outcome is a deoptimization).
    pub unsafe fn racy_decode_embedded_feedback(operand_start: usize) -> u8 { *(operand_start as *const u8) }
}

pub unsafe fn name_for_runtime_id(idx: FunctionId) -> *const i8 { (*Runtime::function_for_id(idx)).name }

pub unsafe fn name_for_native_context_index(idx: u32) -> *const i8 {
    match idx {
        3 /* GLOBAL_PROXY_INDEX */ => c"global_proxy_object".as_ptr(),
        4 /* EMBEDDER_DATA_INDEX */ => c"embedder_data".as_ptr(),
        5 /* CONTINUATION_PRESERVED_EMBEDDER_DATA_INDEX */ => c"continuation_preserved_embedder_data".as_ptr(),
        6 /* GENERATOR_NEXT_INTERNAL */ => c"generator_next_internal".as_ptr(),
        7 /* ASYNC_MODULE_EVALUATE_INTERNAL */ => c"async_module_evaluate_internal".as_ptr(),
        8 /* REFLECT_APPLY_INDEX */ => c"reflect_apply".as_ptr(),
        9 /* REFLECT_CONSTRUCT_INDEX */ => c"reflect_construct".as_ptr(),
        10 /* PERFORM_PROMISE_THEN_INDEX */ => c"perform_promise_then".as_ptr(),
        11 /* PROMISE_THEN_INDEX */ => c"promise_then".as_ptr(),
        12 /* PROMISE_RESOLVE_INDEX */ => c"promise_resolve".as_ptr(),
        13 /* FUNCTION_PROTOTYPE_APPLY_INDEX */ => c"function_prototype_apply".as_ptr(),
        14 /* UINT8_ARRAY_FUN_INDEX */ => c"uint8_array_fun".as_ptr(),
        15 /* INT8_ARRAY_FUN_INDEX */ => c"int8_array_fun".as_ptr(),
        16 /* UINT16_ARRAY_FUN_INDEX */ => c"uint16_array_fun".as_ptr(),
        17 /* INT16_ARRAY_FUN_INDEX */ => c"int16_array_fun".as_ptr(),
        18 /* UINT32_ARRAY_FUN_INDEX */ => c"uint32_array_fun".as_ptr(),
        19 /* INT32_ARRAY_FUN_INDEX */ => c"int32_array_fun".as_ptr(),
        20 /* BIGUINT64_ARRAY_FUN_INDEX */ => c"biguint64_array_fun".as_ptr(),
        21 /* BIGINT64_ARRAY_FUN_INDEX */ => c"bigint64_array_fun".as_ptr(),
        22 /* UINT8_CLAMPED_ARRAY_FUN_INDEX */ => c"uint8_clamped_array_fun".as_ptr(),
        23 /* FLOAT32_ARRAY_FUN_INDEX */ => c"float32_array_fun".as_ptr(),
        24 /* FLOAT64_ARRAY_FUN_INDEX */ => c"float64_array_fun".as_ptr(),
        25 /* FLOAT16_ARRAY_FUN_INDEX */ => c"float16_array_fun".as_ptr(),
        26 /* RAB_GSAB_UINT8_ARRAY_MAP_INDEX */ => c"rab_gsab_uint8_array_map".as_ptr(),
        27 /* RAB_GSAB_INT8_ARRAY_MAP_INDEX */ => c"rab_gsab_int8_array_map".as_ptr(),
        28 /* RAB_GSAB_UINT16_ARRAY_MAP_INDEX */ => c"rab_gsab_uint16_array_map".as_ptr(),
        29 /* RAB_GSAB_INT16_ARRAY_MAP_INDEX */ => c"rab_gsab_int16_array_map".as_ptr(),
        30 /* RAB_GSAB_UINT32_ARRAY_MAP_INDEX */ => c"rab_gsab_uint32_array_map".as_ptr(),
        31 /* RAB_GSAB_INT32_ARRAY_MAP_INDEX */ => c"rab_gsab_int32_array_map".as_ptr(),
        32 /* RAB_GSAB_BIGUINT64_ARRAY_MAP_INDEX */ => c"rab_gsab_biguint64_array_map".as_ptr(),
        33 /* RAB_GSAB_BIGINT64_ARRAY_MAP_INDEX */ => c"rab_gsab_bigint64_array_map".as_ptr(),
        34 /* RAB_GSAB_UINT8_CLAMPED_ARRAY_MAP_INDEX */ => c"rab_gsab_uint8_clamped_array_map".as_ptr(),
        35 /* RAB_GSAB_FLOAT32_ARRAY_MAP_INDEX */ => c"rab_gsab_float32_array_map".as_ptr(),
        36 /* RAB_GSAB_FLOAT64_ARRAY_MAP_INDEX */ => c"rab_gsab_float64_array_map".as_ptr(),
        37 /* RAB_GSAB_FLOAT16_ARRAY_MAP_INDEX */ => c"rab_gsab_float16_array_map".as_ptr(),
        38 /* ABSTRACT_MODULE_SOURCE_FUNCTION_INDEX */ => c"abstract_module_source_function".as_ptr(),
        39 /* ABSTRACT_MODULE_SOURCE_PROTOTYPE_INDEX */ => c"abstract_module_source_prototype".as_ptr(),
        40 /* ACCESSOR_PROPERTY_DESCRIPTOR_MAP_INDEX */ => c"accessor_property_descriptor_map".as_ptr(),
        41 /* ALLOW_CODE_GEN_FROM_STRINGS_INDEX */ => c"allow_code_gen_from_strings".as_ptr(),
        42 /* ARRAY_BUFFER_FUN_INDEX */ => c"array_buffer_fun".as_ptr(),
        43 /* ARRAY_BUFFER_MAP_INDEX */ => c"array_buffer_map".as_ptr(),
        44 /* ARRAY_BUFFER_NOINIT_FUN_INDEX */ => c"array_buffer_noinit_fun".as_ptr(),
        45 /* ARRAY_FUNCTION_INDEX */ => c"array_function".as_ptr(),
        46 /* ARRAY_JOIN_STACK_INDEX */ => c"array_join_stack".as_ptr(),
        47 /* ARRAY_FROM_ASYNC_INDEX */ => c"from_async".as_ptr(),
        48 /* ASYNC_FROM_SYNC_ITERATOR_MAP_INDEX */ => c"async_from_sync_iterator_map".as_ptr(),
        49 /* ASYNC_FUNCTION_FUNCTION_INDEX */ => c"async_function_constructor".as_ptr(),
        50 /* ASYNC_FUNCTION_OBJECT_MAP_INDEX */ => c"async_function_object_map".as_ptr(),
        51 /* ASYNC_GENERATOR_FUNCTION_FUNCTION_INDEX */ => c"async_generator_function_function".as_ptr(),
        52 /* BIGINT_FUNCTION_INDEX */ => c"bigint_function".as_ptr(),
        53 /* BOOLEAN_FUNCTION_INDEX */ => c"boolean_function".as_ptr(),
        54 /* BOUND_FUNCTION_WITH_CONSTRUCTOR_MAP_INDEX */ => c"bound_function_with_constructor_map".as_ptr(),
        55 /* BOUND_FUNCTION_WITHOUT_CONSTRUCTOR_MAP_INDEX */ => c"bound_function_without_constructor_map".as_ptr(),
        56 /* CALL_AS_CONSTRUCTOR_DELEGATE_INDEX */ => c"call_as_constructor_delegate".as_ptr(),
        57 /* CALL_AS_FUNCTION_DELEGATE_INDEX */ => c"call_as_function_delegate".as_ptr(),
        58 /* CALLSITE_FUNCTION_INDEX */ => c"callsite_function".as_ptr(),
        59 /* CONTEXT_EXTENSION_FUNCTION_INDEX */ => c"context_extension_function".as_ptr(),
        60 /* DATA_PROPERTY_DESCRIPTOR_MAP_INDEX */ => c"data_property_descriptor_map".as_ptr(),
        61 /* DATA_VIEW_FUN_INDEX */ => c"data_view_fun".as_ptr(),
        62 /* DATE_FUNCTION_INDEX */ => c"date_function".as_ptr(),
        63 /* DEBUG_CONTEXT_ID_INDEX */ => c"debug_context_id".as_ptr(),
        64 /* EMPTY_FUNCTION_INDEX */ => c"empty_function".as_ptr(),
        65 /* ERROR_MESSAGE_FOR_CODE_GEN_FROM_STRINGS_INDEX */ => c"error_message_for_code_gen_from_strings".as_ptr(),
        66 /* ERROR_MESSAGE_FOR_WASM_CODE_GEN_INDEX */ => c"error_message_for_wasm_code_gen".as_ptr(),
        67 /* ERRORS_THROWN_INDEX */ => c"errors_thrown".as_ptr(),
        68 /* EXTRAS_BINDING_OBJECT_INDEX */ => c"extras_binding_object".as_ptr(),
        69 /* FAST_ALIASED_ARGUMENTS_MAP_INDEX */ => c"fast_aliased_arguments_map".as_ptr(),
        70 /* FAST_TEMPLATE_INSTANTIATIONS_CACHE_INDEX */ => c"fast_template_instantiations_cache".as_ptr(),
        71 /* FUNCTION_FUNCTION_INDEX */ => c"function_function".as_ptr(),
        72 /* FUNCTION_PROTOTYPE_INDEX */ => c"function_prototype".as_ptr(),
        73 /* GENERATOR_FUNCTION_FUNCTION_INDEX */ => c"generator_function_function".as_ptr(),
        74 /* GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX */ => c"generator_object_prototype_map".as_ptr(),
        75 /* ASYNC_GENERATOR_OBJECT_PROTOTYPE_MAP_INDEX */ => c"async_generator_object_prototype_map".as_ptr(),
        76 /* INITIAL_ARRAY_ITERATOR_MAP_INDEX */ => c"initial_array_iterator_map".as_ptr(),
        77 /* INITIAL_ARRAY_ITERATOR_PROTOTYPE_INDEX */ => c"initial_array_iterator_prototype".as_ptr(),
        78 /* INITIAL_ARRAY_PROTOTYPE_INDEX */ => c"initial_array_prototype".as_ptr(),
        79 /* INITIAL_ERROR_PROTOTYPE_INDEX */ => c"initial_error_prototype".as_ptr(),
        80 /* INITIAL_GENERATOR_PROTOTYPE_INDEX */ => c"initial_generator_prototype".as_ptr(),
        81 /* INITIAL_ASYNC_ITERATOR_PROTOTYPE_INDEX */ => c"initial_async_iterator_prototype".as_ptr(),
        82 /* INITIAL_ASYNC_GENERATOR_PROTOTYPE_INDEX */ => c"initial_async_generator_prototype".as_ptr(),
        83 /* INITIAL_ITERATOR_FUNCTION_INDEX */ => c"initial_iterator_function".as_ptr(),
        84 /* INITIAL_ITERATOR_HELPER_PROTOTYPE_INDEX */ => c"initial_iterator_helper_prototype".as_ptr(),
        85 /* INITIAL_ITERATOR_PROTOTYPE_INDEX */ => c"initial_iterator_prototype".as_ptr(),
        86 /* INITIAL_DISPOSABLE_STACK_PROTOTYPE_INDEX */ => c"initial_disposable_stack_prototype".as_ptr(),
        87 /* INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX */ => c"initial_map_iterator_prototype".as_ptr(),
        88 /* INITIAL_MAP_PROTOTYPE_MAP_INDEX */ => c"initial_map_prototype_map".as_ptr(),
        89 /* INITIAL_OBJECT_PROTOTYPE_INDEX */ => c"initial_object_prototype".as_ptr(),
        90 /* INITIAL_SET_ITERATOR_PROTOTYPE_INDEX */ => c"initial_set_iterator_prototype".as_ptr(),
        91 /* INITIAL_SET_PROTOTYPE_INDEX */ => c"initial_set_prototype".as_ptr(),
        92 /* INITIAL_SET_PROTOTYPE_MAP_INDEX */ => c"initial_set_prototype_map".as_ptr(),
        93 /* INITIAL_STRING_ITERATOR_MAP_INDEX */ => c"initial_string_iterator_map".as_ptr(),
        94 /* INITIAL_STRING_ITERATOR_PROTOTYPE_INDEX */ => c"initial_string_iterator_prototype".as_ptr(),
        95 /* INITIAL_STRING_PROTOTYPE_INDEX */ => c"initial_string_prototype".as_ptr(),
        96 /* INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX */ => c"initial_weakmap_prototype_map".as_ptr(),
        97 /* INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX */ => c"initial_weakset_prototype_map".as_ptr(),
        98 /* INTL_COLLATOR_FUNCTION_INDEX */ => c"intl_collator_function".as_ptr(),
        99 /* INTL_DATE_TIME_FORMAT_FUNCTION_INDEX */ => c"intl_date_time_format_function".as_ptr(),
        100 /* INTL_DISPLAY_NAMES_FUNCTION_INDEX */ => c"intl_display_names_function".as_ptr(),
        101 /* INTL_DURATION_FORMAT_FUNCTION_INDEX */ => c"intl_duration_format_function".as_ptr(),
        102 /* INTL_NUMBER_FORMAT_FUNCTION_INDEX */ => c"intl_number_format_function".as_ptr(),
        103 /* INTL_LOCALE_FUNCTION_INDEX */ => c"intl_locale_function".as_ptr(),
        104 /* INTL_LIST_FORMAT_FUNCTION_INDEX */ => c"intl_list_format_function".as_ptr(),
        105 /* INTL_PLURAL_RULES_FUNCTION_INDEX */ => c"intl_plural_rules_function".as_ptr(),
        106 /* INTL_RELATIVE_TIME_FORMAT_FUNCTION_INDEX */ => c"intl_relative_time_format_function".as_ptr(),
        107 /* INTL_SEGMENTER_FUNCTION_INDEX */ => c"intl_segmenter_function".as_ptr(),
        108 /* INTL_SEGMENTS_MAP_INDEX */ => c"intl_segments_map".as_ptr(),
        109 /* INTL_SEGMENT_DATA_OBJECT_MAP_INDEX */ => c"intl_segment_data_object_map".as_ptr(),
        110 /* INTL_SEGMENT_DATA_OBJECT_WORDLIKE_MAP_INDEX */ => c"intl_segment_data_object_wordlike_map".as_ptr(),
        111 /* INTL_SEGMENT_ITERATOR_MAP_INDEX */ => c"intl_segment_iterator_map".as_ptr(),
        112 /* ITERATOR_FILTER_HELPER_MAP_INDEX */ => c"iterator_filter_helper_map".as_ptr(),
        113 /* ITERATOR_MAP_HELPER_MAP_INDEX */ => c"iterator_map_helper_map".as_ptr(),
        114 /* ITERATOR_TAKE_HELPER_MAP_INDEX */ => c"iterator_take_helper_map".as_ptr(),
        115 /* ITERATOR_DROP_HELPER_MAP_INDEX */ => c"iterator_drop_helper_map".as_ptr(),
        116 /* ITERATOR_FLAT_MAP_HELPER_MAP_INDEX */ => c"iterator_flatMap_helper_map".as_ptr(),
        117 /* ITERATOR_CONCAT_HELPER_MAP_INDEX */ => c"iterator_concat_helper_map".as_ptr(),
        118 /* ITERATOR_ZIP_HELPER_MAP_INDEX */ => c"iterator_zip_helper_map".as_ptr(),
        119 /* ITERATOR_ZIP_KEYED_HELPER_MAP_INDEX */ => c"iterator_zip_keyed_helper_map".as_ptr(),
        120 /* ITERATOR_FUNCTION_INDEX */ => c"iterator_function".as_ptr(),
        121 /* VALID_ITERATOR_WRAPPER_MAP_INDEX */ => c"valid_iterator_wrapper_map".as_ptr(),
        122 /* ITERATOR_RESULT_MAP_INDEX */ => c"iterator_result_map".as_ptr(),
        123 /* JS_ARRAY_PACKED_SMI_ELEMENTS_MAP_INDEX */ => c"js_array_packed_smi_elements_map".as_ptr(),
        124 /* JS_ARRAY_HOLEY_SMI_ELEMENTS_MAP_INDEX */ => c"js_array_holey_smi_elements_map".as_ptr(),
        125 /* JS_ARRAY_PACKED_ELEMENTS_MAP_INDEX */ => c"js_array_packed_elements_map".as_ptr(),
        126 /* JS_ARRAY_HOLEY_ELEMENTS_MAP_INDEX */ => c"js_array_holey_elements_map".as_ptr(),
        127 /* JS_ARRAY_PACKED_DOUBLE_ELEMENTS_MAP_INDEX */ => c"js_array_packed_double_elements_map".as_ptr(),
        128 /* JS_ARRAY_HOLEY_DOUBLE_ELEMENTS_MAP_INDEX */ => c"js_array_holey_double_elements_map".as_ptr(),
        129 /* JS_ARRAY_TEMPLATE_LITERAL_OBJECT_MAP */ => c"js_array_template_literal_object_map".as_ptr(),
        130 /* JS_DISPOSABLE_STACK_FUNCTION_INDEX */ => c"js_disposable_stack_function".as_ptr(),
        131 /* JS_ASYNC_DISPOSABLE_STACK_FUNCTION_INDEX */ => c"js_async_disposable_stack_function".as_ptr(),
        132 /* JS_DISPOSABLE_STACK_MAP_INDEX */ => c"js_disposable_stack_map".as_ptr(),
        133 /* JS_MAP_FUN_INDEX */ => c"js_map_fun".as_ptr(),
        134 /* JS_MAP_MAP_INDEX */ => c"js_map_map".as_ptr(),
        135 /* JS_MODULE_NAMESPACE_MAP */ => c"js_module_namespace_map".as_ptr(),
        136 /* JS_DEFERRED_MODULE_NAMESPACE_MAP */ => c"js_deferred_module_namespace_map".as_ptr(),
        137 /* JS_RAW_JSON_MAP */ => c"js_raw_json_map".as_ptr(),
        138 /* JS_SET_FUN_INDEX */ => c"js_set_fun".as_ptr(),
        139 /* JS_SET_MAP_INDEX */ => c"js_set_map".as_ptr(),
        140 /* JS_WEAK_MAP_FUN_INDEX */ => c"js_weak_map_fun".as_ptr(),
        141 /* JS_WEAK_SET_FUN_INDEX */ => c"js_weak_set_fun".as_ptr(),
        142 /* JS_WEAK_REF_FUNCTION_INDEX */ => c"js_weak_ref_fun".as_ptr(),
        143 /* JS_FINALIZATION_REGISTRY_FUNCTION_INDEX */ => c"js_finalization_registry_fun".as_ptr(),
        144 /* JSON_OBJECT */ => c"json_object".as_ptr(),
        145 /* PROMISE_WITHRESOLVERS_RESULT_MAP_INDEX */ => c"promise_withresolvers_result_map".as_ptr(),
        146 /* META_MAP_INDEX */ => c"meta_map".as_ptr(),
        147 /* FUNCTION_CONTEXT_MAP_INDEX */ => c"function_context_map".as_ptr(),
        148 /* MODULE_CONTEXT_MAP_INDEX */ => c"module_context_map".as_ptr(),
        149 /* EVAL_CONTEXT_MAP_INDEX */ => c"eval_context_map".as_ptr(),
        150 /* SCRIPT_CONTEXT_MAP_INDEX */ => c"script_context_map".as_ptr(),
        151 /* AWAIT_CONTEXT_MAP_INDEX */ => c"await_context_map".as_ptr(),
        152 /* BLOCK_CONTEXT_MAP_INDEX */ => c"block_context_map".as_ptr(),
        153 /* CATCH_CONTEXT_MAP_INDEX */ => c"catch_context_map".as_ptr(),
        154 /* WITH_CONTEXT_MAP_INDEX */ => c"with_context_map".as_ptr(),
        155 /* DEBUG_EVALUATE_CONTEXT_MAP_INDEX */ => c"debug_evaluate_context_map".as_ptr(),
        156 /* JS_RAB_GSAB_DATA_VIEW_MAP_INDEX */ => c"js_rab_gsab_data_view_map".as_ptr(),
        157 /* MAP_CACHE_INDEX */ => c"map_cache".as_ptr(),
        158 /* MAP_KEY_ITERATOR_MAP_INDEX */ => c"map_key_iterator_map".as_ptr(),
        159 /* MAP_KEY_VALUE_ITERATOR_MAP_INDEX */ => c"map_key_value_iterator_map".as_ptr(),
        160 /* MAP_VALUE_ITERATOR_MAP_INDEX */ => c"map_value_iterator_map".as_ptr(),
        161 /* MATH_RANDOM_INDEX_INDEX */ => c"math_random_index".as_ptr(),
        162 /* MATH_RANDOM_STATE_INDEX */ => c"math_random_state".as_ptr(),
        163 /* MATH_RANDOM_CACHE_INDEX */ => c"math_random_cache".as_ptr(),
        164 /* NORMALIZED_MAP_CACHE_INDEX */ => c"normalized_map_cache".as_ptr(),
        165 /* NUMBER_FUNCTION_INDEX */ => c"number_function".as_ptr(),
        166 /* OBJECT_FUNCTION_INDEX */ => c"object_function".as_ptr(),
        167 /* OBJECT_FUNCTION_PROTOTYPE_INDEX */ => c"object_function_prototype".as_ptr(),
        168 /* OBJECT_FUNCTION_PROTOTYPE_MAP_INDEX */ => c"object_function_prototype_map".as_ptr(),
        169 /* PROMISE_HOOK_INIT_FUNCTION_INDEX */ => c"promise_hook_init_function".as_ptr(),
        170 /* PROMISE_HOOK_BEFORE_FUNCTION_INDEX */ => c"promise_hook_before_function".as_ptr(),
        171 /* PROMISE_HOOK_AFTER_FUNCTION_INDEX */ => c"promise_hook_after_function".as_ptr(),
        172 /* PROMISE_HOOK_RESOLVE_FUNCTION_INDEX */ => c"promise_hook_resolve_function".as_ptr(),
        173 /* PROXY_CALLABLE_MAP_INDEX */ => c"proxy_callable_map".as_ptr(),
        174 /* PROXY_CONSTRUCTOR_MAP_INDEX */ => c"proxy_constructor_map".as_ptr(),
        175 /* PROXY_FUNCTION_INDEX */ => c"proxy_function".as_ptr(),
        176 /* PROXY_MAP_INDEX */ => c"proxy_map".as_ptr(),
        177 /* PROXY_REVOCABLE_RESULT_MAP_INDEX */ => c"proxy_revocable_result_map".as_ptr(),
        178 /* PROMISE_PROTOTYPE_INDEX */ => c"promise_prototype".as_ptr(),
        179 /* RECORDER_CONTEXT_ID */ => c"recorder_context_id".as_ptr(),
        180 /* REGEXP_EXEC_FUNCTION_INDEX */ => c"regexp_exec_function".as_ptr(),
        181 /* REGEXP_FUNCTION_INDEX */ => c"regexp_function".as_ptr(),
        182 /* REGEXP_LAST_MATCH_INFO_INDEX */ => c"regexp_last_match_info".as_ptr(),
        183 /* REGEXP_MATCH_ALL_FUNCTION_INDEX */ => c"regexp_match_all_function".as_ptr(),
        184 /* REGEXP_MATCH_FUNCTION_INDEX */ => c"regexp_match_function".as_ptr(),
        185 /* REGEXP_PROTOTYPE_INDEX */ => c"regexp_prototype".as_ptr(),
        186 /* REGEXP_PROTOTYPE_MAP_INDEX */ => c"regexp_prototype_map".as_ptr(),
        187 /* REGEXP_REPLACE_FUNCTION_INDEX */ => c"regexp_replace_function".as_ptr(),
        188 /* REGEXP_RESULT_MAP_INDEX */ => c"regexp_result_map".as_ptr(),
        189 /* REGEXP_RESULT_WITH_INDICES_MAP_INDEX */ => c"regexp_result_with_indices_map".as_ptr(),
        190 /* REGEXP_RESULT_INDICES_MAP_INDEX */ => c"regexp_result_indices_map".as_ptr(),
        191 /* REGEXP_SEARCH_FUNCTION_INDEX */ => c"regexp_search_function".as_ptr(),
        192 /* REGEXP_SPLIT_FUNCTION_INDEX */ => c"regexp_split_function".as_ptr(),
        193 /* INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX */ => c"initial_regexp_string_iterator_prototype_map".as_ptr(),
        194 /* SCRIPT_CONTEXT_TABLE_INDEX */ => c"script_context_table".as_ptr(),
        195 /* SCRIPT_EXECUTION_CALLBACK_INDEX */ => c"script_execution_callback".as_ptr(),
        196 /* TEMPORAL_GET_EPOCH_NANOSECONDS_CALLBACK_INDEX */ => c"temporal_get_epoch_nanoseconds_callback".as_ptr(),
        197 /* SECURITY_TOKEN_INDEX */ => c"security_token".as_ptr(),
        198 /* SERIALIZED_OBJECTS */ => c"serialized_objects".as_ptr(),
        199 /* SET_VALUE_ITERATOR_MAP_INDEX */ => c"set_value_iterator_map".as_ptr(),
        200 /* SET_KEY_VALUE_ITERATOR_MAP_INDEX */ => c"set_key_value_iterator_map".as_ptr(),
        201 /* SHARED_ARRAY_BUFFER_FUN_INDEX */ => c"shared_array_buffer_fun".as_ptr(),
        202 /* SLOPPY_ARGUMENTS_MAP_INDEX */ => c"sloppy_arguments_map".as_ptr(),
        203 /* SLOW_ALIASED_ARGUMENTS_MAP_INDEX */ => c"slow_aliased_arguments_map".as_ptr(),
        204 /* STRICT_ARGUMENTS_MAP_INDEX */ => c"strict_arguments_map".as_ptr(),
        205 /* SLOW_OBJECT_WITH_NULL_PROTOTYPE_MAP */ => c"slow_object_with_null_prototype_map".as_ptr(),
        206 /* SLOW_OBJECT_WITH_OBJECT_PROTOTYPE_MAP */ => c"slow_object_with_object_prototype_map".as_ptr(),
        207 /* SLOW_TEMPLATE_INSTANTIATIONS_CACHE_INDEX */ => c"slow_template_instantiations_cache".as_ptr(),
        208 /* ATOMICS_WAITASYNC_PROMISES */ => c"atomics_waitasync_promises".as_ptr(),
        209 /* SET_UINT8_ARRAY_RESULT_MAP */ => c"set_unit8_array_result_map".as_ptr(),
        210 /* WASM_DEBUG_MAPS */ => c"wasm_debug_maps".as_ptr(),
        211 /* INITIAL_ARRAY_PROTOTYPE_VALIDITY_CELL_INDEX */ => c"initial_array_prototype_validity_cell".as_ptr(),
        212 /* FUNCTION_MAP_INDEX */ => c"function_map".as_ptr(),
        213 /* FUNCTION_WITH_NAME_MAP_INDEX */ => c"function_with_name_map".as_ptr(),
        214 /* FUNCTION_WITHOUT_PROTOTYPE_MAP_INDEX */ => c"function_without_prototype_map".as_ptr(),
        215 /* METHOD_WITH_NAME_MAP_INDEX */ => c"method_with_name_map".as_ptr(),
        216 /* FUNCTION_WITH_READONLY_PROTOTYPE_MAP_INDEX */ => c"function_with_readonly_prototype_map".as_ptr(),
        217 /* ASYNC_FUNCTION_MAP_INDEX */ => c"async_function_map".as_ptr(),
        218 /* ASYNC_FUNCTION_WITH_NAME_MAP_INDEX */ => c"async_function_with_name_map".as_ptr(),
        219 /* GENERATOR_FUNCTION_MAP_INDEX */ => c"generator_function_map".as_ptr(),
        220 /* GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX */ => c"generator_function_with_name_map".as_ptr(),
        221 /* ASYNC_GENERATOR_FUNCTION_MAP_INDEX */ => c"async_generator_function_map".as_ptr(),
        222 /* ASYNC_GENERATOR_FUNCTION_WITH_NAME_MAP_INDEX */ => c"async_generator_function_with_name_map".as_ptr(),
        223 /* CLASS_FUNCTION_MAP_INDEX */ => c"class_function_map".as_ptr(),
        224 /* STRING_FUNCTION_INDEX */ => c"string_function".as_ptr(),
        225 /* STRING_FUNCTION_PROTOTYPE_MAP_INDEX */ => c"string_function_prototype_map".as_ptr(),
        226 /* SYMBOL_FUNCTION_INDEX */ => c"symbol_function".as_ptr(),
        227 /* IS_WASM_JS_INSTALLED_INDEX */ => c"is_wasm_js_installed".as_ptr(),
        228 /* IS_WASM_JSPI_INSTALLED_INDEX */ => c"is_wasm_jspi_installed".as_ptr(),
        229 /* WASM_WEBASSEMBLY_OBJECT_INDEX */ => c"wasm_webassembly_object".as_ptr(),
        230 /* WASM_EXPORTED_FUNCTION_MAP_INDEX */ => c"wasm_exported_function_map".as_ptr(),
        231 /* WASM_TAG_CONSTRUCTOR_INDEX */ => c"wasm_tag_constructor".as_ptr(),
        232 /* WASM_EXCEPTION_CONSTRUCTOR_INDEX */ => c"wasm_exception_constructor".as_ptr(),
        233 /* WASM_GLOBAL_CONSTRUCTOR_INDEX */ => c"wasm_global_constructor".as_ptr(),
        234 /* WASM_INSTANCE_CONSTRUCTOR_INDEX */ => c"wasm_instance_constructor".as_ptr(),
        235 /* WASM_JS_TAG_INDEX */ => c"wasm_js_tag".as_ptr(),
        236 /* WASM_MEMORY_CONSTRUCTOR_INDEX */ => c"wasm_memory_constructor".as_ptr(),
        237 /* WASM_MODULE_CONSTRUCTOR_INDEX */ => c"wasm_module_constructor".as_ptr(),
        238 /* WASM_TABLE_CONSTRUCTOR_INDEX */ => c"wasm_table_constructor".as_ptr(),
        239 /* WASM_SUSPENDING_CONSTRUCTOR_INDEX */ => c"wasm_suspending_constructor".as_ptr(),
        240 /* WASM_SUSPENDER_CONSTRUCTOR_INDEX */ => c"wasm_suspender_constructor".as_ptr(),
        241 /* WASM_SUSPENDING_MAP */ => c"wasm_suspending_map".as_ptr(),
        242 /* WASM_SUSPENDING_PROTOTYPE */ => c"wasm_suspending_prototype".as_ptr(),
        243 /* WASM_MEMORY_MAP_DESCRIPTOR_TEMPLATE_INDEX */ => c"wasm_memory_map_descriptor_template".as_ptr(),
        244 /* WASM_MEMORY_MAP_DESCRIPTOR_CONSTRUCTOR_INDEX */ => c"wasm_memory_map_descriptor_constructor".as_ptr(),
        245 /* TEMPLATE_WEAKMAP_INDEX */ => c"template_weakmap".as_ptr(),
        246 /* TYPED_ARRAY_FUN_INDEX */ => c"typed_array_function".as_ptr(),
        247 /* TYPED_ARRAY_PROTOTYPE_INDEX */ => c"typed_array_prototype".as_ptr(),
        248 /* ARRAY_ENTRIES_ITERATOR_INDEX */ => c"array_entries_iterator".as_ptr(),
        249 /* ARRAY_FOR_EACH_ITERATOR_INDEX */ => c"array_for_each_iterator".as_ptr(),
        250 /* ARRAY_KEYS_ITERATOR_INDEX */ => c"array_keys_iterator".as_ptr(),
        251 /* ARRAY_VALUES_ITERATOR_INDEX */ => c"array_values_iterator".as_ptr(),
        252 /* ERROR_FUNCTION_INDEX */ => c"error_function".as_ptr(),
        253 /* ERROR_TO_STRING */ => c"error_to_string".as_ptr(),
        254 /* EVAL_ERROR_FUNCTION_INDEX */ => c"eval_error_function".as_ptr(),
        255 /* AGGREGATE_ERROR_FUNCTION_INDEX */ => c"aggregate_error_function".as_ptr(),
        256 /* GLOBAL_EVAL_FUN_INDEX */ => c"global_eval_fun".as_ptr(),
        257 /* GLOBAL_PARSE_FLOAT_FUN_INDEX */ => c"global_parse_float_fun".as_ptr(),
        258 /* GLOBAL_PARSE_INT_FUN_INDEX */ => c"global_parse_int_fun".as_ptr(),
        259 /* GLOBAL_PROXY_FUNCTION_INDEX */ => c"global_proxy_function".as_ptr(),
        260 /* MAP_DELETE_INDEX */ => c"map_delete".as_ptr(),
        261 /* MAP_GET_INDEX */ => c"map_get".as_ptr(),
        262 /* MAP_HAS_INDEX */ => c"map_has".as_ptr(),
        263 /* MAP_SET_INDEX */ => c"map_set".as_ptr(),
        264 /* FUNCTION_HAS_INSTANCE_INDEX */ => c"function_has_instance".as_ptr(),
        265 /* FUNCTION_TO_STRING_INDEX */ => c"function_to_string".as_ptr(),
        266 /* OBJECT_TO_STRING */ => c"object_to_string".as_ptr(),
        267 /* OBJECT_VALUE_OF_FUNCTION_INDEX */ => c"object_value_of_function".as_ptr(),
        268 /* PROMISE_ALL_INDEX */ => c"promise_all".as_ptr(),
        269 /* PROMISE_ALL_SETTLED_INDEX */ => c"promise_all_settled".as_ptr(),
        270 /* PROMISE_ANY_INDEX */ => c"promise_any".as_ptr(),
        271 /* PROMISE_FUNCTION_INDEX */ => c"promise_function".as_ptr(),
        272 /* RANGE_ERROR_FUNCTION_INDEX */ => c"range_error_function".as_ptr(),
        273 /* REFERENCE_ERROR_FUNCTION_INDEX */ => c"reference_error_function".as_ptr(),
        274 /* SET_ADD_INDEX */ => c"set_add".as_ptr(),
        275 /* SET_DELETE_INDEX */ => c"set_delete".as_ptr(),
        276 /* SET_HAS_INDEX */ => c"set_has".as_ptr(),
        277 /* SHADOW_REALM_IMPORT_VALUE_REJECTED_INDEX */ => c"shadow_realm_import_value_rejected".as_ptr(),
        278 /* SUPPRESSED_ERROR_FUNCTION_INDEX */ => c"suppressed_error_function".as_ptr(),
        279 /* SYNTAX_ERROR_FUNCTION_INDEX */ => c"syntax_error_function".as_ptr(),
        280 /* TYPE_ERROR_FUNCTION_INDEX */ => c"type_error_function".as_ptr(),
        281 /* URI_ERROR_FUNCTION_INDEX */ => c"uri_error_function".as_ptr(),
        282 /* WASM_COMPILE_ERROR_FUNCTION_INDEX */ => c"wasm_compile_error_function".as_ptr(),
        283 /* WASM_LINK_ERROR_FUNCTION_INDEX */ => c"wasm_link_error_function".as_ptr(),
        284 /* WASM_SUSPEND_ERROR_FUNCTION_INDEX */ => c"wasm_suspend_error_function".as_ptr(),
        285 /* WASM_RUNTIME_ERROR_FUNCTION_INDEX */ => c"wasm_runtime_error_function".as_ptr(),
        286 /* WEAKMAP_SET_INDEX */ => c"weakmap_set".as_ptr(),
        287 /* WEAKMAP_GET_INDEX */ => c"weakmap_get".as_ptr(),
        288 /* WEAKMAP_DELETE_INDEX */ => c"weakmap_delete".as_ptr(),
        289 /* WEAKSET_ADD_INDEX */ => c"weakset_add".as_ptr(),
        290 /* WRAPPED_FUNCTION_MAP_INDEX */ => c"wrapped_function_map".as_ptr(),
        291 /* RETAINED_MAPS */ => c"retained_maps".as_ptr(),
        292 /* JS_TEMPORAL_DURATION_FUNCTION_INDEX */ => c"temporal_duration_function".as_ptr(),
        293 /* JS_TEMPORAL_INSTANT_FUNCTION_INDEX */ => c"temporal_instant_function".as_ptr(),
        294 /* JS_TEMPORAL_PLAIN_DATE_FUNCTION_INDEX */ => c"temporal_plain_date_function".as_ptr(),
        295 /* JS_TEMPORAL_PLAIN_DATE_TIME_FUNCTION_INDEX */ => c"temporal_plain_date_time_function".as_ptr(),
        296 /* JS_TEMPORAL_PLAIN_MONTH_DAY_FUNCTION_INDEX */ => c"temporal_plain_month_day_function".as_ptr(),
        297 /* JS_TEMPORAL_PLAIN_TIME_FUNCTION_INDEX */ => c"temporal_plain_time_function".as_ptr(),
        298 /* JS_TEMPORAL_PLAIN_YEAR_MONTH_FUNCTION_INDEX */ => c"temporal_plain_year_month_function".as_ptr(),
        299 /* JS_TEMPORAL_TIME_ZONE_FUNCTION_INDEX */ => c"temporal_time_zone_function".as_ptr(),
        300 /* JS_TEMPORAL_ZONED_DATE_TIME_FUNCTION_INDEX */ => c"temporal_zoned_date_time_function".as_ptr(),
        301 /* TEMPORAL_OBJECT_INDEX */ => c"temporal_object".as_ptr(),
        _ => unreachable!(),
    }
}

impl BytecodeDecoder {
    /// Decode a single bytecode and operands to |os|.
    pub unsafe fn decode(
        os: *mut basic_ostream,
        bytecode_start: *const u8,
        constant_pool: Tagged<TrustedFixedArray>,
        with_hex: bool,
    ) -> *mut basic_ostream {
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
            rt::object!(saved_format = basic_ios::construct_with_sb(std::ptr::null_mut::<basic_streambuf>()));
            basic_ios::copyfmt(saved_format, saved_format);
            basic_ios::fill_with_ch(rt::virtual_base::<basic_ostream, basic_ios>(os, -3), b'0' as i8);
            ios_base::flags_with_fmtfl(rt::virtual_base::<basic_ostream, ios_base>(os, -3), ios_base::HEX);
            let bytecode_size = Bytecodes::size(bytecode, operand_scale);
            for i in 0..prefix_offset.wrapping_add(bytecode_size) {
                print_i8(
                    basic_ostream::shl_u32(print___iom_t6(os, setw(2)), *bytecode_start.offset(i as isize) as u32),
                    b' ' as i8,
                );
            }
            basic_ios::copyfmt(rt::virtual_base::<basic_ostream, basic_ios>(os, -3), saved_format);
            let bytecode_column_size = Bytecodes::MAX_OPERANDS + 1;
            for _ in prefix_offset.wrapping_add(bytecode_size)..bytecode_column_size {
                print_str(os, c"   ".as_ptr());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            Bytecodes::to_string_with_operand_scale(t.p(), bytecode, operand_scale, c".".as_ptr());
            print_string(os, t.live());
        }
        // Operands for the debug break are from the original instruction.
        if Bytecodes::is_debug_break(bytecode) {
            return os;
        }
        let number_of_operands = Bytecodes::number_of_operands(bytecode);
        if number_of_operands > 0 {
            print_str(os, c" ".as_ptr());
        }
        let mut i: i32 = 0;
        while i < number_of_operands {
            let op_type = Bytecodes::get_operand_type(bytecode, i);
            let operand_offset = Bytecodes::get_operand_offset(bytecode, i, operand_scale);
            let operand_start = bytecode_start.offset(prefix_offset.wrapping_add(operand_offset) as isize) as usize;
            match op_type {
                OperandType::ConstantPoolIndex => {
                    let idx = Self::decode_unsigned_operand(operand_start, op_type, operand_scale);
                    let obj = TaggedArrayBaseTrustedFixedArray::get(
                        constant_pool.arrow() as *const TaggedArrayBaseTrustedFixedArray,
                        idx,
                    );
                    print_str(basic_ostream::shl_u32(print_str(os, c"[".as_ptr()), idx), c":".as_ptr());
                    let mut string = <Tagged<String>>::new();
                    if try_cast::<TaggedObject, Tagged<String>, String, Object, (), (), (), (), (), (), false>(
                        obj,
                        &raw mut string,
                    ) {
                        print_i8(os, b'"' as i8);
                        if String::length(string.arrow()) > String::MAX_SHORT_PRINT_LENGTH {
                            String::print_uc16(string.arrow(), os, 0, (String::MAX_SHORT_PRINT_LENGTH - 3) as i32);
                            print_str(os, c"...".as_ptr());
                        } else {
                            String::print_uc16(string.arrow(), os, 0, -1);
                        }
                        print_i8(os, b'"' as i8);
                    } else {
                        print_brief(os, &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(obj.base));
                    }
                    print_str(os, c"]".as_ptr());
                }
                OperandType::FeedbackSlot => {
                    // TODO(leszeks): If we had the feedback metadata here, we could print
                    // the feedback slot type -- or with the feedback vector we could even
                    // print the feedback itself inline.
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(os, c"FBV[".as_ptr()),
                            Self::decode_unsigned_operand(operand_start, op_type, operand_scale),
                        ),
                        c"]".as_ptr(),
                    );
                }
                OperandType::EmbeddedFeedback => {
                    let feedback = Self::racy_decode_embedded_feedback(operand_start);
                    print_str(os, c"EmbeddedFeedback[".as_ptr());
                    if Bytecodes::is_binary_op_with_embedded_feedback(bytecode)
                        || Bytecodes::is_unary_op_with_embedded_feedback(bytecode)
                    {
                        print_str(
                            os,
                            BinaryOperationFeedback::type_index_to_string(
                                BinaryOperationFeedbackTypeIndex::type_index(feedback),
                            ),
                        );
                    } else if Bytecodes::is_compare_with_embedded_feedback(bytecode) {
                        print_str(
                            os,
                            CompareOperationFeedback::type_index_to_string(
                                CompareOperationFeedbackTypeIndex::type_index(feedback),
                            ),
                        );
                    } else {
                        basic_ostream::shl_u32(os, feedback as u32);
                    }
                    print_str(os, c"]".as_ptr());
                }
                // TODO(leszeks): If we had the Context here we could print the context
                // contents.
                // TODO(leszeks): We should add a ContextDepth type and print that
                // combined with the context slot similar to RegList.
                OperandType::ContextSlot | OperandType::CoverageSlot | OperandType::UImm => {
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(os, c"[".as_ptr()),
                            Self::decode_unsigned_operand(operand_start, op_type, operand_scale),
                        ),
                        c"]".as_ptr(),
                    );
                }
                OperandType::IntrinsicId => {
                    let id =
                        IntrinsicId::intrinsic_id(
                            Self::decode_unsigned_operand(operand_start, op_type, operand_scale) as i32
                        );
                    print_str(
                        print_str(
                            print_str(os, c"[".as_ptr()),
                            name_for_runtime_id(IntrinsicsHelper::to_runtime_id(id)),
                        ),
                        c"]".as_ptr(),
                    );
                }
                OperandType::NativeContextIndex => {
                    let id = Self::decode_unsigned_operand(operand_start, op_type, operand_scale);
                    print_str(
                        print_str(print_str(os, c"[".as_ptr()), name_for_native_context_index(id)),
                        c"]".as_ptr(),
                    );
                }
                OperandType::RuntimeId => {
                    print_str(
                        print_str(
                            print_str(os, c"[".as_ptr()),
                            name_for_runtime_id(FunctionId::function_id(Self::decode_unsigned_operand(
                                operand_start,
                                op_type,
                                operand_scale,
                            ) as i32)),
                        ),
                        c"]".as_ptr(),
                    );
                }
                OperandType::AbortReason => {
                    print_str(
                        print_str(
                            print_str(os, c"[".as_ptr()),
                            get_abort_reason(AbortReason::abort_reason(Self::decode_unsigned_operand(
                                operand_start,
                                op_type,
                                operand_scale,
                            ) as u8)),
                        ),
                        c"]".as_ptr(),
                    );
                }
                OperandType::Imm => {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(os, c"[".as_ptr()),
                            Self::decode_signed_operand(operand_start, op_type, operand_scale),
                        ),
                        c"]".as_ptr(),
                    );
                }
                OperandType::Flag8 | OperandType::Flag16 => {
                    basic_ostream::shl_2(
                        basic_ostream::shl_u32(
                            basic_ostream::shl_2(print_str(os, c"#".as_ptr()), Some(hex)),
                            Self::decode_unsigned_operand(operand_start, op_type, operand_scale),
                        ),
                        Some(dec),
                    );
                }
                OperandType::Reg | OperandType::RegOut | OperandType::RegInOut => {
                    let reg = Self::decode_register_operand(operand_start, op_type, operand_scale);
                    {
                        rt::temp!(t, basic_string<i8>);
                        Register::to_string(t.p(), &raw const reg);
                        print_string(os, t.live());
                    }
                }
                OperandType::RegOutTriple => {
                    let reg_list = Self::decode_register_list_operand(operand_start, 3, op_type, operand_scale);
                    {
                        let mut t = rt::room!(Register);
                        rt::temp!(t_2, basic_string<i8>);
                        let mut t_3 = rt::room!(Register);
                        rt::temp!(t_4, basic_string<i8>);
                        Register::to_string(t_2.p(), {
                            t = reg_list.first_register();
                            &raw const t
                        });
                        print_string(print_str(print_string(os, t_2.live()), c"-".as_ptr()), {
                            Register::to_string(t_4.p(), {
                                t_3 = reg_list.last_register();
                                &raw const t_3
                            });
                            t_4.live()
                        });
                    }
                }
                OperandType::RegOutPair | OperandType::RegPair => {
                    let reg_list = Self::decode_register_list_operand(operand_start, 2, op_type, operand_scale);
                    {
                        let mut t = rt::room!(Register);
                        rt::temp!(t_2, basic_string<i8>);
                        let mut t_3 = rt::room!(Register);
                        rt::temp!(t_4, basic_string<i8>);
                        Register::to_string(t_2.p(), {
                            t = reg_list.first_register();
                            &raw const t
                        });
                        print_string(print_str(print_string(os, t_2.live()), c"-".as_ptr()), {
                            Register::to_string(t_4.p(), {
                                t_3 = reg_list.last_register();
                                &raw const t_3
                            });
                            t_4.live()
                        });
                    }
                }
                OperandType::RegOutList | OperandType::RegList => {
                    let reg_count_offset = Bytecodes::get_operand_offset(bytecode, i.wrapping_add(1), operand_scale);
                    let reg_count_operand =
                        bytecode_start.offset(prefix_offset.wrapping_add(reg_count_offset) as isize) as usize;
                    let count = Self::decode_unsigned_operand(reg_count_operand, OperandType::RegCount, operand_scale);
                    let reg_list = Self::decode_register_list_operand(operand_start, count, op_type, operand_scale);
                    {
                        let mut t = rt::room!(Register);
                        rt::temp!(t_2, basic_string<i8>);
                        let mut t_3 = rt::room!(Register);
                        rt::temp!(t_4, basic_string<i8>);
                        Register::to_string(t_2.p(), {
                            t = reg_list.first_register();
                            &raw const t
                        });
                        print_string(print_str(print_string(os, t_2.live()), c"-".as_ptr()), {
                            Register::to_string(t_4.p(), {
                                t_3 = reg_list.last_register();
                                &raw const t_3
                            });
                            t_4.live()
                        });
                    }
                    i += 1; // Skip RegCount.
                }
                // Dealt with in RegList.
                OperandType::None | OperandType::RegCount => {
                    unreachable!();
                }
            }
            if i != number_of_operands - 1 {
                print_str(os, c", ".as_ptr());
            }
            i = i.wrapping_add(1);
        }
        os
    }
}
