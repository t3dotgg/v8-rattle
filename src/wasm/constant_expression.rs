// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/constant-expression.cc, src/wasm/constant-expression.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::variant::{
    __Cr_get_T_1393_641f3, __Cr_holds_alternative_T_1345_635a5, __union_0_0_WasmValue_PrintSymbol,
    get_MessageTemplate_d18e, variant_WasmValue_PrintSymbol,
};
use crate::src::base::bit_field::{
    BitField_Kind_60_3_usize, BitField_u32_0_30_usize, BitField_u32_0_32_usize, BitField_u32_30_30_usize,
    base_kShift_00691, base_kShift_185f4, base_kShift_ef6c2,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::signature::{FixedSizeSignature_ValueType_1, Signature, internal_FixedSizeSignature_bf14f};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoder_a2bc;
use crate::src::wasm::module_instantiate::kOnlyInternalFunction;
use crate::src::wasm::value_type::{HeapType, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::kV8MaxWasmModuleSize;
use crate::src::wasm::wasm_module::{WasmModule, WireBytesRef};
use crate::src::wasm::wasm_objects::{WasmFuncRef, WasmNull, WasmTrustedInstanceData};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;

impl ConstantExpression {
    pub unsafe fn wire_bytes_ref(this: *const Self) -> WireBytesRef {
        WireBytesRef::new_u32(
            BitField_u32_0_30_usize::base_decode_usize_aee8f::<
                { BitField_u32_0_30_usize::base_kMask_e630d },
                { base_kShift_185f4 },
            >((*this).bit_field_),
            BitField_u32_30_30_usize::base_decode_usize_aee8f::<
                { BitField_u32_30_30_usize::base_kMask_cbcbe },
                { base_kShift_ef6c2 },
            >((*this).bit_field_),
        )
    }
}

/// Evaluates a constant expression.
/// Returns a {WasmValue} if the evaluation succeeds, or an error as a
/// {MessageTemplate} if it fails.
/// Resets {zone} so make sure it contains no useful data.
pub unsafe fn EvaluateConstantExpression(
    zone: *mut Zone,
    expr: ConstantExpression,
    expected: ValueType,
    mut module: *const WasmModule,
    mut isolate: *mut Isolate,
    mut trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
) -> variant_WasmValue_PrintSymbol {
    match expr.kind() {
        constant_expression_kind::kEmpty => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        constant_expression_kind::kI32Const => {
            return {
                rt::local!(t_1, WasmValue);
                WasmValue::ctor_i32(t_1, expr.i32_value());
                variant_WasmValue_PrintSymbol::new_WasmValue_ref(t_1)
            };
        }
        constant_expression_kind::kRefNull => {
            return {
                rt::local!(t_2, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    t_2,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(if expected.base.use_wasm_null() {
                        internal_Cast_T_SourceLocation_520_d4b93::<WasmNull, Object>(
                            FactoryBase::<Factory>::internal_wasm_null_b62c8(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                            SourceLocation::CurrentIfDebug(),
                        )
                    } else {
                        internal_Cast_T_SourceLocation_520_d4b93::<Null, Object>(
                            FactoryBase::<Factory>::internal_null_value_df4cf(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                            SourceLocation::CurrentIfDebug(),
                        )
                    }),
                    WasmModule::canonical_type(module, ValueType::RefNull(expr.type_())),
                );
                variant_WasmValue_PrintSymbol::new_WasmValue_ref(t_2)
            };
        }
        constant_expression_kind::kRefFunc => {
            let index = expr.index();
            let value = WasmTrustedInstanceData::GetOrCreateFuncRef(
                isolate,
                trusted_instance_data,
                index as i32,
                kOnlyInternalFunction,
            );
            return {
                rt::local!(t_3, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    t_3,
                    DirectHandle::<Object>::new_T_669::<WasmFuncRef>(value),
                    WasmModule::canonical_type(module, expected),
                );
                variant_WasmValue_PrintSymbol::new_WasmValue_ref(t_3)
            };
        }
        constant_expression_kind::kWireBytesRef => {
            let ref_ = ConstantExpression::wire_bytes_ref(&raw const expr);
            let module_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
                trusted_instance_data.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ));
            let start = module_bytes.begin().offset(ref_.offset() as isize);
            let end = module_bytes.begin().offset(ref_.end_offset() as isize);
            let mut sig = rt::room!(FixedSizeSignature_ValueType_1);
            internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut sig, expected);
            let body = FunctionBody::new(&raw mut sig as *const Signature<ValueType>, ref_.offset(), start, end);
            let mut detected = WasmDetectedFeatures::new();
            let result: variant_WasmValue_PrintSymbol = {
                // We need a scope for the decoder because its destructor resets some
                // Zone elements, which has to be done before we reset the Zone
                // afterwards.
                // We use FullValidationTag so we do not have to create another template
                // instance of WasmFullDecoder, which would cost us >50Kb binary code
                // size.
                rt::local!(decoder, WasmFullDecoder_a2bc);
                WasmFullDecoder_a2bc::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_fd2af(
                    decoder,
                    zone,
                    module,
                    WasmEnabledFeatures::All(),
                    &raw mut detected,
                    &raw const body,
                    &raw mut module,
                    &raw mut isolate,
                    &raw mut trusted_instance_data,
                );
                let _decoder = rt::guard(decoder);
                WasmFullDecoder_a2bc::wasm_DecodeFunctionBody_71aee(decoder);
                if ConstantExpressionInterface::has_error(WasmFullDecoder_a2bc::interface(decoder)) {
                    variant_WasmValue_PrintSymbol::__Cr_new_T_1199_7e8d7(ConstantExpressionInterface::error(
                        WasmFullDecoder_a2bc::interface(decoder),
                    ))
                } else {
                    variant_WasmValue_PrintSymbol::new_WasmValue_ref(&mut ConstantExpressionInterface::computed_value(
                        WasmFullDecoder_a2bc::interface(decoder),
                    ))
                }
            };
            Zone::Reset(zone);
            return result;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// A representation of a constant expression. The most common expression types
/// are hard-coded, while the rest are represented as a {WireBytesRef}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpression {
    pub bit_field_: usize,
}
// Make sure we reserve enough bits for a {WireBytesRef}'s length and offset.
const _: () = assert!(kV8MaxWasmModuleSize <= BitField_u32_30_30_usize::base_kMax_9845e + 1);
const _: () = assert!(kV8MaxWasmModuleSize <= BitField_u32_0_30_usize::base_kMax_7591b + 1);

pub type ConstantExpression_Kind = i32;
pub mod constant_expression_kind {
    pub const kEmpty: i32 = 0;
    pub const kI32Const: i32 = 1;
    pub const kRefNull: i32 = 2;
    pub const kRefFunc: i32 = 3;
    pub const kWireBytesRef: i32 = 4;
    pub const kLastKind: i32 = kWireBytesRef;
}

impl ConstantExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { bit_field_: 0 } }

    #[inline]
    pub unsafe fn I32Const(value: i32) -> Self {
        Self::new_usize(
            BitField_u32_0_32_usize::base_encode_T_98db5::<{ base_kShift_185f4 }>(value as u32)
                | BitField_Kind_60_3_usize::base_encode_T_a9d53::<{ base_kShift_00691 }>(
                    constant_expression_kind::kI32Const,
                ),
        )
    }

    #[inline]
    pub unsafe fn RefFunc(index: u32) -> Self {
        Self::new_usize(
            BitField_u32_0_32_usize::base_encode_T_98db5::<{ base_kShift_185f4 }>(index)
                | BitField_Kind_60_3_usize::base_encode_T_a9d53::<{ base_kShift_00691 }>(
                    constant_expression_kind::kRefFunc,
                ),
        )
    }

    #[inline]
    pub unsafe fn RefNull(type_: HeapType) -> Self {
        Self::new_usize(
            BitField_u32_0_32_usize::base_encode_T_98db5::<{ base_kShift_185f4 }>(type_.base.raw_bit_field())
                | BitField_Kind_60_3_usize::base_encode_T_a9d53::<{ base_kShift_00691 }>(
                    constant_expression_kind::kRefNull,
                ),
        )
    }

    #[inline]
    pub unsafe fn WireBytes(offset: u32, length: u32) -> Self {
        Self::new_usize(
            BitField_u32_0_30_usize::base_encode_u32_3f161::<
                { BitField_u32_0_30_usize::base_kMax_7591b },
                { base_kShift_185f4 },
            >(offset)
                | BitField_u32_30_30_usize::base_encode_u32_3f161::<
                    { BitField_u32_30_30_usize::base_kMax_9845e },
                    { base_kShift_ef6c2 },
                >(length)
                | BitField_Kind_60_3_usize::base_encode_T_a9d53::<{ base_kShift_00691 }>(
                    constant_expression_kind::kWireBytesRef,
                ),
        )
    }

    #[inline]
    pub unsafe fn kind(self) -> ConstantExpression_Kind {
        BitField_Kind_60_3_usize::base_decode_usize_0498b::<
            { BitField_Kind_60_3_usize::base_kMask_0915b },
            { base_kShift_00691 },
        >(self.bit_field_)
    }

    #[inline]
    pub unsafe fn is_set(self) -> bool { self.kind() != constant_expression_kind::kEmpty }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitField_u32_0_32_usize::base_decode_usize_aee8f::<
            { BitField_u32_0_32_usize::base_kMask_e29d0 },
            { base_kShift_185f4 },
        >(self.bit_field_)
    }

    #[inline]
    pub unsafe fn type_(self) -> HeapType {
        HeapType::FromBits(BitField_u32_0_32_usize::base_decode_usize_aee8f::<
            { BitField_u32_0_32_usize::base_kMask_e29d0 },
            { base_kShift_185f4 },
        >(self.bit_field_))
    }

    #[inline]
    pub unsafe fn i32_value(self) -> i32 {
        BitField_u32_0_32_usize::base_decode_usize_aee8f::<
            { BitField_u32_0_32_usize::base_kMask_e29d0 },
            { base_kShift_185f4 },
        >(self.bit_field_) as i32
    }

    #[inline]
    pub unsafe fn new_usize(bit_field: usize) -> Self { Self { bit_field_: bit_field } }
}

// We want to keep {ConstantExpression} small to reduce memory usage during
// compilation/instantiation.
const _: () = assert!(size_of::<ConstantExpression>() <= 8);

#[inline(always)]
pub unsafe fn is_error(result: variant_WasmValue_PrintSymbol) -> bool {
    __Cr_holds_alternative_T_1345_635a5::<WasmValue, MessageTemplate, __union_0_0_WasmValue_PrintSymbol, 1>(
        &raw const result,
    )
}

#[inline(always)]
pub unsafe fn to_error(mut result: variant_WasmValue_PrintSymbol) -> MessageTemplate {
    *get_MessageTemplate_d18e(&raw mut result)
}

#[inline(always)]
pub unsafe fn to_value(mut result: variant_WasmValue_PrintSymbol) -> WasmValue {
    *__Cr_get_T_1393_641f3(&raw mut result)
}
