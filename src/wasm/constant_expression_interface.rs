// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/constant-expression-interface.cc, src/wasm/constant-expression-interface.h

use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG_SIZE, SMI_VALUE_SIZE};
use crate::lib::memory::{allocator, make_shared_2, shared_ptr};
use crate::lib::vector::vector;
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::logging::{unimplemented, unreachable, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::overflowing_math::{
    add_with_wraparound_i32, add_with_wraparound_isize, mul_with_wraparound_i32, mul_with_wraparound_isize,
    sub_with_wraparound_i32, sub_with_wraparound_isize,
};
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::Managed;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::is_wasm_null;
use crate::src::objects::pod_array::PodArrayBase;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::decoder::{Decoder, FullValidationTag};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BinOpNoValidationTag, ControlBaseFullValidationTag, DecodingMode, GlobalIndexImmediate,
    IndexImmediate, MemoryAccessImmediate, MemoryOrderImmediate, NewWithArgs, NewWithArgsIndependentHeapType,
    NewWithArgsMutrtcvoid, PcForErrorsValidate, S128Const, Simd128Immediate, StringConstImmediate,
    StructIndexImmediate, Trap, ValueBaseFullValidationTag, WasmFullDecoder,
};
use crate::src::wasm::module_instantiate::PrecreateExternal;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    CanonicalValueType, Exactness, IndependentHeapType, ModuleTypeIndex, RefTypeKind, ValueKind, ValueType,
    WASM_REF_I31, WASM_REF_STRING, WASM_S128, WASM_WAITQUEUE_REF,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_STRING_LITERALS;
use crate::src::wasm::wasm_module::{
    TypeDefinition, WasmElemSegment, WasmElemSegmentStatus, WasmFunction, WasmGlobal, WasmModule, WasmStringRefLiteral,
    WireBytesRef,
};
use crate::src::wasm::wasm_objects::{
    UnshareStringsMode, WasmArray, WasmCustomMap, WasmNull, WasmStruct, WasmTrustedInstanceData, WasmTypeInfo,
    js_to_wasm_object, wasm_to_js_object,
};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ANY_CONVERT_EXTERN, EXPR_END, EXPR_EXTERN_CONVERT_ANY, EXPR_I32_ADD, EXPR_I32_MUL, EXPR_I32_SUB, EXPR_I64_ADD,
    EXPR_I64_MUL, EXPR_I64_SUB, TrapReason, WasmOpcode,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;

/// An interface for WasmFullDecoder used to decode constant expressions.
/// This interface has two modes: only validation (when {isolate == nullptr}),
/// and code-generation (when {isolate != nullptr}). We merge two distinct
/// functionalities in one class to reduce the number of WasmFullDecoder
/// instantiations, and thus V8 binary code size.
/// In code-generation mode, the result can be retrieved with {computed_value()}
/// if {!has_error()}, or with {error()} otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpressionInterface {
    pub end_found: bool,
    pub ends_with_struct_new: bool,
    pub computed_value: WasmValue,
    pub error: MessageTemplate,
    pub module: *const WasmModule,
    pub outer_module: *mut WasmModule,
    pub isolate: *mut Isolate,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpressionInterfaceValue {
    pub base: PcForErrorsValidate,
    pub type_: ValueType,
    pub runtime_value: WasmValue,
}

impl ConstantExpressionInterfaceValue {
    #[inline]
    pub unsafe fn new_str(args: *const u8, args_2: IndependentHeapType) -> Self {
        let mut this = Self {
            base: rt::room!(PcForErrorsValidate),
            type_: rt::room!(ValueType),
            runtime_value: rt::room!(WasmValue),
        };
        *(&raw mut this as *mut ValueBaseFullValidationTag) =
            ValueBaseFullValidationTag::new(args, args_2.base.to_value_type());
        this.runtime_value = WasmValue::new();
        this
    }

    #[inline]
    pub unsafe fn new(args: *const u8, args_2: ValueType) -> Self {
        let mut this = Self {
            base: rt::room!(PcForErrorsValidate),
            type_: rt::room!(ValueType),
            runtime_value: rt::room!(WasmValue),
        };
        *(&raw mut this as *mut ValueBaseFullValidationTag) = ValueBaseFullValidationTag::new(args, args_2);
        this.runtime_value = WasmValue::new();
        this
    }

    #[inline]
    pub unsafe fn new_mutrtcvoid(args: *mut *mut rt::c_void, args_2: IndependentHeapType) -> Self {
        let mut this = Self {
            base: rt::room!(PcForErrorsValidate),
            type_: rt::room!(ValueType),
            runtime_value: rt::room!(WasmValue),
        };
        *(&raw mut this as *mut ValueBaseFullValidationTag) =
            ValueBaseFullValidationTag::new(std::ptr::null::<u8>(), args_2.base.to_value_type());
        this.runtime_value = WasmValue::new();
        this
    }
}

impl ConstantExpressionInterface {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        module: *const WasmModule,
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    ) {
        (*this).end_found = false;
        (*this).ends_with_struct_new = false;
        (*this).computed_value = WasmValue::new();
        (*this).error = MessageTemplate::None;
        (*this).module = module;
        (*this).outer_module = std::ptr::null_mut::<WasmModule>();
        (*this).isolate = isolate;
        (*this).trusted_instance_data = trusted_instance_data;
    }

    #[inline]
    pub unsafe fn new(outer_module: *mut WasmModule) -> Self {
        Self {
            end_found: false,
            ends_with_struct_new: false,
            computed_value: WasmValue::new(),
            error: MessageTemplate::None,
            module: std::ptr::null::<WasmModule>(),
            outer_module,
            isolate: std::ptr::null_mut::<Isolate>(),
            trusted_instance_data: DirectHandle::<WasmTrustedInstanceData>::new(),
        }
    }

    #[inline(always)]
    pub unsafe fn atomic_fence(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const MemoryOrderImmediate,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn atomic_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        opcode: WasmOpcode,
        args: *const ConstantExpressionInterfaceValue,
        argc: usize,
        imm: *const MemoryAccessImmediate,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn local_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        result: *mut ConstantExpressionInterfaceValue,
        imm: *const IndexImmediate,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn pop_control(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        block: *mut ControlBaseFullValidationTag<ConstantExpressionInterfaceValue>,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn trap(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        reason: TrapReason,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn computed_value(this: *const Self) -> WasmValue {
        // The value has to be initialized.
        (*this).computed_value
    }

    #[inline]
    pub unsafe fn end_found(this: *const Self) -> bool { (*this).end_found }

    #[inline]
    pub unsafe fn ends_with_struct_new(this: *const Self) -> bool { (*this).ends_with_struct_new }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { !matches!((*this).error, MessageTemplate::None) }

    #[inline]
    pub unsafe fn error(this: *const Self) -> MessageTemplate { (*this).error }

    #[inline]
    pub unsafe fn generate_value(this: *const Self) -> bool { !(*this).isolate.is_null() && !Self::has_error(this) }
}

rt::forward!(ConstantExpressionInterfaceValue as NewWithArgsIndependentHeapType: new(args: *const u8, args_2: IndependentHeapType) -> Self = Self::new_str);

impl<T: Copy, U: Copy> NewWithArgs<T, U> for ConstantExpressionInterfaceValue {
    #[inline(always)]
    unsafe fn new(args: *const u8, args_2: ValueType) -> Self { ConstantExpressionInterfaceValue::new(args, args_2) }
}

rt::forward!(ConstantExpressionInterfaceValue as NewWithArgsMutrtcvoid: new(args: *mut *mut rt::c_void, args_2: IndependentHeapType) -> Self = Self::new_mutrtcvoid);
rt::forward!(ConstantExpressionInterface as Trap<FullValidationTag, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue, ControlBaseFullValidationTag<ConstantExpressionInterfaceValue>>: trap(this: *mut Self, decoder: *mut WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>, reason: TrapReason) = Self::trap);

impl ConstantExpressionInterface {
    pub unsafe fn i32_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        result: *mut ConstantExpressionInterfaceValue,
        value: i32,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t = WasmValue::construct_from_i32(value));
                (*result).runtime_value = *t;
            }
        }
    }

    pub unsafe fn i64_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        result: *mut ConstantExpressionInterfaceValue,
        value: isize,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t = WasmValue::construct_from_isize(value));
                (*result).runtime_value = *t;
            }
        }
    }

    pub unsafe fn f32_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        result: *mut ConstantExpressionInterfaceValue,
        value: f32,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t = WasmValue::construct_from_f32(value));
                (*result).runtime_value = *t;
            }
        }
    }

    pub unsafe fn f64_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        result: *mut ConstantExpressionInterfaceValue,
        value: f64,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t = WasmValue::construct_from_f64(value));
                (*result).runtime_value = *t;
            }
        }
    }

    pub unsafe fn s128_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const Simd128Immediate,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        (*result).runtime_value =
            WasmValue::with_raw_bytes(&raw const (*imm).value as *const u8, WASM_S128.to_canonical_value_type());
    }
}

rt::forward!(ConstantExpressionInterface as S128Const<FullValidationTag, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue, ControlBaseFullValidationTag<ConstantExpressionInterfaceValue>>: s128_const(this: *mut Self, decoder: *mut WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>, imm: *const Simd128Immediate, result: *mut ConstantExpressionInterfaceValue) = Self::s128_const);

impl ConstantExpressionInterface {
    pub unsafe fn un_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        opcode: WasmOpcode,
        input: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        match opcode {
            EXPR_EXTERN_CONVERT_ANY => {
                // We should not unshare strings; otherwise we might end up with an
                // unshared string in a shared externref field. Note: for non-shared
                // anyref it is not possible to get a shared string here, because that
                // could only come from any.convert_extern, or via the JS->wasm
                // boundary; but JS strings are unshared.
                {
                    rt::local!(
                        t = WasmValue::construct_with_ref(
                            wasm_to_js_object(
                                (*this).isolate,
                                WasmValue::to_ref(&raw const (*input).runtime_value),
                                UnshareStringsMode::KeepSharedStrings
                            ),
                            CanonicalValueType::ref_maybe_null(
                                CanonicalValueType { base: (*result).type_.base },
                                (*input).type_.base.nullability()
                            )
                        )
                    );
                    (*result).runtime_value = *t;
                }
            }
            EXPR_ANY_CONVERT_EXTERN => {
                let mut error_message: *const i8 = std::ptr::null::<i8>();
                {
                    rt::local!(
                        t = WasmValue::construct_with_ref(
                            js_to_wasm_object(
                                (*this).isolate,
                                WasmValue::to_ref(&raw const (*input).runtime_value),
                                CanonicalValueType { base: (*result).type_.base },
                                &raw mut error_message
                            )
                            .to_handle_checked(),
                            CanonicalValueType::ref_maybe_null(
                                CanonicalValueType { base: (*result).type_.base },
                                (*input).type_.base.nullability()
                            )
                        )
                    );
                    (*result).runtime_value = *t;
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn bin_op(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        opcode: WasmOpcode,
        lhs: *const ConstantExpressionInterfaceValue,
        rhs: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        match opcode {
            EXPR_I32_ADD => {
                rt::local!(
                    t = WasmValue::construct_from_i32(add_with_wraparound_i32(
                        WasmValue::to_i32(&raw const (*lhs).runtime_value),
                        WasmValue::to_i32(&raw const (*rhs).runtime_value)
                    ))
                );
                (*result).runtime_value = *t;
            }
            EXPR_I32_SUB => {
                rt::local!(
                    t = WasmValue::construct_from_i32(sub_with_wraparound_i32(
                        WasmValue::to_i32(&raw const (*lhs).runtime_value),
                        WasmValue::to_i32(&raw const (*rhs).runtime_value)
                    ))
                );
                (*result).runtime_value = *t;
            }
            EXPR_I32_MUL => {
                rt::local!(
                    t = WasmValue::construct_from_i32(mul_with_wraparound_i32(
                        WasmValue::to_i32(&raw const (*lhs).runtime_value),
                        WasmValue::to_i32(&raw const (*rhs).runtime_value)
                    ))
                );
                (*result).runtime_value = *t;
            }
            EXPR_I64_ADD => {
                rt::local!(
                    t = WasmValue::construct_from_isize(add_with_wraparound_isize(
                        WasmValue::to_i64(&raw const (*lhs).runtime_value),
                        WasmValue::to_i64(&raw const (*rhs).runtime_value)
                    ))
                );
                (*result).runtime_value = *t;
            }
            EXPR_I64_SUB => {
                rt::local!(
                    t = WasmValue::construct_from_isize(sub_with_wraparound_isize(
                        WasmValue::to_i64(&raw const (*lhs).runtime_value),
                        WasmValue::to_i64(&raw const (*rhs).runtime_value)
                    ))
                );
                (*result).runtime_value = *t;
            }
            EXPR_I64_MUL => {
                rt::local!(
                    t = WasmValue::construct_from_isize(mul_with_wraparound_isize(
                        WasmValue::to_i64(&raw const (*lhs).runtime_value),
                        WasmValue::to_i64(&raw const (*rhs).runtime_value)
                    ))
                );
                (*result).runtime_value = *t;
            }
            _ => {
                unreachable!();
            }
        }
    }
}

rt::forward!(ConstantExpressionInterface as BinOpNoValidationTag<FullValidationTag, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue, ControlBaseFullValidationTag<ConstantExpressionInterfaceValue>>: bin_op(this: *mut Self, decoder: *mut WasmFullDecoder<FullValidationTag, ConstantExpressionInterface, { DecodingMode::ConstantExpression as u32 }, ConstantExpressionInterfaceValue>, opcode: WasmOpcode, lhs: *const ConstantExpressionInterfaceValue, rhs: *const ConstantExpressionInterfaceValue, result: *mut ConstantExpressionInterfaceValue) = Self::bin_op);

impl ConstantExpressionInterface {
    pub unsafe fn ref_null(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        type_: ValueType,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_handle(if type_.base.use_wasm_null() {
                        cast::<Handle<WasmNull>, Handle<Object>, Object, WasmNull>(FactoryBase::<Factory>::wasm_null(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        ))
                    } else {
                        cast::<Handle<Null>, Handle<Object>, Object, Null>(FactoryBase::<Factory>::null_value(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        ))
                    }),
                    WasmModule::canonical_type((*decoder).base.module, type_)
                )
            );
            (*result).runtime_value = *t;
        }
    }

    pub unsafe fn ref_func(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        function_index: u32,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if (*this).isolate.is_null() {
            (*vector::<WasmFunction, allocator<WasmFunction>>::index_mut(
                &raw mut (*(*this).outer_module).functions,
                function_index as usize,
            ))
            .declared = true;
            return;
        }
        if !Self::generate_value(this) {
            return;
        }
        let sig_index = (*vector::<WasmFunction, allocator<WasmFunction>>::index(
            &raw const (*(*this).module).functions,
            function_index as usize,
        ))
        .sig_index;
        let mut type_ = CanonicalValueType::ref_(
            WasmModule::canonical_type_id((*this).module, sig_index),
            SharedFlag::new(false),
            RefTypeKind::Function,
        );
        // Imported functions can be subtypes of their static import type; for
        // non-imported or exactly imported functions we can return an exact type.
        if (*decoder).base.enabled.has_custom_descriptors()
            && (function_index >= (*(*this).module).num_imported_functions
                || (*vector::<WasmFunction, allocator<WasmFunction>>::index(
                    &raw const (*(*this).module).functions,
                    function_index as usize,
                ))
                .exact)
        {
            type_ = type_.as_exact(Exactness::Exact);
        }
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            (*this).isolate,
            (*this).trusted_instance_data,
            function_index as i32,
            PrecreateExternal::OnlyInternalFunction,
        );
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle_wasm_func_ref(func_ref),
                    type_
                )
            );
            (*result).runtime_value = *t;
        }
    }

    pub unsafe fn global_get(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        result: *mut ConstantExpressionInterfaceValue,
        imm: *const GlobalIndexImmediate,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let global = vector::<WasmGlobal, allocator<WasmGlobal>>::index(
            &raw const (*(*this).module).globals,
            (*imm).base.index as usize,
        );
        (*result).runtime_value = WasmTrustedInstanceData::get_global_value(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
            (*this).isolate,
            global,
        );
    }

    pub unsafe fn get_rtt(
        this: *mut Self,
        index: ModuleTypeIndex,
        type_: *const TypeDefinition,
        descriptor: *const ConstantExpressionInterfaceValue,
    ) -> DirectHandle<Map> {
        if !TypeDefinition::has_descriptor(type_) {
            return direct_handle_tagged::<Tagged<Map>, Map>(
                cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    WasmTrustedInstanceData::managed_object_maps((*this).trusted_instance_data.arrow().arrow().arrow())
                        .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    index.base.index,
                )),
                (*this).isolate,
            );
        }
        let desc = (*descriptor).runtime_value;
        let maybe_obj = WasmValue::to_ref(&raw const desc);
        if is_wasm_null(maybe_obj.deref_object()) {
            (*this).error = MessageTemplate::WasmTrapNullDereference;
            return DirectHandle::new();
        }
        if V8_FLAGS.wasm_merged_descriptors.to_bool() {
            return DirectHandle::from_direct_handle_wasm_custom_map(cast::<
                DirectHandle<Object>,
                DirectHandle<WasmCustomMap>,
                WasmCustomMap,
                Object,
            >(maybe_obj));
        }
        direct_handle_tagged::<Tagged<Map>, Map>(
            WasmStruct::described_rtt(
                cast::<TaggedObject, Tagged<WasmStruct>, WasmStruct, Object>(maybe_obj.deref_object()).arrow(),
            ),
            (*this).isolate,
        )
    }

    pub unsafe fn struct_new(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const StructIndexImmediate,
        descriptor: *const ConstantExpressionInterfaceValue,
        args: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        // Declaratively adding a prototype is only permitted if the initializer
        // ends with struct.new[_default]. Since no control flow is allowed in
        // initializers, an 'end' instruction indicates the end of the initializer.
        // prefix, opcode
        let offset_to_next_instr = 2u32.wrapping_add((*imm).base.length) as i32;
        (*this).ends_with_struct_new =
            Decoder::lookahead(decoder as *mut Decoder, offset_to_next_instr, EXPR_END as u8);
        if !Self::generate_value(this) {
            return;
        }
        let type_ = WasmModule::type_((*this).module, (*imm).base.index);
        let struct_type = *(*type_).struct_type();
        let rtt = Self::get_rtt(this, (*imm).base.index, type_, descriptor);
        if rtt.is_null() {
            // Trap (descriptor was null).
            return;
        }
        let obj: DirectHandle<HeapObject>;
        let header_size: i32;
        if TypeDefinition::is_descriptor(type_) {
            // TODO(14616): Support shared custom descriptors.
            if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
                unimplemented!();
            }
            let first_field: DirectHandle<Object> =
                if StructTypeBase::first_field_can_be_prototype(struct_type as *const StructTypeBase) {
                    WasmValue::to_ref(&raw const (*args.add(0)).runtime_value)
                } else {
                    DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        Smi::zero(),
                        (*this).isolate,
                    ))
                };
            if V8_FLAGS.wasm_merged_descriptors.to_bool() {
                obj = DirectHandle::<HeapObject>::from_direct_handle_wasm_custom_map(
                    WasmCustomMap::allocate_uninitialized(
                        (*this).isolate,
                        (*this).trusted_instance_data,
                        (*imm).base.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmCustomMap::HEADER_SIZE;
            } else {
                obj = DirectHandle::<HeapObject>::from_direct_handle_wasm_struct(
                    WasmStruct::allocate_descriptor_uninitialized(
                        (*this).isolate,
                        (*this).trusted_instance_data,
                        (*imm).base.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmStruct::HEADER_SIZE;
            }
        } else {
            // Allocate in old space, because we expect values in globals to be
            // long-lived.
            obj = DirectHandle::<HeapObject>::from_handle_wasm_struct(Factory::new_wasm_struct_uninitialized(
                Isolate::factory((*this).isolate),
                struct_type,
                rtt,
                if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
                    AllocationType::SharedOld
                } else {
                    AllocationType::Old
                },
            ));
            header_size = WasmStruct::HEADER_SIZE;
        }
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new(obj.deref_heap_object(), (*type_).is_shared));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            let offset =
                header_size.wrapping_add(StructTypeBase::field_offset(struct_type as *const StructTypeBase, i) as i32);
            if StructType::field(struct_type, i).base.is_numeric() {
                let address = HeapObject::get_field_address(obj.arrow().arrow_heap_object().arrow(), offset) as *mut u8;
                WasmValue::copy_to(
                    &WasmValue::packed(
                        &raw const (*args.offset(i as isize)).runtime_value,
                        StructType::field(struct_type, i),
                    ),
                    address,
                );
            } else {
                let value = WasmValue::to_ref(&raw const (*args.offset(i as isize)).runtime_value).deref_object();
                <TaggedField<Object>>::store_i32::<TaggedObject>(obj.deref_heap_object(), offset, value);
                WriteBarrier::for_value_object(
                    obj.deref_heap_object(),
                    HeapObject::raw_maybe_weak_field(obj.arrow().arrow_heap_object().arrow(), offset),
                    value,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            i += 1;
        }
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle_heap_object(obj),
                    WasmModule::canonical_type(
                        (*decoder).base.module,
                        ValueType::ref_(StructIndexImmediate::heap_type(imm))
                            .as_exact_if_enabled((*decoder).base.enabled, Exactness::Exact)
                    )
                )
            );
            (*result).runtime_value = *t;
        }
    }

    pub unsafe fn string_const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const StringConstImmediate,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        const { assert!(V8_MAX_WASM_STRING_LITERALS - 0 <= Smi::MAX_VALUE as usize - 0) };
        let literal = vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::index(
            &raw const (*(*this).module).stringref_literals,
            (*imm).index as usize,
        );
        let module_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
            (*this).trusted_instance_data.arrow().arrow().arrow(),
        ));
        let string_bytes =
            module_bytes.sub_vector((*literal).source.offset() as usize, (*literal).source.end_offset() as usize);
        let string = DirectHandle::<String>::from_handle(
            Factory::new_string_from_utf8_u8(
                Isolate::factory((*this).isolate),
                string_bytes,
                Utf8Variant::Wtf8,
                AllocationType::Young,
            )
            .to_handle_checked(),
        );
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle(string),
                    WASM_REF_STRING.base.to_canonical_value_type()
                )
            );
            (*result).runtime_value = *t;
        }
    }
}

pub unsafe fn default_value_for_type(type_: ValueType, isolate: *mut Isolate, module: *const WasmModule) -> WasmValue {
    match type_.base.kind() {
        ValueKind::I32 | ValueKind::I8 | ValueKind::I16 => {
            rt::local!(v = WasmValue::construct_from_i32(0));
            *v
        }
        ValueKind::I64 => {
            rt::local!(v = WasmValue::construct_from_isize(0));
            *v
        }
        ValueKind::F16 | ValueKind::F32 => {
            rt::local!(v = WasmValue::construct_from_f32(0.0));
            *v
        }
        ValueKind::F64 => {
            rt::local!(v = WasmValue::construct_from_f64(0.0));
            *v
        }
        ValueKind::S128 => {
            rt::local!(v = WasmValue::construct_from_simd128(Simd128::new()));
            *v
        }
        ValueKind::RefNull => {
            rt::local!(
                v = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_handle(if type_.base.use_wasm_null() {
                        cast::<Handle<WasmNull>, Handle<Object>, Object, WasmNull>(FactoryBase::<Factory>::wasm_null(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ))
                    } else {
                        cast::<Handle<Null>, Handle<Object>, Object, Null>(FactoryBase::<Factory>::null_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ))
                    }),
                    WasmModule::canonical_type(module, type_)
                )
            );
            *v
        }
        ValueKind::Void | ValueKind::Ref | ValueKind::Top | ValueKind::Bottom => unreachable!(),
    }
}

impl ConstantExpressionInterface {
    pub unsafe fn struct_new_default(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const StructIndexImmediate,
        descriptor: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        // Declaratively adding a prototype is only permitted if the initializer
        // ends with struct.new[_default]. Since no control flow is allowed in
        // initializers, an 'end' instruction indicates the end of the initializer.
        // prefix, opcode
        let offset_to_next_instr = 2u32.wrapping_add((*imm).base.length) as i32;
        (*this).ends_with_struct_new =
            Decoder::lookahead(decoder as *mut Decoder, offset_to_next_instr, EXPR_END as u8);
        if !Self::generate_value(this) {
            return;
        }
        let type_ = WasmModule::type_((*this).module, (*imm).base.index);
        let struct_type = *(*type_).struct_type();
        let rtt = Self::get_rtt(this, (*imm).base.index, type_, descriptor);
        if rtt.is_null() {
            // Trap (descriptor was null).
            return;
        }
        let obj: DirectHandle<HeapObject>;
        let header_size: i32;
        if TypeDefinition::is_descriptor(type_) {
            // TODO(14616): Implement shared custom descriptors.
            if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
                unimplemented!();
            }
            let first_field = DirectHandle::<Object>::with_object_object(
                TaggedObject::from_tagged_impl(Smi::zero().base),
                (*this).isolate,
            );
            if V8_FLAGS.wasm_merged_descriptors.to_bool() {
                obj = DirectHandle::<HeapObject>::from_direct_handle_wasm_custom_map(
                    WasmCustomMap::allocate_uninitialized(
                        (*this).isolate,
                        (*this).trusted_instance_data,
                        (*imm).base.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmCustomMap::HEADER_SIZE;
            } else {
                obj = DirectHandle::<HeapObject>::from_direct_handle_wasm_struct(
                    WasmStruct::allocate_descriptor_uninitialized(
                        (*this).isolate,
                        (*this).trusted_instance_data,
                        (*imm).base.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmStruct::HEADER_SIZE;
            }
        } else {
            // Allocate in old space, because we expect values in globals to be
            // long-lived.
            obj = DirectHandle::<HeapObject>::from_handle_wasm_struct(Factory::new_wasm_struct_uninitialized(
                Isolate::factory((*this).isolate),
                struct_type,
                rtt,
                if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
                    AllocationType::SharedOld
                } else {
                    AllocationType::Old
                },
            ));
            header_size = WasmStruct::HEADER_SIZE;
        }
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new(obj.deref_heap_object(), (*type_).is_shared));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            let offset =
                header_size.wrapping_add(StructTypeBase::field_offset(struct_type as *const StructTypeBase, i) as i32);
            let ftype = StructType::field(struct_type, i);
            if ftype.base.is_numeric() {
                let address = HeapObject::get_field_address(obj.arrow().arrow_heap_object().arrow(), offset) as *mut u8;
                WasmValue::copy_to(
                    &WasmValue::packed(&default_value_for_type(ftype, (*this).isolate, (*this).module), ftype),
                    address,
                );
            } else {
                // No write barrier needed, as read-only-space objects never move.
                <TaggedField<Object>>::store_i32::<TaggedObject>(
                    obj.deref_heap_object(),
                    offset,
                    WasmValue::to_ref(&default_value_for_type(ftype, (*this).isolate, (*this).module)).deref_object(),
                );
            }
            i += 1;
        }
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle_heap_object(obj),
                    WasmModule::canonical_type(
                        (*decoder).base.module,
                        ValueType::ref_(StructIndexImmediate::heap_type(imm))
                            .as_exact_if_enabled((*decoder).base.enabled, Exactness::Exact)
                    )
                )
            );
            (*result).runtime_value = *t;
        }
    }

    pub unsafe fn array_new(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const ArrayIndexImmediate,
        length: *const ConstantExpressionInterfaceValue,
        initial_value: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        Self::array_new_impl(this, decoder, imm, length, initial_value, result, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn array_new_default(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const ArrayIndexImmediate,
        length: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let mut initial_value = ConstantExpressionInterfaceValue::new(
            Decoder::pc(decoder as *const Decoder),
            (*(*imm).array_type).element_type(),
        );
        initial_value.runtime_value =
            default_value_for_type((*(*imm).array_type).element_type(), (*this).isolate, (*decoder).base.module);
        // We can skip the write barriers because default values live in RO-space.
        Self::array_new_impl(
            this,
            decoder,
            imm,
            length,
            &raw const initial_value,
            result,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    pub unsafe fn array_new_impl(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        imm: *const ArrayIndexImmediate,
        length: *const ConstantExpressionInterfaceValue,
        initial_value: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
        write_barrier: WriteBarrierMode,
    ) {
        let rtt = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::managed_object_maps((*this).trusted_instance_data.arrow().arrow().arrow())
                    .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                (*imm).base.index.base.index,
            )),
            (*this).isolate,
        );
        if WasmValue::to_u32(&raw const (*length).runtime_value) > WasmArray::max_length((*imm).array_type) as u32 {
            (*this).error = MessageTemplate::WasmTrapArrayTooLarge;
            return;
        }
        let allocation: AllocationType = if *SharedFlag::to_bool(&raw const (*imm).shared) {
            AllocationType::SharedOld
        } else {
            AllocationType::Old
        };
        let obj = Factory::new_wasm_array(
            Isolate::factory((*this).isolate),
            (*(*imm).array_type).element_type(),
            WasmValue::to_u32(&raw const (*length).runtime_value),
            (*initial_value).runtime_value,
            rtt,
            allocation,
            write_barrier,
        );
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle_wasm_array(obj),
                    WasmModule::canonical_type(
                        (*decoder).base.module,
                        ValueType::ref_(ArrayIndexImmediate::heap_type(imm))
                            .as_exact_if_enabled((*decoder).base.enabled, Exactness::Exact)
                    )
                )
            );
            (*result).runtime_value = *t;
        }
    }

    pub unsafe fn array_new_fixed(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        array_imm: *const ArrayIndexImmediate,
        length_imm: *const IndexImmediate,
        elements: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let rtt = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::managed_object_maps((*this).trusted_instance_data.arrow().arrow().arrow())
                    .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                (*array_imm).base.index.base.index,
            )),
            (*this).isolate,
        );
        let element_values = Zone::allocate_vector::<WasmValue>((*decoder).base.zone, (*length_imm).index as usize);
        let mut i: usize = 0;
        while i < (*length_imm).index as usize {
            *element_values.index(i) = (*elements.add(i)).runtime_value;
            i += 1;
        }
        let allocation: AllocationType = if *SharedFlag::to_bool(&raw const (*array_imm).shared) {
            AllocationType::SharedOld
        } else {
            AllocationType::Old
        };
        let obj = Factory::new_wasm_array_from_elements(
            Isolate::factory((*this).isolate),
            (*array_imm).array_type,
            element_values,
            rtt,
            allocation,
        );
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new(obj.deref().base, (*array_imm).shared));
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle_wasm_array(obj),
                    WasmModule::canonical_type(
                        (*decoder).base.module,
                        ValueType::ref_(ArrayIndexImmediate::heap_type(array_imm))
                            .as_exact_if_enabled((*decoder).base.enabled, Exactness::Exact)
                    )
                )
            );
            (*result).runtime_value = *t;
        }
    }

    /// TODO(14034): These expressions are non-constant for now. There are plans to
    /// make them constant in the future, so we retain the required infrastructure
    /// here.
    pub unsafe fn array_new_segment(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        array_imm: *const ArrayIndexImmediate,
        segment_imm: *const IndexImmediate,
        offset_value: *const ConstantExpressionInterfaceValue,
        length_value: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let rtt = DirectHandle::<Map>::with_object(
            cast::<TaggedObject, Tagged<Map>, Map, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                WasmTrustedInstanceData::managed_object_maps((*this).trusted_instance_data.arrow().arrow().arrow())
                    .arrow() as *const TaggedArrayBase<FixedArray, Object>,
                (*array_imm).base.index.base.index,
            )),
            (*this).isolate,
        );
        let length = WasmValue::to_u32(&raw const (*length_value).runtime_value);
        let offset = WasmValue::to_u32(&raw const (*offset_value).runtime_value);
        if length > WasmArray::max_length((*array_imm).array_type) as u32 {
            (*this).error = MessageTemplate::WasmTrapArrayTooLarge;
            return;
        }
        let element_type = WasmTypeInfo::element_type(Map::wasm_type_info(rtt.arrow().arrow().arrow()).arrow());
        let result_type = WasmTypeInfo::type_(Map::wasm_type_info(rtt.arrow().arrow().arrow()).arrow())
            .as_exact_if_enabled((*decoder).base.enabled, Exactness::Exact);
        let allocation: AllocationType = if *SharedFlag::to_bool(&raw const (*array_imm).shared) {
            AllocationType::SharedOld
        } else {
            AllocationType::Old
        };
        if element_type.base.is_numeric() {
            let length_in_bytes =
                length.wrapping_mul((*(*array_imm).array_type).element_type().base.value_kind_size() as u32);
            let segment_source = PodArrayBase::<WireBytesRef, TrustedByteArray>::get(
                WasmTrustedInstanceData::data_segments((*this).trusted_instance_data.arrow().arrow().arrow()).arrow()
                    as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
                (*segment_imm).index,
            );
            if !is_in_bounds_u32(offset, length_in_bytes, segment_source.length()) {
                (*this).error = MessageTemplate::WasmTrapDataSegmentOutOfBounds;
                return;
            }
            let source = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
                (*this).trusted_instance_data.arrow().arrow().arrow(),
            ))
            .add(offset as usize);
            let array_value = Factory::new_wasm_array_from_memory(
                Isolate::factory((*this).isolate),
                length,
                rtt,
                allocation,
                element_type,
                source,
            );
            let _publish_guard =
                rt::scoped(SharedObjectConditionalSafePublishGuard::new(array_value.deref().base, (*array_imm).shared));
            {
                rt::local!(
                    t = WasmValue::construct_with_ref(
                        DirectHandle::<Object>::from_direct_handle_wasm_array(array_value),
                        result_type
                    )
                );
                (*result).runtime_value = *t;
            }
        } else {
            let elem_segment = vector::<WasmElemSegment, allocator<WasmElemSegment>>::index(
                &raw const (*(*decoder).base.module).elem_segments,
                (*segment_imm).index as usize,
            );
            // A constant expression should not observe if a passive segment_source is
            // dropped. However, it should consider active and declarative segments as
            // empty.
            if !is_in_bounds_usize(
                offset as usize,
                length as usize,
                if matches!((*elem_segment).status, WasmElemSegmentStatus::StatusPassive) {
                    (*elem_segment).element_count
                } else {
                    0u32
                } as usize,
            ) {
                (*this).error = MessageTemplate::WasmTrapElementSegmentOutOfBounds;
                return;
            }
            let array_object = Factory::new_wasm_array_from_element_segment(
                Isolate::factory((*this).isolate),
                (*this).trusted_instance_data,
                (*segment_imm).index,
                offset,
                length,
                rtt,
                allocation,
                element_type,
            );
            if is_smi_object(array_object.deref_object()) {
                // A smi result stands for an error code.
                (*this).error = MessageTemplate::from_raw(
                    cast::<TaggedObject, TaggedSmi, Smi, Object>(array_object.deref_object()).value(),
                );
            } else {
                let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                    cast::<TaggedObject, Tagged<WasmArray>, WasmArray, Object>(array_object.deref_object()).base,
                    (*array_imm).shared,
                ));
                {
                    rt::local!(t = WasmValue::construct_with_ref(array_object, result_type));
                    (*result).runtime_value = *t;
                }
            }
        }
    }

    pub unsafe fn ref_i31(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        input: *const ConstantExpressionInterfaceValue,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let raw = WasmValue::to_i32(&raw const (*input).runtime_value) as usize;
        // We have to craft the Smi manually because we accept out-of-bounds inputs.
        // For 32-bit Smi builds, set the topmost bit to sign-extend the second bit.
        // This way, interpretation in JS (if this value escapes there) will be the
        // same as i31.get_s.
        const { assert!(((SMI_VALUE_SIZE == 31) as i32 ^ (SMI_VALUE_SIZE == 32) as i32) == 1) };
        let shifted = (raw << (SMI_TAG_SIZE + SMI_SHIFT_SIZE)) as isize;
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged::<TaggedSmi, Smi>(
                        TaggedSmi::with_ptr(shifted as usize),
                        (*this).isolate
                    )),
                    WASM_REF_I31.base.to_canonical_value_type()
                )
            );
            (*result).runtime_value = *t;
        }
    }

    pub unsafe fn waitqueue_new(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        result: *mut ConstantExpressionInterfaceValue,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        // Memory fence is implemented in Managed<>::from.
        rt::scoped!(shared_ptr<FutexManagedObjectWaitList>, ptr = make_shared_2::<FutexManagedObjectWaitList>());
        let managed = Managed::<FutexManagedObjectWaitList>::from(
            (*this).isolate,
            size_of::<FutexManagedObjectWaitList>(),
            <shared_ptr<FutexManagedObjectWaitList>>::new_copy(ptr),
            AllocationType::SharedOld,
        );
        {
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::<Object>::from_direct_handle_futex_managed_object_wait_list(managed),
                    WASM_WAITQUEUE_REF.as_non_null().base.to_canonical_value_type()
                )
            );
            (*result).runtime_value = *t;
        }
    }

    pub unsafe fn do_return(
        this: *mut Self,
        decoder: *mut WasmFullDecoder<
            FullValidationTag,
            Self,
            { DecodingMode::ConstantExpression as u32 },
            ConstantExpressionInterfaceValue,
        >,
        p2: u32,
    ) {
        (*this).end_found = true;
        // End decoding on "end". Note: We need this because we do not know the length
        // of a constant expression while decoding it.
        Decoder::set_end(decoder as *mut Decoder, Decoder::pc(decoder as *const Decoder).add(1));
        if Self::generate_value(this) {
            (*this).computed_value = (*<WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >>::stack_value(decoder, 1))
            .runtime_value;
        }
    }
}
