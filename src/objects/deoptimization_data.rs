// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/deoptimization-data-inl.h, src/objects/deoptimization-data.cc, src/objects/deoptimization-data.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{Vector_const_u8, Vector_u8};
use crate::src::base::vlq::{VLQDecode, VLQDecodeUnsigned};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{PtrComprCageBase, allocation_type};
use crate::src::common::ptr_compr::GetPtrComprCageBase;
use crate::src::copies::base::logging::CmpNEImpl_37ee;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_0af0c, __Cr_function_fn_28de9, __Cr_function_fn_41395, __Cr_function_fn_51a0d,
    __Cr_function_fn_a3f28, __Cr_function_fn_ddb46,
};
use crate::src::deoptimizer::translation_opcode::{
    IsTranslationFrameOpcode, IsTranslationJsFrameOpcode, TranslationOpcode, TranslationOpcodeIsBegin,
    TranslationOpcodeOperandCount, kNumTranslationOpcodes, translation_opcode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle_Object, Handle_DeoptimizationData, Handle_Object, UncheckedCast_c193};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_MaybeObject_Tagged, Cast_SharedFunctionInfo_Object_Tagged, Cast_Smi_7dbb, Is_BytecodeArray_Object,
    Is_RegExpData_Object, TrustedCast_142d, TrustedCast_6351, TrustedCast_69a8, TrustedCast_9421, TrustedCast_9b00,
    TrustedCast_BytecodeArray_Object_Tagged, TrustedCast_RegExpData_Object_Tagged, TrustedCast_Smi_61bf,
    TrustedCast_f253,
};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{
    ProtectedFixedArray, TaggedArrayBase_6b0d, TaggedArrayBase_a8fc, TrustedWeakFixedArray,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::js_regexp::RegExpData;
use crate::src::objects::shared_function_info::SharedFunctionInfoWrapper;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, Tagged_DeoptimizationFrameTranslation, Tagged_DeoptimizationLiteralArray, Tagged_MaybeObject,
    Tagged_Object, Tagged_ProtectedFixedArray, Tagged_SharedFunctionInfo, Tagged_Smi,
    Tagged_TrustedPodArray_InliningPosition, Tagged_Union_Smi_TrustedObject, Tagged_d2ec,
};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::BytecodeOffset;

impl DeoptimizationData {
    #[inline]
    pub unsafe fn FrameTranslation(this: *const Self) -> Tagged_DeoptimizationFrameTranslation {
        TrustedCast_69a8(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kFrameTranslationIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetFrameTranslation(this: *mut Self, value: Tagged_DeoptimizationFrameTranslation) {
        TaggedArrayBase_a8fc::set(
            &raw mut (*this).base.base,
            Self::kFrameTranslationIndex as u32,
            Tagged_Union_Smi_TrustedObject::new_DeoptimizationFrameTranslation(value),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn InlinedFunctionCount(this: *const Self) -> Tagged_Smi {
        TrustedCast_Smi_61bf(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kInlinedFunctionCountIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetInlinedFunctionCount(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kInlinedFunctionCountIndex as u32, value);
    }

    #[inline]
    pub unsafe fn ProtectedLiteralArray(this: *const Self) -> Tagged_ProtectedFixedArray {
        TrustedCast_142d(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kProtectedLiteralArrayIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetProtectedLiteralArray(this: *mut Self, value: Tagged_ProtectedFixedArray) {
        TaggedArrayBase_a8fc::set(
            &raw mut (*this).base.base,
            Self::kProtectedLiteralArrayIndex as u32,
            Tagged_Union_Smi_TrustedObject::new_ProtectedFixedArray(value),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn LiteralArray(this: *const Self) -> Tagged_DeoptimizationLiteralArray {
        TrustedCast_9421(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kLiteralArrayIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetLiteralArray(this: *mut Self, value: Tagged_DeoptimizationLiteralArray) {
        TaggedArrayBase_a8fc::set(
            &raw mut (*this).base.base,
            Self::kLiteralArrayIndex as u32,
            Tagged_Union_Smi_TrustedObject::new_DeoptimizationLiteralArray(value),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn SetOsrBytecodeOffset(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kOsrBytecodeOffsetIndex as u32, value);
    }

    #[inline]
    pub unsafe fn SetOsrPcOffset(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kOsrPcOffsetIndex as u32, value);
    }

    #[inline]
    pub unsafe fn OptimizationId(this: *const Self) -> Tagged_Smi {
        TrustedCast_Smi_61bf(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kOptimizationIdIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetOptimizationId(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kOptimizationIdIndex as u32, value);
    }

    #[inline]
    pub unsafe fn SetWrappedSharedFunctionInfo(this: *mut Self, value: Tagged_d2ec) {
        TaggedArrayBase_a8fc::set(
            &raw mut (*this).base.base,
            Self::kWrappedSharedFunctionInfoIndex as u32,
            Tagged_Union_Smi_TrustedObject::new_4e29(value),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn WrappedSharedFunctionInfo(this: *const Self) -> Tagged_d2ec {
        TrustedCast_9b00(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kWrappedSharedFunctionInfoIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn InliningPositions(this: *const Self) -> Tagged_TrustedPodArray_InliningPosition {
        TrustedCast_6351(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kInliningPositionsIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetInliningPositions(this: *mut Self, value: Tagged_TrustedPodArray_InliningPosition) {
        TaggedArrayBase_a8fc::set(
            &raw mut (*this).base.base,
            Self::kInliningPositionsIndex as u32,
            Tagged_Union_Smi_TrustedObject::new_TrustedPodArray_InliningPosition(value),
            TaggedArrayBase_a8fc::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn DeoptExitStart(this: *const Self) -> Tagged_Smi {
        TrustedCast_Smi_61bf(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kDeoptExitStartIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetDeoptExitStart(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kDeoptExitStartIndex as u32, value);
    }

    #[inline]
    pub unsafe fn EagerDeoptCount(this: *const Self) -> Tagged_Smi {
        TrustedCast_Smi_61bf(
            TaggedArrayBase_a8fc::get(&raw const (*this).base.base, Self::kEagerDeoptCountIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetEagerDeoptCount(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kEagerDeoptCountIndex as u32, value);
    }

    #[inline]
    pub unsafe fn SetLazyDeoptCount(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kLazyDeoptCountIndex as u32, value);
    }

    #[inline]
    pub unsafe fn BytecodeOffsetRaw(this: *const Self, i: i32) -> Tagged_Smi {
        Cast_Smi_7dbb(
            TaggedArrayBase_a8fc::get(
                &raw const (*this).base.base,
                Self::IndexForEntry(i).wrapping_add(Self::kBytecodeOffsetRawOffset) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetBytecodeOffsetRaw(this: *mut Self, i: i32, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(
            &raw mut (*this).base.base,
            Self::IndexForEntry(i).wrapping_add(Self::kBytecodeOffsetRawOffset) as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn SetTranslationIndex(this: *mut Self, i: i32, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(
            &raw mut (*this).base.base,
            Self::IndexForEntry(i).wrapping_add(Self::kTranslationIndexOffset) as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn TranslationIndex(this: *const Self, i: i32) -> Tagged_Smi {
        Cast_Smi_7dbb(
            TaggedArrayBase_a8fc::get(
                &raw const (*this).base.base,
                Self::IndexForEntry(i).wrapping_add(Self::kTranslationIndexOffset) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Pc(this: *const Self, i: i32) -> Tagged_Smi {
        Cast_Smi_7dbb(
            TaggedArrayBase_a8fc::get(
                &raw const (*this).base.base,
                Self::IndexForEntry(i).wrapping_add(Self::kPcOffset) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetPc(this: *mut Self, i: i32, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(
            &raw mut (*this).base.base,
            Self::IndexForEntry(i).wrapping_add(Self::kPcOffset) as u32,
            value,
        );
    }

    #[inline]
    pub unsafe fn GetSharedFunctionInfo(this: *const Self) -> Tagged_SharedFunctionInfo {
        SharedFunctionInfoWrapper::shared_info(
            TrustedCast_f253(Self::WrappedSharedFunctionInfo(this), SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }

    #[inline]
    pub unsafe fn GetBytecodeOffsetOrBuiltinContinuationId(this: *const Self, i: i32) -> BytecodeOffset {
        BytecodeOffset::new(Self::BytecodeOffsetRaw(this, i).value())
    }

    #[inline]
    pub unsafe fn SetBytecodeOffset(this: *mut Self, i: i32, value: BytecodeOffset) {
        Self::SetBytecodeOffsetRaw(this, i, Smi::FromInt(value.ToInt()));
    }

    #[inline]
    pub unsafe fn DeoptCount(this: *const Self) -> u32 {
        let len = *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
            &raw const (*this).base.base.base,
        ));
        len.wrapping_sub(Self::kFirstDeoptEntryIndex as u32) / Self::kDeoptEntrySize as u32
    }
}

impl DeoptimizationLiteralArray {
    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> Tagged_Object {
        Self::get_PtrComprCageBase(this, GetPtrComprCageBase(), index)
    }

    #[inline]
    pub unsafe fn get_PtrComprCageBase(this: *const Self, cage_base: PtrComprCageBase, index: i32) -> Tagged_Object {
        let maybe = TaggedArrayBase_6b0d::get(this as *const TaggedArrayBase_6b0d, index as u32);
        rt::check!(!maybe.base.IsCleared(), V8_Fatal, c"!maybe.IsCleared()");
        maybe.base.GetHeapObjectOrSmi()
    }

    #[inline]
    pub unsafe fn get_raw(this: *const Self, index: i32) -> Tagged_MaybeObject {
        TaggedArrayBase_6b0d::get(this as *const TaggedArrayBase_6b0d, index as u32)
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: Tagged_Object) {
        let mut maybe = Tagged_MaybeObject::new_Object(value);
        if Is_BytecodeArray_Object(value) {
            // The BytecodeArray lives in trusted space, so we cannot reference it from
            // a fixed array. However, we can use the BytecodeArray's wrapper object,
            // which exists for exactly this purpose.
            Tagged_MaybeObject::op_assign_BytecodeWrapper(
                &raw mut maybe,
                BytecodeArray::wrapper(
                    TrustedCast_BytecodeArray_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
            );
        } else if Is_RegExpData_Object(value) {
            // Store the RegExpData wrapper if the sandbox is enabled, as data lives in
            // trusted space. We can't store a tagged value to a trusted space object
            // inside the sandbox, we'd need to go through the trusted pointer table.
            // Otherwise we can store the RegExpData object directly.
            Tagged_MaybeObject::op_assign_RegExpDataWrapper(
                &raw mut maybe,
                RegExpData::wrapper(
                    TrustedCast_RegExpData_Object_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
            );
        } else if Code::IsWeakObjectInDeoptimizationLiteralArray(value) {
            Tagged_MaybeObject::op_assign_Weak_HeapObject(
                &raw mut maybe,
                MakeWeak_HeapObject(Cast_HeapObject_MaybeObject_Tagged(maybe, SourceLocation::CurrentIfDebug())),
            );
        }
        TaggedArrayBase_6b0d::set(
            this as *mut TaggedArrayBase_6b0d,
            index as u32,
            maybe,
            TaggedArrayBase_6b0d::kDefaultMode,
        );
    }
}

impl DeoptimizationLiteral {
    pub unsafe fn Reify_Isolate(this: *const Self, isolate: *mut Isolate) -> DirectHandle_Object {
        (*this).Validate();
        match (*this).kind_ {
            deoptimization_literal_kind::kObject => return DirectHandle_Object::new_Object((*this).object_),
            deoptimization_literal_kind::kNumber => {
                return DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_1(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    *(*this).number_(),
                ));
            }
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DirectHandle_Object::new_BigInt(BigInt::FromInt64_Isolate(
                    isolate,
                    *(*this).int64_(),
                    allocation_type::kOld,
                ));
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DirectHandle_Object::new_BigInt(BigInt::FromUint64_Isolate(
                    isolate,
                    *(*this).uint64_(),
                    allocation_type::kOld,
                ));
            }
            deoptimization_literal_kind::kWasmI31Ref
            | deoptimization_literal_kind::kWasmInt32
            | deoptimization_literal_kind::kWasmFloat32
            | deoptimization_literal_kind::kWasmFloat64
            | deoptimization_literal_kind::kInvalid => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Reify_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> DirectHandle_Object {
        (*this).Validate();
        match (*this).kind_ {
            deoptimization_literal_kind::kObject => return DirectHandle_Object::new_Object((*this).object_),
            deoptimization_literal_kind::kNumber => {
                return DirectHandle_Object::new_Number(FactoryBase_LocalFactory::NewNumber_1(
                    LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                    *(*this).number_(),
                ));
            }
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DirectHandle_Object::new_BigInt(BigInt::FromInt64_LocalIsolate(
                    isolate,
                    *(*this).int64_(),
                    allocation_type::kOld,
                ));
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DirectHandle_Object::new_BigInt(BigInt::FromUint64_LocalIsolate(
                    isolate,
                    *(*this).uint64_(),
                    allocation_type::kOld,
                ));
            }
            deoptimization_literal_kind::kWasmI31Ref
            | deoptimization_literal_kind::kWasmInt32
            | deoptimization_literal_kind::kWasmFloat32
            | deoptimization_literal_kind::kWasmFloat64
            | deoptimization_literal_kind::kInvalid => {}
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SerializationSize(this: *const Self) -> usize {
        match (*this).kind_ {
            deoptimization_literal_kind::kInvalid
            | deoptimization_literal_kind::kObject
            | deoptimization_literal_kind::kNumber => {}
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DeoptimizationLiteral_SerializationSize_kSizeOfKind + size_of::<isize>();
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DeoptimizationLiteral_SerializationSize_kSizeOfKind + size_of::<usize>();
            }
            deoptimization_literal_kind::kWasmI31Ref | deoptimization_literal_kind::kWasmInt32 => {
                return DeoptimizationLiteral_SerializationSize_kSizeOfKind + size_of::<i32>();
            }
            deoptimization_literal_kind::kWasmFloat32 => {
                return DeoptimizationLiteral_SerializationSize_kSizeOfKind + size_of::<Float32>();
            }
            deoptimization_literal_kind::kWasmFloat64 => {
                return DeoptimizationLiteral_SerializationSize_kSizeOfKind + size_of::<Float64>();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub const DeoptimizationLiteral_SerializationSize_kSizeOfKind: usize = 1;

impl DeoptimizationLiteral {
    pub unsafe fn Write(this: *const Self, mut buffer: Vector_u8) -> usize {
        *buffer.op_index(0) = (*this).kind();
        Vector_u8::op_add_assign(&raw mut buffer, DeoptimizationLiteral_Write_kSizeOfKind);
        let WriteValue = DeoptimizationLiteral_Write_Lambda { buffer };
        match (*this).kind_ {
            deoptimization_literal_kind::kInvalid
            | deoptimization_literal_kind::kObject
            | deoptimization_literal_kind::kNumber => {}
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DeoptimizationLiteral_Write_Lambda::call_isize(&raw const WriteValue, *(*this).int64_());
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DeoptimizationLiteral_Write_Lambda::call_usize(&raw const WriteValue, *(*this).uint64_());
            }
            deoptimization_literal_kind::kWasmI31Ref | deoptimization_literal_kind::kWasmInt32 => {
                return DeoptimizationLiteral_Write_Lambda::call_i32(&raw const WriteValue, *(*this).int32_());
            }
            deoptimization_literal_kind::kWasmFloat32 => {
                return DeoptimizationLiteral_Write_Lambda::call_Float32(&raw const WriteValue, *(*this).float32_());
            }
            deoptimization_literal_kind::kWasmFloat64 => {
                return DeoptimizationLiteral_Write_Lambda::call_Float64(&raw const WriteValue, *(*this).float64_());
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub const DeoptimizationLiteral_Write_kSizeOfKind: usize = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteral_Write_Lambda {
    pub buffer: Vector_u8,
}

impl DeoptimizationLiteral_Write_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, value: i32) -> usize {
        ((*this).buffer.data() as *mut i32).write_unaligned(value);
        size_of::<i32>() + DeoptimizationLiteral_Write_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_isize(this: *const Self, value: isize) -> usize {
        ((*this).buffer.data() as *mut isize).write_unaligned(value);
        size_of::<isize>() + DeoptimizationLiteral_Write_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: usize) -> usize {
        ((*this).buffer.data() as *mut usize).write_unaligned(value);
        size_of::<usize>() + DeoptimizationLiteral_Write_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_Float32(this: *const Self, mut value: Float32) -> usize {
        rt::memcpy_inline(
            (*this).buffer.data() as *mut rt::c_void,
            &raw mut value as *const rt::c_void,
            size_of::<Float32>(),
        );
        size_of::<Float32>() + DeoptimizationLiteral_Write_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_Float64(this: *const Self, mut value: Float64) -> usize {
        rt::memcpy_inline(
            (*this).buffer.data() as *mut rt::c_void,
            &raw mut value as *const rt::c_void,
            size_of::<Float64>(),
        );
        size_of::<Float64>() + DeoptimizationLiteral_Write_kSizeOfKind
    }
}

impl DeoptimizationLiteral {
    // static
    pub unsafe fn Read(mut buffer: Vector_const_u8, out: *mut Self) -> usize {
        let kind = *buffer.op_index(0);
        Vector_const_u8::op_add_assign(&raw mut buffer, DeoptimizationLiteral_Read_kSizeOfKind);
        let Read = DeoptimizationLiteral_Read_Lambda_114 { _empty: 0 };
        match kind {
            deoptimization_literal_kind::kInvalid
            | deoptimization_literal_kind::kObject
            | deoptimization_literal_kind::kNumber => {}
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_isize_isize(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_fn_51a0d::new()).0,
                );
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_usize_usize(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_fn_ddb46::new()).0,
                );
            }
            deoptimization_literal_kind::kWasmI31Ref => {
                return {
                    rt::large_temp!(t_1, __Cr_function_fn_28de9);
                    DeoptimizationLiteral_Read_Lambda_114::call_i32_Tagged_Smi(&raw const Read, buffer, out, {
                        __Cr_function_fn_28de9::ctor_Lambda_void(
                            t_1.p(),
                            DeoptimizationLiteral_Read_Lambda_142 { _empty: 0 },
                        );
                        t_1.live()
                    })
                };
            }
            deoptimization_literal_kind::kWasmInt32 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_i32_i32(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_fn_41395::new()).0,
                );
            }
            deoptimization_literal_kind::kWasmFloat32 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_Float32_Float32(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_fn_0af0c::new()).0,
                );
            }
            deoptimization_literal_kind::kWasmFloat64 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_Float64_Float64(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_fn_a3f28::new()).0,
                );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub const DeoptimizationLiteral_Read_kSizeOfKind: usize = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteral_Read_Lambda_114 {
    pub _empty: u8,
}

impl DeoptimizationLiteral_Read_Lambda_114 {
    #[inline]
    pub unsafe fn call_i32_i32(
        this: *const Self,
        buffer: Vector_const_u8,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_fn_41395,
    ) -> usize {
        let value: i32 = (buffer.data() as *const i32).read_unaligned();
        let result_value: i32 =
            if __Cr_function_fn_41395::to_bool(convert) { __Cr_function_fn_41395::call(convert, value) } else { value };
        *out = DeoptimizationLiteral::new_i32(result_value);
        size_of::<i32>() + DeoptimizationLiteral_Read_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_i32_Tagged_Smi(
        this: *const Self,
        buffer: Vector_const_u8,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_fn_28de9,
    ) -> usize {
        let value: i32 = (buffer.data() as *const i32).read_unaligned();
        let mut result_value = Tagged_Smi::new();
        result_value = __Cr_function_fn_28de9::call(convert, value);
        *out = DeoptimizationLiteral::new_Tagged_Smi(result_value);
        size_of::<i32>() + DeoptimizationLiteral_Read_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_isize_isize(
        this: *const Self,
        buffer: Vector_const_u8,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_fn_51a0d,
    ) -> usize {
        let value: isize = (buffer.data() as *const isize).read_unaligned();
        let result_value: isize =
            if __Cr_function_fn_51a0d::to_bool(convert) { __Cr_function_fn_51a0d::call(convert, value) } else { value };
        *out = DeoptimizationLiteral::new_isize(result_value);
        size_of::<isize>() + DeoptimizationLiteral_Read_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_usize_usize(
        this: *const Self,
        buffer: Vector_const_u8,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_fn_ddb46,
    ) -> usize {
        let value: usize = (buffer.data() as *const usize).read_unaligned();
        let result_value: usize =
            if __Cr_function_fn_ddb46::to_bool(convert) { __Cr_function_fn_ddb46::call(convert, value) } else { value };
        *out = DeoptimizationLiteral::new_usize(result_value);
        size_of::<usize>() + DeoptimizationLiteral_Read_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_Float32_Float32(
        this: *const Self,
        buffer: Vector_const_u8,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_fn_0af0c,
    ) -> usize {
        let mut value = Float32::new();
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, buffer.data() as *const rt::c_void, size_of::<Float32>());
        let mut result_value = Float32::new();
        result_value =
            if __Cr_function_fn_0af0c::to_bool(convert) { __Cr_function_fn_0af0c::call(convert, value) } else { value };
        *out = DeoptimizationLiteral::new_Float32(result_value);
        size_of::<Float32>() + DeoptimizationLiteral_Read_kSizeOfKind
    }

    #[inline]
    pub unsafe fn call_Float64_Float64(
        this: *const Self,
        buffer: Vector_const_u8,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_fn_a3f28,
    ) -> usize {
        let mut value = Float64::new();
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, buffer.data() as *const rt::c_void, size_of::<Float64>());
        let mut result_value = Float64::new();
        result_value =
            if __Cr_function_fn_a3f28::to_bool(convert) { __Cr_function_fn_a3f28::call(convert, value) } else { value };
        *out = DeoptimizationLiteral::new_Float64(result_value);
        size_of::<Float64>() + DeoptimizationLiteral_Read_kSizeOfKind
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteral_Read_Lambda_142 {
    pub _empty: u8,
}

impl DeoptimizationLiteral_Read_Lambda_142 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: i32) -> Tagged_Smi { Smi::FromInt(value) }
}

impl DeoptimizationData {
    // TODO(375937549): Convert deopt_entry_count to uint32_t.
    pub unsafe fn New(isolate: *mut Isolate, deopt_entry_count: i32) -> Handle_DeoptimizationData {
        UncheckedCast_c193(FactoryBase_Factory::NewProtectedFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::LengthFor(deopt_entry_count) as u32,
        ))
    }

    pub unsafe fn New_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        deopt_entry_count: i32,
    ) -> Handle_DeoptimizationData {
        UncheckedCast_c193(FactoryBase_LocalFactory::NewProtectedFixedArray(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            Self::LengthFor(deopt_entry_count) as u32,
        ))
    }

    pub unsafe fn Empty(isolate: *mut Isolate) -> Handle_DeoptimizationData {
        UncheckedCast_c193(Factory::empty_protected_fixed_array(Isolate::factory(isolate)))
    }

    pub unsafe fn Empty_LocalIsolate_ptr(isolate: *mut LocalIsolate) -> Handle_DeoptimizationData {
        UncheckedCast_c193(FactoryBase_LocalFactory::empty_protected_fixed_array(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory
        ))
    }

    pub unsafe fn GetInlinedFunction(this: *mut Self, index: i32) -> Tagged_SharedFunctionInfo {
        if index == -1 {
            Self::GetSharedFunctionInfo(this)
        } else {
            Cast_SharedFunctionInfo_Object_Tagged(
                DeoptimizationLiteralArray::get(Self::LiteralArray(this).op_arrow(), index),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }
}

impl DeoptTranslationIterator {
    pub unsafe fn ctor(this: *mut Self, buffer: Vector_const_u8, index: i32) {
        (*this).buffer_ = buffer;
        (*this).index_ = index;
        (*this).remaining_ops_to_use_from_previous_translation_ = 0;
        (*this).previous_index_ = 0;
        (*this).ops_since_previous_index_was_updated_ = 0;
    }
}

impl DeoptimizationFrameTranslation_Iterator_ {
    pub unsafe fn ctor(this: *mut Self, buffer: Tagged_DeoptimizationFrameTranslation, index: i32) {
        DeoptTranslationIterator::ctor(
            this as *mut DeoptTranslationIterator,
            Vector_u8::new_u8_ptr(
                PrimitiveArrayBase_TrustedByteArray_4388::begin(&raw mut (*buffer.op_arrow()).base.base),
                *SafeHeapObjectSize::base_value_a903e(&mut TrustedFixedArrayBase::ulength(
                    &raw const (*buffer.op_arrow()).base.base.base,
                )) as usize,
            )
            .to_Vector_const_u8_u8(),
            index,
        );
        _ = DisallowGarbageCollection::new();
    }
}

impl DeoptTranslationIterator {
    pub unsafe fn NextOperand(this: *mut Self) -> i32 {
        if (*this).remaining_ops_to_use_from_previous_translation_ != 0 {
            let value = VLQDecode((*this).buffer_.begin(), &raw mut (*this).previous_index_);
            value
        } else {
            let value = VLQDecode((*this).buffer_.begin(), &raw mut (*this).index_);
            value
        }
    }

    pub unsafe fn NextOpcodeAtPreviousIndex(this: *mut Self) -> TranslationOpcode {
        let opcode = *(*this).buffer_.op_index({
            let v_1 = (*this).previous_index_;
            (*this).previous_index_ = v_1.wrapping_add(1);
            v_1
        } as usize) as TranslationOpcode;
        opcode
    }

    pub unsafe fn NextUnsignedOperandAtPreviousIndex(this: *mut Self) -> u32 {
        let value = VLQDecodeUnsigned((*this).buffer_.begin(), &raw mut (*this).previous_index_);
        value
    }

    pub unsafe fn NextOperandUnsigned(this: *mut Self) -> u32 {
        if (*this).remaining_ops_to_use_from_previous_translation_ != 0 {
            Self::NextUnsignedOperandAtPreviousIndex(this)
        } else {
            let value = VLQDecodeUnsigned((*this).buffer_.begin(), &raw mut (*this).index_);
            value
        }
    }

    pub unsafe fn NextOpcode(this: *mut Self) -> TranslationOpcode {
        if (*this).remaining_ops_to_use_from_previous_translation_ != 0 {
            (*this).remaining_ops_to_use_from_previous_translation_ =
                (*this).remaining_ops_to_use_from_previous_translation_.wrapping_sub(1);
        }
        if (*this).remaining_ops_to_use_from_previous_translation_ != 0 {
            return Self::NextOpcodeAtPreviousIndex(this);
        }
        let _cmp = CmpLTImpl_i32_i32((*this).index_, (*this).buffer_.length());
        rt::check!(_cmp, V8_Fatal, c"index_ < buffer_.length()");
        let mut opcode_byte = *(*this).buffer_.op_index({
            let v_1 = (*this).index_;
            (*this).index_ = v_1.wrapping_add(1);
            v_1
        } as usize);
        // If the opcode byte is greater than any valid opcode, then the opcode is
        // implicitly MATCH_PREVIOUS_TRANSLATION and the operand is the opcode byte
        // minus kNumTranslationOpcodes. This special-case encoding of the most common
        // opcode saves some memory.
        if opcode_byte as i32 >= kNumTranslationOpcodes {
            (*this).remaining_ops_to_use_from_previous_translation_ =
                (opcode_byte as i32).wrapping_sub(kNumTranslationOpcodes);
            opcode_byte = translation_opcode::MATCH_PREVIOUS_TRANSLATION as u8;
        } else if opcode_byte == translation_opcode::MATCH_PREVIOUS_TRANSLATION as u8 {
            (*this).remaining_ops_to_use_from_previous_translation_ = Self::NextOperandUnsigned(this) as i32;
        }
        let mut opcode = opcode_byte as TranslationOpcode;
        if TranslationOpcodeIsBegin(opcode) {
            let mut temp_index = (*this).index_;
            // The first argument for BEGIN is the distance, in bytes, since the
            // previous BEGIN, or zero to indicate that MATCH_PREVIOUS_TRANSLATION will
            // not be used in this translation.
            let lookback_distance = VLQDecodeUnsigned((*this).buffer_.begin(), &raw mut temp_index);
            if lookback_distance != 0 {
                (*this).previous_index_ =
                    ((*this).index_.wrapping_sub(1) as u32).wrapping_sub(lookback_distance) as i32;
            }
            (*this).ops_since_previous_index_was_updated_ = 1;
        } else if opcode == translation_opcode::MATCH_PREVIOUS_TRANSLATION {
            let mut i: i32 = 0;
            while i < (*this).ops_since_previous_index_was_updated_ {
                Self::SkipOpcodeAndItsOperandsAtPreviousIndex(this);
                i = i.wrapping_add(1);
            }
            (*this).ops_since_previous_index_was_updated_ = 0;
            opcode = Self::NextOpcodeAtPreviousIndex(this);
        } else {
            (*this).ops_since_previous_index_was_updated_ =
                (*this).ops_since_previous_index_was_updated_.wrapping_add(1);
        }
        opcode
    }

    pub unsafe fn EnterBeginOpcode(this: *mut Self) -> DeoptimizationFrameTranslation_FrameCount {
        let opcode = Self::NextOpcode(this);
        Self::NextOperand(this);
        let frame_count = Self::NextOperand(this);
        let jsframe_count = Self::NextOperand(this);
        DeoptimizationFrameTranslation_FrameCount { total_frame_count: frame_count, js_frame_count: jsframe_count }
    }

    pub unsafe fn SeekNextJSFrame(this: *mut Self) -> TranslationOpcode {
        while Self::HasNextOpcode(this) {
            let opcode = Self::NextOpcode(this);
            if IsTranslationJsFrameOpcode(opcode) {
                return opcode;
            } else {
                // Skip over operands to advance to the next opcode.
                Self::SkipOperands(this, TranslationOpcodeOperandCount(opcode));
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SeekNextFrame(this: *mut Self) -> TranslationOpcode {
        while Self::HasNextOpcode(this) {
            let opcode = Self::NextOpcode(this);
            if IsTranslationFrameOpcode(opcode) {
                return opcode;
            } else {
                // Skip over operands to advance to the next opcode.
                Self::SkipOperands(this, TranslationOpcodeOperandCount(opcode));
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn HasNextOpcode(this: *const Self) -> bool {
        (*this).index_ < (*this).buffer_.length() || (*this).remaining_ops_to_use_from_previous_translation_ > 1
    }

    pub unsafe fn SkipOpcodeAndItsOperandsAtPreviousIndex(this: *mut Self) {
        let opcode = Self::NextOpcodeAtPreviousIndex(this);
        let mut count = TranslationOpcodeOperandCount(opcode);
        while count != 0 {
            Self::NextUnsignedOperandAtPreviousIndex(this);
            count = count.wrapping_sub(1);
        }
    }
}

// This class holds data required during deoptimization. It does not have its
// own instance type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteralArray {
    pub base: TrustedWeakFixedArray,
}

pub type DeoptimizationLiteralKind = u8;
pub mod deoptimization_literal_kind {
    pub const kObject: u8 = 0;
    pub const kNumber: u8 = 1;
    pub const kSignedBigInt64: u8 = 2;
    pub const kUnsignedBigInt64: u8 = 3;
    pub const kInvalid: u8 = 4;
    pub const kWasmI31Ref: u8 = 5;
    pub const kWasmInt32: u8 = 6;
    pub const kWasmFloat32: u8 = 7;
    pub const kWasmFloat64: u8 = 8;
    pub const kWasmInt64: u8 = kSignedBigInt64;
}

// A deoptimization literal during code generation. For JS this is transformed
// into a heap object after code generation. For Wasm the DeoptimizationLiteral
// is directly used by the deoptimizer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteral {
    pub kind_: DeoptimizationLiteralKind,
    pub object_: Handle_Object,
}

impl DeoptimizationLiteral {
    #[inline(always)]
    pub unsafe fn number_(&self) -> *mut f64 { (&raw const *self as *mut u8).add(8) as *mut f64 }

    #[inline(always)]
    pub unsafe fn float32_(&self) -> *mut Float32 { (&raw const *self as *mut u8).add(8) as *mut Float32 }

    #[inline(always)]
    pub unsafe fn float64_(&self) -> *mut Float64 { (&raw const *self as *mut u8).add(8) as *mut Float64 }

    #[inline(always)]
    pub unsafe fn int32_(&self) -> *mut i32 { (&raw const *self as *mut u8).add(8) as *mut i32 }

    #[inline(always)]
    pub unsafe fn int64_(&self) -> *mut isize { (&raw const *self as *mut u8).add(8) as *mut isize }

    #[inline(always)]
    pub unsafe fn uint64_(&self) -> *mut usize { (&raw const *self as *mut u8).add(8) as *mut usize }
}

impl DeoptimizationLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { kind_: deoptimization_literal_kind::kInvalid, object_: Handle_Object::new() } }

    #[inline]
    pub unsafe fn new_Handle_Object(object: Handle_Object) -> Self {
        let this = Self { kind_: deoptimization_literal_kind::kObject, object_: object };
        rt::check!(!this.object_.base.is_null(), V8_Fatal, c"!object_.is_null()");
        this
    }

    #[inline]
    pub unsafe fn new_Float32(number: Float32) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmFloat32, object_: rt::room!(Handle_Object) };
        *this.float32_() = number;
        this
    }

    #[inline]
    pub unsafe fn new_Float64(number: Float64) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmFloat64, object_: rt::room!(Handle_Object) };
        *this.float64_() = number;
        this
    }

    #[inline]
    pub unsafe fn new_f64(number: f64) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kNumber, object_: rt::room!(Handle_Object) };
        *this.number_() = number;
        this
    }

    #[inline]
    pub unsafe fn new_isize(signed_bigint64: isize) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kSignedBigInt64, object_: rt::room!(Handle_Object) };
        *this.int64_() = signed_bigint64;
        this
    }

    #[inline]
    pub unsafe fn new_usize(unsigned_bigint64: usize) -> Self {
        let mut this =
            Self { kind_: deoptimization_literal_kind::kUnsignedBigInt64, object_: rt::room!(Handle_Object) };
        *this.uint64_() = unsigned_bigint64;
        this
    }

    #[inline]
    pub unsafe fn new_i32(int32: i32) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmInt32, object_: rt::room!(Handle_Object) };
        *this.int32_() = int32;
        this
    }

    #[inline]
    pub unsafe fn new_Tagged_Smi(smi: Tagged_Smi) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmI31Ref, object_: rt::room!(Handle_Object) };
        *this.int32_() = smi.value();
        this
    }

    #[inline]
    pub unsafe fn IsObject(self, object: Handle_Object) -> bool {
        self.kind_ == deoptimization_literal_kind::kObject && self.object_.equals(object)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if (*this).kind_ != (*other).kind_ {
            return false;
        }
        match (*this).kind_ {
            deoptimization_literal_kind::kObject => return (*this).object_.equals((*other).object_),
            deoptimization_literal_kind::kNumber => {
                return bit_cast_usize_f64((*this).number_()) == bit_cast_usize_f64((*other).number_());
            }
            deoptimization_literal_kind::kWasmI31Ref | deoptimization_literal_kind::kWasmInt32 => {
                return *(*this).int32_() == *(*other).int32_();
            }
            deoptimization_literal_kind::kSignedBigInt64 => return *(*this).int64_() == *(*other).int64_(),
            deoptimization_literal_kind::kUnsignedBigInt64 => return *(*this).uint64_() == *(*other).uint64_(),
            deoptimization_literal_kind::kInvalid => return true,
            deoptimization_literal_kind::kWasmFloat32 => {
                return (*(*this).float32_()).get_bits() == (*(*other).float32_()).get_bits();
            }
            deoptimization_literal_kind::kWasmFloat64 => {
                return (*(*this).float64_()).get_bits() == (*(*other).float64_()).get_bits();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn GetFloat64(mut self) -> Float64 { *self.float64_() }

    #[inline]
    pub unsafe fn GetFloat32(mut self) -> Float32 { *self.float32_() }

    #[inline]
    pub unsafe fn GetInt64(mut self) -> isize { *self.int64_() }

    #[inline]
    pub unsafe fn GetInt32(mut self) -> i32 { *self.int32_() }

    #[inline]
    pub unsafe fn GetSmi(mut self) -> Tagged_Smi { Smi::FromInt(*self.int32_()) }

    #[inline]
    pub unsafe fn Validate(self) {
        let _cmp = CmpNEImpl_37ee(self.kind_, deoptimization_literal_kind::kInvalid);
        rt::check!(_cmp, V8_Fatal, c"kind_ != DeoptimizationLiteralKind::kInvalid");
    }

    #[inline]
    pub unsafe fn kind(self) -> DeoptimizationLiteralKind {
        self.Validate();
        self.kind_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationFrameTranslation {
    pub base: TrustedByteArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationFrameTranslation_FrameCount {
    pub total_frame_count: i32,
    pub js_frame_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptTranslationIterator {
    pub buffer_: Vector_const_u8,
    pub index_: i32,
    // This decrementing counter indicates how many more times to read operations
    // from the previous translation before continuing to move the index forward.
    pub remaining_ops_to_use_from_previous_translation_: i32,
    // An index into buffer_ for operations starting at a previous BEGIN, which
    // can be used to read operations referred to by MATCH_PREVIOUS_TRANSLATION.
    pub previous_index_: i32,
    // When starting a new MATCH_PREVIOUS_TRANSLATION operation, we'll need to
    // advance the previous_index_ by this many steps.
    pub ops_since_previous_index_was_updated_: i32,
}

impl DeoptTranslationIterator {
    #[inline]
    pub unsafe fn SkipOperands(this: *mut Self, n: i32) {
        for _ in 0..n {
            Self::NextOperand(this);
        }
    }
}

// Iterator over the deoptimization values. The iterator is not GC-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationFrameTranslation_Iterator_ {
    pub base: DeoptTranslationIterator,
    pub no_gc_: DisallowGarbageCollection,
}

// DeoptimizationData is a fixed array used to hold the deoptimization data for
// optimized code.  It also contains information about functions that were
// inlined.  If N different functions were inlined then the first N elements of
// the literal array will contain these functions.
//
// It can be empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationData {
    pub base: ProtectedFixedArray,
}

impl DeoptimizationData {
    // Layout description.  Indices in the array.
    pub const kFrameTranslationIndex: i32 = 0;

    pub const kInlinedFunctionCountIndex: i32 = 1;

    pub const kProtectedLiteralArrayIndex: i32 = 2;

    pub const kLiteralArrayIndex: i32 = 3;

    pub const kOsrBytecodeOffsetIndex: i32 = 4;

    pub const kOsrPcOffsetIndex: i32 = 5;

    pub const kOptimizationIdIndex: i32 = 6;

    pub const kWrappedSharedFunctionInfoIndex: i32 = 7;

    pub const kInliningPositionsIndex: i32 = 8;

    pub const kDeoptExitStartIndex: i32 = 9;

    pub const kEagerDeoptCountIndex: i32 = 10;

    pub const kLazyDeoptCountIndex: i32 = 11;

    pub const kFirstDeoptEntryIndex: i32 = 12;

    // Offsets of deopt entry elements relative to the start of the entry.
    pub const kBytecodeOffsetRawOffset: i32 = 0;

    pub const kTranslationIndexOffset: i32 = 1;

    pub const kPcOffset: i32 = 2;

    pub const kDeoptEntrySize: i32 = 3;

    pub const kNotInlinedIndex: i32 = -1;

    #[inline]
    pub unsafe fn IndexForEntry(i: i32) -> i32 {
        Self::kFirstDeoptEntryIndex.wrapping_add(i.wrapping_mul(Self::kDeoptEntrySize))
    }

    #[inline]
    pub unsafe fn LengthFor(entry_count: i32) -> i32 { Self::IndexForEntry(entry_count) }
}
