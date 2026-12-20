// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/constant-expression.cc, src/wasm/constant-expression.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::variant::{
    get_MessageTemplate_d18e, get_WasmValue_7ef3, holds_alternative_MessageTemplate_5c34,
    variant_WasmValue_MessageTemplate,
};
use crate::src::base::bit_field::{
    BitField_Kind_60_3_usize, BitField_u32_0_30_usize, BitField_u32_0_32_usize, BitField_u32_30_30_usize,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::signature::{FixedSizeSignature_ValueType, FixedSizeSignature_ValueType_1, FunctionSig};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Object, DirectHandle_WasmTrustedInstanceData};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_Object_Null_Handle, Cast_Object_WasmNull_Handle};
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoder_a2bc;
use crate::src::wasm::module_instantiate::kOnlyInternalFunction;
use crate::src::wasm::value_type::{HeapType, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{WasmModule, WireBytesRef};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;

impl ConstantExpression {
    pub unsafe fn wire_bytes_ref(this: *const Self) -> WireBytesRef {
        WireBytesRef::new_u32(
            BitField_u32_0_30_usize::decode((*this).bit_field_),
            BitField_u32_30_30_usize::decode((*this).bit_field_),
        )
    }
}

pub unsafe fn EvaluateConstantExpression(
    zone: *mut Zone,
    expr: ConstantExpression,
    expected: ValueType,
    mut module: *const WasmModule,
    mut isolate: *mut Isolate,
    mut trusted_instance_data: DirectHandle_WasmTrustedInstanceData,
) -> variant_WasmValue_MessageTemplate {
    match expr.kind() {
        constant_expression_kind::kEmpty => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        constant_expression_kind::kI32Const => {
            return {
                rt::large!(t_1, WasmValue);
                WasmValue::ctor_i32(t_1, expr.i32_value());
                variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(t_1)
            };
        }
        constant_expression_kind::kRefNull => {
            return {
                rt::large!(t_2, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    t_2,
                    DirectHandle_Object::new_Object(if expected.base.use_wasm_null() {
                        Cast_Object_WasmNull_Handle(
                            FactoryBase_Factory::wasm_null(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                            SourceLocation::CurrentIfDebug(),
                        )
                    } else {
                        Cast_Object_Null_Handle(
                            FactoryBase_Factory::null_value(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                            SourceLocation::CurrentIfDebug(),
                        )
                    }),
                    WasmModule::canonical_type(module, ValueType::RefNull(expr.type_())),
                );
                variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(t_2)
            };
        }
        constant_expression_kind::kRefFunc => {
            let index: u32 = expr.index();
            let value = WasmTrustedInstanceData::GetOrCreateFuncRef(
                isolate,
                trusted_instance_data,
                index as i32,
                kOnlyInternalFunction,
            );
            return {
                rt::large!(t_3, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    t_3,
                    DirectHandle_Object::new_WasmFuncRef(value),
                    WasmModule::canonical_type(module, expected),
                );
                variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(t_3)
            };
        }
        constant_expression_kind::kWireBytesRef => {
            let ref_ = ConstantExpression::wire_bytes_ref(&raw const expr);
            let module_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
                trusted_instance_data.op_arrow().op_arrow().op_arrow(),
            ));
            let start: *const u8 = module_bytes.begin().offset(ref_.offset() as isize);
            let end: *const u8 = module_bytes.begin().offset(ref_.end_offset() as isize);
            let mut sig = rt::room!(FixedSizeSignature_ValueType_1);
            FixedSizeSignature_ValueType::Returns_ValueType(&raw mut sig, expected);
            let body = FunctionBody::new(&raw mut sig as *const FunctionSig, ref_.offset(), start, end);
            let mut detected = WasmDetectedFeatures::new();
            let mut result = variant_WasmValue_MessageTemplate::new_WasmValue_0();
            {
                // We need a scope for the decoder because its destructor resets some
                // Zone elements, which has to be done before we reset the Zone
                // afterwards.
                // We use FullValidationTag so we do not have to create another template
                // instance of WasmFullDecoder, which would cost us >50Kb binary code
                // size.
                rt::large!(decoder, WasmFullDecoder_a2bc);
                WasmFullDecoder_a2bc::ctor_5849(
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
                WasmFullDecoder_a2bc::DecodeFunctionBody(decoder);
                {
                    let mut t_4 = rt::room!(WasmValue);
                    result = if ConstantExpressionInterface::has_error(WasmFullDecoder_a2bc::interface(decoder)) {
                        variant_WasmValue_MessageTemplate::new_MessageTemplate_c7e9(ConstantExpressionInterface::error(
                            WasmFullDecoder_a2bc::interface(decoder),
                        ))
                    } else {
                        t_4 = ConstantExpressionInterface::computed_value(WasmFullDecoder_a2bc::interface(decoder));
                        variant_WasmValue_MessageTemplate::new_WasmValue_0_0_0_WasmValue_0_0(&raw mut t_4)
                    };
                }
            }
            Zone::Reset(zone);
            return result;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// A representation of a constant expression. The most common expression types
// are hard-coded, while the rest are represented as a {WireBytesRef}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpression {
    pub bit_field_: usize,
}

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
            BitField_u32_0_32_usize::encode(value as u32)
                | BitField_Kind_60_3_usize::encode(constant_expression_kind::kI32Const),
        )
    }

    #[inline]
    pub unsafe fn RefFunc(index: u32) -> Self {
        Self::new_usize(
            BitField_u32_0_32_usize::encode(index)
                | BitField_Kind_60_3_usize::encode(constant_expression_kind::kRefFunc),
        )
    }

    #[inline]
    pub unsafe fn RefNull(type_: HeapType) -> Self {
        Self::new_usize(
            BitField_u32_0_32_usize::encode(type_.base.raw_bit_field())
                | BitField_Kind_60_3_usize::encode(constant_expression_kind::kRefNull),
        )
    }

    #[inline]
    pub unsafe fn WireBytes(offset: u32, length: u32) -> Self {
        Self::new_usize(
            BitField_u32_0_30_usize::encode(offset)
                | BitField_u32_30_30_usize::encode(length)
                | BitField_Kind_60_3_usize::encode(constant_expression_kind::kWireBytesRef),
        )
    }

    #[inline]
    pub unsafe fn kind(self) -> ConstantExpression_Kind { BitField_Kind_60_3_usize::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn is_set(self) -> bool { self.kind() != constant_expression_kind::kEmpty }

    #[inline]
    pub unsafe fn index(self) -> u32 { BitField_u32_0_32_usize::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn type_(self) -> HeapType { HeapType::FromBits(BitField_u32_0_32_usize::decode(self.bit_field_)) }

    #[inline]
    pub unsafe fn i32_value(self) -> i32 { BitField_u32_0_32_usize::decode(self.bit_field_) as i32 }

    #[inline]
    pub unsafe fn new_usize(bit_field: usize) -> Self { Self { bit_field_: bit_field } }
}

#[inline(always)]
pub unsafe fn is_error(result: variant_WasmValue_MessageTemplate) -> bool {
    holds_alternative_MessageTemplate_5c34(&raw const result)
}

#[inline(always)]
pub unsafe fn to_error(mut result: variant_WasmValue_MessageTemplate) -> MessageTemplate {
    *get_MessageTemplate_d18e(&raw mut result)
}

#[inline(always)]
pub unsafe fn to_value(mut result: variant_WasmValue_MessageTemplate) -> WasmValue {
    *get_WasmValue_7ef3(&raw mut result)
}
