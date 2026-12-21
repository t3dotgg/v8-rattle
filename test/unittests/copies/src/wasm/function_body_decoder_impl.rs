// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder-impl.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::array::array_256_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::src::base::vector::vector_of_initializer_list;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::machine_type::{MachineType, element_size_log2_of};
use crate::src::wasm::decoder::FullValidationTag;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, ControlBaseFullValidationTag, DecodingMode, FastZoneVector, FieldImmediate,
    MemoryAccessImmediateKind, MemoryOrderImmediate, Merge, MergeUnion, SimdLaneImmediate, StackElementsCountMode,
    ValueBaseFullValidationTag, WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG, WasmDecoder, WasmFullDecoder,
    WasmFullDecoderVtable, call_interface_if_ok_and_reachable,
};
use crate::src::wasm::value_type::{
    ModuleTypeIndex, RefTypeKind, ValueType, WASM_ANY_REF, WASM_BOTTOM, WASM_EQ_REF, WASM_EQ_REF_STATIC, WASM_I16,
    WASM_I32, WASM_I64, WASM_I8, WASM_S128, WASM_SHARED_ANY_REF, WASM_SHARED_EQ_REF_STATIC, WASM_WAITQUEUE_REF,
    generic_kind,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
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
use crate::src::wasm::wasm_subtyping::is_subtype_of_value_type;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::wasm::function_body_decoder_unittest::PublishTrackingInterface;
use rt::{Place as _, Ptr, Text as _};

impl WasmFullDecoder<FullValidationTag, PublishTrackingInterface, { DecodingMode::FunctionBody as u32 }> {
    #[inline]
    pub unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        enabled: WasmEnabledFeatures,
        detected: Ptr<WasmDetectedFeatures>,
        body: Ptr<FunctionBody>,
    ) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_full_validation_tag_function_body(self, zone, module, enabled, detected, body.sig, body.start, body.end, body.offset);
        self.m().vptr = Ptr::new(rt::table!(WASM_FULL_DECODER_VTABLE));
        self.m().locals_offset = 0;
        self.m().interface = PublishTrackingInterface::new();
        self.m().stack = FastZoneVector::<ValueBaseFullValidationTag>::with_initial_size(16, zone);
        self.m().locals_initializers_stack = FastZoneVector::<u32>::new();
        self.m().control =
            FastZoneVector::<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>::with_initial_size(16, zone);
        self.m().current_code_reachable_and_ok = true;
        self.m().has_nondefaultable_locals = true;
        self.m().current_catch = -1;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WASM_FULL_DECODER_VTABLE));
        self.control.reset(self.zone);
        self.stack.reset(self.zone);
        self.locals_initializers_stack.reset(self.zone);
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::destroy(self);
    }

    pub unsafe fn decode_nop_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_nop(Ptr::new(p0), p1) }

    pub unsafe fn decode_nop_for_testing_unsupported_in_liftoff_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_nop_for_testing_unsupported_in_liftoff(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_abs_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_abs(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_add_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_add(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_ceil_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_ceil(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_convert_f64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_convert_f64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_copy_sign_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_copy_sign(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_div_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_div(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_eq_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_eq(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_floor_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_floor(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_ge_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_ge(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_gt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_gt(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_le_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_le(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_lt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_lt(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_max_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_max(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_min_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_min(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_mul_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_mul(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_ne_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_ne(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_nearest_int_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_nearest_int(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_neg_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_neg(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_reinterpret_i32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_reinterpret_i32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_s_convert_i32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_s_convert_i32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_s_convert_i64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_s_convert_i64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_sqrt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_sqrt(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_sub_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f32_sub(Ptr::new(p0), p1) }

    pub unsafe fn decode_f32_trunc_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_trunc(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_u_convert_i32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_u_convert_i32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_u_convert_i64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_u_convert_i64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_abs_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_abs(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_add_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_add(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_ceil_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_ceil(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_convert_f32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_convert_f32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_copy_sign_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_copy_sign(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_div_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_div(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_eq_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_eq(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_floor_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_floor(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_ge_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_ge(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_gt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_gt(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_le_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_le(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_lt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_lt(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_max_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_max(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_min_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_min(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_mul_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_mul(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_ne_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_ne(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_nearest_int_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_nearest_int(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_neg_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_neg(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_reinterpret_i64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_reinterpret_i64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_s_convert_i32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_s_convert_i32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_s_convert_i64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_s_convert_i64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_sqrt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_sqrt(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_sub_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_f64_sub(Ptr::new(p0), p1) }

    pub unsafe fn decode_f64_trunc_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_trunc(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_u_convert_i32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_u_convert_i32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_u_convert_i64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_u_convert_i64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_and_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_and(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_clz_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_clz(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_convert_i64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_convert_i64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_ctz_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_ctz(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_div_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_div_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_div_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_div_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_eq_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_eq(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_eqz_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_eqz(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_ge_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_ge_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_ge_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_ge_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_gt_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_gt_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_gt_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_gt_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_ior_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_ior(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_le_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_le_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_le_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_le_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_lt_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_lt_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_lt_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_lt_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_ne_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_ne(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_popcnt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_popcnt(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_reinterpret_f32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_reinterpret_f32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_rem_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_rem_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_rem_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_rem_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_rol_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_rol(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_ror_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_ror(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_s_convert_f32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_s_convert_f32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_s_convert_f64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_s_convert_f64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_shl_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_shl(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_shr_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_shr_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_shr_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_shr_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_u_convert_f32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_u_convert_f32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_u_convert_f64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_u_convert_f64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_xor_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_xor(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_and_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_and(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_clz_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_clz(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_ctz_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_ctz(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_div_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_div_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_div_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_div_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_eq_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_eq(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_eqz_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_eqz(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_ge_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_ge_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_ge_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_ge_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_gt_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_gt_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_gt_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_gt_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_ior_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_ior(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_le_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_le_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_le_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_le_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_lt_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_lt_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_lt_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_lt_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_ne_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_ne(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_popcnt_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_popcnt(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_reinterpret_f64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_reinterpret_f64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_rem_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_rem_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_rem_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_rem_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_rol_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_rol(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_ror_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_ror(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_s_convert_f32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_s_convert_f32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_s_convert_f64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_s_convert_f64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_s_convert_i32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_s_convert_i32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_shl_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_shl(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_shr_s_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_shr_s(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_shr_u_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_shr_u(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_u_convert_f32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_u_convert_f32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_u_convert_f64_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_u_convert_f64(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_u_convert_i32_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_u_convert_i32(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_xor_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_xor(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_add_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_add(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_mul_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_mul(Ptr::new(p0), p1) }

    pub unsafe fn decode_i32_sub_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i32_sub(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_add_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_add(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_mul_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_mul(Ptr::new(p0), p1) }

    pub unsafe fn decode_i64_sub_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_i64_sub(Ptr::new(p0), p1) }

    pub unsafe fn decode_block_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_block(Ptr::new(p0), p1) }

    pub unsafe fn decode_rethrow_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_rethrow(Ptr::new(p0), p1) }

    pub unsafe fn decode_throw_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_throw(Ptr::new(p0), p1) }

    pub unsafe fn decode_try_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_try(Ptr::new(p0), p1) }

    pub unsafe fn decode_catch_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_catch(Ptr::new(p0), p1) }

    pub unsafe fn decode_delegate_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_delegate(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_catch_all_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_catch_all(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_try_table_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_try_table(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_throw_ref_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_throw_ref(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_br_on_null_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_br_on_null(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_br_on_non_null_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_br_on_non_null(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_loop_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_loop(Ptr::new(p0), p1) }

    pub unsafe fn decode_if_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_if(Ptr::new(p0), p1) }

    pub unsafe fn decode_else_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_else(Ptr::new(p0), p1) }

    pub unsafe fn decode_end_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_end(Ptr::new(p0), p1) }

    pub unsafe fn decode_select_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_select(Ptr::new(p0), p1) }

    pub unsafe fn decode_select_with_type_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_select_with_type(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_br_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_br(Ptr::new(p0), p1) }

    pub unsafe fn decode_br_if_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_br_if(Ptr::new(p0), p1) }

    pub unsafe fn decode_br_table_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_br_table(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_return_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_return(Ptr::new(p0), p1) }

    pub unsafe fn decode_unreachable_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_unreachable(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i32_const_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i32_const(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_i64_const_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_i64_const(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f32_const_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f32_const(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_f64_const_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_f64_const(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_ref_null_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_ref_null(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_ref_is_null_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_ref_is_null(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_ref_func_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_ref_func(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_ref_as_non_null_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_ref_as_non_null(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_local_get_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_local_get(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_local_set_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_local_set(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_local_tee_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_local_tee(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_drop_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_drop(Ptr::new(p0), p1) }

    pub unsafe fn decode_global_get_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_global_get(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_global_set_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_global_set(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_table_get_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_table_get(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_table_set_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_table_set(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_load_mem_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_load_mem(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_store_mem_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_store_mem(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_memory_grow_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_memory_grow(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_memory_size_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_memory_size(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_call_function_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_call_function(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_call_indirect_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_call_indirect(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_return_call_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_return_call(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_return_call_indirect_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_return_call_indirect(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_call_ref_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_call_ref(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_return_call_ref_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_return_call_ref(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_ref_eq_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_ref_eq(Ptr::new(p0), p1) }

    pub unsafe fn decode_cont_new_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_cont_new(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_cont_bind_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_cont_bind(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_resume_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_resume(Ptr::new(p0), p1) }

    pub unsafe fn decode_resume_throw_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_resume_throw(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_resume_throw_ref_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_resume_throw_ref(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_suspend_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_suspend(Ptr::new(p0), p1) }

    pub unsafe fn decode_switch_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_switch(Ptr::new(p0), p1) }

    pub unsafe fn decode_numeric_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_numeric(Ptr::new(p0), p1) }

    pub unsafe fn decode_simd_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_simd(Ptr::new(p0), p1) }

    pub unsafe fn decode_atomic_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_atomic(Ptr::new(p0), p1) }

    pub unsafe fn decode_gc_plain(p0: *mut Self, p1: WasmOpcode) -> i32 { Self::decode_gc(Ptr::new(p0), p1) }

    pub unsafe fn decode_sign_extension_i_i_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_sign_extension_i_i(Ptr::new(p0), p1)
    }

    pub unsafe fn decode_sign_extension_l_l_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::decode_sign_extension_l_l(Ptr::new(p0), p1)
    }

    pub unsafe fn unknown_opcode_error_plain(p0: *mut Self, p1: WasmOpcode) -> i32 {
        Self::unknown_opcode_error(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn get_opcode_handler(&self, opcode: u8) -> Option<unsafe fn(*mut Self, WasmOpcode) -> i32> {
        *OPCODE_HANDLERS.p().index(opcode as usize)
    }

    #[inline]
    pub unsafe fn simd_extract_lane(&self, opcode: WasmOpcode, type_: ValueType, opcode_length: u32) -> u32 {
        let mut imm =
            SimdLaneImmediate::new_full_validation_tag(self.p().cast(), self.pc.offset(opcode_length as isize));
        if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_wasm_opcode::<
            { FullValidationTag::VALIDATE },
        >(self, self.pc.offset(opcode_length as isize), opcode, imm.p())
        {
            return 0;
        }
        let input = self.pop_with_expected_type(WASM_S128);
        let result = self.push_value_type(type_);
        call_interface_if_ok_and_reachable!(
            self,
            opcode,
            imm.p(),
            vector_of_initializer_list(initializer_list::of(&[input])),
            result
        );
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn simd_replace_lane(&self, opcode: WasmOpcode, type_: ValueType, opcode_length: u32) -> u32 {
        let mut imm =
            SimdLaneImmediate::new_full_validation_tag(self.p().cast(), self.pc.offset(opcode_length as isize));
        if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_wasm_opcode::<
            { FullValidationTag::VALIDATE },
        >(self, self.pc.offset(opcode_length as isize), opcode, imm.p())
        {
            return 0;
        }
        let [v128, lane_val] = self.pop_with_expected_types_independent_value_type(WASM_S128, type_).__elems;
        let result = self.push_value_type(WASM_S128.to_value_type());
        call_interface_if_ok_and_reachable!(
            self,
            opcode,
            imm.p(),
            vector_of_initializer_list(initializer_list::of(&[v128, lane_val])),
            result
        );
        opcode_length.wrapping_add(imm.length)
    }

    #[inline]
    pub unsafe fn decode_atomic_opcode(&self, opcode: WasmOpcode, opcode_length: u32) -> u32 {
        // Fast check for out-of-range opcodes (only allow 0xfeXX).
        if !(!FullValidationTag::VALIDATE || opcode as i32 >> 8 == ATOMIC_PREFIX as i32) {
            self.decode_error(c"invalid atomic opcode: 0x%x".p(), opcode);
            return 0;
        }
        let memtype: MachineType = match opcode {
            EXPR_I32_ATOMIC_STORE => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_STORE => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_STORE8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_STORE16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_STORE8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_STORE16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_STORE32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_ATOMIC_NOTIFY => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_WAIT => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_WAIT => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_LOAD => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_LOAD => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_LOAD8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_LOAD16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_LOAD8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_LOAD16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_LOAD32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_ADD => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_ADD8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_ADD16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_ADD => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I64_ATOMIC_ADD8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_ADD16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_ADD32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_SUB => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_SUB => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_SUB8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_SUB16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_SUB8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_SUB16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_SUB32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_AND => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_AND => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_AND8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_AND16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_AND8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_AND16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_AND32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_OR => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_OR => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_OR8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_OR16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_OR8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_OR16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_OR32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_XOR => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_XOR => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_XOR8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_XOR16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_XOR8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_XOR16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_XOR32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_EXCHANGE => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_EXCHANGE => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_EXCHANGE8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_EXCHANGE16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_EXCHANGE8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_EXCHANGE16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_EXCHANGE32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE => {
                self.detected.add_threads();
                MachineType::Uint64()
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U => {
                self.detected.add_threads();
                MachineType::Uint8()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U => {
                self.detected.add_threads();
                MachineType::Uint16()
            }
            EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => {
                self.detected.add_threads();
                MachineType::Uint32()
            }
            EXPR_ATOMIC_FENCE => {
                self.detected.add_threads();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                if memory_order.order == atomic_memory_order::ACQ_REL {
                    if !(!FullValidationTag::VALIDATE || self.enabled.has_acquire_release()) {
                        self.decode_error_with_2_args(
                            self.pc.offset(opcode_length as isize),
                            c"invalid memory ordering: acquire-release requires --wasm-acquire-release flag".p(),
                        );
                        return 0;
                    }
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_PAUSE => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                return opcode_length;
            }
            EXPR_STRUCT_ATOMIC_GET_S | EXPR_STRUCT_ATOMIC_GET_U => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut field = FieldImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    self,
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    field.p(),
                ) {
                    return 0;
                }
                let field_type = field.struct_imm.struct_type.field(field.field_imm.index);
                if !(!FullValidationTag::VALIDATE || field_type.is_packed()) {
                    {
                        rt::temp!(t, string);
                        self.decode_error_u32_u32(
                            c"%s: Field %d of type %d has type %s. Use struct.atomic.get instead.".p(),
                            WasmOpcodes::opcode_name(opcode),
                            field.field_imm.index,
                            field.struct_imm.index.index,
                            ({
                                field_type.name(t.p());
                                t.live()
                            })
                            .c_str(),
                        );
                    }
                    return 0;
                }
                let struct_obj = self.pop_with_expected_type_2(ValueType::ref_null(field.struct_imm.heap_type()));
                self.push_value_type(field_type.unpacked());
                if *struct_obj.type_.is_shared().to_ref() {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(field.length);
            }
            EXPR_STRUCT_ATOMIC_GET => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut field = FieldImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    self,
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    field.p(),
                ) {
                    return 0;
                }
                let field_type = field.struct_imm.struct_type.field(field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || (field_type.is_ref()
                            && (is_subtype_of_value_type(field_type, WASM_ANY_REF.to_value_type(), self.module)
                                || is_subtype_of_value_type(
                                    field_type,
                                    WASM_SHARED_ANY_REF.to_value_type(),
                                    self.module,
                                )))))
                {
                    {
                        let index = field.field_imm.index;
                        let index_2 = field.struct_imm.index.index;
                        rt::object!(string, t = field_type.name());
                        self.decode_error_2::<u32, u32, Ptr<i8>>(
                            c"struct.atomic.get: Field %d of type %d has invalid type %s ".p(),
                            index,
                            index_2,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                let struct_obj = self.pop_with_expected_type_2(ValueType::ref_null(field.struct_imm.heap_type()));
                self.push_value_type(field_type.unpacked());
                if !*struct_obj.type_.is_shared().to_ref() {
                    // Emitting atomic operations for unshared types as well would require
                    // aligning all i64 fields in them, potentially regressing memory
                    // usage.
                }
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(field.length);
            }
            EXPR_STRUCT_ATOMIC_SET => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut field = FieldImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    self,
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    field.p(),
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!FullValidationTag::VALIDATE || struct_type.mutability(field.field_imm.index)) {
                    self.decode_error_str_2::<u32, u32>(
                        c"struct.atomic.set: Field %d of type %d is immutable.".p(),
                        field.field_imm.index,
                        field.struct_imm.index.index,
                    );
                    return 0;
                }
                let field_type = struct_type.field(field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I8.eq(field_type)
                        || WASM_I16.eq(field_type)
                        || WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || (field_type.is_ref()
                            && (is_subtype_of_value_type(field_type, WASM_ANY_REF.to_value_type(), self.module)
                                || is_subtype_of_value_type(
                                    field_type,
                                    WASM_SHARED_ANY_REF.to_value_type(),
                                    self.module,
                                )))))
                {
                    {
                        let index = field.field_imm.index;
                        let index_2 = field.struct_imm.index.index;
                        rt::object!(string, t = field_type.name());
                        self.decode_error_2::<u32, u32, Ptr<i8>>(
                            c"struct.atomic.set: Field %d of type %d has invalid type %s ".p(),
                            index,
                            index_2,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                let struct_obj = self
                    .pop_with_2_expected_types_2(
                        ValueType::ref_null(field.struct_imm.heap_type()),
                        field_type.unpacked(),
                    )
                    .__elems[0];
                if *struct_obj.type_.is_shared().to_ref() {}
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_STRUCT_ATOMIC_ADD
            | EXPR_STRUCT_ATOMIC_SUB
            | EXPR_STRUCT_ATOMIC_AND
            | EXPR_STRUCT_ATOMIC_OR
            | EXPR_STRUCT_ATOMIC_XOR
            | EXPR_STRUCT_ATOMIC_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut field = FieldImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    self,
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    field.p(),
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!FullValidationTag::VALIDATE || struct_type.mutability(field.field_imm.index)) {
                    self.decode_error_2::<Ptr<i8>, u32, u32>(
                        c"%s: Field %d of type %d is immutable.".p(),
                        WasmOpcodes::opcode_name(opcode),
                        field.field_imm.index,
                        field.struct_imm.index.index,
                    );
                    return 0;
                }
                let field_type = struct_type.field(field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || (opcode == EXPR_STRUCT_ATOMIC_EXCHANGE
                            && is_subtype_of_value_type(
                                field_type.as_non_shared(),
                                WASM_ANY_REF.to_value_type(),
                                self.module,
                            ))))
                {
                    {
                        rt::temp!(t, string);
                        self.decode_error_u32_u32(
                            c"%s: Field %d of type %d has invalid type %s ".p(),
                            WasmOpcodes::opcode_name(opcode),
                            field.field_imm.index,
                            field.struct_imm.index.index,
                            ({
                                field_type.name(t.p());
                                t.live()
                            })
                            .c_str(),
                        );
                    }
                    return 0;
                }
                self.pop_with_2_expected_types_2(
                    ValueType::ref_null(field.struct_imm.heap_type()),
                    field_type.unpacked(),
                );
                self.push_value_type(field_type.unpacked());
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_STRUCT_ATOMIC_COMPARE_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut field = FieldImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(
                    self,
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    field.p(),
                ) {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                if !(!FullValidationTag::VALIDATE || struct_type.mutability(field.field_imm.index)) {
                    self.decode_error_2::<Ptr<i8>, u32, u32>(
                        c"%s: Field %d of type %d is immutable.".p(),
                        WasmOpcodes::opcode_name(opcode),
                        field.field_imm.index,
                        field.struct_imm.index.index,
                    );
                    return 0;
                }
                let field_type = struct_type.field(field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || is_subtype_of_value_type(
                            field_type.as_non_shared(),
                            WASM_EQ_REF.to_value_type(),
                            self.module,
                        )))
                {
                    {
                        rt::temp!(t, string);
                        self.decode_error_u32_u32(
                            c"%s: Field %d of type %d has invalid type %s ".p(),
                            WasmOpcodes::opcode_name(opcode),
                            field.field_imm.index,
                            field.struct_imm.index.index,
                            ({
                                field_type.name(t.p());
                                t.live()
                            })
                            .c_str(),
                        );
                    }
                    return 0;
                }
                self.pop_with_3_expected_types(
                    ValueType::ref_null(field.struct_imm.heap_type()),
                    field_type.unpacked(),
                    field_type.unpacked(),
                );
                self.push_value_type(field_type.unpacked());
                return opcode_length.wrapping_add(field.length).wrapping_add(MemoryOrderImmediate::LENGTH);
            }
            EXPR_STRUCT_WAIT => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                let mut field = FieldImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_field_immediate::<
                    { FullValidationTag::VALIDATE },
                >(self, self.pc.offset(opcode_length as isize), field.p())
                {
                    return 0;
                }
                let struct_type = field.struct_imm.struct_type;
                let field_type = struct_type.field(field.field_imm.index);
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(field_type)
                        || WASM_I64.eq(field_type)
                        || is_subtype_of_value_type(
                            field_type.as_non_shared(),
                            WASM_EQ_REF.to_value_type(),
                            self.module,
                        )))
                {
                    {
                        rt::temp!(t, string);
                        self.decode_error_u32_module_type_index(
                            c"%s: Field %d of type %d must be of type i32, i64, or subtype of eqref, found %s instead"
                                .p(),
                            WasmOpcodes::opcode_name(opcode),
                            field.struct_imm.index,
                            field.field_imm.index,
                            ({
                                field_type.name(t.p());
                                t.live()
                            })
                            .c_str(),
                        );
                    }
                    return 0;
                }
                let expected_type: ValueType = if field_type.is_ref() {
                    (if *field_type.is_shared().to_ref() {
                        WASM_SHARED_EQ_REF_STATIC.p()
                    } else {
                        WASM_EQ_REF_STATIC.p()
                    })
                    .to_value_type()
                } else {
                    field_type
                };
                self.pop_with_expected_types_value_type_independent_heap_type(
                    ValueType::ref_null(field.struct_imm.heap_type()),
                    WASM_WAITQUEUE_REF,
                    expected_type,
                    WASM_I64,
                );
                self.push_value_type(WASM_I32.to_value_type());
                return opcode_length.wrapping_add(field.length);
            }
            EXPR_ARRAY_WAIT => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                let mut imm = ArrayIndexImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(self, self.pc.offset(opcode_length as isize), imm.p()) {
                    return 0;
                }
                let element_type = imm.array_type.element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || is_subtype_of_value_type(
                            element_type.as_non_shared(),
                            WASM_EQ_REF.to_value_type(),
                            self.module,
                        )))
                {
                    {
                        let a = WasmOpcodes::opcode_name(opcode);
                        let index = imm.index.index;
                        rt::object!(string, t = element_type.name());
                        self.decode_error_2::<Ptr<i8>, u32, Ptr<i8>>(
                            c"%s: Array type %d must have element type i32, i64, or subtype of eqref, found %s instead"
                                .p(),
                            a,
                            index,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                let expected_type: ValueType = if element_type.is_ref() {
                    (if *element_type.is_shared().to_ref() {
                        WASM_SHARED_EQ_REF_STATIC.p()
                    } else {
                        WASM_EQ_REF_STATIC.p()
                    })
                    .to_value_type()
                } else {
                    element_type
                };
                self.pop_with_expected_types_independent_value_type_independent_value_type_value_type_2(
                    ValueType::ref_null(imm.heap_type()),
                    WASM_WAITQUEUE_REF,
                    WASM_I32,
                    expected_type,
                    WASM_I64,
                );
                self.push_value_type(WASM_I32.to_value_type());
                return opcode_length.wrapping_add(imm.length);
            }
            EXPR_WAITQUEUE_NOTIFY => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                self.pop_with_expected_types_independent_heap_type_independent_value_type(WASM_WAITQUEUE_REF, WASM_I32);
                self.push_value_type(WASM_I32.to_value_type());
                return opcode_length;
            }
            EXPR_WAITQUEUE_NEW => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                self.push_value_type(WASM_WAITQUEUE_REF.as_non_null().to_value_type());
                return opcode_length;
            }
            EXPR_PUBLISH => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                let value = self.peek(0);
                if !(!FullValidationTag::VALIDATE || (value.type_.is_ref() || WASM_BOTTOM.eq(value.type_))) {
                    self.pop_type_error(0, value, c"reference type".p());
                    return 0;
                }
                // No-op for unshared types.
                if !*value.type_.is_shared().to_ref() {
                    return opcode_length;
                }
                // No-op for references to anything that cannot be a struct or array.
                let kind = value.type_.ref_type_kind();
                if matches!(kind, RefTypeKind::Struct | RefTypeKind::Array)
                    || value.type_.is_reference_to(generic_kind::EQ)
                    || value.type_.is_reference_to(generic_kind::ANY)
                {
                    if self.current_code_reachable_and_ok {
                        self.interface.publish(self.p(), value.p());
                    }
                }
                return opcode_length;
            }
            EXPR_ARRAY_ATOMIC_GET => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new(
                    self.p().cast(),
                    self.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(self, self.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize), imm.p()) {
                    return 0;
                }
                let element_type = imm.array_type.element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || (element_type.is_ref()
                            && (is_subtype_of_value_type(element_type, WASM_ANY_REF.to_value_type(), self.module)
                                || is_subtype_of_value_type(
                                    element_type,
                                    WASM_SHARED_ANY_REF.to_value_type(),
                                    self.module,
                                )))))
                {
                    {
                        let index = imm.index.index;
                        rt::object!(string, t = imm.array_type.element_type().name());
                        self.decode_error_str_2::<u32, Ptr<i8>>(
                            c"array.atomic.get: Array %d has invalid element type %s ".p(),
                            index,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                let array_obj =
                    self.pop_with_expected_types_value_type(ValueType::ref_null(imm.heap_type()), WASM_I32).__elems[0];
                self.push_value_type(element_type.unpacked());
                if *array_obj.type_.is_shared().to_ref() {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.length);
            }
            EXPR_ARRAY_ATOMIC_GET_S | EXPR_ARRAY_ATOMIC_GET_U => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new(
                    self.p().cast(),
                    self.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(self, self.pc.offset(MemoryOrderImmediate::LENGTH as isize).offset(opcode_length as isize), imm.p()) {
                    return 0;
                }
                let element_type = imm.array_type.element_type();
                if !(!FullValidationTag::VALIDATE || element_type.is_packed()) {
                    {
                        let a = WasmOpcodes::opcode_name(opcode);
                        let index = imm.index.index;
                        rt::object!(string, t = element_type.name());
                        self.decode_error_2::<Ptr<i8>, u32, Ptr<i8>>(
                            c"%s: Array type %d has type %s. Use array.atomic.get instead.".p(),
                            a,
                            index,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                let array_obj =
                    self.pop_with_expected_types_value_type(ValueType::ref_null(imm.heap_type()), WASM_I32).__elems[0];
                self.push_value_type(element_type.unpacked());
                if *array_obj.type_.is_shared().to_ref() {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.length);
            }
            EXPR_ARRAY_ATOMIC_SET => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(self, self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize), imm.p()) {
                    return 0;
                }
                if !(!FullValidationTag::VALIDATE || imm.array_type.mutability()) {
                    self.decode_error_3::<u32>(c"array.atomic.set: Array type %d is immutable".p(), imm.index.index);
                    return 0;
                }
                let element_type = imm.array_type.element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I8.eq(element_type)
                        || WASM_I16.eq(element_type)
                        || WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || (element_type.is_ref()
                            && (is_subtype_of_value_type(element_type, WASM_ANY_REF.to_value_type(), self.module)
                                || is_subtype_of_value_type(
                                    element_type,
                                    WASM_SHARED_ANY_REF.to_value_type(),
                                    self.module,
                                )))))
                {
                    {
                        let index = imm.index;
                        rt::object!(string, t = element_type.name());
                        self.decode_error_str_2::<ModuleTypeIndex, Ptr<i8>>(
                            c"array.atomic.set: Array type %d has invalid type %s ".p(),
                            index,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                self.pop_with_expected_types_value_type_value_type_value_type(
                    ValueType::ref_null(imm.heap_type()),
                    WASM_I32,
                    element_type.unpacked(),
                );
                if *imm.heap_type().is_shared().to_ref() {}
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.length);
            }
            EXPR_ARRAY_ATOMIC_ADD
            | EXPR_ARRAY_ATOMIC_SUB
            | EXPR_ARRAY_ATOMIC_AND
            | EXPR_ARRAY_ATOMIC_OR
            | EXPR_ARRAY_ATOMIC_XOR
            | EXPR_ARRAY_ATOMIC_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(self, self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize), imm.p()) {
                    return 0;
                }
                if !(!FullValidationTag::VALIDATE || imm.array_type.mutability()) {
                    self.decode_error_str_2::<Ptr<i8>, u32>(
                        c"%s: Array type %d is immutable".p(),
                        WasmOpcodes::opcode_name(opcode),
                        imm.index.index,
                    );
                    return 0;
                }
                let element_type = imm.array_type.element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || (opcode == EXPR_ARRAY_ATOMIC_EXCHANGE
                            && is_subtype_of_value_type(
                                element_type.as_non_shared(),
                                WASM_ANY_REF.to_value_type(),
                                self.module,
                            ))))
                {
                    {
                        let a = WasmOpcodes::opcode_name(opcode);
                        let index = imm.index;
                        rt::object!(string, t = element_type.name());
                        self.decode_error_2::<Ptr<i8>, ModuleTypeIndex, Ptr<i8>>(
                            c"%s: Array type %d has invalid type %s ".p(),
                            a,
                            index,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                self.pop_with_expected_types_value_type_value_type_value_type(
                    ValueType::ref_null(imm.heap_type()),
                    WASM_I32,
                    element_type,
                );
                self.push_value_type(element_type);
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.length);
            }
            EXPR_ARRAY_ATOMIC_COMPARE_EXCHANGE => {
                if !(!FullValidationTag::VALIDATE || self.enabled.has_shared()) {
                    self.decode_error(c"Invalid opcode 0x%02x (enable with --wasm-shared)".p(), opcode);
                    return 0;
                }
                self.detected.add_shared();
                rt::local!(
                    memory_order = MemoryOrderImmediate::construct_full_validation_tag(
                        self.p().cast(),
                        self.pc.offset(opcode_length as isize)
                    )
                );
                if !(!FullValidationTag::VALIDATE || self.ok()) {
                    return 0;
                }
                let mut imm = ArrayIndexImmediate::new(
                    self.p().cast(),
                    self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize),
                    WASM_FULL_DECODER_VALIDATE_FULL_VALIDATION_TAG,
                );
                if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_array_index_immediate::<{ FullValidationTag::VALIDATE }>(self, self.pc.offset(opcode_length as isize).offset(MemoryOrderImmediate::LENGTH as isize), imm.p()) {
                    return 0;
                }
                if !(!FullValidationTag::VALIDATE || imm.array_type.mutability()) {
                    self.decode_error_str_2::<Ptr<i8>, u32>(
                        c"%s: Array type %d is immutable".p(),
                        WasmOpcodes::opcode_name(opcode),
                        imm.index.index,
                    );
                    return 0;
                }
                let element_type = imm.array_type.element_type();
                if !(!FullValidationTag::VALIDATE
                    || (WASM_I32.eq(element_type)
                        || WASM_I64.eq(element_type)
                        || is_subtype_of_value_type(
                            element_type.as_non_shared(),
                            WASM_EQ_REF.to_value_type(),
                            self.module,
                        )))
                {
                    {
                        let a = WasmOpcodes::opcode_name(opcode);
                        let index = imm.index;
                        rt::object!(string, t = element_type.name());
                        self.decode_error_2::<Ptr<i8>, ModuleTypeIndex, Ptr<i8>>(
                            c"%s: Array type %d has invalid type %s ".p(),
                            a,
                            index,
                            t.c_str(),
                        );
                    }
                    return 0;
                }
                self.pop_with_expected_types_value_type_independent_value_type_value_type(
                    ValueType::ref_null(imm.heap_type()),
                    WASM_I32,
                    element_type,
                    element_type,
                );
                self.push_value_type(element_type);
                return opcode_length.wrapping_add(MemoryOrderImmediate::LENGTH).wrapping_add(imm.length);
            }
            _ => {
                // This path is only possible if we are validating.
                self.decode_error(c"invalid atomic opcode: 0x%x".p(), opcode);
                return 0;
            }
        };
        let element_size_log2 = element_size_log2_of(memtype.representation()) as u32;
        let kind: MemoryAccessImmediateKind = if WasmOpcodes::is_atomic_rmw_opcode(opcode) {
            MemoryAccessImmediateKind::AtomicRMW
        } else {
            MemoryAccessImmediateKind::Atomic
        };
        let mut imm = self.make_memory_access_immediate(opcode_length, element_size_log2, kind);
        if !WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::validate_memory_access_immediate::<
            { FullValidationTag::VALIDATE },
        >(self, self.pc.offset(opcode_length as isize), imm.p())
        {
            return false as u32;
        }
        if !(!FullValidationTag::VALIDATE || imm.alignment == element_size_log2) {
            self.decode_error_str::<u32, u32>(
                self.pc,
                c"invalid alignment for atomic operation; expected alignment is %u, actual alignment is %u".p(),
                element_size_log2,
                imm.alignment,
            );
        }
        let sig = WasmOpcodes::signature_for_atomic_op(opcode, imm.memory.is_memory64());
        self.pop_args_function_sig(sig);
        if sig.return_count() != 0 {
            self.push_value_type(sig.get_return(0));
        } else {
        }
        if !self.check_statically_out_of_bounds(imm.memory, memtype.MemSize() as usize, imm.offset) {}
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
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if self.stack.back().type_.eq(merge.vals.first.type_) {
                return true;
            }
        }
        self.type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_no(merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_return_merge(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if self.stack.back().type_.eq(merge.vals.first.type_) {
                return true;
            }
        }
        self.type_check_stack_against_merge_slow_publish_tracking_interface_return_merge(merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if self.stack.back().type_.eq(merge.vals.first.type_) {
                return true;
            }
        }
        self.type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes(merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes_2(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if self.stack.back().type_.eq(merge.vals.first.type_) {
                self.stack.back().set_pc_for_errors(self.pc);
                return true;
            }
        }
        self.type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes_2(merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_fallthrough_merge_no(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if self.stack.back().type_.eq(merge.vals.first.type_) {
                return true;
            }
        }
        self.type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_no(merge)
    }

    #[inline(always)]
    pub unsafe fn type_check_stack_against_merge_publish_tracking_interface_fallthrough_merge_yes(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Handle trivial cases first. Arity 0 is the most common case.
        if arity == 0
            && (matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) || actual == 0)
        {
            return true;
        }
        // Arity 1 is still common enough that we handle it separately (only doing
        // the most basic subtype check).
        if arity == 1
            && if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual == arity
            } else {
                actual >= arity
            }
        {
            if self.stack.back().type_.eq(merge.vals.first.type_) {
                return true;
            }
        }
        self.type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_yes(merge)
    }

    /// Slow path for {TypeCheckStackAgainstMerge}.
    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_no(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let merge_description = c"branch".p();
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression || !self.control.back().unreachable() {
            if if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                self.decode_error_2::<u32, Ptr<i8>, u32>(
                    c"expected %u elements on the stack for %s, found %u".p(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = self.stack.end().offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = merge.index(i);
                if !is_subtype_of_value_type(val.type_, old.type_, self.module) {
                    {
                        rt::object!(string, t = old.type_.name());
                        let a = t.c_str();
                        rt::object!(string, t_2 = val.type_.name());
                        self.decode_error_str_str_u32(
                            c"type error in %s[%u] (expected %s, got %s)".p(),
                            merge_description,
                            i,
                            a,
                            t_2.c_str(),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            self.decode_error_2::<u32, Ptr<i8>, u32>(
                c"expected %u elements on the stack for %s, found %u".p(),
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
            self.peek_with_index(depth, i, merge.index(i as u32).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        !FullValidationTag::VALIDATE || self.ok()
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_return_merge(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let merge_description = c"return".p();
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression || !self.control.back().unreachable() {
            if if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                self.decode_error_2::<u32, Ptr<i8>, u32>(
                    c"expected %u elements on the stack for %s, found %u".p(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = self.stack.end().offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = merge.index(i);
                if !is_subtype_of_value_type(val.type_, old.type_, self.module) {
                    {
                        rt::object!(string, t = old.type_.name());
                        let a = t.c_str();
                        rt::object!(string, t_2 = val.type_.name());
                        self.decode_error_str_str_u32(
                            c"type error in %s[%u] (expected %s, got %s)".p(),
                            merge_description,
                            i,
                            a,
                            t_2.c_str(),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            self.decode_error_2::<u32, Ptr<i8>, u32>(
                c"expected %u elements on the stack for %s, found %u".p(),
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
            self.peek_with_index(depth, i, merge.index(i as u32).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        !FullValidationTag::VALIDATE || self.ok()
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let merge_description = c"branch".p();
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression || !self.control.back().unreachable() {
            if if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                self.decode_error_2::<u32, Ptr<i8>, u32>(
                    c"expected %u elements on the stack for %s, found %u".p(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = self.stack.end().offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = merge.index(i);
                if !is_subtype_of_value_type(val.type_, old.type_, self.module) {
                    {
                        rt::object!(string, t = old.type_.name());
                        let a = t.c_str();
                        rt::object!(string, t_2 = val.type_.name());
                        self.decode_error_str_str_u32(
                            c"type error in %s[%u] (expected %s, got %s)".p(),
                            merge_description,
                            i,
                            a,
                            t_2.c_str(),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            self.decode_error_2::<u32, Ptr<i8>, u32>(
                c"expected %u elements on the stack for %s, found %u".p(),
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
            self.peek_with_index(depth, i, merge.index(i as u32).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = self.ensure_stack_arguments(arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack.ensure_more_capacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = self.stack_value(arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if WASM_BOTTOM.eq(stack_base.offset(i as isize).type_) {
                    stack_base.offset(i as isize).m().type_ = merge.index(i).type_;
                }
                i += 1;
            }
        }
        !FullValidationTag::VALIDATE || self.ok()
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_branch_merge_yes_2(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let merge_description = c"branch".p();
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression || !self.control.back().unreachable() {
            if if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                self.decode_error_2::<u32, Ptr<i8>, u32>(
                    c"expected %u elements on the stack for %s, found %u".p(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = self.stack.end().offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = merge.index(i);
                if !is_subtype_of_value_type(val.type_, old.type_, self.module) {
                    {
                        rt::object!(string, t = old.type_.name());
                        let a = t.c_str();
                        rt::object!(string, t_2 = val.type_.name());
                        self.decode_error_str_str_u32(
                            c"type error in %s[%u] (expected %s, got %s)".p(),
                            merge_description,
                            i,
                            a,
                            t_2.c_str(),
                        );
                    }
                    return false;
                }
                // Upcast type on the stack to the target type of the label.
                val.m().type_ = old.type_;
                val.set_pc_for_errors(self.pc);
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::from_raw_publish_tracking_interface(false as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            self.decode_error_2::<u32, Ptr<i8>, u32>(
                c"expected %u elements on the stack for %s, found %u".p(),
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
            self.peek_with_index(depth, i, merge.index(i as u32).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = self.ensure_stack_arguments(arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack.ensure_more_capacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = self.stack_value(arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if WASM_BOTTOM.eq(stack_base.offset(i as isize).type_) {
                    stack_base.offset(i as isize).m().type_ = merge.index(i).type_;
                    stack_base.offset(i as isize).set_pc_for_errors(self.pc);
                }
                i += 1;
            }
        }
        !FullValidationTag::VALIDATE || self.ok()
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_no(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let merge_description = c"fallthru".p();
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression || !self.control.back().unreachable() {
            if if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                self.decode_error_2::<u32, Ptr<i8>, u32>(
                    c"expected %u elements on the stack for %s, found %u".p(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = self.stack.end().offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = merge.index(i);
                if !is_subtype_of_value_type(val.type_, old.type_, self.module) {
                    {
                        rt::object!(string, t = old.type_.name());
                        let a = t.c_str();
                        rt::object!(string, t_2 = val.type_.name());
                        self.decode_error_str_str_u32(
                            c"type error in %s[%u] (expected %s, got %s)".p(),
                            merge_description,
                            i,
                            a,
                            t_2.c_str(),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            self.decode_error_2::<u32, Ptr<i8>, u32>(
                c"expected %u elements on the stack for %s, found %u".p(),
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
            self.peek_with_index(depth, i, merge.index(i as u32).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        !FullValidationTag::VALIDATE || self.ok()
    }

    #[inline(never)]
    pub unsafe fn type_check_stack_against_merge_slow_publish_tracking_interface_fallthrough_merge_yes(
        &self,
        merge: Ptr<Merge<ValueBaseFullValidationTag, MergeUnion<ValueBaseFullValidationTag>>>,
    ) -> bool {
        let merge_description = c"fallthru".p();
        let arity = merge.arity;
        let actual = self.stack.size().wrapping_sub(self.control.back().stack_depth);
        // Here we have to check for !unreachable(), because we need to typecheck as
        // if the current code is reachable even if it is spec-only reachable.
        if DecodingMode::FunctionBody == DecodingMode::ConstantExpression || !self.control.back().unreachable() {
            if if !matches!(
                StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
                StackElementsCountMode::NonStrictCounting
            ) {
                actual != arity
            } else {
                actual < arity
            } {
                self.decode_error_2::<u32, Ptr<i8>, u32>(
                    c"expected %u elements on the stack for %s, found %u".p(),
                    arity,
                    merge_description,
                    actual,
                );
                return false;
            }
            // Typecheck the topmost {merge->arity} values on the stack.
            let stack_values = self.stack.end().offset((arity as isize).wrapping_neg());
            for i in 0..arity {
                let val = stack_values.offset(i as isize);
                let old = merge.index(i);
                if !is_subtype_of_value_type(val.type_, old.type_, self.module) {
                    {
                        rt::object!(string, t = old.type_.name());
                        let a = t.c_str();
                        rt::object!(string, t_2 = val.type_.name());
                        self.decode_error_str_str_u32(
                            c"type error in %s[%u] (expected %s, got %s)".p(),
                            merge_description,
                            i,
                            a,
                            t_2.c_str(),
                        );
                    }
                    return false;
                }
            }
            return true;
        }
        // Unreachable code validation starts here.
        if !matches!(
            StackElementsCountMode::from_raw_publish_tracking_interface(true as u8),
            StackElementsCountMode::NonStrictCounting
        ) && actual > arity
        {
            self.decode_error_2::<u32, Ptr<i8>, u32>(
                c"expected %u elements on the stack for %s, found %u".p(),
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
            self.peek_with_index(depth, i, merge.index(i as u32).type_);
            i -= 1;
            depth = depth.wrapping_add(1);
        }
        let inserted_value_count = self.ensure_stack_arguments(arity as i32) as u32;
        if inserted_value_count > 0 {
            // stack.ensure_more_capacity() may have inserted unreachable values into
            // the bottom of the stack. If so, mark them with the correct type. If
            // drop values were also inserted, disregard them, as they will be
            // dropped anyway.
            let stack_base = self.stack_value(arity);
            let mut i: u32 = 0;
            while i < arity.min(inserted_value_count) {
                if WASM_BOTTOM.eq(stack_base.offset(i as isize).type_) {
                    stack_base.offset(i as isize).m().type_ = merge.index(i).type_;
                }
                i += 1;
            }
        }
        !FullValidationTag::VALIDATE || self.ok()
    }

    #[inline]
    pub unsafe fn do_return_publish_tracking_interface(&self) -> bool {
        if !(!FullValidationTag::VALIDATE
            || self.type_check_stack_against_merge_publish_tracking_interface_fallthrough_merge_no(
                self.control.front().end_merge.p(),
            ))
        {
            return false;
        }
        self.end_control();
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
        &self,
        c: Ptr<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>,
    ) -> bool {
        self.type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes(c.br_merge())
    }

    #[inline]
    pub unsafe fn type_check_branch_publish_tracking_interface_yes(
        &self,
        c: Ptr<ControlBaseFullValidationTag<ValueBaseFullValidationTag>>,
    ) -> bool {
        self.type_check_stack_against_merge_publish_tracking_interface_branch_merge_yes_2(c.br_merge())
    }
}

pub static OPCODE_HANDLERS: rt::Const<array_256_3> =
    rt::Const::new(
        array_256_3 {
            __elems:
                [
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_unreachable_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_nop_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_block_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_loop_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_if_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_else_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_try_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_catch_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_throw_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_rethrow_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_throw_ref_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_end_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_br_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_br_if_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_br_table_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_return_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_call_function_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_call_indirect_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_return_call_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_return_call_indirect_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_call_ref_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_return_call_ref_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_nop_for_testing_unsupported_in_liftoff_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_delegate_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_catch_all_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_drop_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_select_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_select_with_type_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_try_table_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_local_get_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_local_set_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_local_tee_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_global_get_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_global_set_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_table_get_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_table_set_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_load_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_store_mem_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_memory_size_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_memory_grow_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_const_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_const_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_const_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_const_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_eqz_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_eq_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_ne_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_lt_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_lt_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_gt_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_gt_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_le_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_le_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_ge_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_ge_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_eqz_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_eq_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_ne_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_lt_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_lt_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_gt_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_gt_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_le_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_le_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_ge_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_ge_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_eq_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_ne_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_lt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_gt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_le_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_ge_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_eq_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_ne_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_lt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_gt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_le_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_ge_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_clz_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_ctz_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_popcnt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_add_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_sub_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_mul_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_div_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_div_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_rem_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_rem_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_and_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_ior_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_xor_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_shl_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_shr_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_shr_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_rol_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_ror_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_clz_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_ctz_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_popcnt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_add_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_sub_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_mul_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_div_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_div_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_rem_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_rem_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_and_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_ior_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_xor_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_shl_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_shr_s_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_shr_u_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_rol_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_ror_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_abs_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_neg_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_ceil_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_floor_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_trunc_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_nearest_int_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_sqrt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_add_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_sub_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_mul_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_div_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_min_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_max_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_copy_sign_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_abs_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_neg_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_ceil_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_floor_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_trunc_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_nearest_int_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_sqrt_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_add_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_sub_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_mul_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_div_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_min_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_max_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_copy_sign_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_convert_i64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_s_convert_f32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_u_convert_f32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_s_convert_f64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_u_convert_f64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_s_convert_i32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_u_convert_i32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_s_convert_f32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_u_convert_f32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_s_convert_f64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_u_convert_f64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_s_convert_i32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_u_convert_i32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_s_convert_i64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_u_convert_i64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_convert_f64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_s_convert_i32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_u_convert_i32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_s_convert_i64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_u_convert_i64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_convert_f32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i32_reinterpret_f32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_i64_reinterpret_f64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f32_reinterpret_i32_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_f64_reinterpret_i64_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_sign_extension_i_i_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_sign_extension_i_i_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_sign_extension_l_l_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_sign_extension_l_l_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_sign_extension_l_l_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_ref_null_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_ref_is_null_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_ref_func_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_ref_eq_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_ref_as_non_null_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_br_on_null_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_br_on_non_null_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_cont_new_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_cont_bind_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_suspend_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_resume_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_resume_throw_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_resume_throw_ref_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_switch_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_gc_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_numeric_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_simd_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::decode_atomic_plain,
                    ),
                    Some(
                        <WasmFullDecoder<
                            FullValidationTag,
                            PublishTrackingInterface,
                            { DecodingMode::FunctionBody as u32 },
                        >>::unknown_opcode_error_plain,
                    ),
                ],
        },
    );

impl StackElementsCountMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw_publish_tracking_interface(number: u8) -> Self {
        if number > Self::StrictCounting as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl rt::Destroy
    for WasmFullDecoder<FullValidationTag, PublishTrackingInterface, { DecodingMode::FunctionBody as u32 }>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut WasmFullDecoder<FullValidationTag, PublishTrackingInterface, { DecodingMode::FunctionBody as u32 }>,
    ) {
        <WasmFullDecoder<FullValidationTag, PublishTrackingInterface, { DecodingMode::FunctionBody as u32 }>>::destroy(
            &*this,
        )
    }
}

pub static WASM_FULL_DECODER_VTABLE: rt::Const<(
    rt::VTable<
        WasmFullDecoderVtable<FullValidationTag, PublishTrackingInterface, { DecodingMode::FunctionBody as u32 }>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmFullDecoderVtable::<
        FullValidationTag,
        PublishTrackingInterface,
        { DecodingMode::FunctionBody as u32 },
        ValueBaseFullValidationTag,
        ControlBaseFullValidationTag<ValueBaseFullValidationTag>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        on_first_error: |p0| unsafe { (*p0).on_first_error() },
        _of: PhantomData,
    },
},));
