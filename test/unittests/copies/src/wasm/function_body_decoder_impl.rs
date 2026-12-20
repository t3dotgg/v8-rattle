// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder-impl.h

use crate::lib::array::ArrayFn_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::machine_type::{MachineType, element_size_log2_of};
use crate::src::codegen::signature::Signature;
use crate::src::wasm::decoder::{Decoder, FullValidationTag};
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, ControlBaseFullValidationTag, DecodingMode, FastZoneVector, FieldImmediate,
    MemoryAccessImmediateKind, MemoryOrderImmediate, MergeFullValidationTag, PcForErrorsValidate, SimdLaneImmediate,
    StackElementsCountMode, StructIndexImmediate, ValueBaseFullValidationTag,
    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG, WasmDecoder, WasmFullDecoderPublishTrackingInterface,
    WasmFullDecoderTraceLinePublishTrackingInterface, WasmFullDecoderVtablePublishTrackingInterface, trace,
};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    ModuleTypeIndex, RefTypeKind, ValueType, ValueTypeBase, WASM_ANY_REF, WASM_BOTTOM, WASM_EQ_REF, WASM_EQ_REF_STATIC,
    WASM_I16, WASM_I32, WASM_I64, WASM_I8, WASM_S128, WASM_SHARED_ANY_REF, WASM_SHARED_EQ_REF_STATIC,
    WASM_WAITQUEUE_REF, generic_kind,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmMemory, WasmModule};
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_ARRAY_ATOMIC_ADD, EXPR_ARRAY_ATOMIC_AND, EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE,
    EXPR_ARRAY_ATOMIC_EXCHANGE, EXPR_ARRAY_ATOMIC_GET, EXPR_ARRAY_ATOMIC_GET_S, EXPR_ARRAY_ATOMIC_GET_U,
    EXPR_ARRAY_ATOMIC_OR, EXPR_ARRAY_ATOMIC_SET, EXPR_ARRAY_ATOMIC_SUB, EXPR_ARRAY_ATOMIC_XOR, EXPR_ARRAY_WAIT,
    EXPR_ATOMIC_FENCE, EXPR_ATOMIC_NOTIFY, EXPR_I32_ATOMIC_ADD, EXPR_I32_ATOMIC_ADD16_U, EXPR_I32_ATOMIC_ADD8_U,
    EXPR_I32_ATOMIC_AND, EXPR_I32_ATOMIC_AND16_U, EXPR_I32_ATOMIC_AND8_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE,
    EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U, EXPR_I32_ATOMIC_EXCHANGE,
    EXPR_I32_ATOMIC_EXCHANGE16_U, EXPR_I32_ATOMIC_EXCHANGE8_U, EXPR_I32_ATOMIC_LOAD, EXPR_I32_ATOMIC_LOAD16_U,
    EXPR_I32_ATOMIC_LOAD8_U, EXPR_I32_ATOMIC_OR, EXPR_I32_ATOMIC_OR16_U, EXPR_I32_ATOMIC_OR8_U, EXPR_I32_ATOMIC_STORE,
    EXPR_I32_ATOMIC_STORE16_U, EXPR_I32_ATOMIC_STORE8_U, EXPR_I32_ATOMIC_SUB, EXPR_I32_ATOMIC_SUB16_U,
    EXPR_I32_ATOMIC_SUB8_U, EXPR_I32_ATOMIC_WAIT, EXPR_I32_ATOMIC_XOR, EXPR_I32_ATOMIC_XOR16_U, EXPR_I32_ATOMIC_XOR8_U,
    EXPR_I64_ATOMIC_ADD, EXPR_I64_ATOMIC_ADD16_U, EXPR_I64_ATOMIC_ADD32_U, EXPR_I64_ATOMIC_ADD8_U, EXPR_I64_ATOMIC_AND,
    EXPR_I64_ATOMIC_AND16_U, EXPR_I64_ATOMIC_AND32_U, EXPR_I64_ATOMIC_AND8_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE,
    EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U,
    EXPR_I64_ATOMIC_EXCHANGE, EXPR_I64_ATOMIC_EXCHANGE16_U, EXPR_I64_ATOMIC_EXCHANGE32_U, EXPR_I64_ATOMIC_EXCHANGE8_U,
    EXPR_I64_ATOMIC_LOAD, EXPR_I64_ATOMIC_LOAD16_U, EXPR_I64_ATOMIC_LOAD32_U, EXPR_I64_ATOMIC_LOAD8_U,
    EXPR_I64_ATOMIC_OR, EXPR_I64_ATOMIC_OR16_U, EXPR_I64_ATOMIC_OR32_U, EXPR_I64_ATOMIC_OR8_U, EXPR_I64_ATOMIC_STORE,
    EXPR_I64_ATOMIC_STORE16_U, EXPR_I64_ATOMIC_STORE32_U, EXPR_I64_ATOMIC_STORE8_U, EXPR_I64_ATOMIC_SUB,
    EXPR_I64_ATOMIC_SUB16_U, EXPR_I64_ATOMIC_SUB32_U, EXPR_I64_ATOMIC_SUB8_U, EXPR_I64_ATOMIC_WAIT,
    EXPR_I64_ATOMIC_XOR, EXPR_I64_ATOMIC_XOR16_U, EXPR_I64_ATOMIC_XOR32_U, EXPR_I64_ATOMIC_XOR8_U, EXPR_PAUSE,
    EXPR_PUBLISH, EXPR_STRUCT_ATOMIC_ADD, EXPR_STRUCT_ATOMIC_AND, EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE,
    EXPR_STRUCT_ATOMIC_EXCHANGE, EXPR_STRUCT_ATOMIC_GET, EXPR_STRUCT_ATOMIC_GET_S, EXPR_STRUCT_ATOMIC_GET_U,
    EXPR_STRUCT_ATOMIC_OR, EXPR_STRUCT_ATOMIC_SET, EXPR_STRUCT_ATOMIC_SUB, EXPR_STRUCT_ATOMIC_XOR, EXPR_STRUCT_WAIT,
    EXPR_WAITQUEUE_NEW, EXPR_WAITQUEUE_NOTIFY, WasmOpcode, WasmOpcodes,
};
use crate::src::wasm::wasm_result::WasmError;
use crate::src::wasm::wasm_subtyping::is_subtype_of_value_type;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{EmptyInterfaceBase, PublishTrackingInterface};

impl WasmFullDecoderPublishTrackingInterface {
    #[inline]
    pub unsafe fn construct_zone(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        enabled: WasmEnabledFeatures,
        detected: *mut WasmDetectedFeatures,
        body: *const FunctionBody,
    ) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            zone,
            module,
            enabled,
            detected,
            (*body).sig,
            (*body).start,
            (*body).end,
            (*body).offset,
        );
        (*this).base.base.vptr =
            &raw const WASM_FULL_DECODER_PUBLISH_TRACKING_INTERFACE_VTABLE.0.0.slots as *const rt::Table;
        (*this).locals_offset = 0;
        (*this).interface = PublishTrackingInterface::new();
        (*this).stack = FastZoneVector::<ValueBaseFullValidationTag>::with_initial_size(16, zone);
        (*this).locals_initializers_stack = FastZoneVector::<u32>::new();
        (*this).control =
            FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::with_initial_size(16, zone);
        (*this).current_code_reachable_and_ok = true;
        (*this).has_nondefaultable_locals = true;
        (*this).current_catch = -1;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WASM_FULL_DECODER_PUBLISH_TRACKING_INTERFACE_VTABLE.0.0.slots as *const rt::Table;
        FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::reset(
            &raw mut (*this).control,
            (*this).base.zone,
        );
        FastZoneVector::<ValueBaseFullValidationTag>::reset(&raw mut (*this).stack, (*this).base.zone);
        FastZoneVector::<u32>::reset(&raw mut (*this).locals_initializers_stack, (*this).base.zone);
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::destroy(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
        );
    }

    #[inline]
    pub unsafe fn decode_nop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_nop_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_nop_for_testing_unsupported_in_liftoff(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_nop_for_testing_unsupported_in_liftoff_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_abs(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_abs_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_add_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_ceil(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_ceil_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_convert_f64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_convert_f64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_copy_sign(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_copy_sign_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_div(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_div_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_eq_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_floor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_floor_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_ge(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_ge_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_gt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_gt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_le(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_le_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_lt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_lt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_max(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_max_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_min(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_min_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_mul_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_ne_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_nearest_int(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_nearest_int_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_neg(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_neg_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_reinterpret_i32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_reinterpret_i32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_s_convert_i32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_s_convert_i32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_s_convert_i64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_s_convert_i64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_sqrt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_sqrt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_sub_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_trunc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_trunc_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_u_convert_i32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_u_convert_i32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_u_convert_i64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_u_convert_i64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_abs(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_abs_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_add_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_ceil(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_ceil_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_convert_f32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_convert_f32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_copy_sign(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_copy_sign_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_div(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_div_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_eq_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_floor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_floor_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_ge(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_ge_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_gt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_gt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_le(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_le_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_lt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_lt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_max(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_max_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_min(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_min_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_mul_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_ne_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_nearest_int(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_nearest_int_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_neg(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_neg_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_reinterpret_i64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_reinterpret_i64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_s_convert_i32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_s_convert_i32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_s_convert_i64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_s_convert_i64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_sqrt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_sqrt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_sub_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_trunc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_trunc_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_u_convert_i32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_u_convert_i32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_u_convert_i64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_u_convert_i64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_and(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_and_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_clz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_clz_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_convert_i64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_convert_i64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_ctz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_ctz_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_div_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_div_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_div_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_div_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_eq_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_eqz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_eqz_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_ge_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_ge_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_ge_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_ge_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_gt_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_gt_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_gt_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_gt_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_ior(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_ior_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_le_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_le_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_le_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_le_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_lt_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_lt_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_lt_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_lt_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_ne_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_popcnt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_popcnt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_reinterpret_f32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_reinterpret_f32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_rem_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_rem_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_rem_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_rem_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_rol(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_rol_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_ror(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_ror_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_s_convert_f32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_s_convert_f32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_s_convert_f64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_s_convert_f64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_shl(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_shl_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_shr_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_shr_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_shr_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_shr_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_u_convert_f32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_u_convert_f32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_u_convert_f64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_u_convert_f64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_xor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_xor_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_and(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_and_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_clz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_clz_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_ctz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_ctz_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_div_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_div_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_div_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_div_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_eq_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_eqz(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_eqz_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_ge_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_ge_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_ge_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_ge_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_gt_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_gt_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_gt_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_gt_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_ior(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_ior_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_le_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_le_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_le_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_le_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_lt_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_lt_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_lt_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_lt_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_ne(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_ne_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_popcnt(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_popcnt_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_reinterpret_f64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_reinterpret_f64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_rem_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_rem_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_rem_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_rem_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_rol(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_rol_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_ror(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_ror_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_s_convert_f32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_s_convert_f32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_s_convert_f64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_s_convert_f64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_s_convert_i32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_s_convert_i32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_shl(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_shl_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_shr_s(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_shr_s_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_shr_u(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_shr_u_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_u_convert_f32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_u_convert_f32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_u_convert_f64(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_u_convert_f64_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_u_convert_i32(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_u_convert_i32_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_xor(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_xor_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_add_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_mul_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_sub_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_add(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_add_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_mul(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_mul_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_sub(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_sub_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_block(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_block_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_rethrow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_rethrow_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_throw(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_throw_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_try(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_try_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_catch(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_catch_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_delegate(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_delegate_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_catch_all(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_catch_all_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_try_table(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_try_table_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_throw_ref(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_throw_ref_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_br_on_null(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_br_on_null_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_br_on_non_null(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_br_on_non_null_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_loop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_loop_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_if(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_if_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_else(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_else_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_end(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_end_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_select(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_select_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_select_with_type(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_select_with_type_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_br(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_br_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_br_if(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_br_if_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_br_table(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_br_table_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_return(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_return_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_unreachable(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_unreachable_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i32_const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i32_const_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_i64_const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_i64_const_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f32_const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f32_const_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_f64_const(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_f64_const_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_ref_null(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_ref_null_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_ref_is_null(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_ref_is_null_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_ref_func(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_ref_func_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_ref_as_non_null(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_ref_as_non_null_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline(always)]
    pub unsafe fn decode_local_get(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_local_get_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_local_set(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_local_set_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_local_tee(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_local_tee_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_drop(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_drop_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_global_get(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_global_get_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_global_set(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_global_set_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_table_get(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_table_get_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_table_set(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_table_set_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_load_mem(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_load_mem_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_store_mem(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_store_mem_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_memory_grow(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_memory_grow_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_memory_size(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_memory_size_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_call_function(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_call_function_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_call_indirect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_call_indirect_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_return_call(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_return_call_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_return_call_indirect(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_return_call_indirect_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_call_ref(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_call_ref_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_return_call_ref(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_return_call_ref_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_ref_eq(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_ref_eq_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_cont_new(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_cont_new_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_cont_bind(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_cont_bind_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_resume(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_resume_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_resume_throw(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_resume_throw_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_resume_throw_ref(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_resume_throw_ref_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_suspend(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_suspend_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_switch(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_switch_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_numeric(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_numeric_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_simd(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_simd_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_atomic(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_atomic_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_gc(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_gc_impl_2(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_sign_extension_i_i(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_sign_extension_i_i_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn decode_sign_extension_l_l(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        let mut trace_msg = WasmFullDecoderTraceLinePublishTrackingInterface::new(decoder);
        Self::decode_sign_extension_l_l_impl(decoder, &raw mut trace_msg, opcode)
    }

    #[inline]
    pub unsafe fn unknown_opcode_error(decoder: *mut Self, opcode: WasmOpcode) -> i32 {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
            decoder as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            c"Invalid opcode 0x%x".as_ptr(),
            opcode,
        );
        0
    }

    #[inline]
    pub unsafe fn get_opcode_handler(this: *mut Self, opcode: u8) -> Option<unsafe fn(*mut Self, WasmOpcode) -> i32> {
        *ArrayFn_3::index_const(OPCODE_HANDLERS.p(), opcode as usize)
    }

    #[inline]
    pub unsafe fn simd_extract_lane_full_validation_tag(
        this: *mut Self,
        opcode: WasmOpcode,
        type_: ValueType,
        opcode_length: u32,
    ) -> u32 {
        let mut imm = SimdLaneImmediate::new_full_validation_tag(
            this as *mut Decoder,
            (*this).base.base.pc.offset(opcode_length as isize),
        );
        if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_wasm_opcode::<
            { FullValidationTag::VALIDATE },
        >(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            (*this).base.base.pc.offset(opcode_length as isize),
            opcode,
            &raw mut imm,
        ) {
            return 0;
        }
        let input = Self::pop_with_expected_types_independent_value_type(this, WASM_S128);
        let result = Self::push_value_type_value_type(this, type_);
        if (*this).current_code_reachable_and_ok {
            EmptyInterfaceBase::simd_lane_op(
                &raw mut (*this).interface as *mut EmptyInterfaceBase,
                this,
                opcode,
                &raw const imm,
                vector_of_initializer_list::<ValueBaseFullValidationTag>(initializer_list::<
                    ValueBaseFullValidationTag,
                > {
                    __begin: &[input] as *const [ValueBaseFullValidationTag; 1] as *const ValueBaseFullValidationTag,
                    __size: 1,
                }),
                result,
            );
        }
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn simd_replace_lane_full_validation_tag(
        this: *mut Self,
        opcode: WasmOpcode,
        type_: ValueType,
        opcode_length: u32,
    ) -> u32 {
        let mut imm = SimdLaneImmediate::new_full_validation_tag(
            this as *mut Decoder,
            (*this).base.base.pc.offset(opcode_length as isize),
        );
        if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_wasm_opcode::<
            { FullValidationTag::VALIDATE },
        >(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            (*this).base.base.pc.offset(opcode_length as isize),
            opcode,
            &raw mut imm,
        ) {
            return 0;
        }
        let [v128, lane_val] =
            Self::pop_with_expected_types_independent_value_type_value_type(this, WASM_S128, type_).__elems;
        let result = Self::push_value_type_value_type(this, WASM_S128.to_value_type());
        if (*this).current_code_reachable_and_ok {
            EmptyInterfaceBase::simd_lane_op(
                &raw mut (*this).interface as *mut EmptyInterfaceBase,
                this,
                opcode,
                &raw const imm,
                vector_of_initializer_list::<ValueBaseFullValidationTag>(initializer_list::<
                    ValueBaseFullValidationTag,
                > {
                    __begin: &[v128, lane_val] as *const [ValueBaseFullValidationTag; 2]
                        as *const ValueBaseFullValidationTag,
                    __size: 2,
                }),
                result,
            );
        }
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn decode_atomic_opcode(this: *mut Self, opcode: WasmOpcode, opcode_length: u32) -> u32 {
        // Fast check for out-of-range opcodes (only allow 0xfeXX).
        if !(!FullValidationTag::VALIDATE || opcode as i32 >> 8 == ATOMIC_PREFIX as i32) {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                c"invalid atomic opcode: 0x%x".as_ptr(),
                opcode,
            );
            return 0;
        }
        let memtype: MachineType = match opcode {
            EXPR_I32_ATOMIC_STORE => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_STORE => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_STORE8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_STORE16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_STORE8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_STORE16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_STORE32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_ATOMIC_NOTIFY => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_WAIT => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_WAIT => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_LOAD => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_LOAD => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_LOAD8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_LOAD16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_LOAD8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_LOAD16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_LOAD32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_ADD => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_ADD8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_ADD16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_ADD => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I64_ATOMIC_ADD8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_ADD16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_ADD32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_SUB => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_SUB => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_SUB8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_SUB16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_SUB8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_SUB16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_SUB32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_AND => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_AND => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_AND8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_AND16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_AND8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_AND16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_AND32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_OR => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_OR => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_OR8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_OR16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_OR8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_OR16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_OR32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_XOR => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_XOR => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_XOR8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_XOR16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_XOR8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_XOR16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_XOR32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_EXCHANGE => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_EXCHANGE => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_EXCHANGE8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_EXCHANGE16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_EXCHANGE8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_EXCHANGE16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_EXCHANGE32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                MachineType::Uint32()
            }
            EXPR_ATOMIC_FENCE => {
                WasmDetectedFeatures::add_threads((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                if (*memory_order).order == atomic_memory_order::ACQ_REL {
                    if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_acquire_release()) {
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_str_2(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            (*this).base.base.pc.offset(opcode_length as isize),
                            c"invalid memory ordering: acquire-release requires --wasm-acquire-release flag".as_ptr(),
                        );
                        return 0;
                    }
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_PAUSE => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                return opcode_length;
            }
            EXPR_STRUCT_ATOMIC_GET_S | EXPR_STRUCT_ATOMIC_GET_U => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = FieldImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let field_type = StructType::field(field.struct_imm.struct_type, field.field_imm.index);
                if !(!FullValidationTag::VALIDATE || field_type.base.is_packed()) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_u32_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"%s: Field %d of type %d has type %s. Use struct.atomic.get instead.".as_ptr(),
                            WasmOpcodes::opcode_name(opcode),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const field_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::pop_with_expected_types(
                    this,
                    ValueType::ref_null(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                );
                Self::push_value_type_value_type(this, field_type.unpacked());
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&struct_obj.type_.base.is_shared()) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(field.length);
            }
            EXPR_STRUCT_ATOMIC_GET => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = FieldImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let field_type = StructType::field(field.struct_imm.struct_type, field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || (field_type.base.is_ref()
                            && (is_subtype_of_value_type(
                                field_type,
                                WASM_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            ) || is_subtype_of_value_type(
                                field_type,
                                WASM_SHARED_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            )))))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                            u32,
                            u32,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"struct.atomic.get: Field %d of type %d has invalid type %s ".as_ptr(),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const field_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::pop_with_expected_types(
                    this,
                    ValueType::ref_null(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                );
                Self::push_value_type_value_type(this, field_type.unpacked());
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&struct_obj.type_.base.is_shared()) {
                    // Emitting atomic operations for unshared types as well would require
                    // aligning all i64 fields in them, potentially regressing memory
                    // usage.
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(field.length);
            }
            EXPR_STRUCT_ATOMIC_SET => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = FieldImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!FullValidationTag::VALIDATE
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, field.field_imm.index))
                {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_2::<
                        u32,
                        u32,
                    >(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"struct.atomic.set: Field %d of type %d is immutable.".as_ptr(),
                        field.field_imm.index,
                        field.struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I8.eq(field_type)
                        || WASM_I16.eq(field_type)
                        || WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || (field_type.base.is_ref()
                            && (is_subtype_of_value_type(
                                field_type,
                                WASM_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            ) || is_subtype_of_value_type(
                                field_type,
                                WASM_SHARED_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            )))))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                            u32,
                            u32,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"struct.atomic.set: Field %d of type %d has invalid type %s ".as_ptr(),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const field_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                let struct_obj = Self::pop_with_expected_types_value_type_value_type(
                    this,
                    ValueType::ref_null(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    field_type.unpacked(),
                )
                .__elems[0];
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&struct_obj.type_.base.is_shared()) {}
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_STRUCT_ATOMIC_ADD
            | EXPR_STRUCT_ATOMIC_SUB
            | EXPR_STRUCT_ATOMIC_AND
            | EXPR_STRUCT_ATOMIC_OR
            | EXPR_STRUCT_ATOMIC_XOR
            | EXPR_STRUCT_ATOMIC_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = FieldImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!FullValidationTag::VALIDATE
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, field.field_imm.index))
                {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                        *const i8,
                        u32,
                        u32,
                    >(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"%s: Field %d of type %d is immutable.".as_ptr(),
                        WasmOpcodes::opcode_name(opcode),
                        field.field_imm.index,
                        field.struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || (opcode == EXPR_STRUCT_ATOMIC_EXCHANGE
                            && is_subtype_of_value_type(
                                field_type.as_non_shared(),
                                WASM_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            ))))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_u32_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"%s: Field %d of type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::opcode_name(opcode),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const field_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::pop_with_expected_types_value_type_value_type(
                    this,
                    ValueType::ref_null(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    field_type.unpacked(),
                );
                Self::push_value_type_value_type(this, field_type.unpacked());
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut field = FieldImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!FullValidationTag::VALIDATE
                    || StructTypeBase::mutability(struct_type as *const StructTypeBase, field.field_imm.index))
                {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                        *const i8,
                        u32,
                        u32,
                    >(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"%s: Field %d of type %d is immutable.".as_ptr(),
                        WasmOpcodes::opcode_name(opcode),
                        field.field_imm.index,
                        field.struct_imm.base.index.base.index,
                    );
                    return 0;
                }
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || is_subtype_of_value_type(
                            field_type.as_non_shared(),
                            WASM_EQ_REF.base.to_value_type(),
                            (*this).base.module,
                        )))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_u32_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"%s: Field %d of type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::opcode_name(opcode),
                            field.field_imm.index,
                            field.struct_imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const field_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::pop_with_expected_types_value_type_value_type_value_type(
                    this,
                    ValueType::ref_null(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    field_type.unpacked(),
                    field_type.unpacked(),
                );
                Self::push_value_type_value_type(this, field_type.unpacked());
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_STRUCT_WAIT => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                let mut field = FieldImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    (*this).base.base.pc.offset(opcode_length as isize),
                    &raw mut field,
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                let field_type = StructType::field(struct_type, field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || is_subtype_of_value_type(
                            field_type.as_non_shared(),
                            WASM_EQ_REF.base.to_value_type(),
                            (*this).base.module,
                        )))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_u32_module_type_index(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, c"%s: Field %d of type %d must be of type i32, i64, or subtype of eqref, found %s instead".as_ptr(), WasmOpcodes::opcode_name(opcode), field.struct_imm.base.index, field.field_imm.index, <basic_string<i8>>::c_str({
                            ValueTypeBase::name(t.p(), &raw const field_type.base);
                            t.live()
                        }));
                    }
                    return 0;
                }
                let expected_type: ValueType = if field_type.base.is_ref() {
                    (*if *StrongAlias::<SharedFlagTag, bool>::to_bool(&field_type.base.is_shared()) {
                        WASM_SHARED_EQ_REF_STATIC.p()
                    } else {
                        WASM_EQ_REF_STATIC.p()
                    })
                    .base
                    .to_value_type()
                } else {
                    field_type
                };
                Self::pop_with_expected_types_value_type_independent_heap_type(
                    this,
                    ValueType::ref_null(StructIndexImmediate::heap_type(&raw const field.struct_imm)),
                    WASM_WAITQUEUE_REF,
                    expected_type,
                    WASM_I64,
                );
                Self::push_value_type_value_type(this, WASM_I32.to_value_type());
                return opcode_length.wrapping_add(field.length);
            }
            EXPR_ARRAY_WAIT => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc.offset(opcode_length as isize), &raw mut imm) {
                    return 0;
                }
                let element_type = (*imm.array_type).element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || is_subtype_of_value_type(
                            element_type.as_non_shared(),
                            WASM_EQ_REF.base.to_value_type(),
                            (*this).base.module,
                        )))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                            *const i8,
                            u32,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"%s: Array type %d must have element type i32, i64, or subtype of eqref, found %s instead"
                                .as_ptr(),
                            WasmOpcodes::opcode_name(opcode),
                            imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const element_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                let expected_type: ValueType = if element_type.base.is_ref() {
                    (*if *StrongAlias::<SharedFlagTag, bool>::to_bool(&element_type.base.is_shared()) {
                        WASM_SHARED_EQ_REF_STATIC.p()
                    } else {
                        WASM_EQ_REF_STATIC.p()
                    })
                    .base
                    .to_value_type()
                } else {
                    element_type
                };
                Self::pop_with_expected_types_independent_value_type_independent_value_type_value_type(
                    this,
                    ValueType::ref_null(ArrayIndexImmediate::heap_type(&raw const imm)),
                    WASM_WAITQUEUE_REF,
                    WASM_I32,
                    expected_type,
                    WASM_I64,
                );
                Self::push_value_type_value_type(this, WASM_I32.to_value_type());
                return opcode_length.wrapping_add(imm.base.length);
            }
            EXPR_WAITQUEUE_NOTIFY => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                Self::pop_with_expected_types_independent_heap_type_independent_value_type(
                    this,
                    WASM_WAITQUEUE_REF,
                    WASM_I32,
                );
                Self::push_value_type_value_type(this, WASM_I32.to_value_type());
                return opcode_length;
            }
            EXPR_WAITQUEUE_NEW => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                Self::push_value_type_value_type(this, WASM_WAITQUEUE_REF.as_non_null().base.to_value_type());
                return opcode_length;
            }
            EXPR_PUBLISH => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                let value = Self::peek_i32(this, 0);
                if !(!FullValidationTag::VALIDATE || (value.type_.base.is_ref() || WASM_BOTTOM.base.eq(value.type_))) {
                    Self::pop_type_error(this, 0, value, c"reference type".as_ptr());
                    return 0;
                }
                // No-op for unshared types.
                if !*StrongAlias::<SharedFlagTag, bool>::to_bool(&value.type_.base.is_shared()) {
                    return opcode_length;
                }
                // No-op for references to anything that cannot be a struct or array.
                let kind = value.type_.base.ref_type_kind();
                if matches!(kind, RefTypeKind::Struct | RefTypeKind::Array)
                    || value.type_.base.is_reference_to(generic_kind::EQ)
                    || value.type_.base.is_reference_to(generic_kind::ANY)
                {
                    if (*this).current_code_reachable_and_ok {
                        PublishTrackingInterface::publish(&raw mut (*this).interface, this, &raw const value);
                    }
                }
                return opcode_length;
            }
            EXPR_ARRAY_ATOMIC_GET => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize), &raw mut imm) {
                    return 0;
                }
                let element_type = (*imm.array_type).element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || (element_type.base.is_ref()
                            && (is_subtype_of_value_type(
                                element_type,
                                WASM_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            ) || is_subtype_of_value_type(
                                element_type,
                                WASM_SHARED_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            )))))
                {
                    {
                        let mut t = rt::room!(ValueType);
                        rt::temp!(t_2, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_2::<
                            u32,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"array.atomic.get: Array %d has invalid element type %s ".as_ptr(),
                            imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t_2.p(), {
                                    t = (*imm.array_type).element_type();
                                    &raw const t.base
                                });
                                t_2.live()
                            }),
                        );
                    }
                    return 0;
                }
                let array_obj = Self::pop_with_expected_types_value_type_independent_value_type(
                    this,
                    ValueType::ref_null(ArrayIndexImmediate::heap_type(&raw const imm)),
                    WASM_I32,
                )
                .__elems[0];
                Self::push_value_type_value_type(this, element_type.unpacked());
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&array_obj.type_.base.is_shared()) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.base.length);
            }
            EXPR_ARRAY_ATOMIC_GET_S | EXPR_ARRAY_ATOMIC_GET_U => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize), &raw mut imm) {
                    return 0;
                }
                let element_type = (*imm.array_type).element_type();
                if !(!FullValidationTag::VALIDATE || element_type.base.is_packed()) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                            *const i8,
                            u32,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"%s: Array type %d has type %s. Use array.atomic.get instead.".as_ptr(),
                            WasmOpcodes::opcode_name(opcode),
                            imm.base.index.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const element_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                let array_obj = Self::pop_with_expected_types_value_type_independent_value_type(
                    this,
                    ValueType::ref_null(ArrayIndexImmediate::heap_type(&raw const imm)),
                    WASM_I32,
                )
                .__elems[0];
                Self::push_value_type_value_type(this, element_type.unpacked());
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&array_obj.type_.base.is_shared()) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.base.length);
            }
            EXPR_ARRAY_ATOMIC_SET => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize), &raw mut imm) {
                    return 0;
                }
                if !(!FullValidationTag::VALIDATE || (*imm.array_type).base.mutability()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_4::<u32>(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"array.atomic.set: Array type %d is immutable".as_ptr(),
                        imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type = (*imm.array_type).element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I8.eq(element_type)
                        || WASM_I16.eq(element_type)
                        || WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || (element_type.base.is_ref()
                            && (is_subtype_of_value_type(
                                element_type,
                                WASM_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            ) || is_subtype_of_value_type(
                                element_type,
                                WASM_SHARED_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            )))))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_2::<
                            ModuleTypeIndex,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"array.atomic.set: Array type %d has invalid type %s ".as_ptr(),
                            imm.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const element_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::pop_with_expected_types_value_type_value_type_independent_value_type_2(
                    this,
                    ValueType::ref_null(ArrayIndexImmediate::heap_type(&raw const imm)),
                    WASM_I32,
                    element_type.unpacked(),
                );
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(
                    &ArrayIndexImmediate::heap_type(&raw const imm).base.is_shared(),
                ) {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.base.length);
            }
            EXPR_ARRAY_ATOMIC_ADD
            | EXPR_ARRAY_ATOMIC_SUB
            | EXPR_ARRAY_ATOMIC_AND
            | EXPR_ARRAY_ATOMIC_OR
            | EXPR_ARRAY_ATOMIC_XOR
            | EXPR_ARRAY_ATOMIC_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize), &raw mut imm) {
                    return 0;
                }
                if !(!FullValidationTag::VALIDATE || (*imm.array_type).base.mutability()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_2::<
                        *const i8,
                        u32,
                    >(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"%s: Array type %d is immutable".as_ptr(),
                        WasmOpcodes::opcode_name(opcode),
                        imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type = (*imm.array_type).element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || (opcode == EXPR_ARRAY_ATOMIC_EXCHANGE
                            && is_subtype_of_value_type(
                                element_type.as_non_shared(),
                                WASM_ANY_REF.base.to_value_type(),
                                (*this).base.module,
                            ))))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                            *const i8,
                            ModuleTypeIndex,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"%s: Array type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::opcode_name(opcode),
                            imm.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const element_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::pop_with_expected_types_value_type_value_type_independent_value_type_2(
                    this,
                    ValueType::ref_null(ArrayIndexImmediate::heap_type(&raw const imm)),
                    WASM_I32,
                    element_type,
                );
                Self::push_value_type_value_type(this, element_type);
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.base.length);
            }
            EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || (*this).base.enabled.has_shared()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"Invalid opcode 0x%02x (enable with --wasm-shared)".as_ptr(),
                        opcode,
                    );
                    return 0;
                }
                WasmDetectedFeatures::add_shared((*this).base.detected);
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        this as *mut Decoder,
                        (*this).base.base.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new::<FullValidationTag>(
                    this as *mut Decoder,
                    (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize), &raw mut imm) {
                    return 0;
                }
                if !(!FullValidationTag::VALIDATE || (*imm.array_type).base.mutability()) {
                    WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_2::<
                        *const i8,
                        u32,
                    >(
                        this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                        c"%s: Array type %d is immutable".as_ptr(),
                        WasmOpcodes::opcode_name(opcode),
                        imm.base.index.base.index,
                    );
                    return 0;
                }
                let element_type = (*imm.array_type).element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || is_subtype_of_value_type(
                            element_type.as_non_shared(),
                            WASM_EQ_REF.base.to_value_type(),
                            (*this).base.module,
                        )))
                {
                    {
                        rt::temp!(t, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                            *const i8,
                            ModuleTypeIndex,
                            *const i8,
                        >(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"%s: Array type %d has invalid type %s ".as_ptr(),
                            WasmOpcodes::opcode_name(opcode),
                            imm.base.index,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const element_type.base);
                                t.live()
                            }),
                        );
                    }
                    return 0;
                }
                Self::pop_with_expected_types_value_type_independent_value_type_value_type(
                    this,
                    ValueType::ref_null(ArrayIndexImmediate::heap_type(&raw const imm)),
                    WASM_I32,
                    element_type,
                    element_type,
                );
                Self::push_value_type_value_type(this, element_type);
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.base.length);
            }
            _ => {
                // This path is only possible if we are validating.
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    c"invalid atomic opcode: 0x%x".as_ptr(),
                    opcode,
                );
                return 0;
            }
        };
        let element_size_log2 = element_size_log2_of(memtype.representation()) as u32;
        let kind: MemoryAccessImmediateKind = if WasmOpcodes::is_atomic_rmw_opcode(opcode) {
            MemoryAccessImmediateKind::AtomicRMW
        } else {
            MemoryAccessImmediateKind::Atomic
        };
        let mut imm = Self::make_memory_access_immediate(this, opcode_length, element_size_log2, kind);
        if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_memory_access_immediate::<
            { FullValidationTag::VALIDATE },
        >(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            (*this).base.base.pc.offset(opcode_length as isize),
            &raw mut imm,
        ) {
            return false as u32;
        }
        if !(!FullValidationTag::VALIDATE || imm.alignment == element_size_log2) {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str::<u32, u32>(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                (*this).base.base.pc,
                c"invalid alignment for atomic operation; expected alignment is %u, actual alignment is %u".as_ptr(),
                element_size_log2,
                imm.alignment,
            );
        }
        let sig = WasmOpcodes::signature_for_atomic_op(opcode, WasmMemory::is_memory64(imm.memory));
        Self::pop_args_function_sig(this, sig);
        if Signature::<ValueType>::return_count(sig) != 0 {
            Self::push_value_type_value_type(this, Signature::<ValueType>::get_return(sig, 0));
        } else {
        }
        if !Self::check_statically_out_of_bounds_2(this, imm.memory, memtype.MemSize() as usize, imm.offset) {}
        opcode_length.wrapping_add(imm.length)
    }

    /// - If the current code is reachable, check if the current stack values are
    ///   compatible with {merge} based on their number and types. If
    ///   {strict_count}, check that #(stack elements) == {merge->arity}, otherwise
    ///   #(stack elements) >= {merge->arity}.
    /// - If the current code is unreachable, check if any values that may exist on
    ///   top of the stack are compatible with {merge}. If {push_branch_values},
    ///   push back to the stack values based on the type of {merge} (this is
    ///   needed for conditional branches due to their typing rules, and
    ///   fallthroughs so that the outer control finds the expected values on the
    ///   stack). TODO(manoskouk): We expect the unreachable-code behavior to
    ///   change, either due to relaxation of dead code verification, or the
    ///   introduction of subtyping.
    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_branch_merge_no(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if (*FastZoneVector::<ValueBaseFullValidationTag>::back(&raw mut (*this).stack))
                .type_
                .eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_no(this, merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_return_merge(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if (*FastZoneVector::<ValueBaseFullValidationTag>::back(&raw mut (*this).stack))
                .type_
                .eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::type_check_stack_against_merge_slow_publish_tracking_interface_return_merge(this, merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if (*FastZoneVector::<ValueBaseFullValidationTag>::back(&raw mut (*this).stack))
                .type_
                .eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes(this, merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes_2(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if (*FastZoneVector::<ValueBaseFullValidationTag>::back(&raw mut (*this).stack))
                .type_
                .eq((*merge).vals.first.type_)
            {
                PcForErrorsValidate::set_pc_for_errors(
                    FastZoneVector::<ValueBaseFullValidationTag>::back(&raw mut (*this).stack)
                        as *mut PcForErrorsValidate,
                    (*this).base.base.pc,
                );
                return true;
            }
        }
        Self::type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes_2(this, merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_fallthrough_merge_no(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if (*FastZoneVector::<ValueBaseFullValidationTag>::back(&raw mut (*this).stack))
                .type_
                .eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_no(this, merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_fallthrough_merge_yes(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if (*FastZoneVector::<ValueBaseFullValidationTag>::back(&raw mut (*this).stack))
                .type_
                .eq((*merge).vals.first.type_)
            {
                return true;
            }
        }
        Self::type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_yes(this, merge)
    }

    /// Slow path for {TypeCheckStackAgainstMerge}.
    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_no(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"branch".as_ptr();
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression
            || !ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::unreachable(FastZoneVector::<
                ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
            >::back(
                &raw mut (*this).control
            ))
        {
            if if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                    u32,
                    *const i8,
                    u32,
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = FastZoneVector::<ValueBaseFullValidationTag>::end(&raw const (*this).stack)
                .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = MergeFullValidationTag::index_2(merge, i);
                if !is_subtype_of_value_type((*val).type_, (*old).type_, (*this).base.module) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const (*old).type_.base);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                u32,
                *const i8,
                u32,
            >(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::peek_with_index(this, depth, i, (*MergeFullValidationTag::index_2(merge, i as u32)).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        !FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_return_merge(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"return".as_ptr();
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression
            || !ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::unreachable(FastZoneVector::<
                ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
            >::back(
                &raw mut (*this).control
            ))
        {
            if if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                    u32,
                    *const i8,
                    u32,
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = FastZoneVector::<ValueBaseFullValidationTag>::end(&raw const (*this).stack)
                .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = MergeFullValidationTag::index_2(merge, i);
                if !is_subtype_of_value_type((*val).type_, (*old).type_, (*this).base.module) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const (*old).type_.base);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                u32,
                *const i8,
                u32,
            >(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::peek_with_index(this, depth, i, (*MergeFullValidationTag::index_2(merge, i as u32)).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        !FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"branch".as_ptr();
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression
            || !ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::unreachable(FastZoneVector::<
                ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
            >::back(
                &raw mut (*this).control
            ))
        {
            if if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                    u32,
                    *const i8,
                    u32,
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = FastZoneVector::<ValueBaseFullValidationTag>::end(&raw const (*this).stack)
                .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = MergeFullValidationTag::index_2(merge, i);
                if !is_subtype_of_value_type((*val).type_, (*old).type_, (*this).base.module) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const (*old).type_.base);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                u32,
                *const i8,
                u32,
            >(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::peek_with_index(this, depth, i, (*MergeFullValidationTag::index_2(merge, i as u32)).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = Self::ensure_stack_arguments(this, arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack.ensure_more_capacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = Self::stack_value(this, arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if WASM_BOTTOM.base.eq((*stack_base.offset(i as isize)).type_) {
                    (*stack_base.offset(i as isize)).type_ = (*MergeFullValidationTag::index_2(merge, i)).type_;
                }
                i += 1;
            }
        }
        !FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes_2(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"branch".as_ptr();
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression
            || !ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::unreachable(FastZoneVector::<
                ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
            >::back(
                &raw mut (*this).control
            ))
        {
            if if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                    u32,
                    *const i8,
                    u32,
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = FastZoneVector::<ValueBaseFullValidationTag>::end(&raw const (*this).stack)
                .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = MergeFullValidationTag::index_2(merge, i);
                if !is_subtype_of_value_type((*val).type_, (*old).type_, (*this).base.module) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const (*old).type_.base);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
                // Upcast type on the stack to the target type of the label.
                (*val).type_ = (*old).type_;
                PcForErrorsValidate::set_pc_for_errors(val as *mut PcForErrorsValidate, (*this).base.base.pc);
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                u32,
                *const i8,
                u32,
            >(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::peek_with_index(this, depth, i, (*MergeFullValidationTag::index_2(merge, i as u32)).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = Self::ensure_stack_arguments(this, arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack.ensure_more_capacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = Self::stack_value(this, arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if WASM_BOTTOM.base.eq((*stack_base.offset(i as isize)).type_) {
                    (*stack_base.offset(i as isize)).type_ = (*MergeFullValidationTag::index_2(merge, i)).type_;
                    PcForErrorsValidate::set_pc_for_errors(
                        stack_base.offset(i as isize) as *mut PcForErrorsValidate,
                        (*this).base.base.pc,
                    );
                }
                i += 1;
            }
        }
        !FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_no(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"fallthru".as_ptr();
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression
            || !ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::unreachable(FastZoneVector::<
                ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
            >::back(
                &raw mut (*this).control
            ))
        {
            if if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                    u32,
                    *const i8,
                    u32,
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = FastZoneVector::<ValueBaseFullValidationTag>::end(&raw const (*this).stack)
                .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = MergeFullValidationTag::index_2(merge, i);
                if !is_subtype_of_value_type((*val).type_, (*old).type_, (*this).base.module) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const (*old).type_.base);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                u32,
                *const i8,
                u32,
            >(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::peek_with_index(this, depth, i, (*MergeFullValidationTag::index_2(merge, i as u32)).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        !FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_yes(
        this: *mut Self,
        merge: *mut MergeFullValidationTag,
    ) -> bool {
        let merge_description: *const i8 = c"fallthru".as_ptr();
        let arity = (*merge).arity;
        let actual = FastZoneVector::<ValueBaseFullValidationTag>::size(&raw const (*this).stack).wrapping_sub(
            (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::back(
                &raw mut (*this).control,
            ))
            .stack_depth,
        );
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression
            || !ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::unreachable(FastZoneVector::<
                ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
            >::back(
                &raw mut (*this).control
            ))
        {
            if if !matches!(
                StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                    u32,
                    *const i8,
                    u32,
                >(
                    this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    c"expected %u elements on the stack for %s, found %u".as_ptr(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = FastZoneVector::<ValueBaseFullValidationTag>::end(&raw const (*this).stack)
                .offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = MergeFullValidationTag::index_2(merge, i);
                if !is_subtype_of_value_type((*val).type_, (*old).type_, (*this).base.module) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_str_u32(
                            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                            c"type error in %s[%u] (expected %s, got %s)".as_ptr(),
                            merge_description,
                            i,
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t.p(), &raw const (*old).type_.base);
                                t.live()
                            }),
                            <basic_string<i8>>::c_str({
                                ValueTypeBase::name(t_2.p(), &raw const (*val).type_.base);
                                t_2.live()
                            }),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::stack_elements_count_mode_publish_tracking_interface(true as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_error_3::<
                u32,
                *const i8,
                u32,
            >(
                this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                c"expected %u elements on the stack for %s, found %u".as_ptr(),
                arity,
                merge_description,
                actual,
            );
            return false;
        }
        // TODO(manoskouk): Use similar code as above if we keep unreachable checks.
        let mut i = arity.wrapping_sub(1) as i32;
        let mut depth: i32 = 0;
        while i >= 0 {
            Self::peek_with_index(this, depth, i, (*MergeFullValidationTag::index_2(merge, i as u32)).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = Self::ensure_stack_arguments(this, arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack.ensure_more_capacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = Self::stack_value(this, arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if WASM_BOTTOM.base.eq((*stack_base.offset(i as isize)).type_) {
                    (*stack_base.offset(i as isize)).type_ = (*MergeFullValidationTag::index_2(merge, i)).type_;
                }
                i += 1;
            }
        }
        !FullValidationTag::VALIDATE || Decoder::ok(this as *const Decoder)
    }

    #[inline]
    pub unsafe fn do_return_publish_tracking_interface(this: *mut Self) -> bool {
        if !(!FullValidationTag::VALIDATE
            || Self::type_check_stack_against_merge_publish_tracking_interface_fallthrough_merge_no(
                this,
                &raw mut (*FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::front(
                    &raw mut (*this).control,
                ))
                .end_merge,
            ))
        {
            return false;
        }
        Self::end_control(this);
        true
    }

    /// If the current code is reachable, check if the current stack values are
    /// compatible with a jump to {c}, based on their number and types.
    /// Otherwise, we have a polymorphic stack: check if any values that may exist
    /// on top of the stack are compatible with {c}. If {push_branch_values},
    /// push back to the stack values based on the type of {c} (this is needed for
    /// conditional branches due to their typing rules, and fallthroughs so that
    /// the outer control finds enough values on the stack).
    #[inline]
    pub unsafe fn type_check_branch_publish_tracking_interface_no(
        this: *mut Self,
        c: *mut ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
    ) -> bool {
        Self::type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes(
            this,
            ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::br_merge(c),
        )
    }

    #[inline]
    pub unsafe fn type_check_branch_publish_tracking_interface_yes(
        this: *mut Self,
        c: *mut ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
    ) -> bool {
        Self::type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes_2(
            this,
            ControlBaseFullValidationTag::<ValueBaseFullValidationTag>::br_merge(c),
        )
    }

    #[inline]
    pub unsafe fn on_first_error(this: *mut Self) {
        (*this).base.base.end = (*this).base.base.pc; // Terminate decoding loop.
        (*this).current_code_reachable_and_ok = false;
        trace!(c" !%s\n".as_ptr(), <basic_string<i8>>::c_str(WasmError::message(&raw const (*this).base.base.error)));
        // Cannot use CALL_INTERFACE_* macros because we emitted an error.
    }
}

pub static OPCODE_HANDLERS: rt::Const<ArrayFn_3> = rt::Const::new(ArrayFn_3 {
    __elems: [
        Some(WasmFullDecoderPublishTrackingInterface::decode_unreachable),
        Some(WasmFullDecoderPublishTrackingInterface::decode_nop),
        Some(WasmFullDecoderPublishTrackingInterface::decode_block),
        Some(WasmFullDecoderPublishTrackingInterface::decode_loop),
        Some(WasmFullDecoderPublishTrackingInterface::decode_if),
        Some(WasmFullDecoderPublishTrackingInterface::decode_else),
        Some(WasmFullDecoderPublishTrackingInterface::decode_try),
        Some(WasmFullDecoderPublishTrackingInterface::decode_catch),
        Some(WasmFullDecoderPublishTrackingInterface::decode_throw),
        Some(WasmFullDecoderPublishTrackingInterface::decode_rethrow),
        Some(WasmFullDecoderPublishTrackingInterface::decode_throw_ref),
        Some(WasmFullDecoderPublishTrackingInterface::decode_end),
        Some(WasmFullDecoderPublishTrackingInterface::decode_br),
        Some(WasmFullDecoderPublishTrackingInterface::decode_br_if),
        Some(WasmFullDecoderPublishTrackingInterface::decode_br_table),
        Some(WasmFullDecoderPublishTrackingInterface::decode_return),
        Some(WasmFullDecoderPublishTrackingInterface::decode_call_function),
        Some(WasmFullDecoderPublishTrackingInterface::decode_call_indirect),
        Some(WasmFullDecoderPublishTrackingInterface::decode_return_call),
        Some(WasmFullDecoderPublishTrackingInterface::decode_return_call_indirect),
        Some(WasmFullDecoderPublishTrackingInterface::decode_call_ref),
        Some(WasmFullDecoderPublishTrackingInterface::decode_return_call_ref),
        Some(WasmFullDecoderPublishTrackingInterface::decode_nop_for_testing_unsupported_in_liftoff),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::decode_delegate),
        Some(WasmFullDecoderPublishTrackingInterface::decode_catch_all),
        Some(WasmFullDecoderPublishTrackingInterface::decode_drop),
        Some(WasmFullDecoderPublishTrackingInterface::decode_select),
        Some(WasmFullDecoderPublishTrackingInterface::decode_select_with_type),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::decode_try_table),
        Some(WasmFullDecoderPublishTrackingInterface::decode_local_get),
        Some(WasmFullDecoderPublishTrackingInterface::decode_local_set),
        Some(WasmFullDecoderPublishTrackingInterface::decode_local_tee),
        Some(WasmFullDecoderPublishTrackingInterface::decode_global_get),
        Some(WasmFullDecoderPublishTrackingInterface::decode_global_set),
        Some(WasmFullDecoderPublishTrackingInterface::decode_table_get),
        Some(WasmFullDecoderPublishTrackingInterface::decode_table_set),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_load_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_store_mem),
        Some(WasmFullDecoderPublishTrackingInterface::decode_memory_size),
        Some(WasmFullDecoderPublishTrackingInterface::decode_memory_grow),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_const),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_const),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_const),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_const),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_eqz),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_eq),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_ne),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_lt_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_lt_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_gt_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_gt_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_le_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_le_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_ge_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_ge_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_eqz),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_eq),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_ne),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_lt_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_lt_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_gt_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_gt_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_le_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_le_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_ge_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_ge_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_eq),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_ne),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_lt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_gt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_le),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_ge),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_eq),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_ne),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_lt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_gt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_le),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_ge),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_clz),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_ctz),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_popcnt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_add),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_sub),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_mul),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_div_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_div_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_rem_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_rem_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_and),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_ior),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_xor),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_shl),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_shr_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_shr_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_rol),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_ror),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_clz),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_ctz),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_popcnt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_add),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_sub),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_mul),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_div_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_div_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_rem_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_rem_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_and),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_ior),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_xor),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_shl),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_shr_s),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_shr_u),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_rol),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_ror),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_abs),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_neg),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_ceil),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_floor),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_trunc),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_nearest_int),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_sqrt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_add),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_sub),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_mul),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_div),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_min),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_max),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_copy_sign),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_abs),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_neg),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_ceil),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_floor),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_trunc),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_nearest_int),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_sqrt),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_add),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_sub),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_mul),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_div),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_min),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_max),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_copy_sign),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_convert_i64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_s_convert_f32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_u_convert_f32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_s_convert_f64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_u_convert_f64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_s_convert_i32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_u_convert_i32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_s_convert_f32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_u_convert_f32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_s_convert_f64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_u_convert_f64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_s_convert_i32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_u_convert_i32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_s_convert_i64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_u_convert_i64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_convert_f64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_s_convert_i32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_u_convert_i32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_s_convert_i64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_u_convert_i64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_convert_f32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i32_reinterpret_f32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_i64_reinterpret_f64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f32_reinterpret_i32),
        Some(WasmFullDecoderPublishTrackingInterface::decode_f64_reinterpret_i64),
        Some(WasmFullDecoderPublishTrackingInterface::decode_sign_extension_i_i),
        Some(WasmFullDecoderPublishTrackingInterface::decode_sign_extension_i_i),
        Some(WasmFullDecoderPublishTrackingInterface::decode_sign_extension_l_l),
        Some(WasmFullDecoderPublishTrackingInterface::decode_sign_extension_l_l),
        Some(WasmFullDecoderPublishTrackingInterface::decode_sign_extension_l_l),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::decode_ref_null),
        Some(WasmFullDecoderPublishTrackingInterface::decode_ref_is_null),
        Some(WasmFullDecoderPublishTrackingInterface::decode_ref_func),
        Some(WasmFullDecoderPublishTrackingInterface::decode_ref_eq),
        Some(WasmFullDecoderPublishTrackingInterface::decode_ref_as_non_null),
        Some(WasmFullDecoderPublishTrackingInterface::decode_br_on_null),
        Some(WasmFullDecoderPublishTrackingInterface::decode_br_on_non_null),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::decode_cont_new),
        Some(WasmFullDecoderPublishTrackingInterface::decode_cont_bind),
        Some(WasmFullDecoderPublishTrackingInterface::decode_suspend),
        Some(WasmFullDecoderPublishTrackingInterface::decode_resume),
        Some(WasmFullDecoderPublishTrackingInterface::decode_resume_throw),
        Some(WasmFullDecoderPublishTrackingInterface::decode_resume_throw_ref),
        Some(WasmFullDecoderPublishTrackingInterface::decode_switch),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
        Some(WasmFullDecoderPublishTrackingInterface::decode_gc),
        Some(WasmFullDecoderPublishTrackingInterface::decode_numeric),
        Some(WasmFullDecoderPublishTrackingInterface::decode_simd),
        Some(WasmFullDecoderPublishTrackingInterface::decode_atomic),
        Some(WasmFullDecoderPublishTrackingInterface::unknown_opcode_error),
    ],
});

impl StackElementsCountMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn stack_elements_count_mode_publish_tracking_interface(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl rt::Destroy for WasmFullDecoderPublishTrackingInterface {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmFullDecoderPublishTrackingInterface) {
        WasmFullDecoderPublishTrackingInterface::destroy(this)
    }
}

pub static WASM_FULL_DECODER_PUBLISH_TRACKING_INTERFACE_VTABLE: rt::Const<(
    rt::VTable<WasmFullDecoderVtablePublishTrackingInterface>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmFullDecoderVtablePublishTrackingInterface {
        destroy: WasmFullDecoderPublishTrackingInterface::destroy,
        delete: |p0| unsafe {
            WasmFullDecoderPublishTrackingInterface::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        on_first_error: WasmFullDecoderPublishTrackingInterface::on_first_error,
        _of: std::marker::PhantomData,
    },
},));
