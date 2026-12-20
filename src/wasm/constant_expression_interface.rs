// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/constant-expression-interface.cc, src/wasm/constant-expression-interface.h

use crate::include::v8_internal::{kSmiShiftSize, kSmiTagSize};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__vector::vector::{
    vector_WasmElemSegment, vector_WasmFunction, vector_WasmGlobal, vector_WasmStringRefLiteral,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::bounds::{IsInBounds_u32, IsInBounds_usize};
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationType, allocation_type};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::overflowing_math::{
    AddWithWraparound_i32, AddWithWraparound_isize, MulWithWraparound_i32, MulWithWraparound_isize,
    SubWithWraparound_i32, SubWithWraparound_isize,
};
use crate::src::copies::lib::__memory::shared_ptr::make_shared_FutexManagedObjectWaitList_0;
use crate::src::execution::futex_emulation::FutexManagedObjectWaitList;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, direct_handle_Smi, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::managed::Managed;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    Object, SKIP_WRITE_BARRIER, SharedObjectConditionalSafePublishGuard, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::IsWasmNull;
use crate::src::objects::pod_array::PodArrayBase;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::objects::tagged_field::TaggedField_Object;
use crate::src::strings::unicode::utf8_variant;
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, GlobalIndexImmediate, IndexImmediate, MemoryAccessImmediate, MemoryOrderImmediate,
    PcForErrors_1, Simd128Immediate, StringConstImmediate, StructIndexImmediate, ValueBase_FullValidationTag,
    WasmFullDecoder_a2bc, wasm_ControlBase_6524d,
};
use crate::src::wasm::module_instantiate::kOnlyInternalFunction;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    CanonicalValueType, IndependentHeapType, ModuleTypeIndex, ValueType, kBottom, kExact, kF16, kF32, kF64, kI16, kI32,
    kI64, kI8, kRef, kRefNull, kS128, kTop, kVoid, kWasmRefI31, kWasmRefString, kWasmS128, kWasmWaitqueueRef,
    ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmElemSegment, WasmModule, WireBytesRef};
use crate::src::wasm::wasm_objects::{
    JSToWasmObject, WasmArray, WasmCustomMap, WasmFuncRef, WasmNull, WasmStruct, WasmToJSObject,
    WasmTrustedInstanceData, WasmTypeInfo, kKeepSharedStrings,
};
use crate::src::wasm::wasm_opcodes::{
    TrapReason, WasmOpcode, kExprAnyConvertExtern, kExprEnd, kExprExternConvertAny, kExprI32Add, kExprI32Mul,
    kExprI32Sub, kExprI64Add, kExprI64Mul, kExprI64Sub,
};
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;

impl ConstantExpressionInterface {
    pub unsafe fn I32Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        result: *mut ConstantExpressionInterface_Value,
        value: i32,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t_1, WasmValue);
                WasmValue::ctor_i32(t_1, value);
                (*result).runtime_value = *t_1;
            }
        }
    }

    pub unsafe fn I64Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        result: *mut ConstantExpressionInterface_Value,
        value: isize,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t_1, WasmValue);
                WasmValue::ctor_isize(t_1, value);
                (*result).runtime_value = *t_1;
            }
        }
    }

    pub unsafe fn F32Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        result: *mut ConstantExpressionInterface_Value,
        value: f32,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t_1, WasmValue);
                WasmValue::ctor_f32(t_1, value);
                (*result).runtime_value = *t_1;
            }
        }
    }

    pub unsafe fn F64Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        result: *mut ConstantExpressionInterface_Value,
        value: f64,
    ) {
        if Self::generate_value(this) {
            {
                rt::local!(t_1, WasmValue);
                WasmValue::ctor_f64(t_1, value);
                (*result).runtime_value = *t_1;
            }
        }
    }

    pub unsafe fn S128Const(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        imm: *const Simd128Immediate,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        (*result).runtime_value =
            WasmValue::new_u8_ptr(&raw const (*imm).value as *const u8, kWasmS128.to_CanonicalValueType());
    }

    pub unsafe fn UnOp(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        opcode: WasmOpcode,
        input: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        match opcode {
            kExprExternConvertAny => {
                // We should not unshare strings; otherwise we might end up with an
                // unshared string in a shared externref field. Note: for non-shared
                // anyref it is not possible to get a shared string here, because that
                // could only come from any.convert_extern, or via the JS->Wasm
                // boundary; but JS strings are unshared.
                {
                    rt::local!(t_1, WasmValue);
                    WasmValue::ctor_DirectHandle_Object(
                        t_1,
                        WasmToJSObject(
                            (*this).isolate_,
                            WasmValue::to_ref(&raw const (*input).runtime_value),
                            kKeepSharedStrings,
                        ),
                        CanonicalValueType::RefMaybeNull(
                            CanonicalValueType { base: (*result).type_.base },
                            (*input).type_.base.nullability(),
                        ),
                    );
                    (*result).runtime_value = *t_1;
                }
            }
            kExprAnyConvertExtern => {
                let mut error_message: *const i8 = std::ptr::null::<i8>();
                {
                    rt::local!(t_2, WasmValue);
                    WasmValue::ctor_DirectHandle_Object(
                        t_2,
                        JSToWasmObject(
                            (*this).isolate_,
                            WasmValue::to_ref(&raw const (*input).runtime_value),
                            CanonicalValueType { base: (*result).type_.base },
                            &raw mut error_message,
                        )
                        .ToHandleChecked(),
                        CanonicalValueType::RefMaybeNull(
                            CanonicalValueType { base: (*result).type_.base },
                            (*input).type_.base.nullability(),
                        ),
                    );
                    (*result).runtime_value = *t_2;
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn BinOp(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        opcode: WasmOpcode,
        lhs: *const ConstantExpressionInterface_Value,
        rhs: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        match opcode {
            kExprI32Add => {
                rt::local!(t_1, WasmValue);
                WasmValue::ctor_i32(
                    t_1,
                    AddWithWraparound_i32(
                        WasmValue::to_i32(&raw const (*lhs).runtime_value),
                        WasmValue::to_i32(&raw const (*rhs).runtime_value),
                    ),
                );
                (*result).runtime_value = *t_1;
            }
            kExprI32Sub => {
                rt::local!(t_2, WasmValue);
                WasmValue::ctor_i32(
                    t_2,
                    SubWithWraparound_i32(
                        WasmValue::to_i32(&raw const (*lhs).runtime_value),
                        WasmValue::to_i32(&raw const (*rhs).runtime_value),
                    ),
                );
                (*result).runtime_value = *t_2;
            }
            kExprI32Mul => {
                rt::local!(t_3, WasmValue);
                WasmValue::ctor_i32(
                    t_3,
                    MulWithWraparound_i32(
                        WasmValue::to_i32(&raw const (*lhs).runtime_value),
                        WasmValue::to_i32(&raw const (*rhs).runtime_value),
                    ),
                );
                (*result).runtime_value = *t_3;
            }
            kExprI64Add => {
                rt::local!(t_4, WasmValue);
                WasmValue::ctor_isize(
                    t_4,
                    AddWithWraparound_isize(
                        WasmValue::to_i64(&raw const (*lhs).runtime_value),
                        WasmValue::to_i64(&raw const (*rhs).runtime_value),
                    ),
                );
                (*result).runtime_value = *t_4;
            }
            kExprI64Sub => {
                rt::local!(t_5, WasmValue);
                WasmValue::ctor_isize(
                    t_5,
                    SubWithWraparound_isize(
                        WasmValue::to_i64(&raw const (*lhs).runtime_value),
                        WasmValue::to_i64(&raw const (*rhs).runtime_value),
                    ),
                );
                (*result).runtime_value = *t_5;
            }
            kExprI64Mul => {
                rt::local!(t_6, WasmValue);
                WasmValue::ctor_isize(
                    t_6,
                    MulWithWraparound_isize(
                        WasmValue::to_i64(&raw const (*lhs).runtime_value),
                        WasmValue::to_i64(&raw const (*rhs).runtime_value),
                    ),
                );
                (*result).runtime_value = *t_6;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn RefNull(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        type_: ValueType,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::internal_new_T_674_f08ef(if type_.base.use_wasm_null() {
                    internal_Cast_T_SourceLocation_520_d4b93::<WasmNull, Object>(
                        FactoryBase::<Factory>::internal_wasm_null_b62c8(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                } else {
                    internal_Cast_T_SourceLocation_520_d4b93::<Null, Object>(
                        FactoryBase::<Factory>::internal_null_value_df4cf(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                        ),
                        SourceLocation::CurrentIfDebug(),
                    )
                }),
                WasmModule::canonical_type((*decoder).base.module_, type_),
            );
            (*result).runtime_value = *t_1;
        }
    }

    pub unsafe fn RefFunc(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        function_index: u32,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if (*this).isolate_.is_null() {
            (*vector_WasmFunction::op_index(&raw mut (*(*this).outer_module_).functions, function_index as usize))
                .declared = true;
            return;
        }
        if !Self::generate_value(this) {
            return;
        }
        let sig_index =
            (*vector_WasmFunction::op_index_const(&raw const (*(*this).module_).functions, function_index as usize))
                .sig_index;
        let mut type_ = CanonicalValueType::Ref(
            WasmModule::canonical_type_id((*this).module_, sig_index),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ref_type_kind::kFunction,
        );
        // Imported functions can be subtypes of their static import type; for
        // non-imported or exactly imported functions we can return an exact type.
        if (*decoder).base.enabled_.has_custom_descriptors()
            && (function_index >= (*(*this).module_).num_imported_functions
                || (*vector_WasmFunction::op_index_const(
                    &raw const (*(*this).module_).functions,
                    function_index as usize,
                ))
                .exact)
        {
            type_ = type_.AsExact(kExact);
        }
        let func_ref = WasmTrustedInstanceData::GetOrCreateFuncRef(
            (*this).isolate_,
            (*this).trusted_instance_data_,
            function_index as i32,
            kOnlyInternalFunction,
        );
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(t_1, DirectHandle::<Object>::new_T_669::<WasmFuncRef>(func_ref), type_);
            (*result).runtime_value = *t_1;
        }
    }

    pub unsafe fn GlobalGet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        result: *mut ConstantExpressionInterface_Value,
        imm: *const GlobalIndexImmediate,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let global =
            vector_WasmGlobal::op_index_const(&raw const (*(*this).module_).globals, (*imm).base.index as usize);
        (*result).runtime_value = WasmTrustedInstanceData::GetGlobalValue(
            (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate_,
            global,
        );
    }

    pub unsafe fn GetRtt(
        this: *mut Self,
        index: ModuleTypeIndex,
        type_: *const TypeDefinition,
        descriptor: *const ConstantExpressionInterface_Value,
    ) -> DirectHandle<Map> {
        if !TypeDefinition::has_descriptor(type_) {
            return internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        WasmTrustedInstanceData::managed_object_maps(
                            (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        index.base.index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
        }
        let desc = (*descriptor).runtime_value;
        let maybe_obj = WasmValue::to_ref(&raw const desc);
        if IsWasmNull(maybe_obj.internal_op_deref_const_1a7e3()) {
            (*this).error_ = message_template::kWasmTrapNullDereference;
            return DirectHandle::<Map>::new();
        }
        if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
            return DirectHandle::<Map>::new_T_669::<WasmCustomMap>(internal_Cast_T_SourceLocation_520_cef79::<
                Object,
                WasmCustomMap,
            >(
                maybe_obj, SourceLocation::CurrentIfDebug()
            ));
        }
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
            WasmStruct::described_rtt(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmStruct>(
                    maybe_obj.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            (*this).isolate_,
        )
    }

    pub unsafe fn StructNew(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        imm: *const StructIndexImmediate,
        descriptor: *const ConstantExpressionInterface_Value,
        args: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        // Declaratively adding a prototype is only permitted if the initializer
        // ends with struct.new[_default]. Since no control flow is allowed in
        // initializers, an 'end' instruction indicates the end of the initializer.
        // prefix, opcode
        let offset_to_next_instr = 2u32.wrapping_add((*imm).base.length) as i32;
        (*this).ends_with_struct_new_ =
            Decoder::lookahead(decoder as *mut Decoder, offset_to_next_instr, kExprEnd as u8);
        if !Self::generate_value(this) {
            return;
        }
        let type_ = WasmModule::type_((*this).module_, (*imm).base.index);
        let struct_type = *(*type_).struct_type();
        let rtt = Self::GetRtt(this, (*imm).base.index, type_, descriptor);
        if rtt.is_null() {
            // Trap (descriptor was null).
            return;
        }
        let obj: DirectHandle<HeapObject>;
        let header_size: i32;
        if TypeDefinition::is_descriptor(type_) {
            // TODO(14616): Support shared custom descriptors.
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            let first_field: DirectHandle<Object> =
                if StructTypeBase::first_field_can_be_prototype(struct_type as *const StructTypeBase) {
                    WasmValue::to_ref(&raw const (*args.add(0)).runtime_value)
                } else {
                    DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(Smi::zero(), (*this).isolate_))
                };
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                obj = DirectHandle::<HeapObject>::new_T_669::<WasmCustomMap>(WasmCustomMap::AllocateUninitialized(
                    (*this).isolate_,
                    (*this).trusted_instance_data_,
                    (*imm).base.index,
                    rtt,
                    first_field,
                ));
                header_size = WasmCustomMap::kHeaderSize;
            } else {
                obj = DirectHandle::<HeapObject>::new_T_669::<WasmStruct>(WasmStruct::AllocateDescriptorUninitialized(
                    (*this).isolate_,
                    (*this).trusted_instance_data_,
                    (*imm).base.index,
                    rtt,
                    first_field,
                ));
                header_size = WasmStruct::kHeaderSize;
            }
        } else {
            // Allocate in old space, because we expect values in globals to be
            // long-lived.
            obj = DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<WasmStruct>(
                Factory::NewWasmStructUninitialized(
                    Isolate::factory((*this).isolate_),
                    struct_type,
                    rtt,
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                        allocation_type::kSharedOld
                    } else {
                        allocation_type::kOld
                    },
                ),
            );
            header_size = WasmStruct::kHeaderSize;
        }
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
            obj.internal_op_deref_const_e170f(),
            (*type_).is_shared,
        ));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            let offset =
                header_size.wrapping_add(StructTypeBase::field_offset(struct_type as *const StructTypeBase, i) as i32);
            if StructType::field(struct_type, i).base.is_numeric() {
                let address =
                    HeapObject::GetFieldAddress(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(), offset)
                        as *mut u8;
                WasmValue::CopyTo(
                    &WasmValue::Packed(
                        &raw const (*args.offset(i as isize)).runtime_value,
                        StructType::field(struct_type, i),
                    ),
                    address,
                );
            } else {
                let value = WasmValue::to_ref(&raw const (*args.offset(i as isize)).runtime_value)
                    .internal_op_deref_const_1a7e3();
                TaggedField_Object::store_Tagged_HeapObject_i32_Tagged_Object(
                    obj.internal_op_deref_const_e170f(),
                    offset,
                    value,
                );
                WriteBarrier::ForValue_Object_Tagged_HeapObject(
                    obj.internal_op_deref_const_e170f(),
                    HeapObject::RawMaybeWeakField(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(), offset),
                    value,
                    UPDATE_WRITE_BARRIER,
                );
            }
            i = i.wrapping_add(1);
        }
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::new_T_669::<HeapObject>(obj),
                WasmModule::canonical_type(
                    (*decoder).base.module_,
                    ValueType::Ref(StructIndexImmediate::heap_type(imm))
                        .AsExactIfEnabled((*decoder).base.enabled_, kExact),
                ),
            );
            (*result).runtime_value = *t_1;
        }
    }

    pub unsafe fn StringConst(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        imm: *const StringConstImmediate,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let literal = vector_WasmStringRefLiteral::op_index_const(
            &raw const (*(*this).module_).stringref_literals,
            (*imm).index as usize,
        );
        let module_bytes = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
            (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let string_bytes =
            module_bytes.SubVector((*literal).source.offset() as usize, (*literal).source.end_offset() as usize);
        let string = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewStringFromUtf8_Vector_const_u8_Utf8Variant_AllocationType(
                Isolate::factory((*this).isolate_),
                string_bytes,
                utf8_variant::kWtf8,
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        );
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::new_T_669::<String_>(string),
                kWasmRefString.base.to_CanonicalValueType(),
            );
            (*result).runtime_value = *t_1;
        }
    }
}

pub unsafe fn DefaultValueForType(type_: ValueType, isolate: *mut Isolate, module: *const WasmModule) -> WasmValue {
    match type_.base.kind() {
        kI32 | kI8 | kI16 => {
            return {
                rt::local!(v_1, WasmValue);
                WasmValue::ctor_i32(v_1, 0);
                *v_1
            };
        }
        kI64 => {
            return {
                rt::local!(v_2, WasmValue);
                WasmValue::ctor_isize(v_2, 0);
                *v_2
            };
        }
        kF16 | kF32 => {
            return {
                rt::local!(v_3, WasmValue);
                WasmValue::ctor_f32(v_3, 0.0);
                *v_3
            };
        }
        kF64 => {
            return {
                rt::local!(v_4, WasmValue);
                WasmValue::ctor_f64(v_4, 0.0);
                *v_4
            };
        }
        kS128 => {
            return {
                rt::local!(v_5, WasmValue);
                WasmValue::ctor_Simd128(v_5, Simd128::new());
                *v_5
            };
        }
        kRefNull => {
            return {
                rt::local!(v_6, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    v_6,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(if type_.base.use_wasm_null() {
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
                    WasmModule::canonical_type(module, type_),
                );
                *v_6
            };
        }
        kVoid | kRef | kTop | kBottom => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ConstantExpressionInterface {
    pub unsafe fn StructNewDefault(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        imm: *const StructIndexImmediate,
        descriptor: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        // Declaratively adding a prototype is only permitted if the initializer
        // ends with struct.new[_default]. Since no control flow is allowed in
        // initializers, an 'end' instruction indicates the end of the initializer.
        // prefix, opcode
        let offset_to_next_instr = 2u32.wrapping_add((*imm).base.length) as i32;
        (*this).ends_with_struct_new_ =
            Decoder::lookahead(decoder as *mut Decoder, offset_to_next_instr, kExprEnd as u8);
        if !Self::generate_value(this) {
            return;
        }
        let type_ = WasmModule::type_((*this).module_, (*imm).base.index);
        let struct_type = *(*type_).struct_type();
        let rtt = Self::GetRtt(this, (*imm).base.index, type_, descriptor);
        if rtt.is_null() {
            // Trap (descriptor was null).
            return;
        }
        let obj: DirectHandle<HeapObject>;
        let header_size: i32;
        if TypeDefinition::is_descriptor(type_) {
            // TODO(14616): Implement shared custom descriptors.
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            let first_field = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
                (*this).isolate_,
            );
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() {
                obj = DirectHandle::<HeapObject>::new_T_669::<WasmCustomMap>(WasmCustomMap::AllocateUninitialized(
                    (*this).isolate_,
                    (*this).trusted_instance_data_,
                    (*imm).base.index,
                    rtt,
                    first_field,
                ));
                header_size = WasmCustomMap::kHeaderSize;
            } else {
                obj = DirectHandle::<HeapObject>::new_T_669::<WasmStruct>(WasmStruct::AllocateDescriptorUninitialized(
                    (*this).isolate_,
                    (*this).trusted_instance_data_,
                    (*imm).base.index,
                    rtt,
                    first_field,
                ));
                header_size = WasmStruct::kHeaderSize;
            }
        } else {
            // Allocate in old space, because we expect values in globals to be
            // long-lived.
            obj = DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<WasmStruct>(
                Factory::NewWasmStructUninitialized(
                    Isolate::factory((*this).isolate_),
                    struct_type,
                    rtt,
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                        allocation_type::kSharedOld
                    } else {
                        allocation_type::kOld
                    },
                ),
            );
            header_size = WasmStruct::kHeaderSize;
        }
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
            obj.internal_op_deref_const_e170f(),
            (*type_).is_shared,
        ));
        let mut i: u32 = 0;
        while i < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
            let offset =
                header_size.wrapping_add(StructTypeBase::field_offset(struct_type as *const StructTypeBase, i) as i32);
            let ftype = StructType::field(struct_type, i);
            if ftype.base.is_numeric() {
                let address =
                    HeapObject::GetFieldAddress(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow(), offset)
                        as *mut u8;
                WasmValue::CopyTo(
                    &WasmValue::Packed(&DefaultValueForType(ftype, (*this).isolate_, (*this).module_), ftype),
                    address,
                );
            } else {
                // No write barrier needed, as read-only-space objects never move.
                TaggedField_Object::store_Tagged_HeapObject_i32_Tagged_Object(
                    obj.internal_op_deref_const_e170f(),
                    offset,
                    WasmValue::to_ref(&DefaultValueForType(ftype, (*this).isolate_, (*this).module_))
                        .internal_op_deref_const_1a7e3(),
                );
            }
            i = i.wrapping_add(1);
        }
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::new_T_669::<HeapObject>(obj),
                WasmModule::canonical_type(
                    (*decoder).base.module_,
                    ValueType::Ref(StructIndexImmediate::heap_type(imm))
                        .AsExactIfEnabled((*decoder).base.enabled_, kExact),
                ),
            );
            (*result).runtime_value = *t_1;
        }
    }

    pub unsafe fn ArrayNew(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        imm: *const ArrayIndexImmediate,
        length: *const ConstantExpressionInterface_Value,
        initial_value: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        Self::ArrayNewImpl(this, decoder, imm, length, initial_value, result, UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn ArrayNewDefault(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        imm: *const ArrayIndexImmediate,
        length: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let mut initial_value = ConstantExpressionInterface_Value::new(
            Decoder::pc(decoder as *const Decoder),
            (*(*imm).array_type).element_type(),
        );
        initial_value.runtime_value =
            DefaultValueForType((*(*imm).array_type).element_type(), (*this).isolate_, (*decoder).base.module_);
        // We can skip the write barriers because default values live in RO-space.
        Self::ArrayNewImpl(this, decoder, imm, length, &raw const initial_value, result, SKIP_WRITE_BARRIER);
    }

    pub unsafe fn ArrayNewImpl(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        imm: *const ArrayIndexImmediate,
        length: *const ConstantExpressionInterface_Value,
        initial_value: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
        write_barrier: WriteBarrierMode,
    ) {
        let rtt = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    WasmTrustedInstanceData::managed_object_maps(
                        (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*imm).base.index.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        if WasmValue::to_u32(&raw const (*length).runtime_value)
            > WasmArray::MaxLength_ArrayType_ptr((*imm).array_type) as u32
        {
            (*this).error_ = message_template::kWasmTrapArrayTooLarge;
            return;
        }
        let allocation: AllocationType = if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*imm).shared) {
            allocation_type::kSharedOld
        } else {
            allocation_type::kOld
        };
        let obj = Factory::NewWasmArray(
            Isolate::factory((*this).isolate_),
            (*(*imm).array_type).element_type(),
            WasmValue::to_u32(&raw const (*length).runtime_value),
            (*initial_value).runtime_value,
            rtt,
            allocation,
            write_barrier,
        );
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::new_T_669::<WasmArray>(obj),
                WasmModule::canonical_type(
                    (*decoder).base.module_,
                    ValueType::Ref(ArrayIndexImmediate::heap_type(imm))
                        .AsExactIfEnabled((*decoder).base.enabled_, kExact),
                ),
            );
            (*result).runtime_value = *t_1;
        }
    }

    pub unsafe fn ArrayNewFixed(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        array_imm: *const ArrayIndexImmediate,
        length_imm: *const IndexImmediate,
        elements: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let rtt = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    WasmTrustedInstanceData::managed_object_maps(
                        (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*array_imm).base.index.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let element_values = Zone::AllocateVector::<WasmValue>((*decoder).base.zone_, (*length_imm).index as usize);
        let mut i: usize = 0;
        while i < (*length_imm).index as usize {
            *element_values.op_index(i) = (*elements.add(i)).runtime_value;
            i = i.wrapping_add(1);
        }
        let allocation: AllocationType =
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*array_imm).shared) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kOld
            };
        let obj = Factory::NewWasmArrayFromElements(
            Isolate::factory((*this).isolate_),
            (*array_imm).array_type,
            element_values,
            rtt,
            allocation,
        );
        let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
            obj.internal_op_deref_const_6bcd5().base,
            (*array_imm).shared,
        ));
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::new_T_669::<WasmArray>(obj),
                WasmModule::canonical_type(
                    (*decoder).base.module_,
                    ValueType::Ref(ArrayIndexImmediate::heap_type(array_imm))
                        .AsExactIfEnabled((*decoder).base.enabled_, kExact),
                ),
            );
            (*result).runtime_value = *t_1;
        }
    }

    /// TODO(14034): These expressions are non-constant for now. There are plans to
    /// make them constant in the future, so we retain the required infrastructure
    /// here.
    pub unsafe fn ArrayNewSegment(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        array_imm: *const ArrayIndexImmediate,
        segment_imm: *const IndexImmediate,
        offset_value: *const ConstantExpressionInterface_Value,
        length_value: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let rtt = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    WasmTrustedInstanceData::managed_object_maps(
                        (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    (*array_imm).base.index.base.index,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let length = WasmValue::to_u32(&raw const (*length_value).runtime_value);
        let offset = WasmValue::to_u32(&raw const (*offset_value).runtime_value);
        if length > WasmArray::MaxLength_ArrayType_ptr((*array_imm).array_type) as u32 {
            (*this).error_ = message_template::kWasmTrapArrayTooLarge;
            return;
        }
        let element_type = WasmTypeInfo::element_type(
            Map::wasm_type_info(rtt.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        );
        let result_type = WasmTypeInfo::type_(
            Map::wasm_type_info(rtt.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        )
        .AsExactIfEnabled((*decoder).base.enabled_, kExact);
        let allocation: AllocationType =
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*array_imm).shared) {
                allocation_type::kSharedOld
            } else {
                allocation_type::kOld
            };
        if element_type.base.is_numeric() {
            let length_in_bytes =
                length.wrapping_mul((*(*array_imm).array_type).element_type().base.value_kind_size() as u32);
            let segment_source = PodArrayBase::<WireBytesRef, TrustedByteArray>::internal_get_u32_7cafc(
                WasmTrustedInstanceData::data_segments(
                    (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .op_arrow() as *mut PodArrayBase<WireBytesRef, TrustedByteArray>,
                (*segment_imm).index,
            );
            if !IsInBounds_u32(offset, length_in_bytes, segment_source.length()) {
                (*this).error_ = message_template::kWasmTrapDataSegmentOutOfBounds;
                return;
            }
            let source = NativeModule::wire_bytes(WasmTrustedInstanceData::native_module(
                (*this).trusted_instance_data_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ))
            .op_add(offset as usize);
            let array_value = Factory::NewWasmArrayFromMemory(
                Isolate::factory((*this).isolate_),
                length,
                rtt,
                allocation,
                element_type,
                source,
            );
            let _publish_guard = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                array_value.internal_op_deref_const_6bcd5().base,
                (*array_imm).shared,
            ));
            {
                rt::local!(t_1, WasmValue);
                WasmValue::ctor_DirectHandle_Object(
                    t_1,
                    DirectHandle::<Object>::new_T_669::<WasmArray>(array_value),
                    result_type,
                );
                (*result).runtime_value = *t_1;
            }
        } else {
            let elem_segment = vector_WasmElemSegment::op_index_const(
                &raw const (*(*decoder).base.module_).elem_segments,
                (*segment_imm).index as usize,
            );
            // A constant expression should not observe if a passive segment_source is
            // dropped. However, it should consider active and declarative segments as
            // empty.
            if !IsInBounds_usize(
                offset as usize,
                length as usize,
                if (*elem_segment).status == WasmElemSegment::kStatusPassive {
                    (*elem_segment).element_count
                } else {
                    0u32
                } as usize,
            ) {
                (*this).error_ = message_template::kWasmTrapElementSegmentOutOfBounds;
                return;
            }
            let array_object = Factory::NewWasmArrayFromElementSegment(
                Isolate::factory((*this).isolate_),
                (*this).trusted_instance_data_,
                (*segment_imm).index,
                offset,
                length,
                rtt,
                allocation,
                element_type,
            );
            if IsSmi_Tagged_Object(array_object.internal_op_deref_const_1a7e3()) {
                // A smi result stands for an error code.
                (*this).error_ = Cast_Smi_Object_Tagged(
                    array_object.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .value();
            } else {
                let _publish_guard_2 = rt::scoped(SharedObjectConditionalSafePublishGuard::new(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmArray>(
                        array_object.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                    (*array_imm).shared,
                ));
                {
                    rt::local!(t_2, WasmValue);
                    WasmValue::ctor_DirectHandle_Object(t_2, array_object, result_type);
                    (*result).runtime_value = *t_2;
                }
            }
        }
    }

    pub unsafe fn RefI31(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        input: *const ConstantExpressionInterface_Value,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        let raw = WasmValue::to_i32(&raw const (*input).runtime_value) as usize;
        // We have to craft the Smi manually because we accept out-of-bounds inputs.
        // For 32-bit Smi builds, set the topmost bit to sign-extend the second bit.
        // This way, interpretation in JS (if this value escapes there) will be the
        // same as i31.get_s.
        let shifted = raw.wrapping_shl((kSmiTagSize + kSmiShiftSize) as u32) as isize;
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::new_T_669::<Smi>(direct_handle_Smi(
                    Tagged_Smi::new_usize(shifted as usize),
                    (*this).isolate_,
                )),
                kWasmRefI31.base.to_CanonicalValueType(),
            );
            (*result).runtime_value = *t_1;
        }
    }

    pub unsafe fn WaitqueueNew(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        if !Self::generate_value(this) {
            return;
        }
        // Memory fence is implemented in Managed<>::From.
        let mut ptr = make_shared_FutexManagedObjectWaitList_0();
        let _ptr = rt::guard(&raw mut ptr);
        let managed = Managed::<FutexManagedObjectWaitList>::From_shared_ptr_FutexManagedObjectWaitList(
            (*this).isolate_,
            size_of::<FutexManagedObjectWaitList>(),
            shared_ptr::<FutexManagedObjectWaitList, *mut FutexManagedObjectWaitList>::__Cr_new_T_d58d3(ptr),
            allocation_type::kSharedOld,
        );
        {
            rt::local!(t_1, WasmValue);
            WasmValue::ctor_DirectHandle_Object(
                t_1,
                DirectHandle::<Object>::new_T_669::<Managed<FutexManagedObjectWaitList>>(managed),
                kWasmWaitqueueRef.AsNonNull().base.to_CanonicalValueType(),
            );
            (*result).runtime_value = *t_1;
        }
    }

    pub unsafe fn DoReturn(this: *mut Self, decoder: *mut WasmFullDecoder_a2bc, p2: u32) {
        (*this).end_found_ = true;
        // End decoding on "end". Note: We need this because we do not know the length
        // of a constant expression while decoding it.
        Decoder::set_end(decoder as *mut Decoder, Decoder::pc(decoder as *const Decoder).add(1));
        if Self::generate_value(this) {
            (*this).computed_value_ = (*WasmFullDecoder_a2bc::stack_value(decoder, 1)).runtime_value;
        }
    }
}

/// An interface for WasmFullDecoder used to decode constant expressions.
/// This interface has two modes: only validation (when {isolate_ == nullptr}),
/// and code-generation (when {isolate_ != nullptr}). We merge two distinct
/// functionalities in one class to reduce the number of WasmFullDecoder
/// instantiations, and thus V8 binary code size.
/// In code-generation mode, the result can be retrieved with {computed_value()}
/// if {!has_error()}, or with {error()} otherwise.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpressionInterface {
    pub end_found_: bool,
    pub ends_with_struct_new_: bool,
    pub computed_value_: WasmValue,
    pub error_: MessageTemplate,
    pub module_: *const WasmModule,
    pub outer_module_: *mut WasmModule,
    pub isolate_: *mut Isolate,
    pub trusted_instance_data_: DirectHandle<WasmTrustedInstanceData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantExpressionInterface_Value {
    pub base: PcForErrors_1,
    pub type_: ValueType,
    pub runtime_value: WasmValue,
}

impl ConstantExpressionInterface_Value {
    #[inline]
    pub unsafe fn new_u8_ptr_ref_fd04(args: *const u8, args_2: IndependentHeapType) -> Self {
        let mut this =
            Self { base: rt::room!(PcForErrors_1), type_: rt::room!(ValueType), runtime_value: rt::room!(WasmValue) };
        *(&raw mut this as *mut ValueBase_FullValidationTag) =
            ValueBase_FullValidationTag::new(args, args_2.base.to_ValueType());
        this.runtime_value = WasmValue::new();
        this
    }

    #[inline]
    pub unsafe fn new(args: *const u8, args_2: ValueType) -> Self {
        let mut this =
            Self { base: rt::room!(PcForErrors_1), type_: rt::room!(ValueType), runtime_value: rt::room!(WasmValue) };
        *(&raw mut this as *mut ValueBase_FullValidationTag) = ValueBase_FullValidationTag::new(args, args_2);
        this.runtime_value = WasmValue::new();
        this
    }

    #[inline]
    pub unsafe fn new_mutrtcvoid_34f8(args: *mut *mut rt::c_void, args_2: IndependentHeapType) -> Self {
        let mut this =
            Self { base: rt::room!(PcForErrors_1), type_: rt::room!(ValueType), runtime_value: rt::room!(WasmValue) };
        *(&raw mut this as *mut ValueBase_FullValidationTag) =
            ValueBase_FullValidationTag::new(std::ptr::null::<u8>(), args_2.base.to_ValueType());
        this.runtime_value = WasmValue::new();
        this
    }
}

impl ConstantExpressionInterface {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        module: *const WasmModule,
        isolate: *mut Isolate,
        trusted_instance_data: DirectHandle<WasmTrustedInstanceData>,
    ) {
        (*this).end_found_ = false;
        (*this).ends_with_struct_new_ = false;
        (*this).computed_value_ = WasmValue::new();
        (*this).error_ = message_template::kNone;
        (*this).module_ = module;
        (*this).outer_module_ = std::ptr::null_mut::<WasmModule>();
        (*this).isolate_ = isolate;
        (*this).trusted_instance_data_ = trusted_instance_data;
    }

    #[inline]
    pub unsafe fn new(outer_module: *mut WasmModule) -> Self {
        Self {
            end_found_: false,
            ends_with_struct_new_: false,
            computed_value_: WasmValue::new(),
            error_: message_template::kNone,
            module_: std::ptr::null::<WasmModule>(),
            outer_module_: outer_module,
            isolate_: std::ptr::null_mut::<Isolate>(),
            trusted_instance_data_: DirectHandle::<WasmTrustedInstanceData>::new(),
        }
    }

    #[inline(always)]
    pub unsafe fn AtomicFence(this: *mut Self, decoder: *mut WasmFullDecoder_a2bc, imm: *const MemoryOrderImmediate) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn AtomicOp(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        opcode: WasmOpcode,
        args: *const ConstantExpressionInterface_Value,
        argc: usize,
        imm: *const MemoryAccessImmediate,
        result: *mut ConstantExpressionInterface_Value,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn LocalGet(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        result: *mut ConstantExpressionInterface_Value,
        imm: *const IndexImmediate,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn PopControl(
        this: *mut Self,
        decoder: *mut WasmFullDecoder_a2bc,
        block: *mut wasm_ControlBase_6524d<ConstantExpressionInterface_Value>,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline(always)]
    pub unsafe fn Trap(this: *mut Self, decoder: *mut WasmFullDecoder_a2bc, reason: TrapReason) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn computed_value(this: *const Self) -> WasmValue {
        // The value has to be initialized.
        (*this).computed_value_
    }

    #[inline]
    pub unsafe fn end_found(this: *const Self) -> bool { (*this).end_found_ }

    #[inline]
    pub unsafe fn ends_with_struct_new(this: *const Self) -> bool { (*this).ends_with_struct_new_ }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { (*this).error_ != message_template::kNone }

    #[inline]
    pub unsafe fn error(this: *const Self) -> MessageTemplate { (*this).error_ }

    #[inline]
    pub unsafe fn generate_value(this: *const Self) -> bool { !(*this).isolate_.is_null() && !Self::has_error(this) }
}
