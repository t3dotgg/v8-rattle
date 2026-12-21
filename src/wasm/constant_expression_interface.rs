// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/constant-expression-interface.cc, src/wasm/constant-expression-interface.h

use crate::include::v8_internal::{SMI_SHIFT_SIZE, SMI_TAG_SIZE, SMI_VALUE_SIZE};
use crate::lib::memory::{make_shared, shared_ptr};
use crate::src::base::bounds::{is_in_bounds_u32, is_in_bounds_usize};
use crate::src::base::logging::{unimplemented, unreachable, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::overflowing_math::{
    add_with_wraparound, add_with_wraparound_isize, mul_with_wraparound_i32, mul_with_wraparound_isize,
    sub_with_wraparound_i32, sub_with_wraparound_isize,
};
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::Managed;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, SharedObjectConditionalSafePublishGuard, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::is_wasm_null;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedField;
use crate::src::strings::unicode::Utf8Variant;
use crate::src::wasm::decoder::FullValidationTag;
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, ControlBaseFullValidationTag, DecodingMode, GlobalIndexImmediate, IndexImmediate,
    MemoryAccessImmediate, MemoryOrderImmediate, NewWithArgs, NewWithArgsPtrrtcvoid, NewWithArgsValueType,
    PcForErrorsValidate, Simd128Immediate, StringConstImmediate, StructIndexImmediate, ValueBaseFullValidationTag,
    WasmFullDecoder,
};
use crate::src::wasm::module_instantiate::PrecreateExternal;
use crate::src::wasm::value_type::{
    CanonicalValueType, Exactness, IndependentHeapType, ModuleTypeIndex, RefTypeKind, ValueKind, ValueType,
    WASM_REF_I31, WASM_REF_STRING, WASM_S128, WASM_WAITQUEUE_REF,
};
use crate::src::wasm::wasm_limits::V8_MAX_WASM_STRING_LITERALS;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmElemSegmentStatus, WasmModule};
use crate::src::wasm::wasm_objects::{
    UnshareStringsMode, WasmArray, WasmCustomMap, WasmNull, WasmStruct, WasmTrustedInstanceData, js_to_wasm_object,
    wasm_to_js_object,
};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ANY_CONVERT_EXTERN, EXPR_END, EXPR_EXTERN_CONVERT_ANY, EXPR_I32_ADD, EXPR_I32_MUL, EXPR_I32_SUB, EXPR_I64_ADD,
    EXPR_I64_MUL, EXPR_I64_SUB, TrapReason, WasmOpcode,
};
use crate::src::wasm::wasm_value::WasmValue;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_wasm_custom_map, src::objects::heap_object::is_wasm_struct,
    src::wasm::value_type::WASM_VOID,
};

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
    pub module: Ptr<WasmModule>,
    pub outer_module: Ptr<WasmModule>,
    pub isolate: Ptr<Isolate>,
    pub trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpressionInterfaceValue {
    pub base: PcForErrorsValidate,
    pub type_: ValueType,
    pub runtime_value: WasmValue,
}

rt::derives!(ConstantExpressionInterfaceValue, base: PcForErrorsValidate);

impl ConstantExpressionInterfaceValue {
    #[inline]
    pub unsafe fn new_str(args: Ptr<u8>, args_2: IndependentHeapType) -> Self {
        let mut this = Self {
            base: rt::room!(PcForErrorsValidate),
            type_: rt::room!(ValueType),
            runtime_value: rt::room!(WasmValue),
        };
        *this.p().cast::<ValueBaseFullValidationTag>().m() =
            ValueBaseFullValidationTag::new(args, args_2.to_value_type());
        this.runtime_value = WasmValue::new();
        this
    }

    #[inline]
    pub unsafe fn new(args: Ptr<u8>, args_2: ValueType) -> Self {
        let mut this = Self {
            base: rt::room!(PcForErrorsValidate),
            type_: rt::room!(ValueType),
            runtime_value: rt::room!(WasmValue),
        };
        *this.p().cast::<ValueBaseFullValidationTag>().m() = ValueBaseFullValidationTag::new(args, args_2);
        this.runtime_value = WasmValue::new();
        this
    }

    #[inline]
    pub unsafe fn new_ptrrtcvoid(args: Ptr<Ptr<rt::c_void>>, args_2: IndependentHeapType) -> Self {
        let mut this = Self {
            base: rt::room!(PcForErrorsValidate),
            type_: rt::room!(ValueType),
            runtime_value: rt::room!(WasmValue),
        };
        *this.p().cast::<ValueBaseFullValidationTag>().m() =
            ValueBaseFullValidationTag::new(Ptr::null(), args_2.to_value_type());
        this.runtime_value = WasmValue::new();
        this
    }
}

impl ConstantExpressionInterface {
    #[inline]
    pub unsafe fn construct(
        &self,
        module: Ptr<WasmModule>,
        isolate: Ptr<Isolate>,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    ) {
        self.m().end_found = false;
        self.m().ends_with_struct_new = false;
        self.m().computed_value = WasmValue::new();
        self.m().error = MessageTemplate::None;
        self.m().module = module;
        self.m().outer_module = Ptr::null();
        self.m().isolate = isolate;
        self.m().trusted_instance_data = trusted_instance_data;
        rt::dcheck!(!isolate.is_null());
    }

    #[inline]
    pub unsafe fn new(outer_module: Ptr<WasmModule>) -> Self {
        Self {
            end_found: false,
            ends_with_struct_new: false,
            computed_value: WasmValue::new(),
            error: MessageTemplate::None,
            module: Ptr::null(),
            outer_module,
            isolate: Ptr::null(),
            trusted_instance_data: DirectHandle::new(),
        }
    }

    #[inline(always)]
    pub unsafe fn atomic_fence(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<MemoryOrderImmediate>,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn atomic_op(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        opcode: WasmOpcode,
        args: Ptr<ConstantExpressionInterfaceValue>,
        argc: usize,
        imm: Ptr<MemoryAccessImmediate>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn local_get(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        result: Ptr<ConstantExpressionInterfaceValue>,
        imm: Ptr<IndexImmediate>,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn pop_control(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        block: Ptr<ControlBaseFullValidationTag<ConstantExpressionInterfaceValue>>,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn trap(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        reason: TrapReason,
    ) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn computed_value(&self) -> WasmValue {
        rt::dcheck!(self.generate_value());
        // The value has to be initialized.
        rt::dcheck!(!WASM_VOID.base.eq_canonical_value_type(self.computed_value.type_()));
        self.computed_value
    }

    #[inline]
    pub unsafe fn end_found(&self) -> bool { self.end_found }

    #[inline]
    pub unsafe fn ends_with_struct_new(&self) -> bool { self.ends_with_struct_new }

    #[inline]
    pub unsafe fn has_error(&self) -> bool { !matches!(self.error, MessageTemplate::None) }

    #[inline]
    // DCHECK(has_error());
    // DCHECK_EQ(computed_value.type(), WASM_VOID);
    pub unsafe fn error(&self) -> MessageTemplate { self.error }

    #[inline]
    pub unsafe fn generate_value(&self) -> bool { !self.isolate.is_null() && !self.has_error() }
}

rt::forward!(ConstantExpressionInterfaceValue as NewWithArgs: new(args: Ptr<u8>, args_2: IndependentHeapType) -> Self = Self::new_str);

impl<T: Copy, U: Copy> NewWithArgsValueType<Ptr<T>, U> for ConstantExpressionInterfaceValue {
    #[inline(always)]
    unsafe fn new(args: Ptr<u8>, args_2: ValueType) -> Self { ConstantExpressionInterfaceValue::new(args, args_2) }
}

rt::forward!(ConstantExpressionInterfaceValue as NewWithArgsPtrrtcvoid: new(args: Ptr<Ptr<rt::c_void>>, args_2: IndependentHeapType) -> Self = Self::new_ptrrtcvoid);

impl ConstantExpressionInterface {
    pub unsafe fn i32_const(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        result: Ptr<ConstantExpressionInterfaceValue>,
        value: i32,
    ) {
        if self.generate_value() {
            rt::local!(t = WasmValue::construct_from_i32(value));
            result.m().runtime_value = *t;
        }
    }

    pub unsafe fn i64_const(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        result: Ptr<ConstantExpressionInterfaceValue>,
        value: isize,
    ) {
        if self.generate_value() {
            rt::local!(t = WasmValue::construct_from_isize(value));
            result.m().runtime_value = *t;
        }
    }

    pub unsafe fn f32_const(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        result: Ptr<ConstantExpressionInterfaceValue>,
        value: f32,
    ) {
        if self.generate_value() {
            rt::local!(t = WasmValue::construct_from_f32(value));
            result.m().runtime_value = *t;
        }
    }

    pub unsafe fn f64_const(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        result: Ptr<ConstantExpressionInterfaceValue>,
        value: f64,
    ) {
        if self.generate_value() {
            rt::local!(t = WasmValue::construct_from_f64(value));
            result.m().runtime_value = *t;
        }
    }

    pub unsafe fn s128_const(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<Simd128Immediate>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        result.m().runtime_value = WasmValue::with_raw_bytes(imm.value.p().cast(), WASM_S128.to_canonical_value_type());
    }

    pub unsafe fn un_op(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        opcode: WasmOpcode,
        input: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        match opcode {
            EXPR_EXTERN_CONVERT_ANY => {
                // We should not unshare strings; otherwise we might end up with an
                // unshared string in a shared externref field. Note: for non-shared
                // anyref it is not possible to get a shared string here, because that
                // could only come from any.convert_extern, or via the JS->wasm
                // boundary; but JS strings are unshared.
                rt::local!(
                    t = WasmValue::construct_with_ref(
                        wasm_to_js_object(
                            self.isolate,
                            input.runtime_value.to_ref(),
                            UnshareStringsMode::KeepSharedStrings
                        ),
                        CanonicalValueType::ref_maybe_null(
                            CanonicalValueType { base: result.type_.base },
                            input.type_.nullability()
                        )
                    )
                );
                result.m().runtime_value = *t;
            }
            EXPR_ANY_CONVERT_EXTERN => {
                let mut error_message: Ptr<i8> = Ptr::null();
                rt::local!(
                    t = WasmValue::construct_with_ref(
                        js_to_wasm_object(
                            self.isolate,
                            input.runtime_value.to_ref(),
                            CanonicalValueType { base: result.type_.base },
                            error_message.p()
                        )
                        .to_handle_checked_2(),
                        CanonicalValueType::ref_maybe_null(
                            CanonicalValueType { base: result.type_.base },
                            input.type_.nullability()
                        )
                    )
                );
                result.m().runtime_value = *t;
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn bin_op(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        opcode: WasmOpcode,
        lhs: Ptr<ConstantExpressionInterfaceValue>,
        rhs: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        match opcode {
            EXPR_I32_ADD => {
                rt::local!(
                    t = WasmValue::construct_from_i32(add_with_wraparound(
                        lhs.runtime_value.to_i32(),
                        rhs.runtime_value.to_i32()
                    ))
                );
                result.m().runtime_value = *t;
            }
            EXPR_I32_SUB => {
                rt::local!(
                    t = WasmValue::construct_from_i32(sub_with_wraparound_i32(
                        lhs.runtime_value.to_i32(),
                        rhs.runtime_value.to_i32()
                    ))
                );
                result.m().runtime_value = *t;
            }
            EXPR_I32_MUL => {
                rt::local!(
                    t = WasmValue::construct_from_i32(mul_with_wraparound_i32(
                        lhs.runtime_value.to_i32(),
                        rhs.runtime_value.to_i32()
                    ))
                );
                result.m().runtime_value = *t;
            }
            EXPR_I64_ADD => {
                rt::local!(
                    t = WasmValue::construct_from_isize(add_with_wraparound_isize(
                        lhs.runtime_value.to_i64(),
                        rhs.runtime_value.to_i64()
                    ))
                );
                result.m().runtime_value = *t;
            }
            EXPR_I64_SUB => {
                rt::local!(
                    t = WasmValue::construct_from_isize(sub_with_wraparound_isize(
                        lhs.runtime_value.to_i64(),
                        rhs.runtime_value.to_i64()
                    ))
                );
                result.m().runtime_value = *t;
            }
            EXPR_I64_MUL => {
                rt::local!(
                    t = WasmValue::construct_from_isize(mul_with_wraparound_isize(
                        lhs.runtime_value.to_i64(),
                        rhs.runtime_value.to_i64()
                    ))
                );
                result.m().runtime_value = *t;
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn ref_null(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        type_: ValueType,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::<Object, Handle<Object>>::from_handle(if type_.use_wasm_null() {
                    cast::<Object, WasmNull, _, Handle<Object>>(self.isolate.factory().wasm_null())
                } else {
                    cast::<Object, Null, _, Handle<Object>>(self.isolate.factory().null_value())
                }),
                decoder.module.canonical_type(type_)
            )
        );
        result.m().runtime_value = *t;
    }

    pub unsafe fn ref_func(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        function_index: u32,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if self.isolate.is_null() {
            self.outer_module.functions.index_mut(function_index as usize).m().declared = true;
            return;
        }
        if !self.generate_value() {
            return;
        }
        let sig_index = self.module.functions.index(function_index as usize).sig_index;
        let mut type_ = CanonicalValueType::ref_(
            self.module.canonical_type_id(sig_index),
            SharedFlag::new(false),
            RefTypeKind::Function,
        );
        // Imported functions can be subtypes of their static import type; for
        // non-imported or exactly imported functions we can return an exact type.
        if decoder.enabled.has_custom_descriptors()
            && (function_index >= self.module.num_imported_functions
                || self.module.functions.index(function_index as usize).exact)
        {
            type_ = type_.as_exact(Exactness::Exact);
        }
        let func_ref = WasmTrustedInstanceData::get_or_create_func_ref(
            self.isolate,
            self.trusted_instance_data,
            function_index as i32,
            PrecreateExternal::OnlyInternalFunction,
        );
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_func_ref(func_ref),
                type_
            )
        );
        result.m().runtime_value = *t;
    }

    pub unsafe fn global_get(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        result: Ptr<ConstantExpressionInterfaceValue>,
        imm: Ptr<GlobalIndexImmediate>,
    ) {
        if !self.generate_value() {
            return;
        }
        let global = self.module.globals.index(imm.index as usize);
        rt::dcheck!(!global.mutability);
        result.m().runtime_value = self.trusted_instance_data.get_global_value(self.isolate, global);
    }

    pub unsafe fn get_rtt(
        &self,
        index: ModuleTypeIndex,
        type_: Ptr<TypeDefinition>,
        descriptor: Ptr<ConstantExpressionInterfaceValue>,
    ) -> DirectHandle<Map> {
        if !type_.has_descriptor() {
            return direct_handle_tagged(
                cast::<Map, Object, _, Tagged<Map>>(self.trusted_instance_data.managed_object_maps().get(index.index)),
                self.isolate,
            );
        }
        rt::dcheck!(type_.has_descriptor());
        let desc = descriptor.runtime_value;
        let maybe_obj = desc.to_ref();
        if is_wasm_null(maybe_obj.deref_object()) {
            self.m().error = MessageTemplate::WasmTrapNullDereference;
            return DirectHandle::new();
        }
        rt::dcheck!(desc.type_().ref_index().eq(self.module.canonical_type_id(type_.descriptor)));
        if V8_FLAGS.wasm_merged_descriptors.to_value() {
            rt::dcheck!(is_wasm_custom_map(maybe_obj.deref_object()));
            return DirectHandle::from_direct_handle_wasm_custom_map(cast::<WasmCustomMap, Object, _, _>(maybe_obj));
        }
        rt::dcheck!(is_wasm_struct(maybe_obj.deref_object()));
        direct_handle_tagged(
            cast::<WasmStruct, Object, _, Tagged<WasmStruct>>(maybe_obj.deref_object()).described_rtt(),
            self.isolate,
        )
    }

    pub unsafe fn struct_new(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<StructIndexImmediate>,
        descriptor: Ptr<ConstantExpressionInterfaceValue>,
        args: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        // Declaratively adding a prototype is only permitted if the initializer
        // ends with struct.new[_default]. Since no control flow is allowed in
        // initializers, an 'end' instruction indicates the end of the initializer.
        // prefix, opcode
        let offset_to_next_instr = 2u32.wrapping_add(imm.length) as i32;
        self.m().ends_with_struct_new = decoder.lookahead(offset_to_next_instr, EXPR_END as u8);
        if !self.generate_value() {
            return;
        }
        let type_ = self.module.type_(imm.index);
        let struct_type = *type_.struct_type();
        rt::dcheck!(struct_type == imm.struct_type);
        let rtt = self.get_rtt(imm.index, type_, descriptor);
        if rtt.is_null() {
            // Trap (descriptor was null).
            return;
        }
        let obj: DirectHandle<HeapObject>;
        let header_size: i32;
        if type_.is_descriptor() {
            // TODO(14616): Support shared custom descriptors.
            if *type_.is_shared.to_ref() {
                unimplemented!();
            }
            let first_field: DirectHandle<Object, Handle<Object>> = if struct_type.first_field_can_be_prototype() {
                args.add(0).runtime_value.to_ref()
            } else {
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                    Smi::zero(),
                    self.isolate,
                ))
            };
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                obj = <DirectHandle<HeapObject>>::from_direct_handle_wasm_custom_map(
                    WasmCustomMap::allocate_uninitialized(
                        self.isolate,
                        self.trusted_instance_data,
                        imm.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmCustomMap::HEADER_SIZE;
            } else {
                obj = <DirectHandle<HeapObject>>::from_direct_handle_wasm_struct(
                    WasmStruct::allocate_descriptor_uninitialized(
                        self.isolate,
                        self.trusted_instance_data,
                        imm.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmStruct::HEADER_SIZE;
            }
        } else {
            // Allocate in old space, because we expect values in globals to be
            // long-lived.
            obj = <DirectHandle<HeapObject>>::from_handle_wasm_struct(
                self.isolate.factory().new_wasm_struct_uninitialized(
                    struct_type,
                    rtt,
                    if *type_.is_shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old },
                ),
            );
            header_size = WasmStruct::HEADER_SIZE;
        }
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new(obj.deref_heap_object(), type_.is_shared));
        let mut i: u32 = 0;
        while i < struct_type.field_count() {
            let offset = header_size.wrapping_add(struct_type.field_offset(i) as i32);
            if struct_type.field(i).is_numeric() {
                let address = Ptr::new(obj.get_field_address(offset) as *mut u8);
                args.offset(i as isize).runtime_value.packed(struct_type.field(i)).copy_to(address);
            } else {
                let value = args.offset(i as isize).runtime_value.to_ref().deref_object();
                <TaggedField<Object>>::store_i32(obj.deref_heap_object(), offset, value);
                WriteBarrier::for_value_object(
                    obj.deref_heap_object(),
                    obj.raw_maybe_weak_field(offset),
                    value,
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            i += 1;
        }
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(obj),
                decoder.module.canonical_type(
                    ValueType::ref_(imm.heap_type()).as_exact_if_enabled(decoder.enabled, Exactness::Exact)
                )
            )
        );
        result.m().runtime_value = *t;
    }

    pub unsafe fn string_const(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<StringConstImmediate>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        const { assert!(V8_MAX_WASM_STRING_LITERALS - 0 <= Smi::MAX_VALUE as usize - 0) };
        // DCHECK_LT(imm.index, module->stringref_literals.size());
        let literal = self.module.stringref_literals.index(imm.index as usize);
        let module_bytes = self.trusted_instance_data.native_module().wire_bytes();
        let string_bytes =
            module_bytes.sub_vector(literal.source.offset() as usize, literal.source.end_offset() as usize);
        let string = <DirectHandle<String>>::from_handle(
            self.isolate
                .factory()
                .new_string_from_utf8_u8(string_bytes, Utf8Variant::Wtf8, AllocationType::Young)
                .to_handle_checked(),
        );
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::from_direct_handle(string),
                WASM_REF_STRING.to_canonical_value_type()
            )
        );
        result.m().runtime_value = *t;
    }
}

pub unsafe fn default_value_for_type(type_: ValueType, isolate: Ptr<Isolate>, module: Ptr<WasmModule>) -> WasmValue {
    match type_.kind() {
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
                    DirectHandle::<Object, Handle<Object>>::from_handle(if type_.use_wasm_null() {
                        cast::<Object, WasmNull, _, Handle<Object>>(isolate.factory().wasm_null())
                    } else {
                        cast::<Object, Null, _, Handle<Object>>(isolate.factory().null_value())
                    }),
                    module.canonical_type(type_)
                )
            );
            *v
        }
        ValueKind::Void | ValueKind::Ref | ValueKind::Top | ValueKind::Bottom => unreachable!(),
    }
}

impl ConstantExpressionInterface {
    pub unsafe fn struct_new_default(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<StructIndexImmediate>,
        descriptor: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        // Declaratively adding a prototype is only permitted if the initializer
        // ends with struct.new[_default]. Since no control flow is allowed in
        // initializers, an 'end' instruction indicates the end of the initializer.
        // prefix, opcode
        let offset_to_next_instr = 2u32.wrapping_add(imm.length) as i32;
        self.m().ends_with_struct_new = decoder.lookahead(offset_to_next_instr, EXPR_END as u8);
        if !self.generate_value() {
            return;
        }
        let type_ = self.module.type_(imm.index);
        let struct_type = *type_.struct_type();
        rt::dcheck!(struct_type == imm.struct_type);
        let rtt = self.get_rtt(imm.index, type_, descriptor);
        if rtt.is_null() {
            // Trap (descriptor was null).
            return;
        }
        let obj: DirectHandle<HeapObject>;
        let header_size: i32;
        if type_.is_descriptor() {
            // TODO(14616): Implement shared custom descriptors.
            if *type_.is_shared.to_ref() {
                unimplemented!();
            }
            let first_field = DirectHandle::<Object, Handle<Object>>::with_object_object(
                TaggedObject::from_tagged_impl(Smi::zero().base),
                self.isolate,
            );
            if V8_FLAGS.wasm_merged_descriptors.to_value() {
                obj = <DirectHandle<HeapObject>>::from_direct_handle_wasm_custom_map(
                    WasmCustomMap::allocate_uninitialized(
                        self.isolate,
                        self.trusted_instance_data,
                        imm.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmCustomMap::HEADER_SIZE;
            } else {
                obj = <DirectHandle<HeapObject>>::from_direct_handle_wasm_struct(
                    WasmStruct::allocate_descriptor_uninitialized(
                        self.isolate,
                        self.trusted_instance_data,
                        imm.index,
                        rtt,
                        first_field,
                    ),
                );
                header_size = WasmStruct::HEADER_SIZE;
            }
        } else {
            // Allocate in old space, because we expect values in globals to be
            // long-lived.
            obj = <DirectHandle<HeapObject>>::from_handle_wasm_struct(
                self.isolate.factory().new_wasm_struct_uninitialized(
                    struct_type,
                    rtt,
                    if *type_.is_shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old },
                ),
            );
            header_size = WasmStruct::HEADER_SIZE;
        }
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new(obj.deref_heap_object(), type_.is_shared));
        let mut i: u32 = 0;
        while i < struct_type.field_count() {
            let offset = header_size.wrapping_add(struct_type.field_offset(i) as i32);
            let ftype = struct_type.field(i);
            if ftype.is_numeric() {
                let address = Ptr::new(obj.get_field_address(offset) as *mut u8);
                default_value_for_type(ftype, self.isolate, self.module).packed(ftype).copy_to(address);
            } else {
                // No write barrier needed, as read-only-space objects never move.
                <TaggedField<Object>>::store_i32(
                    obj.deref_heap_object(),
                    offset,
                    default_value_for_type(ftype, self.isolate, self.module).to_ref().deref_object(),
                );
            }
            i += 1;
        }
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(obj),
                decoder.module.canonical_type(
                    ValueType::ref_(imm.heap_type()).as_exact_if_enabled(decoder.enabled, Exactness::Exact)
                )
            )
        );
        result.m().runtime_value = *t;
    }

    pub unsafe fn array_new(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<ArrayIndexImmediate>,
        length: Ptr<ConstantExpressionInterfaceValue>,
        initial_value: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        self.array_new_impl(decoder, imm, length, initial_value, result, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn array_new_default(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<ArrayIndexImmediate>,
        length: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        let mut initial_value = ConstantExpressionInterfaceValue::new(decoder.pc(), imm.array_type.element_type());
        initial_value.runtime_value =
            default_value_for_type(imm.array_type.element_type(), self.isolate, decoder.module);
        // We can skip the write barriers because default values live in RO-space.
        self.array_new_impl(decoder, imm, length, initial_value.p(), result, WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    pub unsafe fn array_new_impl(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        imm: Ptr<ArrayIndexImmediate>,
        length: Ptr<ConstantExpressionInterfaceValue>,
        initial_value: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
        write_barrier: WriteBarrierMode,
    ) {
        let rtt = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(self.trusted_instance_data.managed_object_maps().get(imm.index.index)),
            self.isolate,
        );
        if length.runtime_value.to_u32() > WasmArray::max_length(imm.array_type) as u32 {
            self.m().error = MessageTemplate::WasmTrapArrayTooLarge;
            return;
        }
        let allocation: AllocationType =
            if *imm.shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old };
        let obj = self.isolate.factory().new_wasm_array(
            imm.array_type.element_type(),
            length.runtime_value.to_u32(),
            initial_value.runtime_value,
            rtt,
            allocation,
            write_barrier,
        );
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::from_direct_handle_wasm_array(obj),
                decoder.module.canonical_type(
                    ValueType::ref_(imm.heap_type()).as_exact_if_enabled(decoder.enabled, Exactness::Exact)
                )
            )
        );
        result.m().runtime_value = *t;
    }

    pub unsafe fn array_new_fixed(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        array_imm: Ptr<ArrayIndexImmediate>,
        length_imm: Ptr<IndexImmediate>,
        elements: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        let rtt = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(
                self.trusted_instance_data.managed_object_maps().get(array_imm.index.index),
            ),
            self.isolate,
        );
        let element_values = decoder.zone.allocate_vector::<WasmValue>(length_imm.index as usize);
        let mut i: usize = 0;
        while i < length_imm.index as usize {
            *element_values.index(i).m() = elements.add(i).runtime_value;
            i += 1;
        }
        let allocation: AllocationType =
            if *array_imm.shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old };
        let obj =
            self.isolate.factory().new_wasm_array_from_elements(array_imm.array_type, element_values, rtt, allocation);
        let _publish_guard =
            rt::scoped(SharedObjectConditionalSafePublishGuard::new(obj.deref().base, array_imm.shared));
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::from_direct_handle_wasm_array(obj),
                decoder.module.canonical_type(
                    ValueType::ref_(array_imm.heap_type()).as_exact_if_enabled(decoder.enabled, Exactness::Exact)
                )
            )
        );
        result.m().runtime_value = *t;
    }

    /// TODO(14034): These expressions are non-constant for now. There are plans to
    /// make them constant in the future, so we retain the required infrastructure
    /// here.
    pub unsafe fn array_new_segment(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        array_imm: Ptr<ArrayIndexImmediate>,
        segment_imm: Ptr<IndexImmediate>,
        offset_value: Ptr<ConstantExpressionInterfaceValue>,
        length_value: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        let rtt = <DirectHandle<Map>>::with_object(
            cast::<Map, Object, _, Tagged<Map>>(
                self.trusted_instance_data.managed_object_maps().get(array_imm.index.index),
            ),
            self.isolate,
        );
        // DCHECK_EQ(rtt->wasm_type_info()->type_index(), decoder->module->canonical_type_id(array_imm.index));
        let length = length_value.runtime_value.to_u32();
        let offset = offset_value.runtime_value.to_u32();
        if length > WasmArray::max_length(array_imm.array_type) as u32 {
            self.m().error = MessageTemplate::WasmTrapArrayTooLarge;
            return;
        }
        let element_type = rtt.wasm_type_info().element_type();
        let result_type = rtt.wasm_type_info().type_().as_exact_if_enabled(decoder.enabled, Exactness::Exact);
        let allocation: AllocationType =
            if *array_imm.shared.to_ref() { AllocationType::SharedOld } else { AllocationType::Old };
        if element_type.is_numeric() {
            let length_in_bytes = length.wrapping_mul(array_imm.array_type.element_type().value_kind_size() as u32);
            let segment_source = self.trusted_instance_data.data_segments().get(segment_imm.index);
            if !is_in_bounds_u32(offset, length_in_bytes, segment_source.length()) {
                self.m().error = MessageTemplate::WasmTrapDataSegmentOutOfBounds;
                return;
            }
            let source = self.trusted_instance_data.native_module().wire_bytes().add(offset as usize);
            let array_value =
                self.isolate.factory().new_wasm_array_from_memory(length, rtt, allocation, element_type, source);
            let _publish_guard =
                rt::scoped(SharedObjectConditionalSafePublishGuard::new(array_value.deref().base, array_imm.shared));
            rt::local!(
                t = WasmValue::construct_with_ref(
                    DirectHandle::from_direct_handle_wasm_array(array_value),
                    result_type
                )
            );
            result.m().runtime_value = *t;
        } else {
            let elem_segment = decoder.module.elem_segments.index(segment_imm.index as usize);
            // A constant expression should not observe if a passive segment_source is
            // dropped. However, it should consider active and declarative segments as
            // empty.
            if !is_in_bounds_usize(
                offset as usize,
                length as usize,
                if matches!(elem_segment.status, WasmElemSegmentStatus::StatusPassive) {
                    elem_segment.element_count
                } else {
                    0u32
                } as usize,
            ) {
                self.m().error = MessageTemplate::WasmTrapElementSegmentOutOfBounds;
                return;
            }
            let array_object = self.isolate.factory().new_wasm_array_from_element_segment(
                self.trusted_instance_data,
                segment_imm.index,
                offset,
                length,
                rtt,
                allocation,
                element_type,
            );
            if is_smi_object(array_object.deref_object()) {
                // A smi result stands for an error code.
                self.m().error =
                    MessageTemplate::from_raw(cast::<Smi, Object, _, TaggedSmi>(array_object.deref_object()).value());
            } else {
                let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                    cast::<WasmArray, Object, _, Tagged<WasmArray>>(array_object.deref_object()).base,
                    array_imm.shared,
                ));
                rt::local!(t = WasmValue::construct_with_ref(array_object, result_type));
                result.m().runtime_value = *t;
            }
        }
    }

    pub unsafe fn ref_i31(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        input: Ptr<ConstantExpressionInterfaceValue>,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        let raw = input.runtime_value.to_i32() as usize;
        // We have to craft the Smi manually because we accept out-of-bounds inputs.
        // For 32-bit Smi builds, set the topmost bit to sign-extend the second bit.
        // This way, interpretation in JS (if this value escapes there) will be the
        // same as i31.get_s.
        const { assert!(((SMI_VALUE_SIZE == 31) as i32 ^ (SMI_VALUE_SIZE == 32) as i32) == 1) };
        let shifted = (raw << (SMI_TAG_SIZE + SMI_SHIFT_SIZE)) as isize;
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::from_direct_handle_smi(direct_handle_tagged(
                    TaggedSmi::with_ptr(shifted as usize),
                    self.isolate
                )),
                WASM_REF_I31.to_canonical_value_type()
            )
        );
        result.m().runtime_value = *t;
    }

    pub unsafe fn waitqueue_new(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        result: Ptr<ConstantExpressionInterfaceValue>,
    ) {
        if !self.generate_value() {
            return;
        }
        // Memory fence is implemented in Managed<>::from.
        rt::scoped!(shared_ptr<FutexManagedObjectWaitList>, ptr = make_shared::<FutexManagedObjectWaitList>());
        let managed = Managed::<FutexManagedObjectWaitList>::from(
            self.isolate,
            size_of::<FutexManagedObjectWaitList>(),
            shared_ptr::new_copy(ptr),
            AllocationType::SharedOld,
        );
        rt::local!(
            t = WasmValue::construct_with_ref(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_futex_managed_object_wait_list(managed),
                WASM_WAITQUEUE_REF.as_non_null().to_canonical_value_type()
            )
        );
        result.m().runtime_value = *t;
    }

    pub unsafe fn do_return(
        &self,
        decoder: Ptr<
            WasmFullDecoder<
                FullValidationTag,
                Self,
                { DecodingMode::ConstantExpression as u32 },
                ConstantExpressionInterfaceValue,
            >,
        >,
        p2: u32,
    ) {
        self.m().end_found = true;
        // End decoding on "end". Note: We need this because we do not know the length
        // of a constant expression while decoding it.
        decoder.set_end(decoder.pc().add(1));
        if self.generate_value() {
            self.m().computed_value = decoder.stack_value(1).runtime_value;
        }
    }
}
