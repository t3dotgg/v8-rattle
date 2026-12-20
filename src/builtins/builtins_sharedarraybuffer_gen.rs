// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-sharedarraybuffer-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{kBoundedSizeMask, kRequiresTypedArrayAccessMasks};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    Builtin_AtomicsAdd_InterfaceDescriptor, Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices,
    Builtin_AtomicsAnd_InterfaceDescriptor, Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices,
    Builtin_AtomicsCompareExchange_InterfaceDescriptor,
    Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices, Builtin_AtomicsExchange_InterfaceDescriptor,
    Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices, Builtin_AtomicsLoad_InterfaceDescriptor,
    Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices, Builtin_AtomicsOr_InterfaceDescriptor,
    Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices, Builtin_AtomicsStore_InterfaceDescriptor,
    Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices, Builtin_AtomicsSub_InterfaceDescriptor,
    Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices, Builtin_AtomicsXor_InterfaceDescriptor,
    Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::__optional::optional::optional_TNode_Int32T;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_1765b, __Cr_source_location___impl_value_1fcfe,
    __Cr_source_location___impl_value_26ec1, __Cr_source_location___impl_value_28b06,
    __Cr_source_location___impl_value_2ebb0, __Cr_source_location___impl_value_3a4fe,
    __Cr_source_location___impl_value_57e8a, __Cr_source_location___impl_value_5c9cb,
    __Cr_source_location___impl_value_66084, __Cr_source_location___impl_value_967d9,
    __Cr_source_location___impl_value_9f0f0, __Cr_source_location___impl_value_a8ce5,
    __Cr_source_location___impl_value_ab139, __Cr_source_location___impl_value_bd6eb,
    __Cr_source_location___impl_value_c6041, __Cr_source_location___impl_value_cde10,
    __Cr_source_location___impl_value_d14b8, __Cr_source_location___impl_value_e49ca,
    __Cr_source_location___impl_value_e6e3a, __Cr_source_location___impl_value_f444d,
    __Cr_source_location___impl_value_f9364,
};
use crate::src::builtins::copies::src::codegen::tnode::TNode_BigInt;
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_Object_1, TypedCodeAssemblerVariable_UintPtrT, TypedCodeAssemblerVariable_WordT,
};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    TNode_Context, TNode_Int32T, TNode_IntPtrT, TNode_IntegralT, TNode_JSAny, TNode_JSArrayBufferView,
    TNode_JSTypedArray, TNode_MaybeObject, TNode_Object, TNode_RawPtrT, TNode_UintPtrT, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{TypedArrayAccessMode, branch_hint, goto_hint, typed_array_access_mode};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerState};
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS,
    LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_ELEMENTS,
};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedArrayBufferBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl SharedArrayBufferBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn ComputeStoreOffset(this: *mut Self, index_word: TNode_UintPtrT, shift: i32) -> TNode_UintPtrT {
        let mut offset = CodeAssembler::WordShl(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_WordT::new_UintPtrT(index_word),
            shift,
        );
        if shift != 0 {
            let mut offset_var = rt::room!(TypedCodeAssemblerVariable_WordT);
            TypedCodeAssemblerVariable_WordT::ctor(
                &raw mut offset_var,
                offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _offset_var = rt::guard(&raw mut offset_var);
            let mut no_mask = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut no_mask,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _no_mask = rt::guard(&raw mut no_mask);
            // Use UniqueInt32Constant instead of BoolConstant here in order to ensure
            // that the graph structure does not depend on the value of the predicate
            // (BoolConstant uses cached nodes).
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_IntegralT::new_Int32T(CodeAssembler::UniqueInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kRequiresTypedArrayAccessMasks as i32,
                )),
                &raw mut no_mask,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_WordT::op_assign(
                &raw mut offset_var,
                CodeAssembler::WordAnd(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_WordT::value(&raw const offset_var),
                    TNode_WordT::new_UintPtrT(CodeAssembler::UintPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBoundedSizeMask,
                    )),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, &raw mut no_mask);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut no_mask);
            offset = TypedCodeAssemblerVariable_WordT::value(&raw const offset_var);
        }
        CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, offset)
    }

    // https://tc39.es/ecma262/#sec-validateintegertypedarray
    pub unsafe fn ValidateIntegerTypedArray(
        this: *mut Self,
        maybe_array: TNode_Object,
        context: TNode_Context,
        out_elements_kind: *mut TNode_Int32T,
        out_backing_store: *mut TNode_RawPtrT,
        fail: *mut CodeAssemblerLabel,
        access_mode: TypedArrayAccessMode,
    ) {
        let mut not_float_or_clamped = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_float_or_clamped,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_float_or_clamped = rt::guard(&raw mut not_float_or_clamped);
        let mut invalid = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut invalid,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _invalid = rt::guard(&raw mut invalid);
        // Fail if it is not a heap object.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode_MaybeObject::new_Object(maybe_array),
            )),
            &raw mut invalid,
            goto_hint::kNone,
        );
        // Fail if the array's instance type is not JSTypedArray.
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArrayMap(this as *mut CodeStubAssembler, map)),
            &raw mut invalid,
            goto_hint::kNone,
        );
        let array = CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, maybe_array, rt::EMPTY.as_ptr()),
        );
        let mut ok = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut ok,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _ok = rt::guard(&raw mut ok);
        CodeStubAssembler::IsJSArrayBufferViewValid(
            this as *mut CodeStubAssembler,
            TNode_JSArrayBufferView::new_JSTypedArray(array),
            access_mode,
            &raw mut ok,
            fail,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut ok);
        // clang-format off
        let elements_kind = CodeStubAssembler::GetNonRabGsabElementsKind(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, map),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32,
                )),
            )),
            &raw mut not_float_or_clamped,
            &raw mut invalid,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut invalid);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kNotIntegerTypedArray,
            optional_TNode_Object::__Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(maybe_array),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut not_float_or_clamped);
        *out_elements_kind = elements_kind;
        let array_buffer = CodeStubAssembler::GetTypedArrayBuffer(this as *mut CodeStubAssembler, context, array);
        let backing_store =
            CodeStubAssembler::LoadJSArrayBufferBackingStorePtr(this as *mut CodeStubAssembler, array_buffer);
        let byte_offset = CodeStubAssembler::LoadJSArrayBufferViewByteOffset(
            this as *mut CodeStubAssembler,
            TNode_JSArrayBufferView::new_JSTypedArray(array),
        );
        *out_backing_store = CodeAssembler::RawPtrAdd(
            &raw mut (*this).base.base_CodeAssembler,
            backing_store,
            CodeAssembler::Signed(&raw mut (*this).base.base_CodeAssembler, TNode_WordT::new_UintPtrT(byte_offset)),
        );
    }

    // https://tc39.es/ecma262/#sec-validateatomicaccess
    // ValidateAtomicAccess( taRecord, requestIndex )
    pub unsafe fn ValidateAtomicAccess(
        this: *mut Self,
        array: TNode_JSTypedArray,
        index: TNode_JSAny,
        context: TNode_Context,
        elements_kind: TNode_Int32T,
    ) -> TNode_UintPtrT {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut range_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut range_error,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _range_error = rt::guard(&raw mut range_error);
        let mut unreachable = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut unreachable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _unreachable = rt::guard(&raw mut unreachable);
        // 1. Let length be TypedArrayLength(taRecord).
        let array_length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            array,
            typed_array_access_mode::kRead,
            &raw mut unreachable,
            optional_TNode_Int32T::new_TNode_Int32T_ref_0(elements_kind),
        );
        // 2. Let accessIndex be ? ToIndex(requestIndex).
        let index_uintptr = TorqueGeneratedExportedMacrosAssembler::ToIndex(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            index,
            &raw mut range_error,
        );
        // 3. Assert: accessIndex ≥ 0.
        // 4. If accessIndex ≥ length, throw a RangeError exception.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index_uintptr),
                TNode_WordT::new_UintPtrT(array_length),
            )),
            &raw mut done,
            &raw mut range_error,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut unreachable);
        // This should not happen, since we've just called ValidateIntegerTypedArray.
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut range_error);
        CodeStubAssembler::ThrowRangeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kInvalidAtomicAccessIndex,
            optional_TNode_Object::new_TNode_JSAny_ref_0(index),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
        index_uintptr
    }

    // https://tc39.es/ecma262/#sec-revalidateatomicaccess
    pub unsafe fn RevalidateAtomicAccess(
        this: *mut Self,
        array: TNode_JSTypedArray,
        index_word: TNode_UintPtrT,
        context: TNode_Context,
        elements_kind: TNode_Int32T,
        detached_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut range_error = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut range_error,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _range_error = rt::guard(&raw mut range_error);
        // 2. Let taRecord be ? ValidateTypedArrayBounds(typedArray, ~unordered~).
        let array_length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            array,
            typed_array_access_mode::kRead,
            detached_or_out_of_bounds,
            optional_TNode_Int32T::new_TNode_Int32T_ref_0(elements_kind),
        );
        // 4. If byteIndexInBuffer ≥ taRecord.[[CachedBufferByteLength]],
        //    throw a RangeError exception.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_WordT::new_UintPtrT(index_word),
                TNode_WordT::new_UintPtrT(array_length),
            )),
            &raw mut done,
            &raw mut range_error,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut range_error);
        CodeStubAssembler::ThrowRangeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kInvalidAtomicAccessIndex,
            optional_TNode_Object::new_TNode_Number_0(CodeStubAssembler::ChangeUintPtrToTagged(
                this as *mut CodeStubAssembler,
                index_word,
            )),
            optional_TNode_Object::new_nullopt_t(nullopt),
            optional_TNode_Object::new_nullopt_t(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut done);
    }

    pub unsafe fn BigIntFromSigned64(this: *mut Self, signed64: TNode_IntPtrT) -> TNode_BigInt {
        CodeStubAssembler::BigIntFromInt64(this as *mut CodeStubAssembler, signed64)
    }

    pub unsafe fn BigIntFromUnsigned64(this: *mut Self, unsigned64: TNode_UintPtrT) -> TNode_BigInt {
        CodeStubAssembler::BigIntFromUint64(this as *mut CodeStubAssembler, unsigned64)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsLoadAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsLoadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsLoadAssembler) { AtomicsLoadAssembler::dtor(this) }
}

impl AtomicsLoadAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsLoadImpl(this: *mut Self) {
        let maybe_array = Self::Parameter_Object(
            this,
            Builtin_AtomicsLoad_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ab139.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsLoad_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6041.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsLoad_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e49ca.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: ValidateIntegerTypedArray + ValidateAtomicAccess.
        let mut validate_failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(&raw mut validate_failed);
        let mut elements_kind = TNode_Int32T::new();
        let mut backing_store = TNode_RawPtrT::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            &raw mut validate_failed,
            typed_array_access_mode::kRead,
        );
        let array =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ));
        let index_word = SharedArrayBufferBuiltinsAssembler::ValidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        // 2. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            &raw mut validate_failed,
        );
        // Steps 3-5.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut i8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i8_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i8 = rt::guard(&raw mut i8_);
        let mut u8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u8_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u8 = rt::guard(&raw mut u8_);
        let mut i16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i16_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i16 = rt::guard(&raw mut i16_);
        let mut u16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u16_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u16 = rt::guard(&raw mut u16_);
        let mut i32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i32_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i32 = rt::guard(&raw mut i32_);
        let mut u32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u32_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u32 = rt::guard(&raw mut u32_);
        let mut i64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i64_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i64 = rt::guard(&raw mut i64_);
        let mut u64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u64_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u64 = rt::guard(&raw mut u64_);
        let mut other = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(&raw mut other);
        let mut case_values: [i32; 8] = [
            INT8_ELEMENTS as i32,
            UINT8_ELEMENTS as i32,
            INT16_ELEMENTS as i32,
            UINT16_ELEMENTS as i32,
            INT32_ELEMENTS as i32,
            UINT32_ELEMENTS as i32,
            BIGINT64_ELEMENTS as i32,
            BIGUINT64_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 8] = [
            &raw mut i8_,
            &raw mut u8_,
            &raw mut i16_,
            &raw mut u16_,
            &raw mut i32_,
            &raw mut u32_,
            &raw mut i64_,
            &raw mut u64_,
        ];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            &raw mut other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 8]>(),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Int8T(CodeAssembler::AtomicLoad_Int8T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    TNode_WordT::new_UintPtrT(index_word),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint8T(CodeAssembler::AtomicLoad_Uint8T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    TNode_WordT::new_UintPtrT(index_word),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Int16T(CodeAssembler::AtomicLoad_Int16T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(index_word),
                        1,
                    ),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(CodeAssembler::AtomicLoad_Uint16T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(index_word),
                        1,
                    ),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeInt32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::AtomicLoad_Int32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(index_word),
                        2,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUint32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::AtomicLoad_Uint32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(index_word),
                        2,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_BigInt(SharedArrayBufferBuiltinsAssembler::BigIntFromSigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicLoad64_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(index_word),
                        3,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_BigInt(SharedArrayBufferBuiltinsAssembler::BigIntFromUnsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicLoad64_UintPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_WordT::new_UintPtrT(index_word),
                        3,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut validate_failed);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kTypedArrayValidateErrorOperation,
            c"Atomics.load".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsLoad(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsLoadAssembler);
        AtomicsLoadAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsLoad".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            287,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsLoad);
        AtomicsLoadAssembler::GenerateAtomicsLoadImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsStoreAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsStoreAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsStoreAssembler) { AtomicsStoreAssembler::dtor(this) }
}

impl AtomicsStoreAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsStoreImpl(this: *mut Self) {
        let maybe_array = Self::Parameter_Object(
            this,
            Builtin_AtomicsStore_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_967d9.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsStore_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5c9cb.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsStore_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3a4fe.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsStore_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e6e3a.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: ValidateIntegerTypedArray + ValidateAtomicAccess.
        let mut validate_failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(&raw mut validate_failed);
        let mut elements_kind = TNode_Int32T::new();
        let mut backing_store = TNode_RawPtrT::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            &raw mut validate_failed,
            typed_array_access_mode::kWrite,
        );
        let array =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ));
        let index_word = SharedArrayBufferBuiltinsAssembler::ValidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        let mut u8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u8_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u8 = rt::guard(&raw mut u8_);
        let mut u16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u16_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u16 = rt::guard(&raw mut u16_);
        let mut u32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u32_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u32 = rt::guard(&raw mut u32_);
        let mut u64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u64_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u64 = rt::guard(&raw mut u64_);
        let mut other = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(&raw mut other);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            &raw mut u64_,
            goto_hint::kNone,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            value,
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            &raw mut validate_failed,
        );
        let value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode_Object::new_Number(value_integer),
        );
        // Steps 5-8.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            INT8_ELEMENTS as i32,
            UINT8_ELEMENTS as i32,
            INT16_ELEMENTS as i32,
            UINT16_ELEMENTS as i32,
            INT32_ELEMENTS as i32,
            UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] =
            [&raw mut u8_, &raw mut u8_, &raw mut u16_, &raw mut u16_, &raw mut u32_, &raw mut u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            &raw mut other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 6]>(),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u8_);
        CodeAssembler::AtomicStore(
            &raw mut (*this).base.base.base_CodeAssembler,
            machine_representation::kWord8,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                0,
            )),
            value_word32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(value_integer),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u16_);
        CodeAssembler::AtomicStore(
            &raw mut (*this).base.base.base_CodeAssembler,
            machine_representation::kWord16,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                1,
            )),
            value_word32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(value_integer),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u32_);
        CodeAssembler::AtomicStore(
            &raw mut (*this).base.base.base_CodeAssembler,
            machine_representation::kWord32,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                2,
            )),
            value_word32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(value_integer),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u64_);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint =
            CodeStubAssembler::ToBigInt(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            &raw mut validate_failed,
        );
        let mut var_low = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_low, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_low = rt::guard(&raw mut var_low);
        let mut var_high = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_high, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_high = rt::guard(&raw mut var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            value_bigint,
            &raw mut var_low,
            &raw mut var_high,
        );
        let high: TNode_UintPtrT = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode_UintPtrT::new()
        } else {
            TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_high)
        };
        CodeAssembler::AtomicStore64(
            &raw mut (*this).base.base.base_CodeAssembler,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                3,
            )),
            TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_low),
            high,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_BigInt(value_bigint),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut validate_failed);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kTypedArrayValidateWriteErrorOperation,
            c"Atomics.store".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsStore(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsStoreAssembler);
        AtomicsStoreAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsStore".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            366,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsStore);
        AtomicsStoreAssembler::GenerateAtomicsStoreImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsExchangeAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsExchangeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsExchangeAssembler) { AtomicsExchangeAssembler::dtor(this) }
}

impl AtomicsExchangeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsExchangeImpl(this: *mut Self) {
        let maybe_array = Self::Parameter_Object(
            this,
            Builtin_AtomicsExchange_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f0f0.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsExchange_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_66084.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsExchange_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28b06.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsExchange_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bd6eb.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: ValidateIntegerTypedArray + ValidateAtomicAccess.
        let mut validate_failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(&raw mut validate_failed);
        let mut elements_kind = TNode_Int32T::new();
        let mut backing_store = TNode_RawPtrT::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            &raw mut validate_failed,
            typed_array_access_mode::kWrite,
        );
        let array =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ));
        let index_word = SharedArrayBufferBuiltinsAssembler::ValidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        let mut i8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i8_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i8 = rt::guard(&raw mut i8_);
        let mut u8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u8_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u8 = rt::guard(&raw mut u8_);
        let mut i16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i16_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i16 = rt::guard(&raw mut i16_);
        let mut u16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u16_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u16 = rt::guard(&raw mut u16_);
        let mut i32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i32_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i32 = rt::guard(&raw mut i32_);
        let mut u32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u32_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u32 = rt::guard(&raw mut u32_);
        let mut i64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i64_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i64 = rt::guard(&raw mut i64_);
        let mut u64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u64_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u64 = rt::guard(&raw mut u64_);
        let mut big = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut big,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _big = rt::guard(&raw mut big);
        let mut other = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(&raw mut other);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            &raw mut big,
            goto_hint::kNone,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            value,
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            &raw mut validate_failed,
        );
        let value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode_Object::new_Number(value_integer),
        );
        // Steps 5-7.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            INT8_ELEMENTS as i32,
            UINT8_ELEMENTS as i32,
            INT16_ELEMENTS as i32,
            UINT16_ELEMENTS as i32,
            INT32_ELEMENTS as i32,
            UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] =
            [&raw mut i8_, &raw mut u8_, &raw mut i16_, &raw mut u16_, &raw mut i32_, &raw mut u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            &raw mut other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 6]>(),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int8(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            0,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint8(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            0,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int16(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            1,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint16(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            1,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeInt32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int32(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            2,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUint32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint32(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            2,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint =
            CodeStubAssembler::ToBigInt(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            &raw mut validate_failed,
        );
        let mut var_low = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_low, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_low = rt::guard(&raw mut var_low);
        let mut var_high = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_high, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_high = rt::guard(&raw mut var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            value_bigint,
            &raw mut var_low,
            &raw mut var_high,
        );
        let high: TNode_UintPtrT = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode_UintPtrT::new()
        } else {
            TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_high)
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGINT64_ELEMENTS as i32,
                )),
            )),
            &raw mut i64_,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGUINT64_ELEMENTS as i32,
                )),
            )),
            &raw mut u64_,
            goto_hint::kNone,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_BigInt(SharedArrayBufferBuiltinsAssembler::BigIntFromSigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicExchange64_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    ),
                    TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_low),
                    high,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_BigInt(SharedArrayBufferBuiltinsAssembler::BigIntFromUnsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicExchange64_UintPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    ),
                    TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_low),
                    high,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut validate_failed);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kTypedArrayValidateWriteErrorOperation,
            c"Atomics.exchange".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsExchange(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsExchangeAssembler);
        AtomicsExchangeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsExchange".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            463,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsExchange);
        AtomicsExchangeAssembler::GenerateAtomicsExchangeImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsCompareExchangeAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsCompareExchangeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsCompareExchangeAssembler) { AtomicsCompareExchangeAssembler::dtor(this) }
}

impl AtomicsCompareExchangeAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsCompareExchangeImpl(this: *mut Self) {
        let maybe_array = Self::Parameter_Object(
            this,
            Builtin_AtomicsCompareExchange_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a8ce5.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsCompareExchange_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cde10.p() }),
        );
        let old_value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsCompareExchange_InterfaceDescriptor::kOldValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57e8a.p() }),
        );
        let new_value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsCompareExchange_InterfaceDescriptor::kNewValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9364.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsCompareExchange_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f444d.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: ValidateIntegerTypedArray + ValidateAtomicAccess.
        let mut validate_failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(&raw mut validate_failed);
        let mut elements_kind = TNode_Int32T::new();
        let mut backing_store = TNode_RawPtrT::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            &raw mut validate_failed,
            typed_array_access_mode::kWrite,
        );
        let array =
            CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ));
        let index_word = SharedArrayBufferBuiltinsAssembler::ValidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        let mut i8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i8_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i8 = rt::guard(&raw mut i8_);
        let mut u8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u8_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u8 = rt::guard(&raw mut u8_);
        let mut i16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i16_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i16 = rt::guard(&raw mut i16_);
        let mut u16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u16_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u16 = rt::guard(&raw mut u16_);
        let mut i32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i32_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i32 = rt::guard(&raw mut i32_);
        let mut u32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u32_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u32 = rt::guard(&raw mut u32_);
        let mut i64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i64_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i64 = rt::guard(&raw mut i64_);
        let mut u64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u64_,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u64 = rt::guard(&raw mut u64_);
        let mut big = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut big,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _big = rt::guard(&raw mut big);
        let mut other = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(&raw mut other);
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            &raw mut big,
            goto_hint::kNone,
        );
        // 5. Else,
        //   a. Let expected be 𝔽(? ToIntegerOrInfinity(expectedValue)).
        //   b. Let replacement be 𝔽(? ToIntegerOrInfinity(replacementValue)).
        let old_value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            old_value,
        );
        let new_value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            new_value,
        );
        // 6. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            &raw mut validate_failed,
        );
        let old_value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode_Object::new_Number(old_value_integer),
        );
        let new_value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode_Object::new_Number(new_value_integer),
        );
        // Steps 7-15.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            INT8_ELEMENTS as i32,
            UINT8_ELEMENTS as i32,
            INT16_ELEMENTS as i32,
            UINT16_ELEMENTS as i32,
            INT32_ELEMENTS as i32,
            UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] =
            [&raw mut i8_, &raw mut u8_, &raw mut i16_, &raw mut u16_, &raw mut i32_, &raw mut u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            &raw mut other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 6]>(),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int8(),
                        backing_store,
                        TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            0,
                        )),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint8(),
                        backing_store,
                        TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            0,
                        )),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int16(),
                        backing_store,
                        TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            1,
                        )),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint16(),
                        backing_store,
                        TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            1,
                        )),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeInt32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int32(),
                        backing_store,
                        TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            2,
                        )),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUint32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint32(),
                        backing_store,
                        TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            2,
                        )),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut big);
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        let old_value_bigint =
            CodeStubAssembler::ToBigInt(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(old_value));
        let new_value_bigint =
            CodeStubAssembler::ToBigInt(&raw mut (*this).base.base, context, TNode_Object::new_JSAny(new_value));
        // 6. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            &raw mut validate_failed,
        );
        let mut var_old_low = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_old_low, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_old_low = rt::guard(&raw mut var_old_low);
        let mut var_old_high = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_old_high, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_old_high = rt::guard(&raw mut var_old_high);
        let mut var_new_low = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_new_low, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_new_low = rt::guard(&raw mut var_new_low);
        let mut var_new_high = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_new_high, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_new_high = rt::guard(&raw mut var_new_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            old_value_bigint,
            &raw mut var_old_low,
            &raw mut var_old_high,
        );
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            new_value_bigint,
            &raw mut var_new_low,
            &raw mut var_new_high,
        );
        let old_high: TNode_UintPtrT = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode_UintPtrT::new()
        } else {
            TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_old_high)
        };
        let new_high: TNode_UintPtrT = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode_UintPtrT::new()
        } else {
            TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_new_high)
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGINT64_ELEMENTS as i32,
                )),
            )),
            &raw mut i64_,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGUINT64_ELEMENTS as i32,
                )),
            )),
            &raw mut u64_,
            goto_hint::kNone,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut i64_);
        // This uses Uint64() intentionally: AtomicCompareExchange is not implemented
        // for Int64(), which is fine because the machine instruction only cares
        // about words.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_BigInt(SharedArrayBufferBuiltinsAssembler::BigIntFromSigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicCompareExchange64_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    )),
                    TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_old_low),
                    TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_new_low),
                    old_high,
                    new_high,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_Object::new_BigInt(SharedArrayBufferBuiltinsAssembler::BigIntFromUnsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicCompareExchange64_UintPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    TNode_WordT::new_UintPtrT(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    )),
                    TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_old_low),
                    TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_new_low),
                    old_high,
                    new_high,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut validate_failed);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base,
            context,
            message_template::kTypedArrayValidateWriteErrorOperation,
            c"Atomics.compareExchange".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Object {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsCompareExchange(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsCompareExchangeAssembler);
        AtomicsCompareExchangeAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsCompareExchange".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            598,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsCompareExchange);
        AtomicsCompareExchangeAssembler::GenerateAtomicsCompareExchangeImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsAddAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsAddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsAddAssembler) { AtomicsAddAssembler::dtor(this) }
}

impl AtomicsAddAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsAddImpl(this: *mut Self) {
        let array = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsAdd_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1765b.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsAdd_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1765b.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsAdd_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1765b.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsAdd_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1765b.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::AtomicBinopBuiltinCommon(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode_Object::new_JSAny(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicAdd_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAdd64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_IntPtrT,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAdd64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_UintPtrT,
            ),
            Runtime::kAtomicsAdd,
            c"Atomics.add".as_ptr(),
            typed_array_access_mode::kWrite,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsAdd(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsAddAssembler);
        AtomicsAddAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsAdd".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            758,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsAdd);
        AtomicsAddAssembler::GenerateAtomicsAddImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsSubAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsSubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsSubAssembler) { AtomicsSubAssembler::dtor(this) }
}

impl AtomicsSubAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsSubImpl(this: *mut Self) {
        let array = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsSub_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26ec1.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsSub_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26ec1.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsSub_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26ec1.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsSub_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_26ec1.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::AtomicBinopBuiltinCommon(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode_Object::new_JSAny(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicSub_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicSub64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_IntPtrT,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicSub64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_UintPtrT,
            ),
            Runtime::kAtomicsSub,
            c"Atomics.sub".as_ptr(),
            typed_array_access_mode::kWrite,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsSub(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsSubAssembler);
        AtomicsSubAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsSub".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            760,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsSub);
        AtomicsSubAssembler::GenerateAtomicsSubImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsAndAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsAndAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsAndAssembler) { AtomicsAndAssembler::dtor(this) }
}

impl AtomicsAndAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsAndImpl(this: *mut Self) {
        let array = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsAnd_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fcfe.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsAnd_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fcfe.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsAnd_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fcfe.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsAnd_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1fcfe.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::AtomicBinopBuiltinCommon(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode_Object::new_JSAny(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicAnd_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAnd64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_IntPtrT,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAnd64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_UintPtrT,
            ),
            Runtime::kAtomicsAnd,
            c"Atomics.and".as_ptr(),
            typed_array_access_mode::kWrite,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsAnd(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsAndAssembler);
        AtomicsAndAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsAnd".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            762,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsAnd);
        AtomicsAndAssembler::GenerateAtomicsAndImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsOrAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsOrAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsOrAssembler) { AtomicsOrAssembler::dtor(this) }
}

impl AtomicsOrAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsOrImpl(this: *mut Self) {
        let array = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsOr_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ebb0.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsOr_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ebb0.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsOr_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ebb0.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsOr_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2ebb0.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::AtomicBinopBuiltinCommon(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode_Object::new_JSAny(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicOr_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicOr64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_IntPtrT,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicOr64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_UintPtrT,
            ),
            Runtime::kAtomicsOr,
            c"Atomics.or".as_ptr(),
            typed_array_access_mode::kWrite,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsOr(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsOrAssembler);
        AtomicsOrAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsOr".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            764,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsOr);
        AtomicsOrAssembler::GenerateAtomicsOrImpl(&raw mut assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsXorAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl rt::Destroy for AtomicsXorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsXorAssembler) { AtomicsXorAssembler::dtor(this) }
}

impl AtomicsXorAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::ctor(this as *mut SharedArrayBufferBuiltinsAssembler, state);
    }

    pub unsafe fn GenerateAtomicsXorImpl(this: *mut Self) {
        let array = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsXor_InterfaceDescriptor::kArray,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d14b8.p() }),
        );
        let index = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsXor_InterfaceDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d14b8.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_AtomicsXor_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d14b8.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_AtomicsXor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d14b8.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::AtomicBinopBuiltinCommon(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode_Object::new_JSAny(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicXor_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicXor64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_IntPtrT,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicXor64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_UintPtrT,
            ),
            Runtime::kAtomicsXor,
            c"Atomics.xor".as_ptr(),
            typed_array_access_mode::kWrite,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_Context {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode_JSAny {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsXor(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(AtomicsXorAssembler);
        AtomicsXorAssembler::ctor(&raw mut assembler, state);
        let _assembler = rt::guard(&raw mut assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsXor".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            766,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut assembler.base.base, builtin::AtomicsXor);
        AtomicsXorAssembler::GenerateAtomicsXorImpl(&raw mut assembler);
    }
}

impl SharedArrayBufferBuiltinsAssembler {
    // https://tc39.es/ecma262/#sec-atomicreadmodifywrite
    pub unsafe fn AtomicBinopBuiltinCommon(
        this: *mut Self,
        maybe_array: TNode_Object,
        index: TNode_JSAny,
        value: TNode_JSAny,
        context: TNode_Context,
        function: rt::MemberFn,
        function_int_64: rt::MemberFn,
        function_uint_64: rt::MemberFn,
        runtime_function: Runtime_FunctionId,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) {
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: ValidateIntegerTypedArray + ValidateAtomicAccess.
        let mut validate_failed = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut validate_failed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(&raw mut validate_failed);
        let mut elements_kind = TNode_Int32T::new();
        let mut backing_store = TNode_RawPtrT::new();
        Self::ValidateIntegerTypedArray(
            this,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            &raw mut validate_failed,
            access_mode,
        );
        let array = CodeAssembler_CheckedNode_Object_1::to_TNode_JSTypedArray_JSTypedArray(
            &mut CodeAssembler::Cast_Object(&raw mut (*this).base.base_CodeAssembler, maybe_array, rt::EMPTY.as_ptr()),
        );
        let index_word = Self::ValidateAtomicAccess(this, array, index, context, elements_kind);
        let mut i8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i8_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i8 = rt::guard(&raw mut i8_);
        let mut u8_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u8_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u8 = rt::guard(&raw mut u8_);
        let mut i16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i16_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i16 = rt::guard(&raw mut i16_);
        let mut u16_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u16_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u16 = rt::guard(&raw mut u16_);
        let mut i32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i32_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i32 = rt::guard(&raw mut i32_);
        let mut u32_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u32_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u32 = rt::guard(&raw mut u32_);
        let mut i64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut i64_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _i64 = rt::guard(&raw mut i64_);
        let mut u64_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut u64_,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _u64 = rt::guard(&raw mut u64_);
        let mut big = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut big,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _big = rt::guard(&raw mut big);
        let mut other = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut other,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(&raw mut other);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            &raw mut big,
            goto_hint::kNone,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            value,
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        Self::RevalidateAtomicAccess(this, array, index_word, context, elements_kind, &raw mut validate_failed);
        let value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            this as *mut CodeStubAssembler,
            context,
            TNode_Object::new_Number(value_integer),
        );
        // Steps 5-7.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            INT8_ELEMENTS as i32,
            UINT8_ELEMENTS as i32,
            INT16_ELEMENTS as i32,
            UINT16_ELEMENTS as i32,
            INT32_ELEMENTS as i32,
            UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] =
            [&raw mut i8_, &raw mut u8_, &raw mut i16_, &raw mut u16_, &raw mut i32_, &raw mut u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            &raw mut other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            size_of::<[i8; 6]>(),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T, _>(
                        &raw mut (*this).base.base_CodeAssembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_CodeAssembler),
                        rt::same_bytes(MachineType::Int8()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 0)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T, _>(
                        &raw mut (*this).base.base_CodeAssembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_CodeAssembler),
                        rt::same_bytes(MachineType::Uint8()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 0)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T, _>(
                        &raw mut (*this).base.base_CodeAssembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_CodeAssembler),
                        rt::same_bytes(MachineType::Int16()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 1)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Smi(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T, _>(
                        &raw mut (*this).base.base_CodeAssembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_CodeAssembler),
                        rt::same_bytes(MachineType::Uint16()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 1)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeInt32ToTagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T, _>(
                        &raw mut (*this).base.base_CodeAssembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_CodeAssembler),
                        rt::same_bytes(MachineType::Int32()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 2)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_Number(CodeStubAssembler::ChangeUint32ToTagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode_Word32T, _>(
                        &raw mut (*this).base.base_CodeAssembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_CodeAssembler),
                        rt::same_bytes(MachineType::Uint32()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 2)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint =
            CodeStubAssembler::ToBigInt(this as *mut CodeStubAssembler, context, TNode_Object::new_JSAny(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        Self::RevalidateAtomicAccess(this, array, index_word, context, elements_kind, &raw mut validate_failed);
        let mut var_low = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_low, &raw mut (*this).base.base_CodeAssembler);
        let _var_low = rt::guard(&raw mut var_low);
        let mut var_high = rt::room!(TypedCodeAssemblerVariable_UintPtrT);
        TypedCodeAssemblerVariable_UintPtrT::ctor(&raw mut var_high, &raw mut (*this).base.base_CodeAssembler);
        let _var_high = rt::guard(&raw mut var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            this as *mut CodeStubAssembler,
            value_bigint,
            &raw mut var_low,
            &raw mut var_high,
        );
        let high: TNode_UintPtrT = if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            TNode_UintPtrT::new()
        } else {
            TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_high)
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    BIGINT64_ELEMENTS as i32,
                )),
            )),
            &raw mut i64_,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    BIGUINT64_ELEMENTS as i32,
                )),
            )),
            &raw mut u64_,
            goto_hint::kNone,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut i64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_BigInt(Self::BigIntFromSigned64(
                this,
                function_int_64.get::<unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_IntPtrT, _>(
                    &raw mut (*this).base.base_CodeAssembler,
                )(
                    function_int_64.adjust(&raw mut (*this).base.base_CodeAssembler),
                    rt::same_bytes(backing_store),
                    rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 3)),
                    rt::same_bytes(TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_low)),
                    rt::same_bytes(high),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode_Object::new_BigInt(Self::BigIntFromUnsigned64(
                this,
                function_uint_64.get::<unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode_UintPtrT, _>(
                    &raw mut (*this).base.base_CodeAssembler,
                )(
                    function_uint_64.adjust(&raw mut (*this).base.base_CodeAssembler),
                    rt::same_bytes(backing_store),
                    rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 3)),
                    rt::same_bytes(TypedCodeAssemblerVariable_UintPtrT::value(&raw const var_low)),
                    rt::same_bytes(high),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, &raw mut validate_failed);
        if access_mode == typed_array_access_mode::kWrite {
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                context,
                message_template::kTypedArrayValidateWriteErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        } else {
            CodeStubAssembler::ThrowTypeError(
                this as *mut CodeStubAssembler,
                context,
                message_template::kTypedArrayValidateErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        }
    }
}
