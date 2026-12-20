// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/constant-expression.cc, src/wasm/constant-expression.h

use crate::lib::variant::{ImplWasmValueMessageTemplate, get_2, holds_alternative, variant_2};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_30, BitFieldConstantExpressionKind, BitFieldU32_0_30_2, BitFieldU32_0_32,
    BitFieldU32_30_30,
};
use crate::src::base::logging::unreachable;
use crate::src::codegen::signature::{FixedSizeSignature0, FixedSizeSignature0ValueType1, Signature};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterface;
use crate::src::wasm::function_body_decoder::FunctionBody;
use crate::src::wasm::function_body_decoder_impl::WasmFullDecoderConstantExpressionInterface;
use crate::src::wasm::module_instantiate::PrecreateExternal;
use crate::src::wasm::value_type::{HeapType, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_MODULE_SIZE;
use crate::src::wasm::wasm_module::{WasmModule, WireBytesRef};
use crate::src::wasm::wasm_objects::{WasmNull, WasmTrustedInstanceData};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;

/// A representation of a constant expression. The most common expression types
/// are hard-coded, while the rest are represented as a {WireBytesRef}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpression {
    pub bit_field: usize,
}
// Make sure we reserve enough bits for a {WireBytesRef}'s length and offset.
const _: () = assert!(V8_MAX_WASM_MODULE_SIZE <= BitFieldU32_30_30::MAX + 1);
const _: () = assert!(V8_MAX_WASM_MODULE_SIZE <= BitFieldU32_0_30_2::MAX + 1);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstantExpressionKind {
    Empty,
    I32Const,
    RefNull,
    RefFunc,
    WireBytesRef,
}

impl ConstantExpressionKind {
    pub const LastKind: Self = Self::WireBytesRef;
}

impl ConstantExpressionKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn kind(number: i32) -> Self {
        if !matches!(number, 0..=4) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ConstantExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { bit_field: 0 } }

    #[inline]
    pub unsafe fn i32_const(value: i32) -> Self {
        Self::with_bit_field(
            BitFieldU32_0_32::encode_2::<{ BIT_FIELD_SHIFT_0 }>(value as u32)
                | BitFieldConstantExpressionKind::encode_constant_expression_kind(ConstantExpressionKind::I32Const),
        )
    }

    #[inline]
    pub unsafe fn ref_func(index: u32) -> Self {
        Self::with_bit_field(
            BitFieldU32_0_32::encode_2::<{ BIT_FIELD_SHIFT_0 }>(index)
                | BitFieldConstantExpressionKind::encode_constant_expression_kind(ConstantExpressionKind::RefFunc),
        )
    }

    #[inline]
    pub unsafe fn ref_null(type_: HeapType) -> Self {
        Self::with_bit_field(
            BitFieldU32_0_32::encode_2::<{ BIT_FIELD_SHIFT_0 }>(type_.base.raw_bit_field())
                | BitFieldConstantExpressionKind::encode_constant_expression_kind(ConstantExpressionKind::RefNull),
        )
    }

    #[inline]
    pub unsafe fn wire_bytes(offset: u32, length: u32) -> Self {
        Self::with_bit_field(
            BitFieldU32_0_30_2::encode_u32_3::<{ BitFieldU32_0_30_2::MAX }, { BIT_FIELD_SHIFT_0 }>(offset)
                | BitFieldU32_30_30::encode_u32_3::<{ BitFieldU32_30_30::MAX }, { BIT_FIELD_SHIFT_30 }>(length)
                | BitFieldConstantExpressionKind::encode_constant_expression_kind(ConstantExpressionKind::WireBytesRef),
        )
    }

    #[inline]
    pub unsafe fn kind(self) -> ConstantExpressionKind {
        BitFieldConstantExpressionKind::decode_constant_expression_kind(self.bit_field)
    }

    #[inline]
    pub unsafe fn is_set(self) -> bool { !matches!(self.kind(), ConstantExpressionKind::Empty) }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitFieldU32_0_32::decode_usize_4::<{ BitFieldU32_0_32::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn type_(self) -> HeapType {
        HeapType::from_bits(BitFieldU32_0_32::decode_usize_4::<{ BitFieldU32_0_32::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            self.bit_field,
        ))
    }

    #[inline]
    pub unsafe fn i32_value(self) -> i32 {
        BitFieldU32_0_32::decode_usize_4::<{ BitFieldU32_0_32::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(self.bit_field) as i32
    }

    #[inline]
    pub unsafe fn with_bit_field(bit_field: usize) -> Self { Self { bit_field } }
}

// We want to keep {ConstantExpression} small to reduce memory usage during
// compilation/instantiation.
const _: () = assert!(size_of::<ConstantExpression>() <= 8);

#[inline(always)]
pub unsafe fn is_error(result: variant_2<WasmValue, MessageTemplate>) -> bool {
    holds_alternative::<variant_2<WasmValue, MessageTemplate>, 1>(&raw const result)
}

#[inline(always)]
pub unsafe fn to_error(mut result: variant_2<WasmValue, MessageTemplate>) -> MessageTemplate {
    *get_2::<variant_2<WasmValue, MessageTemplate>, MessageTemplate, 1, *mut ImplWasmValueMessageTemplate>(
        &raw mut result,
    )
}

#[inline(always)]
pub unsafe fn to_value(mut result: variant_2<WasmValue, MessageTemplate>) -> WasmValue {
    *get_2::<variant_2<WasmValue, MessageTemplate>, WasmValue, 0, *mut ImplWasmValueMessageTemplate>(&raw mut result)
}

impl ConstantExpression {
    pub unsafe fn wire_bytes_ref(this: *const Self) -> WireBytesRef {
        WireBytesRef::with_offset(
            BitFieldU32_0_30_2::decode_usize_4::<{ BitFieldU32_0_30_2::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
                (*this).bit_field,
            ),
            BitFieldU32_30_30::decode_usize_4::<{ BitFieldU32_30_30::MASK_U32 }, { BIT_FIELD_SHIFT_30 }>(
                (*this).bit_field,
            ),
        )
    }
}

/// Evaluates a constant expression.
/// Returns a {WasmValue} if the evaluation succeeds, or an error as a
/// {MessageTemplate} if it fails.
/// Resets {zone} so make sure it contains no useful data.
pub unsafe fn evaluate_constant_expression(
    zone: *mut Zone,
    expr: ConstantExpression,
    expected: ValueType,
    mut module: *const WasmModule,
    mut isolate: *mut Isolate,
    mut trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
) -> variant_2<WasmValue, MessageTemplate> {
    match expr.kind() {
        ConstantExpressionKind::Empty => unreachable!(),
        ConstantExpressionKind::I32Const => {
            rt::local!(t = WasmValue::construct_from_i32(expr.i32_value()));
            <variant_2<WasmValue, MessageTemplate>>::from_wasm_value_move(t)
        }
        ConstantExpressionKind::RefNull => {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_handle(if expected.base.use_wasm_null() {
                        cast::<Handle<WasmNull>, Handle<Object>, Object, WasmNull>(FactoryBase::<Factory>::wasm_null(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ))
                    } else {
                        cast::<Handle<Null>, Handle<Object>, Object, Null>(FactoryBase::<Factory>::null_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ))
                    }),
                    WasmModule::canonical_type(module, ValueType::ref_null(expr.type_()))
                )
            );
            <variant_2<WasmValue, MessageTemplate>>::from_wasm_value_move(t)
        }
        ConstantExpressionKind::RefFunc => {
            let index = expr.index();
            let value = WasmTrustedInstanceData::get_or_create_func_ref(
                isolate,
                trusted_instance_data,
                index as i32,
                PrecreateExternal::OnlyInternalFunction,
            );
            {
                rt::local!(
                    t = WasmValue::construct_with_ref(
                        DirectHandle::<Object>::from_direct_handle_wasm_func_ref(value),
                        WasmModule::canonical_type(module, expected)
                    )
                );
                <variant_2<WasmValue, MessageTemplate>>::from_wasm_value_move(t)
            }
        }
        ConstantExpressionKind::WireBytesRef => {
            let ref_ = ConstantExpression::wire_bytes_ref(&raw const expr);
            let module_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
                trusted_instance_data.arrow().arrow().arrow(),
            ));
            let start = module_bytes.begin().offset(ref_.offset() as isize);
            let end = module_bytes.begin().offset(ref_.end_offset() as isize);
            let mut sig = rt::room!(FixedSizeSignature0ValueType1);
            FixedSizeSignature0::<ValueType>::returns(&raw mut sig, expected);
            let body = FunctionBody::new(&raw mut sig as *const Signature<ValueType>, ref_.offset(), start, end);
            let mut detected = WasmDetectedFeatures::new();
            let result: variant_2<WasmValue, MessageTemplate> = {
                // We need a scope for the decoder because its destructor resets some
                // Zone elements, which has to be done before we reset the Zone
                // afterwards.
                // We use FullValidationTag so we do not have to create another template
                // instance of WasmFullDecoder, which would cost us >50Kb binary code
                // size.
                rt::object!(
                    decoder = WasmFullDecoderConstantExpressionInterface::construct(
                        zone,
                        module,
                        WasmEnabledFeatures::all(),
                        &raw mut detected,
                        &raw const body,
                        &raw mut module,
                        &raw mut isolate,
                        &raw mut trusted_instance_data
                    )
                );
                WasmFullDecoderConstantExpressionInterface::decode_function_body_constant_expression_interface(decoder);
                if ConstantExpressionInterface::has_error(WasmFullDecoderConstantExpressionInterface::interface(
                    decoder,
                )) {
                    <variant_2<WasmValue, MessageTemplate>>::new(ConstantExpressionInterface::error(
                        WasmFullDecoderConstantExpressionInterface::interface(decoder),
                    ))
                } else {
                    <variant_2<WasmValue, MessageTemplate>>::from_wasm_value_move(
                        &mut ConstantExpressionInterface::computed_value(
                            WasmFullDecoderConstantExpressionInterface::interface(decoder),
                        ),
                    )
                }
            };
            Zone::reset(zone);
            result
        }
    }
}
