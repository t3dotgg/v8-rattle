// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/deoptimization-data-inl.h, src/objects/deoptimization-data.cc, src/objects/deoptimization-data.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{CmpLTImpl_i32_i32, V8_Fatal, base_CmpNEImpl_T_T_425_e82cf};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::base::vlq::{VLQDecode, VLQDecodeUnsigned_u8_ptr};
use crate::src::codegen::source_position::InliningPosition;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{PtrComprCageBase, allocation_type};
use crate::src::common::ptr_compr::GetPtrComprCageBase;
use crate::src::deoptimizer::translation_opcode::{
    IsTranslationFrameOpcode, IsTranslationJsFrameOpcode, TranslationOpcode, TranslationOpcodeIsBegin,
    TranslationOpcodeOperandCount, kNumTranslationOpcodes, translation_opcode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, UncheckedCast};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::casting::{
    Is_BytecodeArray_Object, Is_RegExpData_Object, TrustedCast_9b00, TrustedCast_Smi_61bf,
    internal_Cast_T_SourceLocation_520_16ead, internal_Cast_T_SourceLocation_520_82895,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_TrustedCast_T_SourceLocation_390_44d53,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{
    ProtectedFixedArray, TaggedArrayBase_6b0d, TaggedArrayBase_a8fc, TrustedWeakFixedArray, kDefaultMode,
};
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_regexp::{RegExpData, RegExpDataWrapper};
use crate::src::objects::objects::Object;
use crate::src::objects::pod_array::TrustedPodArray;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoWrapper};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
    Tagged_TrustedPodArray_InliningPosition, Tagged_Union_Smi_TrustedObject, Tagged_d2ec, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, internal_Union_e13b5};
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::BytecodeOffset;

impl DeoptimizationData {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn FrameTranslation(
        this: *const Self,
    ) -> internal_Tagged_c3d49<DeoptimizationFrameTranslation, Tagged_HeapObject> {
        internal_TrustedCast_T_SourceLocation_390_44d53::<TrustedObject, DeoptimizationFrameTranslation>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kFrameTranslationIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetFrameTranslation(
        this: *mut Self,
        value: internal_Tagged_c3d49<DeoptimizationFrameTranslation, Tagged_HeapObject>,
    ) {
        TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
            &raw mut (*this).base.base,
            Self::kFrameTranslationIndex as u32,
            Tagged_Union_Smi_TrustedObject::internal_new_T_674_97d97::<DeoptimizationFrameTranslation>(value),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn InlinedFunctionCount(this: *const Self) -> Tagged_Smi {
        TrustedCast_Smi_61bf(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kInlinedFunctionCountIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetInlinedFunctionCount(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kInlinedFunctionCountIndex as u32, value);
    }

    #[inline]
    pub unsafe fn ProtectedLiteralArray(
        this: *const Self,
    ) -> internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject> {
        internal_TrustedCast_T_SourceLocation_390_44d53::<TrustedObject, ProtectedFixedArray>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kProtectedLiteralArrayIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetProtectedLiteralArray(
        this: *mut Self,
        value: internal_Tagged_c3d49<ProtectedFixedArray, Tagged_HeapObject>,
    ) {
        TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
            &raw mut (*this).base.base,
            Self::kProtectedLiteralArrayIndex as u32,
            Tagged_Union_Smi_TrustedObject::internal_new_T_674_97d97::<ProtectedFixedArray>(value),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn LiteralArray(
        this: *const Self,
    ) -> internal_Tagged_c3d49<DeoptimizationLiteralArray, Tagged_HeapObject> {
        internal_TrustedCast_T_SourceLocation_390_44d53::<TrustedObject, DeoptimizationLiteralArray>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kLiteralArrayIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetLiteralArray(
        this: *mut Self,
        value: internal_Tagged_c3d49<DeoptimizationLiteralArray, Tagged_HeapObject>,
    ) {
        TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
            &raw mut (*this).base.base,
            Self::kLiteralArrayIndex as u32,
            Tagged_Union_Smi_TrustedObject::internal_new_T_674_97d97::<DeoptimizationLiteralArray>(value),
            kDefaultMode,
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
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kOptimizationIdIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetOptimizationId(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_a8fc::set_85c2(&raw mut (*this).base.base, Self::kOptimizationIdIndex as u32, value);
    }

    #[inline]
    pub unsafe fn SetWrappedSharedFunctionInfo(this: *mut Self, value: Tagged_d2ec) {
        TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
            &raw mut (*this).base.base,
            Self::kWrappedSharedFunctionInfoIndex as u32,
            Tagged_Union_Smi_TrustedObject::internal_new_T_674_ebd87::<
                internal_Union_e13b5<Smi, SharedFunctionInfoWrapper>,
            >(value),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn WrappedSharedFunctionInfo(this: *const Self) -> Tagged_d2ec {
        TrustedCast_9b00(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kWrappedSharedFunctionInfoIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn InliningPositions(this: *const Self) -> Tagged_TrustedPodArray_InliningPosition {
        internal_TrustedCast_T_SourceLocation_390_44d53::<TrustedObject, TrustedPodArray<InliningPosition>>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kInliningPositionsIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetInliningPositions(this: *mut Self, value: Tagged_TrustedPodArray_InliningPosition) {
        TaggedArrayBase_a8fc::set_Tagged_Union_Smi_TrustedObject(
            &raw mut (*this).base.base,
            Self::kInliningPositionsIndex as u32,
            Tagged_Union_Smi_TrustedObject::internal_new_T_674_97d97::<TrustedPodArray<InliningPosition>>(value),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn DeoptExitStart(this: *const Self) -> Tagged_Smi {
        TrustedCast_Smi_61bf(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kDeoptExitStartIndex as u32,
            ),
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
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::kEagerDeoptCountIndex as u32,
            ),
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
        internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<Smi, TrustedObject>>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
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
        internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<Smi, TrustedObject>>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
                &raw const (*this).base.base,
                Self::IndexForEntry(i).wrapping_add(Self::kTranslationIndexOffset) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Pc(this: *const Self, i: i32) -> Tagged_Smi {
        internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<Smi, TrustedObject>>(
            TaggedArrayBase_a8fc::internal_get_u32_const_c2ed7(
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
    pub unsafe fn GetSharedFunctionInfo(
        this: *const Self,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        SharedFunctionInfoWrapper::shared_info(
            internal_TrustedCast_T_SourceLocation_390_44d53::<SharedFunctionInfoWrapper, SharedFunctionInfoWrapper>(
                Self::WrappedSharedFunctionInfo(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }

    /// In case the innermost frame is a builtin continuation stub, then this field
    /// actually contains the builtin id. See uses of
    /// `Builtins::GetBuiltinFromBytecodeOffset`.
    /// TODO(olivf): Add some validation that callers do not misinterpret the
    /// result.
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
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
            &raw const (*this).base.base.base,
        ));
        len.wrapping_sub(Self::kFirstDeoptEntryIndex as u32) / Self::kDeoptEntrySize as u32
    }
}

impl DeoptimizationLiteralArray {
    /// Getters for literals. These include runtime checks that the pointer was not
    /// cleared, if the literal was held weakly.
    #[inline]
    pub unsafe fn get(this: *const Self, index: i32) -> Tagged_Object {
        Self::get_PtrComprCageBase(this, GetPtrComprCageBase(), index)
    }

    #[inline]
    pub unsafe fn get_PtrComprCageBase(this: *const Self, cage_base: PtrComprCageBase, index: i32) -> Tagged_Object {
        let maybe =
            TaggedArrayBase_6b0d::internal_get_u32_const_9e362(this as *const TaggedArrayBase_6b0d, index as u32);
        // Slots in the DeoptimizationLiteralArray should only be cleared when there
        // is no possible code path that could need that slot. This works because the
        // weakly-held deoptimization literals are basically local variables that
        // TurboFan has decided not to keep on the stack. Thus, if the deoptimization
        // literal goes away, then whatever code needed it should be unreachable. The
        // exception is currently running InstructionStream: in that case, the
        // deoptimization literals array might be the only thing keeping the target
        // object alive. Thus, when an InstructionStream is running, we strongly mark
        // all of its deoptimization literals.
        rt::check!(
            !maybe.base.IsCleared::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            V8_Fatal,
            c"!maybe.IsCleared()"
        );
        maybe.base.GetHeapObjectOrSmi::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
    }

    /// TODO(jgruber): Swap these names around. It's confusing that this
    /// WeakFixedArray subclass redefines `get` with different semantics.
    #[inline]
    pub unsafe fn get_raw(this: *const Self, index: i32) -> Tagged_MaybeObject {
        TaggedArrayBase_6b0d::internal_get_u32_const_9e362(this as *const TaggedArrayBase_6b0d, index as u32)
    }

    /// Setter for literals. This will set the object as strong or weak depending
    /// on InstructionStream::IsWeakObjectInOptimizedCode.
    #[inline]
    pub unsafe fn set(this: *mut Self, index: i32, value: Tagged_Object) {
        let mut maybe = Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(value);
        if Is_BytecodeArray_Object(value) {
            // The BytecodeArray lives in trusted space, so we cannot reference it from
            // a fixed array. However, we can use the BytecodeArray's wrapper object,
            // which exists for exactly this purpose.
            Tagged_MaybeObject::internal_op_assign_T_664_18d5d::<BytecodeWrapper>(
                &raw mut maybe,
                BytecodeArray::wrapper(
                    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<BytecodeArray>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
        } else if Is_RegExpData_Object(value) {
            // Store the RegExpData wrapper if the sandbox is enabled, as data lives in
            // trusted space. We can't store a tagged value to a trusted space object
            // inside the sandbox, we'd need to go through the trusted pointer table.
            // Otherwise we can store the RegExpData object directly.
            Tagged_MaybeObject::internal_op_assign_T_664_18d5d::<RegExpDataWrapper>(
                &raw mut maybe,
                RegExpData::wrapper(
                    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<RegExpData>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
            );
        } else if Code::IsWeakObjectInDeoptimizationLiteralArray(value) {
            Tagged_MaybeObject::op_assign_Weak_HeapObject(
                &raw mut maybe,
                MakeWeak_HeapObject(internal_Cast_T_SourceLocation_520_82895::<MaybeObject>(
                    maybe,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        }
        TaggedArrayBase_6b0d::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_1a5fa(
            this as *mut TaggedArrayBase_6b0d,
            index as u32,
            maybe,
            kDefaultMode,
        );
    }
}

impl DeoptimizationLiteral {
    pub unsafe fn Reify_Isolate(this: *const Self, isolate: *mut Isolate) -> DirectHandle<Object> {
        (*this).Validate();
        match (*this).kind_ {
            deoptimization_literal_kind::kObject => {
                return DirectHandle::<Object>::internal_new_T_674_f08ef((*this).object_);
            }
            deoptimization_literal_kind::kNumber => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<Factory>::NewNumber::<1>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        *(*this).number_(),
                    ),
                );
            }
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromInt64_Isolate(
                    isolate,
                    *(*this).int64_(),
                    allocation_type::kOld,
                ));
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromUint64_Isolate(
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

    pub unsafe fn Reify_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> DirectHandle<Object> {
        (*this).Validate();
        match (*this).kind_ {
            deoptimization_literal_kind::kObject => {
                return DirectHandle::<Object>::internal_new_T_674_f08ef((*this).object_);
            }
            deoptimization_literal_kind::kNumber => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                    FactoryBase::<LocalFactory>::NewNumber_1(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        *(*this).number_(),
                    ),
                );
            }
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromInt64_LocalIsolate(
                    isolate,
                    *(*this).int64_(),
                    allocation_type::kOld,
                ));
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromUint64_LocalIsolate(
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

    /// Serialization / deserialization support.
    /// `Write` returns the number of bytes written into the vector.
    /// `Read` writes into the out parameter and returns the number of bytes read.
    pub unsafe fn SerializationSize(this: *const Self) -> usize {
        match (*this).kind_ {
            deoptimization_literal_kind::kInvalid
            | deoptimization_literal_kind::kObject
            | deoptimization_literal_kind::kNumber => {}
            deoptimization_literal_kind::kSignedBigInt64 => return 1 + size_of::<isize>(),
            deoptimization_literal_kind::kUnsignedBigInt64 => return 1 + size_of::<usize>(),
            deoptimization_literal_kind::kWasmI31Ref | deoptimization_literal_kind::kWasmInt32 => {
                return 1 + size_of::<i32>();
            }
            deoptimization_literal_kind::kWasmFloat32 => return 1 + size_of::<Float32>(),
            deoptimization_literal_kind::kWasmFloat64 => return 1 + size_of::<Float64>(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Write(this: *const Self, mut buffer: base_Vector_02473<u8>) -> usize {
        *buffer.op_index(0) = (*this).kind();
        base_Vector_02473::<u8>::op_add_assign(&raw mut buffer, DeoptimizationLiteral_Write_kSizeOfKind);
        let WriteValue = DeoptimizationLiteral_Write_Lambda { buffer };
        match (*this).kind_ {
            deoptimization_literal_kind::kInvalid
            | deoptimization_literal_kind::kObject
            | deoptimization_literal_kind::kNumber => {}
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DeoptimizationLiteral_Write_Lambda::internal_call_T_const_77_273ab::<isize>(
                    &raw const WriteValue,
                    *(*this).int64_(),
                );
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DeoptimizationLiteral_Write_Lambda::internal_call_T_const_77_273ab::<usize>(
                    &raw const WriteValue,
                    *(*this).uint64_(),
                );
            }
            deoptimization_literal_kind::kWasmI31Ref | deoptimization_literal_kind::kWasmInt32 => {
                return DeoptimizationLiteral_Write_Lambda::internal_call_T_const_77_273ab::<i32>(
                    &raw const WriteValue,
                    *(*this).int32_(),
                );
            }
            deoptimization_literal_kind::kWasmFloat32 => {
                return DeoptimizationLiteral_Write_Lambda::internal_call_T_const_77_1f245::<Float32>(
                    &raw const WriteValue,
                    *(*this).float32_(),
                );
            }
            deoptimization_literal_kind::kWasmFloat64 => {
                return DeoptimizationLiteral_Write_Lambda::internal_call_T_const_77_1f245::<Float64>(
                    &raw const WriteValue,
                    *(*this).float64_(),
                );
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
    pub buffer: base_Vector_02473<u8>,
}

impl DeoptimizationLiteral_Write_Lambda {
    #[inline]
    pub unsafe fn internal_call_T_const_77_273ab<value_auto: Copy>(this: *const Self, value: value_auto) -> usize {
        ((*this).buffer.data() as *mut value_auto).write_unaligned(value);
        size_of::<value_auto>() + 1
    }

    #[inline]
    pub unsafe fn internal_call_T_const_77_1f245<value_auto: Copy>(this: *const Self, mut value: value_auto) -> usize {
        rt::memcpy_inline(
            (*this).buffer.data() as *mut rt::c_void,
            &raw mut value as *const rt::c_void,
            size_of::<value_auto>(),
        );
        size_of::<value_auto>() + 1
    }
}

impl DeoptimizationLiteral {
    pub unsafe fn Read(mut buffer: base_Vector_d161b<u8>, out: *mut Self) -> usize {
        let kind = *buffer.op_index(0);
        base_Vector_d161b::<u8>::op_add_assign(&raw mut buffer, DeoptimizationLiteral_Read_kSizeOfKind);
        let Read = DeoptimizationLiteral_Read_Lambda_114 { _empty: 0 }; // NOLINT(readability/braces)
        match kind {
            deoptimization_literal_kind::kInvalid
            | deoptimization_literal_kind::kObject
            | deoptimization_literal_kind::kNumber => {}
            deoptimization_literal_kind::kSignedBigInt64 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_isize_isize(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_8eaa9::<isize, isize>::__Cr_new_8d262()).0,
                );
            }
            deoptimization_literal_kind::kUnsignedBigInt64 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_usize_usize(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_8eaa9::<usize, usize>::__Cr_new_1d452()).0,
                );
            }
            deoptimization_literal_kind::kWasmI31Ref => {
                return {
                    rt::temp!(t_1, __Cr_function_8eaa9<i32, Tagged_Smi>);
                    DeoptimizationLiteral_Read_Lambda_114::call_i32_Tagged_Smi(&raw const Read, buffer, out, {
                        __Cr_function_8eaa9::<i32, Tagged_Smi>::__Cr_ctor_Lambda_void_Lambda_647_6a27d(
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
                    &mut rt::scoped(__Cr_function_8eaa9::<i32, i32>::__Cr_new_23823()).0,
                );
            }
            deoptimization_literal_kind::kWasmFloat32 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_Float32_Float32(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_8eaa9::<*mut Float32, Float32>::__Cr_new_a4149()).0,
                );
            }
            deoptimization_literal_kind::kWasmFloat64 => {
                return DeoptimizationLiteral_Read_Lambda_114::call_Float64_Float64(
                    &raw const Read,
                    buffer,
                    out,
                    &mut rt::scoped(__Cr_function_8eaa9::<*mut Float64, Float64>::__Cr_new_8bfe9()).0,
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
    /// NOLINT(readability/braces)
    #[inline]
    pub unsafe fn call_i32_i32(
        this: *const Self,
        buffer: base_Vector_d161b<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_8eaa9<i32, i32>,
    ) -> usize {
        let value: i32 = (buffer.data() as *const i32).read_unaligned();
        let result_value: i32 = if __Cr_function_8eaa9::<i32, i32>::to_bool(convert) {
            __Cr_function_8eaa9::<i32, i32>::__Cr_call_T_const_a7ced(convert, value)
        } else {
            value
        };
        *out = DeoptimizationLiteral::new_i32(result_value);
        size_of::<i32>() + 1
    }

    #[inline]
    pub unsafe fn call_i32_Tagged_Smi(
        this: *const Self,
        buffer: base_Vector_d161b<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_8eaa9<i32, Tagged_Smi>,
    ) -> usize {
        let value: i32 = (buffer.data() as *const i32).read_unaligned();
        let result_value = __Cr_function_8eaa9::<i32, Tagged_Smi>::__Cr_call_T_const_a7ced(convert, value);
        *out = DeoptimizationLiteral::new_Tagged_Smi(result_value);
        size_of::<i32>() + 1
    }

    #[inline]
    pub unsafe fn call_isize_isize(
        this: *const Self,
        buffer: base_Vector_d161b<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_8eaa9<isize, isize>,
    ) -> usize {
        let value: isize = (buffer.data() as *const isize).read_unaligned();
        let result_value: isize = if __Cr_function_8eaa9::<isize, isize>::to_bool(convert) {
            __Cr_function_8eaa9::<isize, isize>::__Cr_call_T_const_a7ced(convert, value)
        } else {
            value
        };
        *out = DeoptimizationLiteral::new_isize(result_value);
        size_of::<isize>() + 1
    }

    #[inline]
    pub unsafe fn call_usize_usize(
        this: *const Self,
        buffer: base_Vector_d161b<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_8eaa9<usize, usize>,
    ) -> usize {
        let value: usize = (buffer.data() as *const usize).read_unaligned();
        let result_value: usize = if __Cr_function_8eaa9::<usize, usize>::to_bool(convert) {
            __Cr_function_8eaa9::<usize, usize>::__Cr_call_T_const_a7ced(convert, value)
        } else {
            value
        };
        *out = DeoptimizationLiteral::new_usize(result_value);
        size_of::<usize>() + 1
    }

    #[inline]
    pub unsafe fn call_Float32_Float32(
        this: *const Self,
        buffer: base_Vector_d161b<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_8eaa9<*mut Float32, Float32>,
    ) -> usize {
        let mut value = Float32::new();
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, buffer.data() as *const rt::c_void, size_of::<Float32>());
        let result_value: Float32 = if __Cr_function_8eaa9::<*mut Float32, Float32>::to_bool(convert) {
            __Cr_function_8eaa9::<*mut Float32, Float32>::__Cr_call_T_const_bc355(convert, value)
        } else {
            value
        };
        *out = DeoptimizationLiteral::new_Float32(result_value);
        size_of::<Float32>() + 1
    }

    #[inline]
    pub unsafe fn call_Float64_Float64(
        this: *const Self,
        buffer: base_Vector_d161b<u8>,
        out: *mut DeoptimizationLiteral,
        convert: *mut __Cr_function_8eaa9<*mut Float64, Float64>,
    ) -> usize {
        let mut value = Float64::new();
        rt::memcpy_inline(&raw mut value as *mut rt::c_void, buffer.data() as *const rt::c_void, size_of::<Float64>());
        let result_value: Float64 = if __Cr_function_8eaa9::<*mut Float64, Float64>::to_bool(convert) {
            __Cr_function_8eaa9::<*mut Float64, Float64>::__Cr_call_T_const_bc355(convert, value)
        } else {
            value
        };
        *out = DeoptimizationLiteral::new_Float64(result_value);
        size_of::<Float64>() + 1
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
    /// Allocates a DeoptimizationData.
    /// TODO(375937549): Convert deopt_entry_count to uint32_t.
    pub unsafe fn New(isolate: *mut Isolate, deopt_entry_count: i32) -> Handle<Self> {
        UncheckedCast::<ProtectedFixedArray, Self>(FactoryBase::<Factory>::internal_NewProtectedFixedArray_u32_39d13(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Self::LengthFor(deopt_entry_count) as u32,
        ))
    }

    pub unsafe fn New_LocalIsolate_ptr(isolate: *mut LocalIsolate, deopt_entry_count: i32) -> Handle<Self> {
        UncheckedCast::<ProtectedFixedArray, Self>(
            FactoryBase::<LocalFactory>::internal_NewProtectedFixedArray_u32_6cf9f(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                Self::LengthFor(deopt_entry_count) as u32,
            ),
        )
    }

    pub unsafe fn Empty(isolate: *mut Isolate) -> Handle<Self> {
        UncheckedCast::<ProtectedFixedArray, Self>(Factory::empty_protected_fixed_array(Isolate::factory(isolate)))
    }

    pub unsafe fn Empty_LocalIsolate_ptr(isolate: *mut LocalIsolate) -> Handle<Self> {
        UncheckedCast::<ProtectedFixedArray, Self>(
            FactoryBase::<LocalFactory>::internal_empty_protected_fixed_array_4faa0(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>
            ),
        )
    }

    /// Returns the inlined function at the given position in LiteralArray, or the
    /// outer function if index == kNotInlinedIndex.
    pub unsafe fn GetInlinedFunction(
        this: *mut Self,
        index: i32,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject> {
        if index == -1 {
            Self::GetSharedFunctionInfo(this)
        } else {
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                DeoptimizationLiteralArray::get(Self::LiteralArray(this).op_arrow(), index),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }
}

impl DeoptTranslationIterator {
    pub unsafe fn ctor(this: *mut Self, buffer: base_Vector_d161b<u8>, index: i32) {
        (*this).buffer_ = buffer;
        (*this).index_ = index;
        (*this).remaining_ops_to_use_from_previous_translation_ = 0;
        (*this).previous_index_ = 0;
        (*this).ops_since_previous_index_was_updated_ = 0;
        // Starting at a location other than a BEGIN would make
        // MATCH_PREVIOUS_TRANSLATION instructions not work.
    }
}

impl DeoptimizationFrameTranslation_Iterator_ {
    pub unsafe fn ctor(
        this: *mut Self,
        buffer: internal_Tagged_c3d49<DeoptimizationFrameTranslation, Tagged_HeapObject>,
        index: i32,
    ) {
        DeoptTranslationIterator::ctor(
            this as *mut DeoptTranslationIterator,
            base_Vector_02473::<u8>::new_T_usize(
                PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                    buffer.op_arrow() as *mut PrimitiveArrayBase_TrustedByteArray_4388
                ),
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                    buffer.op_arrow() as *const TrustedFixedArrayBase,
                )) as usize,
            )
            .to_Vector_const_u8_u8(),
            index,
        );
        _ = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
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
        let value = VLQDecodeUnsigned_u8_ptr((*this).buffer_.begin(), &raw mut (*this).previous_index_);
        value
    }

    pub unsafe fn NextOperandUnsigned(this: *mut Self) -> u32 {
        if (*this).remaining_ops_to_use_from_previous_translation_ != 0 {
            Self::NextUnsignedOperandAtPreviousIndex(this)
        } else {
            let value = VLQDecodeUnsigned_u8_ptr((*this).buffer_.begin(), &raw mut (*this).index_);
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
            let lookback_distance = VLQDecodeUnsigned_u8_ptr((*this).buffer_.begin(), &raw mut temp_index);
            if lookback_distance != 0 {
                (*this).previous_index_ = (*this).index_.wrapping_sub(1).wrapping_sub(lookback_distance as i32);
                // The previous BEGIN should specify zero as its lookback distance,
                // meaning it won't use MATCH_PREVIOUS_TRANSLATION.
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
        Self::NextOpcode(this);
        Self::NextOperand(this); // Skip lookback distance.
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

// Has to be the last include (doesn't have include guards):

/// This class holds data required during deoptimization. It does not have its
/// own instance type.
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
    /// These kinds are used by Wasm only (as unoptimized JS doesn't have these
    /// types).
    pub const kWasmI31Ref: u8 = 5;
    pub const kWasmInt32: u8 = 6;
    pub const kWasmFloat32: u8 = 7;
    pub const kWasmFloat64: u8 = 8;
    pub const kWasmInt64: u8 = kSignedBigInt64;
}

/// A deoptimization literal during code generation. For JS this is transformed
/// into a heap object after code generation. For Wasm the DeoptimizationLiteral
/// is directly used by the deoptimizer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationLiteral {
    pub kind_: DeoptimizationLiteralKind,
    pub object_: Handle<Object>,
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
    pub unsafe fn new() -> Self {
        Self { kind_: deoptimization_literal_kind::kInvalid, object_: Handle::<Object>::new() }
    }

    #[inline]
    pub unsafe fn new_Handle_Object(object: Handle<Object>) -> Self {
        let this = Self { kind_: deoptimization_literal_kind::kObject, object_: object };
        rt::check!(!this.object_.base.is_null(), V8_Fatal, c"!object_.is_null()");
        this
    }

    #[inline]
    pub unsafe fn new_Float32(number: Float32) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmFloat32, object_: rt::room!(Handle<Object>) };
        *this.float32_() = number;
        this
    }

    #[inline]
    pub unsafe fn new_Float64(number: Float64) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmFloat64, object_: rt::room!(Handle<Object>) };
        *this.float64_() = number;
        this
    }

    #[inline]
    pub unsafe fn new_f64(number: f64) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kNumber, object_: rt::room!(Handle<Object>) };
        *this.number_() = number;
        this
    }

    #[inline]
    pub unsafe fn new_isize(signed_bigint64: isize) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kSignedBigInt64, object_: rt::room!(Handle<Object>) };
        *this.int64_() = signed_bigint64;
        this
    }

    #[inline]
    pub unsafe fn new_usize(unsigned_bigint64: usize) -> Self {
        let mut this =
            Self { kind_: deoptimization_literal_kind::kUnsignedBigInt64, object_: rt::room!(Handle<Object>) };
        *this.uint64_() = unsigned_bigint64;
        this
    }

    #[inline]
    pub unsafe fn new_i32(int32: i32) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmInt32, object_: rt::room!(Handle<Object>) };
        *this.int32_() = int32;
        this
    }

    #[inline]
    pub unsafe fn new_Tagged_Smi(smi: Tagged_Smi) -> Self {
        let mut this = Self { kind_: deoptimization_literal_kind::kWasmI31Ref, object_: rt::room!(Handle<Object>) };
        *this.int32_() = smi.value();
        this
    }

    #[inline]
    pub unsafe fn IsObject(self, object: Handle<Object>) -> bool {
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
                return base_bit_cast_T_144_2b5b3::<f64, usize>((*this).number_())
                    == base_bit_cast_T_144_2b5b3::<f64, usize>((*other).number_());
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
        let _cmp = base_CmpNEImpl_T_T_425_e82cf(self.kind_, deoptimization_literal_kind::kInvalid);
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
    pub buffer_: base_Vector_d161b<u8>,
    pub index_: i32,
    /// This decrementing counter indicates how many more times to read operations
    /// from the previous translation before continuing to move the index forward.
    pub remaining_ops_to_use_from_previous_translation_: i32,
    /// An index into buffer_ for operations starting at a previous BEGIN, which
    /// can be used to read operations referred to by MATCH_PREVIOUS_TRANSLATION.
    pub previous_index_: i32,
    /// When starting a new MATCH_PREVIOUS_TRANSLATION operation, we'll need to
    /// advance the previous_index_ by this many steps.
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

/// Iterator over the deoptimization values. The iterator is not GC-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationFrameTranslation_Iterator_ {
    pub base: DeoptTranslationIterator,
    pub no_gc_: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
}

/// DeoptimizationData is a fixed array used to hold the deoptimization data for
/// optimized code.  It also contains information about functions that were
/// inlined.  If N different functions were inlined then the first N elements of
/// the literal array will contain these functions.
///
/// It can be empty.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationData {
    pub base: ProtectedFixedArray,
}

impl DeoptimizationData {
    /// Layout description.  Indices in the array.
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

    /// Offsets of deopt entry elements relative to the start of the entry.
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
