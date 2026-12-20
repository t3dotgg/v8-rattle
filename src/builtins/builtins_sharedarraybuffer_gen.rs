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
use crate::lib::__optional::optional::__Cr_optional_15d95;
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
use crate::src::builtins::copies::src::codegen::tnode::PhiMachineRepresentationOf_WordT;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    BoolT, Int16T, Int32T, Int8T, IntPtrT, IntegralT, PhiMachineRepresentationOf_UintPtrT, RawPtrT, TNode, Uint16T,
    Uint8T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{TypedArrayAccessMode, branch_hint, goto_hint, typed_array_access_mode};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssembler_CheckedNode, TypedCodeAssemblerVariable,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    BIGINT64_ELEMENTS, BIGUINT64_ELEMENTS, FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND, FLOAT16_ELEMENTS,
    FLOAT32_ELEMENTS, FLOAT64_ELEMENTS, INT16_ELEMENTS, INT32_ELEMENTS, INT8_ELEMENTS,
    LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND, UINT16_ELEMENTS, UINT32_ELEMENTS, UINT8_CLAMPED_ELEMENTS,
    UINT8_ELEMENTS,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{JSAny, MaybeObject, internal_Union_e13b5};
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
    pub unsafe fn ComputeStoreOffset(this: *mut Self, index_word: TNode<UintPtrT>, shift: i32) -> TNode<UintPtrT> {
        let mut offset = CodeAssembler::WordShl(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(index_word),
            shift,
        );
        if shift != 0 {
            // If the ElementsKind is concurrently modified between the bound check
            // and the store, we might write outside of the sandbox. To prevent this
            // ElementsKind switcheroo, mask the offset such that it is at most
            // kMaxSafeBufferSizeForSandbox.
            rt::local!(offset_var, TypedCodeAssemblerVariable<WordT>);
            TypedCodeAssemblerVariable::<WordT>::ctor_T::<{ PhiMachineRepresentationOf_WordT }>(
                offset_var,
                offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _offset_var = rt::guard(offset_var);
            rt::local!(no_mask, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                no_mask,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _no_mask = rt::guard(no_mask);
            // Use UniqueInt32Constant instead of BoolConstant here in order to ensure
            // that the graph structure does not depend on the value of the predicate
            // (BoolConstant uses cached nodes).
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<Int32T>(CodeAssembler::UniqueInt32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kRequiresTypedArrayAccessMasks as i32,
                )),
                no_mask,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<WordT>::op_assign(
                offset_var,
                CodeAssembler::WordAnd(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<WordT>::value(offset_var),
                    TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::UintPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBoundedSizeMask,
                    )),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, no_mask);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, no_mask);
            offset = TypedCodeAssemblerVariable::<WordT>::value(offset_var);
        }
        CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, offset)
    }

    /// https://tc39.es/ecma262/#sec-validateintegertypedarray
    pub unsafe fn ValidateIntegerTypedArray(
        this: *mut Self,
        maybe_array: TNode<Object>,
        context: TNode<Context>,
        out_elements_kind: *mut TNode<Int32T>,
        out_backing_store: *mut TNode<RawPtrT>,
        fail: *mut CodeAssemblerLabel,
        access_mode: TypedArrayAccessMode,
    ) {
        rt::local!(not_float_or_clamped, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_float_or_clamped,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_float_or_clamped = rt::guard(not_float_or_clamped);
        rt::local!(invalid, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(invalid, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _invalid = rt::guard(invalid);
        // The logic of TypedArrayBuiltinsAssembler::ValidateTypedArrayBuffer is
        // inlined to avoid duplicate error branches.

        // Fail if it is not a heap object.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(maybe_array),
            )),
            invalid,
            goto_hint::kNone,
        );
        // Fail if the array's instance type is not JSTypedArray.
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSTypedArrayMap(
                this as *mut CodeStubAssembler,
                map,
            )),
            invalid,
            goto_hint::kNone,
        );
        let array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ));
        // Fail if the array's JSArrayBuffer is detached / out of bounds / immutable.

        rt::local!(ok, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(ok, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _ok = rt::guard(ok);
        CodeStubAssembler::IsJSArrayBufferViewValid(
            this as *mut CodeStubAssembler,
            TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(array),
            access_mode,
            ok,
            fail,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, ok);
        // Fail if the array's element type is float16, float32, float64 or clamped.

        // clang-format off
        const {
            assert!(
                INT8_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && INT8_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                INT16_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && INT16_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                INT32_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && INT32_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                BIGINT64_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && BIGINT64_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                UINT8_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && UINT8_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                UINT16_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && UINT16_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                UINT32_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && UINT32_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                BIGUINT64_ELEMENTS as i32 >= FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && BIGUINT64_ELEMENTS as i32 <= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const { assert!(FLOAT16_ELEMENTS as i32 >= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32) };
        const { assert!(FLOAT32_ELEMENTS as i32 >= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32) };
        const { assert!(FLOAT64_ELEMENTS as i32 >= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32) };
        const { assert!(UINT8_CLAMPED_ELEMENTS as i32 >= LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32) };
        // clang-format on

        let elements_kind = CodeStubAssembler::GetNonRabGsabElementsKind(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadMapElementsKind(this as *mut CodeStubAssembler, map),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32,
                )),
            )),
            not_float_or_clamped,
            invalid,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, invalid);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            this as *mut CodeStubAssembler,
            context,
            message_template::kNotIntegerTypedArray,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(maybe_array),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, not_float_or_clamped);
        *out_elements_kind = elements_kind;
        let array_buffer = CodeStubAssembler::GetTypedArrayBuffer(this as *mut CodeStubAssembler, context, array);
        let backing_store =
            CodeStubAssembler::LoadJSArrayBufferBackingStorePtr(this as *mut CodeStubAssembler, array_buffer);
        let byte_offset = CodeStubAssembler::LoadJSArrayBufferViewByteOffset(
            this as *mut CodeStubAssembler,
            TNode::<JSArrayBufferView>::new_T::<JSTypedArray>(array),
        );
        *out_backing_store = CodeAssembler::RawPtrAdd(
            &raw mut (*this).base.base_CodeAssembler,
            backing_store,
            CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(byte_offset),
            ),
        );
    }

    /// https://tc39.es/ecma262/#sec-validateatomicaccess
    /// ValidateAtomicAccess( taRecord, requestIndex )
    pub unsafe fn ValidateAtomicAccess(
        this: *mut Self,
        array: TNode<JSTypedArray>,
        index: TNode<JSAny>,
        context: TNode<Context>,
        elements_kind: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(range_error, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            range_error,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _range_error = rt::guard(range_error);
        rt::local!(unreachable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            unreachable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _unreachable = rt::guard(unreachable);
        // 1. Let length be TypedArrayLength(taRecord).
        let array_length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            array,
            typed_array_access_mode::kRead,
            unreachable,
            __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_T_389_124fd(elements_kind),
        );
        // 2. Let accessIndex be ? ToIndex(requestIndex).
        let index_uintptr = TorqueGeneratedExportedMacrosAssembler::ToIndex(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            index,
            range_error,
        );
        // 3. Assert: accessIndex ≥ 0.
        // 4. If accessIndex ≥ length, throw a RangeError exception.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(index_uintptr),
                TNode::<WordT>::new_T::<UintPtrT>(array_length),
            )),
            done,
            range_error,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, unreachable);
        // This should not happen, since we've just called ValidateIntegerTypedArray.
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, range_error);
        CodeStubAssembler::ThrowRangeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kInvalidAtomicAccessIndex,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(index),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        // Steps 5-7 compute byteIndexInBuffer. We return accessIndex and compute the
        // offset at the operation site.
        // 8. Return accessIndex.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        index_uintptr
    }

    /// https://tc39.es/ecma262/#sec-revalidateatomicaccess
    pub unsafe fn RevalidateAtomicAccess(
        this: *mut Self,
        array: TNode<JSTypedArray>,
        index_word: TNode<UintPtrT>,
        context: TNode<Context>,
        elements_kind: TNode<Int32T>,
        detached_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(range_error, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(range_error, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _range_error = rt::guard(range_error);
        // 2. Let taRecord be ? ValidateTypedArrayBounds(typedArray, ~unordered~).
        let array_length = CodeStubAssembler::LoadJSTypedArrayLengthAndValidate(
            this as *mut CodeStubAssembler,
            array,
            typed_array_access_mode::kRead,
            detached_or_out_of_bounds,
            __Cr_optional_15d95::<TNode<Int32T>>::__Cr_new_T_389_124fd(elements_kind),
        );
        // 4. If byteIndexInBuffer ≥ taRecord.[[CachedBufferByteLength]],
        //    throw a RangeError exception.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(index_word),
                TNode::<WordT>::new_T::<UintPtrT>(array_length),
            )),
            done,
            range_error,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, range_error);
        CodeStubAssembler::ThrowRangeError(
            this as *mut CodeStubAssembler,
            context,
            message_template::kInvalidAtomicAccessIndex,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<internal_Union_e13b5<Smi, HeapNumber>>(
                CodeStubAssembler::ChangeUintPtrToTagged(this as *mut CodeStubAssembler, index_word),
            ),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    /// Create a BigInt from the result of a 64-bit atomic operation, using
    /// projections on 32-bit platforms.
    pub unsafe fn BigIntFromSigned64(this: *mut Self, signed64: TNode<IntPtrT>) -> TNode<BigInt> {
        CodeStubAssembler::BigIntFromInt64(this as *mut CodeStubAssembler, signed64)
    }

    pub unsafe fn BigIntFromUnsigned64(this: *mut Self, unsigned64: TNode<UintPtrT>) -> TNode<BigInt> {
        CodeStubAssembler::BigIntFromUint64(this as *mut CodeStubAssembler, unsigned64)
    }
}

/// https://tc39.es/ecma262/#sec-atomicload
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
        // https://tc39.es/ecma262/#sec-atomicload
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
        rt::local!(validate_failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(validate_failed);
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            typed_array_access_mode::kRead,
        );
        let array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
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
            validate_failed,
        );
        // Steps 3-5.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        rt::local!(i8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i8_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i8 = rt::guard(i8_);
        rt::local!(u8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u8_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u8 = rt::guard(u8_);
        rt::local!(i16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i16_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i16 = rt::guard(i16_);
        rt::local!(u16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u16_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u16 = rt::guard(u16_);
        rt::local!(i32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i32_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i32 = rt::guard(i32_);
        rt::local!(u32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u32_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u32 = rt::guard(u32_);
        rt::local!(i64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i64_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i64 = rt::guard(i64_);
        rt::local!(u64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u64_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u64 = rt::guard(u64_);
        rt::local!(other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(other);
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
        let mut case_labels: [*mut CodeAssemblerLabel; 8] = [i8_, u8_, i16_, u16_, i32_, u32_, i64_, u64_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const case_labels),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Int8T>(CodeAssembler::AtomicLoad_Int8T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    TNode::<WordT>::new_T::<UintPtrT>(index_word),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint8T>(CodeAssembler::AtomicLoad_Uint8T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    TNode::<WordT>::new_T::<UintPtrT>(index_word),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Int16T>(CodeAssembler::AtomicLoad_Int16T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<UintPtrT>(index_word),
                        1,
                    ),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(CodeAssembler::AtomicLoad_Uint16T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<UintPtrT>(index_word),
                        1,
                    ),
                )),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeInt32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::AtomicLoad_Int32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<UintPtrT>(index_word),
                        2,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUint32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::AtomicLoad_Uint32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<UintPtrT>(index_word),
                        2,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(SharedArrayBufferBuiltinsAssembler::BigIntFromSigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicLoad64::<IntPtrT>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<UintPtrT>(index_word),
                        3,
                    ),
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(SharedArrayBufferBuiltinsAssembler::BigIntFromUnsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicLoad64::<UintPtrT>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    atomic_memory_order::kSeqCst,
                    backing_store,
                    CodeAssembler::WordShl(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<UintPtrT>(index_word),
                        3,
                    ),
                ),
            )),
        );
        // This shouldn't happen, we've already validated the type.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, validate_failed);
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomicload
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-atomicload
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomicload
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsLoad(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomicload
        rt::local!(assembler, AtomicsLoadAssembler);
        AtomicsLoadAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsLoad".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            287,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsLoad);
        AtomicsLoadAssembler::GenerateAtomicsLoadImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.store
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
        // https://tc39.es/ecma262/#sec-atomics.store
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
        rt::local!(validate_failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(validate_failed);
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            typed_array_access_mode::kWrite,
        );
        let array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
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
        rt::local!(u8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u8_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u8 = rt::guard(u8_);
        rt::local!(u16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u16_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u16 = rt::guard(u16_);
        rt::local!(u32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u32_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u32 = rt::guard(u32_);
        rt::local!(u64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u64_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u64 = rt::guard(u64_);
        rt::local!(other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(other);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(BIGINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        const { assert!(BIGUINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            u64_,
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
            validate_failed,
        );
        let value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(value_integer),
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
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [u8_, u8_, u16_, u16_, u32_, u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const case_labels),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u8_);
        CodeAssembler::AtomicStore(
            &raw mut (*this).base.base.base_CodeAssembler,
            machine_representation::kWord8,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                0,
            )),
            value_word32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(value_integer),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u16_);
        CodeAssembler::AtomicStore(
            &raw mut (*this).base.base.base_CodeAssembler,
            machine_representation::kWord16,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                1,
            )),
            value_word32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(value_integer),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u32_);
        CodeAssembler::AtomicStore(
            &raw mut (*this).base.base.base_CodeAssembler,
            machine_representation::kWord32,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                2,
            )),
            value_word32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(value_integer),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u64_);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint =
            CodeStubAssembler::ToBigInt(&raw mut (*this).base.base, context, TNode::<Object>::new_T::<JSAny>(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        rt::local!(var_low, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_low,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_low = rt::guard(var_low);
        rt::local!(var_high, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_high,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_high = rt::guard(var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            value_bigint,
            var_low,
            var_high,
        );
        let high: TNode<UintPtrT> = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)
        };
        CodeAssembler::AtomicStore64(
            &raw mut (*this).base.base.base_CodeAssembler,
            atomic_memory_order::kSeqCst,
            backing_store,
            TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                3,
            )),
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_low),
            high,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(value_bigint),
        );
        // This shouldn't happen, we've already validated the type.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, validate_failed);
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.store
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-atomics.store
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.store
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsStore(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.store
        rt::local!(assembler, AtomicsStoreAssembler);
        AtomicsStoreAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsStore".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            366,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsStore);
        AtomicsStoreAssembler::GenerateAtomicsStoreImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.exchange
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
        // https://tc39.es/ecma262/#sec-atomics.exchange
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
        // Inlines AtomicReadModifyWrite
        // https://tc39.es/ecma262/#sec-atomicreadmodifywrite

        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: ValidateIntegerTypedArray + ValidateAtomicAccess.
        rt::local!(validate_failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(validate_failed);
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            typed_array_access_mode::kWrite,
        );
        let array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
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
        rt::local!(i8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i8_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i8 = rt::guard(i8_);
        rt::local!(u8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u8_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u8 = rt::guard(u8_);
        rt::local!(i16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i16_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i16 = rt::guard(i16_);
        rt::local!(u16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u16_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u16 = rt::guard(u16_);
        rt::local!(i32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i32_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i32 = rt::guard(i32_);
        rt::local!(u32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u32_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u32 = rt::guard(u32_);
        rt::local!(i64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i64_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i64 = rt::guard(i64_);
        rt::local!(u64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u64_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u64 = rt::guard(u64_);
        rt::local!(big, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(big, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _big = rt::guard(big);
        rt::local!(other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(other);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(BIGINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        const { assert!(BIGUINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            big,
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
            validate_failed,
        );
        let value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(value_integer),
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
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const case_labels),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeInt32ToTagged(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUint32ToTagged(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint =
            CodeStubAssembler::ToBigInt(&raw mut (*this).base.base, context, TNode::<Object>::new_T::<JSAny>(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        rt::local!(var_low, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_low,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_low = rt::guard(var_low);
        rt::local!(var_high, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_high,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_high = rt::guard(var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            value_bigint,
            var_low,
            var_high,
        );
        let high: TNode<UintPtrT> = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGINT64_ELEMENTS as i32,
                )),
            )),
            i64_,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGUINT64_ELEMENTS as i32,
                )),
            )),
            u64_,
            goto_hint::kNone,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(SharedArrayBufferBuiltinsAssembler::BigIntFromSigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicExchange64::<IntPtrT>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    ),
                    TypedCodeAssemblerVariable::<UintPtrT>::value(var_low),
                    high,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(SharedArrayBufferBuiltinsAssembler::BigIntFromUnsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicExchange64::<UintPtrT>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    ),
                    TypedCodeAssemblerVariable::<UintPtrT>::value(var_low),
                    high,
                ),
            )),
        );
        // This shouldn't happen, we've already validated the type.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, validate_failed);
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.exchange
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-atomics.exchange
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.exchange
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsExchange(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.exchange
        rt::local!(assembler, AtomicsExchangeAssembler);
        AtomicsExchangeAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsExchange".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            463,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsExchange);
        AtomicsExchangeAssembler::GenerateAtomicsExchangeImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.compareexchange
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
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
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
        rt::local!(validate_failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            validate_failed,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(validate_failed);
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::ValidateIntegerTypedArray(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            typed_array_access_mode::kWrite,
        );
        let array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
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
        rt::local!(i8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i8_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i8 = rt::guard(i8_);
        rt::local!(u8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u8_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u8 = rt::guard(u8_);
        rt::local!(i16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i16_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i16 = rt::guard(i16_);
        rt::local!(u16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u16_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u16 = rt::guard(u16_);
        rt::local!(i32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i32_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i32 = rt::guard(i32_);
        rt::local!(u32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u32_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u32 = rt::guard(u32_);
        rt::local!(i64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i64_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i64 = rt::guard(i64_);
        rt::local!(u64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u64_, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u64 = rt::guard(u64_);
        rt::local!(big, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(big, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _big = rt::guard(big);
        rt::local!(other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _other = rt::guard(other);
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        const { assert!(BIGINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        const { assert!(BIGUINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            big,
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
            validate_failed,
        );
        let old_value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(old_value_integer),
        );
        let new_value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(new_value_integer),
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
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const case_labels),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int8(),
                        backing_store,
                        TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint8(),
                        backing_store,
                        TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int16(),
                        backing_store,
                        TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint16(),
                        backing_store,
                        TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeInt32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Int32(),
                        backing_store,
                        TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUint32ToTagged(
                &raw mut (*this).base.base,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::AtomicCompareExchange(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        MachineType::Uint32(),
                        backing_store,
                        TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, big);
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        let old_value_bigint = CodeStubAssembler::ToBigInt(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(old_value),
        );
        let new_value_bigint = CodeStubAssembler::ToBigInt(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(new_value),
        );
        // 6. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::RevalidateAtomicAccess(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        rt::local!(var_old_low, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_old_low,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_old_low = rt::guard(var_old_low);
        rt::local!(var_old_high, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_old_high,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_old_high = rt::guard(var_old_high);
        rt::local!(var_new_low, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_new_low,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_new_low = rt::guard(var_new_low);
        rt::local!(var_new_high, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_new_high,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_new_high = rt::guard(var_new_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            old_value_bigint,
            var_old_low,
            var_old_high,
        );
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            &raw mut (*this).base.base,
            new_value_bigint,
            var_new_low,
            var_new_high,
        );
        let old_high: TNode<UintPtrT> = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_old_high)
        };
        let new_high: TNode<UintPtrT> = if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_new_high)
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGINT64_ELEMENTS as i32,
                )),
            )),
            i64_,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    BIGUINT64_ELEMENTS as i32,
                )),
            )),
            u64_,
            goto_hint::kNone,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, i64_);
        // This uses Uint64() intentionally: AtomicCompareExchange is not implemented
        // for Int64(), which is fine because the machine instruction only cares
        // about words.
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(SharedArrayBufferBuiltinsAssembler::BigIntFromSigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicCompareExchange64::<IntPtrT>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    )),
                    TypedCodeAssemblerVariable::<UintPtrT>::value(var_old_low),
                    TypedCodeAssemblerVariable::<UintPtrT>::value(var_new_low),
                    old_high,
                    new_high,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(SharedArrayBufferBuiltinsAssembler::BigIntFromUnsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::AtomicCompareExchange64::<UintPtrT>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    backing_store,
                    TNode::<WordT>::new_T::<UintPtrT>(SharedArrayBufferBuiltinsAssembler::ComputeStoreOffset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    )),
                    TypedCodeAssemblerVariable::<UintPtrT>::value(var_old_low),
                    TypedCodeAssemblerVariable::<UintPtrT>::value(var_new_low),
                    old_high,
                    new_high,
                ),
            )),
        );
        // This shouldn't happen, we've already validated the type.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, validate_failed);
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsCompareExchange(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        rt::local!(assembler, AtomicsCompareExchangeAssembler);
        AtomicsCompareExchangeAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsCompareExchange".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            598,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsCompareExchange);
        AtomicsCompareExchangeAssembler::GenerateAtomicsCompareExchangeImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.add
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
        // https://tc39.es/ecma262/#sec-atomics.add
    }

    pub unsafe fn GenerateAtomicsAddImpl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.add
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
            TNode::<Object>::new_T::<JSAny>(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicAdd_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAdd64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAdd64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.add
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.add
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsAdd(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.add
        rt::local!(assembler, AtomicsAddAssembler);
        AtomicsAddAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsAdd".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            758,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsAdd);
        AtomicsAddAssembler::GenerateAtomicsAddImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.sub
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
        // https://tc39.es/ecma262/#sec-atomics.sub
    }

    pub unsafe fn GenerateAtomicsSubImpl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.sub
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
            TNode::<Object>::new_T::<JSAny>(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicSub_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicSub64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicSub64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.sub
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.sub
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsSub(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.sub
        rt::local!(assembler, AtomicsSubAssembler);
        AtomicsSubAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsSub".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            760,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsSub);
        AtomicsSubAssembler::GenerateAtomicsSubImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.and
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
        // https://tc39.es/ecma262/#sec-atomics.and
    }

    pub unsafe fn GenerateAtomicsAndImpl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.and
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
            TNode::<Object>::new_T::<JSAny>(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicAnd_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAnd64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicAnd64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.and
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.and
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsAnd(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.and
        rt::local!(assembler, AtomicsAndAssembler);
        AtomicsAndAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsAnd".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            762,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsAnd);
        AtomicsAndAssembler::GenerateAtomicsAndImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.or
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
        // https://tc39.es/ecma262/#sec-atomics.or
    }

    pub unsafe fn GenerateAtomicsOrImpl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.or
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
            TNode::<Object>::new_T::<JSAny>(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicOr_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicOr64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicOr64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.or
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.or
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsOr(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.or
        rt::local!(assembler, AtomicsOrAssembler);
        AtomicsOrAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsOr".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            764,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsOr);
        AtomicsOrAssembler::GenerateAtomicsOrImpl(assembler);
    }
}

/// https://tc39.es/ecma262/#sec-atomics.xor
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
        // https://tc39.es/ecma262/#sec-atomics.xor
    }

    pub unsafe fn GenerateAtomicsXorImpl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.xor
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
            TNode::<Object>::new_T::<JSAny>(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::AtomicXor_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicXor64_IntPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::AtomicXor64_UintPtrT_plain
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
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
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-atomics.xor
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-atomics.xor
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::dtor(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsXor(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.xor
        rt::local!(assembler, AtomicsXorAssembler);
        AtomicsXorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"AtomicsXor".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            766,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::AtomicsXor);
        AtomicsXorAssembler::GenerateAtomicsXorImpl(assembler);
    }
}

impl SharedArrayBufferBuiltinsAssembler {
    /// https://tc39.es/ecma262/#sec-atomicreadmodifywrite
    pub unsafe fn AtomicBinopBuiltinCommon(
        this: *mut Self,
        maybe_array: TNode<Object>,
        index: TNode<JSAny>,
        value: TNode<JSAny>,
        context: TNode<Context>,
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
        rt::local!(validate_failed, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            validate_failed,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _validate_failed = rt::guard(validate_failed);
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        Self::ValidateIntegerTypedArray(
            this,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            access_mode,
        );
        let array =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSTypedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ));
        let index_word = Self::ValidateAtomicAccess(this, array, index, context, elements_kind);
        rt::local!(i8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i8_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i8 = rt::guard(i8_);
        rt::local!(u8_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u8_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u8 = rt::guard(u8_);
        rt::local!(i16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i16_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i16 = rt::guard(i16_);
        rt::local!(u16_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u16_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u16 = rt::guard(u16_);
        rt::local!(i32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i32_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i32 = rt::guard(i32_);
        rt::local!(u32_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u32_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u32 = rt::guard(u32_);
        rt::local!(i64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(i64_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _i64 = rt::guard(i64_);
        rt::local!(u64_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(u64_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _u64 = rt::guard(u64_);
        rt::local!(big, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(big, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _big = rt::guard(big);
        rt::local!(other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(other, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _other = rt::guard(other);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(BIGINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        const { assert!(BIGUINT64_ELEMENTS as i32 > INT32_ELEMENTS as i32) };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    INT32_ELEMENTS as i32,
                )),
            )),
            big,
            goto_hint::kNone,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            value,
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        Self::RevalidateAtomicAccess(this, array, index_word, context, elements_kind, validate_failed);
        let value_word32 = CodeStubAssembler::TruncateTaggedToWord32(
            this as *mut CodeStubAssembler,
            context,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(value_integer),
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
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        CodeAssembler::Switch(
            &raw mut (*this).base.base_CodeAssembler,
            elements_kind.to_Node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            rt::len(&raw const case_labels),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, i8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, u8_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, i16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, u16_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, i32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeInt32ToTagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::Signed_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, u32_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(CodeStubAssembler::ChangeUint32ToTagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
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
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint = CodeStubAssembler::ToBigInt(
            this as *mut CodeStubAssembler,
            context,
            TNode::<Object>::new_T::<JSAny>(value),
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        Self::RevalidateAtomicAccess(this, array, index_word, context, elements_kind, validate_failed);
        rt::local!(var_low, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_low,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_low = rt::guard(var_low);
        rt::local!(var_high, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_high,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_high = rt::guard(var_high);
        CodeStubAssembler::BigIntToRawBytes_TypedCodeAssemblerVariable_UintPtrT_ptr(
            this as *mut CodeStubAssembler,
            value_bigint,
            var_low,
            var_high,
        );
        let high: TNode<UintPtrT> = if CodeAssembler::Is64(&raw const (*this).base.base_CodeAssembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)
        };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    BIGINT64_ELEMENTS as i32,
                )),
            )),
            i64_,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    BIGUINT64_ELEMENTS as i32,
                )),
            )),
            u64_,
            goto_hint::kNone,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, i64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(Self::BigIntFromSigned64(
                this,
                function_int_64.get::<unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>, _>(
                    &raw mut (*this).base.base_CodeAssembler,
                )(
                    function_int_64.adjust(&raw mut (*this).base.base_CodeAssembler),
                    rt::same_bytes(backing_store),
                    rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 3)),
                    rt::same_bytes(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
                    rt::same_bytes(high),
                ),
            )),
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, u64_);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Object>::new_T::<BigInt>(Self::BigIntFromUnsigned64(
                this,
                function_uint_64
                    .get::<unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>, _>(
                        &raw mut (*this).base.base_CodeAssembler,
                    )(
                    function_uint_64.adjust(&raw mut (*this).base.base_CodeAssembler),
                    rt::same_bytes(backing_store),
                    rt::same_bytes(Self::ComputeStoreOffset(this, index_word, 3)),
                    rt::same_bytes(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
                    rt::same_bytes(high),
                ),
            )),
        );
        // // This shouldn't happen, we've already validated the type.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, other);
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, validate_failed);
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
