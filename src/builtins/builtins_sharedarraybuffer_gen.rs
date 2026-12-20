// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-sharedarraybuffer-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{BOUNDED_SIZE_MASK, REQUIRES_TYPED_ARRAY_ACCESS_MASKS};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices, BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1062_VALUE, SOURCE_LOCATION_IMPL_1085_VALUE, SOURCE_LOCATION_IMPL_1126_VALUE,
    SOURCE_LOCATION_IMPL_1141_VALUE, SOURCE_LOCATION_IMPL_1269_VALUE, SOURCE_LOCATION_IMPL_1319_VALUE,
    SOURCE_LOCATION_IMPL_1329_VALUE, SOURCE_LOCATION_IMPL_150_VALUE, SOURCE_LOCATION_IMPL_1531_VALUE,
    SOURCE_LOCATION_IMPL_1620_VALUE, SOURCE_LOCATION_IMPL_1730_VALUE, SOURCE_LOCATION_IMPL_1736_VALUE,
    SOURCE_LOCATION_IMPL_1926_VALUE, SOURCE_LOCATION_IMPL_2023_VALUE, SOURCE_LOCATION_IMPL_212_VALUE,
    SOURCE_LOCATION_IMPL_455_VALUE, SOURCE_LOCATION_IMPL_669_VALUE, SOURCE_LOCATION_IMPL_700_VALUE,
    SOURCE_LOCATION_IMPL_730_VALUE, SOURCE_LOCATION_IMPL_734_VALUE, SOURCE_LOCATION_IMPL_980_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_WORD_T;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, IntegralT, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT, TNode, TNodeNumber, UintPtrT,
    Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint, TypedArrayAccessMode};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, Parameter,
    TypedCodeAssemblerVariable, cast_2,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt, UnionHeapObject};
use crate::src::runtime::runtime::FunctionId;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedArrayBufferBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl SharedArrayBufferBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn compute_store_offset(this: *mut Self, index_word: TNode<UintPtrT>, shift: i32) -> TNode<UintPtrT> {
        let mut offset = CodeAssembler::word_shl_word_t_i32(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
            shift,
        );
        if shift != 0 {
            // If the ElementsKind is concurrently modified between the bound check
            // and the store, we might write outside of the sandbox. To prevent this
            // ElementsKind switcheroo, mask the offset such that it is at most
            // MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX.
            rt::object!(
                TypedCodeAssemblerVariable<WordT>,
                offset_var = TypedCodeAssemblerVariable::<WordT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_WORD_T as u8 },
                >(offset, &raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                no_mask = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Use unique_int32_constant instead of BoolConstant here in order to ensure
            // that the graph structure does not depend on the value of the predicate
            // (BoolConstant uses cached nodes).
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node_int32_t(CodeAssembler::unique_int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    REQUIRES_TYPED_ARRAY_ACCESS_MASKS as i32,
                )),
                no_mask,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<WordT>::assign(
                offset_var,
                CodeAssembler::word_and_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<WordT>::value(offset_var),
                    TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::uint_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        BOUNDED_SIZE_MASK,
                    )),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, no_mask);
            bind!(this, no_mask);
            offset = TypedCodeAssemblerVariable::<WordT>::value(offset_var);
        }
        CodeAssembler::unsigned_word_t(&raw mut (*this).base.base_code_assembler, offset)
    }

    /// https://tc39.es/ecma262/#sec-validateintegertypedarray
    pub unsafe fn validate_integer_typed_array(
        this: *mut Self,
        maybe_array: TNode<Object>,
        context: TNode<Context>,
        out_elements_kind: *mut TNode<Int32T>,
        out_backing_store: *mut TNode<RawPtrT>,
        fail: *mut CodeAssemblerLabel,
        access_mode: TypedArrayAccessMode,
    ) {
        rt::object!(
            not_float_or_clamped = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            invalid = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // The logic of TypedArrayBuiltinsAssembler::ValidateTypedArrayBuffer is
        // inlined to avoid duplicate error branches.

        // Fail if it is not a heap object.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(maybe_array),
            )),
            invalid,
            GotoHint::None,
        );
        // Fail if the array's instance type is not JSTypedArray.
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, maybe_array));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_typed_array_map(
                this as *mut CodeStubAssembler,
                map,
            )),
            invalid,
            GotoHint::None,
        );
        let array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ),
        );
        // Fail if the array's JSArrayBuffer is detached / out of bounds / immutable.

        rt::object!(
            ok = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeStubAssembler::is_js_array_buffer_view_valid(
            this as *mut CodeStubAssembler,
            TNode::<JSArrayBufferView>::from_t_node_js_typed_array(array),
            access_mode,
            ok,
            fail,
        );
        bind!(this, ok);
        // Fail if the array's element type is float16, float32, float64 or clamped.

        // clang-format off
        const {
            assert!(
                ElementsKind::INT8_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::INT8_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::INT16_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::INT16_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::INT32_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::INT32_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::BIGINT64_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::BIGINT64_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::UINT8_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::UINT8_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::UINT16_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::UINT16_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::UINT32_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::UINT32_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::BIGUINT64_ELEMENTS as i32
                    >= ElementsKind::FIRST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
                    && ElementsKind::BIGUINT64_ELEMENTS as i32
                        <= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::FLOAT16_ELEMENTS as i32
                    >= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::FLOAT32_ELEMENTS as i32
                    >= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::FLOAT64_ELEMENTS as i32
                    >= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        const {
            assert!(
                ElementsKind::UINT8_CLAMPED_ELEMENTS as i32
                    >= ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        // clang-format on

        let elements_kind = CodeStubAssembler::get_non_rab_gsab_elements_kind(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_map_elements_kind(this as *mut CodeStubAssembler, map),
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32,
                )),
            )),
            not_float_or_clamped,
            invalid,
            BranchHint::None,
        );
        bind!(this, invalid);
        CodeStubAssembler::throw_type_error_object(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::NotIntegerTypedArray,
            optional::<TNode<Object>>::from_v_ref(maybe_array),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind!(this, not_float_or_clamped);
        *out_elements_kind = elements_kind;
        let array_buffer = CodeStubAssembler::get_typed_array_buffer(this as *mut CodeStubAssembler, context, array);
        let backing_store =
            CodeStubAssembler::load_js_array_buffer_backing_store_ptr(this as *mut CodeStubAssembler, array_buffer);
        let byte_offset = CodeStubAssembler::load_js_array_buffer_view_byte_offset(
            this as *mut CodeStubAssembler,
            TNode::<JSArrayBufferView>::from_t_node_js_typed_array(array),
        );
        *out_backing_store = CodeAssembler::raw_ptr_add(
            &raw mut (*this).base.base_code_assembler,
            backing_store,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(byte_offset),
            ),
        );
    }

    /// https://tc39.es/ecma262/#sec-validateatomicaccess
    /// validate_atomic_access( taRecord, requestIndex )
    pub unsafe fn validate_atomic_access(
        this: *mut Self,
        array: TNode<JSTypedArray>,
        index: TNode<UnionHeapNumberBigInt>,
        context: TNode<Context>,
        elements_kind: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            range_error = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            unreachable = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // 1. Let length be TypedArrayLength(taRecord).
        let array_length = CodeStubAssembler::load_js_typed_array_length_and_validate(
            this as *mut CodeStubAssembler,
            array,
            TypedArrayAccessMode::Read,
            unreachable,
            optional::<TNode<Int32T>>::from_v_ref(elements_kind),
        );
        // 2. Let accessIndex be ? ToIndex(requestIndex).
        let index_uintptr = TorqueGeneratedExportedMacrosAssembler::ToIndex(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            context,
            index,
            range_error,
        );
        // 3. Assert: accessIndex ≥ 0.
        // 4. If accessIndex ≥ length, throw a RangeError exception.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(index_uintptr),
                TNode::<WordT>::from_t_node_uint_ptr_t(array_length),
            )),
            done,
            range_error,
            BranchHint::None,
        );
        bind!(this, unreachable);
        // This should not happen, since we've just called validate_integer_typed_array.
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, range_error);
        CodeStubAssembler::throw_range_error(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::InvalidAtomicAccessIndex,
            optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(index),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        // Steps 5-7 compute byteIndexInBuffer. We return accessIndex and compute the
        // offset at the operation site.
        // 8. Return accessIndex.
        bind!(this, done);
        index_uintptr
    }

    /// https://tc39.es/ecma262/#sec-revalidateatomicaccess
    pub unsafe fn revalidate_atomic_access(
        this: *mut Self,
        array: TNode<JSTypedArray>,
        index_word: TNode<UintPtrT>,
        context: TNode<Context>,
        elements_kind: TNode<Int32T>,
        detached_or_out_of_bounds: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            range_error = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // 2. Let taRecord be ? ValidateTypedArrayBounds(typedArray, ~unordered~).
        let array_length = CodeStubAssembler::load_js_typed_array_length_and_validate(
            this as *mut CodeStubAssembler,
            array,
            TypedArrayAccessMode::Read,
            detached_or_out_of_bounds,
            optional::<TNode<Int32T>>::from_v_ref(elements_kind),
        );
        // 4. If byteIndexInBuffer ≥ taRecord.[[CachedBufferByteLength]],
        //    throw a range_error exception.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                TNode::<WordT>::from_t_node_uint_ptr_t(array_length),
            )),
            done,
            range_error,
            BranchHint::None,
        );
        bind!(this, range_error);
        CodeStubAssembler::throw_range_error(
            this as *mut CodeStubAssembler,
            context,
            MessageTemplate::InvalidAtomicAccessIndex,
            optional::<TNode<Object>>::from_v_6::<TNodeNumber, Union<Smi, HeapNumber>>(
                CodeStubAssembler::change_uint_ptr_to_tagged(this as *mut CodeStubAssembler, index_word),
            ),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
            optional::<TNode<Object>>::from_nullopt_t(NULLOPT),
        );
        bind!(this, done);
    }

    /// Create a BigInt from the result of a 64-bit atomic operation, using
    /// projections on 32-bit platforms.
    pub unsafe fn bigint_from_signed64(this: *mut Self, signed64: TNode<IntPtrT>) -> TNode<BigInt> {
        CodeStubAssembler::bigint_from_int64(this as *mut CodeStubAssembler, signed64)
    }

    pub unsafe fn bigint_from_unsigned64(this: *mut Self, unsigned64: TNode<UintPtrT>) -> TNode<BigInt> {
        CodeStubAssembler::bigint_from_uint64(this as *mut CodeStubAssembler, unsigned64)
    }
}

/// https://tc39.es/ecma262/#sec-atomicload
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsLoadAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsLoadAssembler {
    pub unsafe fn generate_atomics_load_impl(this: *mut Self) {
        let maybe_array = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1329_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1620_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1531_VALUE.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::validate_integer_typed_array(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            TypedArrayAccessMode::Read,
        );
        let array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ),
        );
        let index_word = SharedArrayBufferBuiltinsAssembler::validate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        // 2. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::revalidate_atomic_access(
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
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut case_values: [i32; 8] = [
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
            ElementsKind::BIGINT64_ELEMENTS as i32,
            ElementsKind::BIGUINT64_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 8] = [i8_, u8_, i16_, u16_, i32_, u32_, i64_, u64_];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base.base_code_assembler,
            elements_kind.to_node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(case_labels),
        );
        bind_2!(this, i8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_int8_t(CodeAssembler::atomic_load_int8_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                )),
            )),
        );
        bind_2!(this, u8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint8_t(CodeAssembler::atomic_load_uint8_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                )),
            )),
        );
        bind_2!(this, i16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_int16_t(CodeAssembler::atomic_load_int16_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    CodeAssembler::word_shl_word_t_i32(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                        1,
                    ),
                )),
            )),
        );
        bind_2!(this, u16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(CodeAssembler::atomic_load_uint16_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    CodeAssembler::word_shl_word_t_i32(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                        1,
                    ),
                )),
            )),
        );
        bind_2!(this, i32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_int32_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::atomic_load_int32_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    CodeAssembler::word_shl_word_t_i32(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                        2,
                    ),
                ),
            )),
        );
        bind_2!(this, u32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint32_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::atomic_load_uint32_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    CodeAssembler::word_shl_word_t_i32(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                        2,
                    ),
                ),
            )),
        );
        bind_2!(this, i64_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(SharedArrayBufferBuiltinsAssembler::bigint_from_signed64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::atomic_load64::<IntPtrT>(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    CodeAssembler::word_shl_word_t_i32(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                        3,
                    ),
                ),
            )),
        );
        bind_2!(this, u64_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(SharedArrayBufferBuiltinsAssembler::bigint_from_unsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::atomic_load64::<UintPtrT>(
                    &raw mut (*this).base.base.base_code_assembler,
                    atomic_memory_order::SEQ_CST,
                    backing_store,
                    CodeAssembler::word_shl_word_t_i32(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<WordT>::from_t_node_uint_ptr_t(index_word),
                        3,
                    ),
                ),
            )),
        );
        // This shouldn't happen, we've already validated the type.
        bind_2!(this, other);
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        bind_2!(this, validate_failed);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::TypedArrayValidateErrorOperation,
            c"Atomics.load".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsLoad(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomicload
        rt::object!(assembler = AtomicsLoadAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsLoad".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            287,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsLoad);
        AtomicsLoadAssembler::generate_atomics_load_impl(assembler);
    }
}

impl AtomicsLoadAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomicload
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomicload
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsLoadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsLoadAssembler) { AtomicsLoadAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.store
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsStoreAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsStoreAssembler {
    pub unsafe fn generate_atomics_store_impl(this: *mut Self) {
        let maybe_array = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_700_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2023_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_730_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_980_VALUE.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::validate_integer_typed_array(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            TypedArrayAccessMode::Write,
        );
        let array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ),
        );
        let index_word = SharedArrayBufferBuiltinsAssembler::validate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::INT32_ELEMENTS as i32,
                )),
            )),
            u64_,
            GotoHint::None,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            context,
            value,
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::revalidate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        let value_word32 = CodeStubAssembler::truncate_tagged_to_word32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_number(value_integer),
        );
        // Steps 5-8.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [u8_, u8_, u16_, u16_, u32_, u32_];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base.base_code_assembler,
            elements_kind.to_node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(case_labels),
        );
        bind_2!(this, u8_);
        CodeAssembler::atomic_store(
            &raw mut (*this).base.base.base_code_assembler,
            MachineRepresentation::Word8,
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::<WordT>::from_t_node_uint_ptr_t(SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                0,
            )),
            value_word32,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(value_integer),
        );
        bind_2!(this, u16_);
        CodeAssembler::atomic_store(
            &raw mut (*this).base.base.base_code_assembler,
            MachineRepresentation::Word16,
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::<WordT>::from_t_node_uint_ptr_t(SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                1,
            )),
            value_word32,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(value_integer),
        );
        bind_2!(this, u32_);
        CodeAssembler::atomic_store(
            &raw mut (*this).base.base.base_code_assembler,
            MachineRepresentation::Word32,
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::<WordT>::from_t_node_uint_ptr_t(SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                2,
            )),
            value_word32,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(value_integer),
        );
        bind_2!(this, u64_);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint = CodeStubAssembler::to_bigint(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(value),
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::revalidate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
            &raw mut (*this).base.base,
            value_bigint,
            var_low,
            var_high,
        );
        let high: TNode<UintPtrT> = if CodeAssembler::is64(&raw const (*this).base.base.base_code_assembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)
        };
        CodeAssembler::atomic_store64(
            &raw mut (*this).base.base.base_code_assembler,
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::<WordT>::from_t_node_uint_ptr_t(SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                index_word,
                3,
            )),
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_low),
            high,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(value_bigint),
        );
        // This shouldn't happen, we've already validated the type.
        bind_2!(this, other);
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        bind_2!(this, validate_failed);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            c"Atomics.store".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsStore(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.store
        rt::object!(assembler = AtomicsStoreAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsStore".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            366,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsStore);
        AtomicsStoreAssembler::generate_atomics_store_impl(assembler);
    }
}

impl AtomicsStoreAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.store
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.store
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsStoreAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsStoreAssembler) { AtomicsStoreAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.exchange
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsExchangeAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsExchangeAssembler {
    pub unsafe fn generate_atomics_exchange_impl(this: *mut Self) {
        let maybe_array = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1736_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_455_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_212_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1126_VALUE.p() }),
        );
        // Inlines AtomicReadModifyWrite
        // https://tc39.es/ecma262/#sec-atomicreadmodifywrite

        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::validate_integer_typed_array(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            TypedArrayAccessMode::Write,
        );
        let array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ),
        );
        let index_word = SharedArrayBufferBuiltinsAssembler::validate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            big = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::INT32_ELEMENTS as i32,
                )),
            )),
            big,
            GotoHint::None,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            context,
            value,
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::revalidate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        let value_word32 = CodeStubAssembler::truncate_tagged_to_word32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_number(value_integer),
        );
        // Steps 5-7.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base.base_code_assembler,
            elements_kind.to_node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(case_labels),
        );
        bind_2!(this, i8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Int8(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            0,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, u8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Uint8(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            0,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, i16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Int16(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            1,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, u16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Uint16(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            1,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, i32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_int32_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Int32(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            2,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, u32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint32_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::unsigned(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Uint32(),
                        backing_store,
                        SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                            this as *mut SharedArrayBufferBuiltinsAssembler,
                            index_word,
                            2,
                        ),
                        value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint = CodeStubAssembler::to_bigint(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(value),
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::revalidate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
            &raw mut (*this).base.base,
            value_bigint,
            var_low,
            var_high,
        );
        let high: TNode<UintPtrT> = if CodeAssembler::is64(&raw const (*this).base.base.base_code_assembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)
        };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::BIGINT64_ELEMENTS as i32,
                )),
            )),
            i64_,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::BIGUINT64_ELEMENTS as i32,
                )),
            )),
            u64_,
            GotoHint::None,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        bind_2!(this, i64_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(SharedArrayBufferBuiltinsAssembler::bigint_from_signed64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::atomic_exchange64::<IntPtrT>(
                    &raw mut (*this).base.base.base_code_assembler,
                    backing_store,
                    SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                        this as *mut SharedArrayBufferBuiltinsAssembler,
                        index_word,
                        3,
                    ),
                    TypedCodeAssemblerVariable::<UintPtrT>::value(var_low),
                    high,
                ),
            )),
        );
        bind_2!(this, u64_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(SharedArrayBufferBuiltinsAssembler::bigint_from_unsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::atomic_exchange64::<UintPtrT>(
                    &raw mut (*this).base.base.base_code_assembler,
                    backing_store,
                    SharedArrayBufferBuiltinsAssembler::compute_store_offset(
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
        bind_2!(this, other);
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        bind_2!(this, validate_failed);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            c"Atomics.exchange".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsExchange(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.exchange
        rt::object!(assembler = AtomicsExchangeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsExchange".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            463,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsExchange);
        AtomicsExchangeAssembler::generate_atomics_exchange_impl(assembler);
    }
}

impl AtomicsExchangeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.exchange
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.exchange
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsExchangeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsExchangeAssembler) { AtomicsExchangeAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.compareexchange
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsCompareExchangeAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsCompareExchangeAssembler {
    pub unsafe fn generate_atomics_compare_exchange_impl(this: *mut Self) {
        let maybe_array = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1062_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_734_VALUE.p() }),
        );
        let old_value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::OldValue,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1141_VALUE.p() }),
        );
        let new_value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::NewValue,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1730_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_669_VALUE.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        SharedArrayBufferBuiltinsAssembler::validate_integer_typed_array(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            TypedArrayAccessMode::Write,
        );
        let array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ),
        );
        let index_word = SharedArrayBufferBuiltinsAssembler::validate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index,
            context,
            elements_kind,
        );
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            big = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::INT32_ELEMENTS as i32,
                )),
            )),
            big,
            GotoHint::None,
        );
        // 5. Else,
        //   a. Let expected be 𝔽(? ToIntegerOrInfinity(expectedValue)).
        //   b. Let replacement be 𝔽(? ToIntegerOrInfinity(replacementValue)).
        let old_value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            context,
            old_value,
        );
        let new_value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            context,
            new_value,
        );
        // 6. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::revalidate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        let old_value_word32 = CodeStubAssembler::truncate_tagged_to_word32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_number(old_value_integer),
        );
        let new_value_word32 = CodeStubAssembler::truncate_tagged_to_word32(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_number(new_value_integer),
        );
        // Steps 7-15.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base.base_code_assembler,
            elements_kind.to_node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(case_labels),
        );
        bind_2!(this, i8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_compare_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Int8(),
                        backing_store,
                        TNode::<WordT>::from_t_node_uint_ptr_t(
                            SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                                this as *mut SharedArrayBufferBuiltinsAssembler,
                                index_word,
                                0,
                            ),
                        ),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, u8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_compare_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Uint8(),
                        backing_store,
                        TNode::<WordT>::from_t_node_uint_ptr_t(
                            SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                                this as *mut SharedArrayBufferBuiltinsAssembler,
                                index_word,
                                0,
                            ),
                        ),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, i16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_compare_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Int16(),
                        backing_store,
                        TNode::<WordT>::from_t_node_uint_ptr_t(
                            SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                                this as *mut SharedArrayBufferBuiltinsAssembler,
                                index_word,
                                1,
                            ),
                        ),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, u16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_compare_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Uint16(),
                        backing_store,
                        TNode::<WordT>::from_t_node_uint_ptr_t(
                            SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                                this as *mut SharedArrayBufferBuiltinsAssembler,
                                index_word,
                                1,
                            ),
                        ),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, i32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_int32_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::signed(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_compare_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Int32(),
                        backing_store,
                        TNode::<WordT>::from_t_node_uint_ptr_t(
                            SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                                this as *mut SharedArrayBufferBuiltinsAssembler,
                                index_word,
                                2,
                            ),
                        ),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, u32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint32_to_tagged(
                &raw mut (*this).base.base,
                CodeAssembler::unsigned(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssembler::atomic_compare_exchange(
                        &raw mut (*this).base.base.base_code_assembler,
                        MachineType::Uint32(),
                        backing_store,
                        TNode::<WordT>::from_t_node_uint_ptr_t(
                            SharedArrayBufferBuiltinsAssembler::compute_store_offset(
                                this as *mut SharedArrayBufferBuiltinsAssembler,
                                index_word,
                                2,
                            ),
                        ),
                        old_value_word32,
                        new_value_word32,
                    ),
                ),
            )),
        );
        bind_2!(this, big);
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        let old_value_bigint = CodeStubAssembler::to_bigint(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(old_value),
        );
        let new_value_bigint = CodeStubAssembler::to_bigint(
            &raw mut (*this).base.base,
            context,
            TNode::<Object>::from_t_node_js_any(new_value),
        );
        // 6. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        SharedArrayBufferBuiltinsAssembler::revalidate_atomic_access(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            array,
            index_word,
            context,
            elements_kind,
            validate_failed,
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_old_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_old_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_new_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_new_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
            &raw mut (*this).base.base,
            old_value_bigint,
            var_old_low,
            var_old_high,
        );
        CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
            &raw mut (*this).base.base,
            new_value_bigint,
            var_new_low,
            var_new_high,
        );
        let old_high: TNode<UintPtrT> = if CodeAssembler::is64(&raw const (*this).base.base.base_code_assembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_old_high)
        };
        let new_high: TNode<UintPtrT> = if CodeAssembler::is64(&raw const (*this).base.base.base_code_assembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_new_high)
        };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::BIGINT64_ELEMENTS as i32,
                )),
            )),
            i64_,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::BIGUINT64_ELEMENTS as i32,
                )),
            )),
            u64_,
            GotoHint::None,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        bind_2!(this, i64_);
        // This uses uint64() intentionally: atomic_compare_exchange is not implemented
        // for int64(), which is fine because the machine instruction only cares
        // about words.
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(SharedArrayBufferBuiltinsAssembler::bigint_from_signed64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::atomic_compare_exchange64::<IntPtrT>(
                    &raw mut (*this).base.base.base_code_assembler,
                    backing_store,
                    TNode::<WordT>::from_t_node_uint_ptr_t(SharedArrayBufferBuiltinsAssembler::compute_store_offset(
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
        bind_2!(this, u64_);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(SharedArrayBufferBuiltinsAssembler::bigint_from_unsigned64(
                this as *mut SharedArrayBufferBuiltinsAssembler,
                CodeAssembler::atomic_compare_exchange64::<UintPtrT>(
                    &raw mut (*this).base.base.base_code_assembler,
                    backing_store,
                    TNode::<WordT>::from_t_node_uint_ptr_t(SharedArrayBufferBuiltinsAssembler::compute_store_offset(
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
        bind_2!(this, other);
        CodeAssembler::unreachable(&raw mut (*this).base.base.base_code_assembler);
        bind_2!(this, validate_failed);
        CodeStubAssembler::throw_type_error(
            &raw mut (*this).base.base,
            context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            c"Atomics.compareExchange".as_ptr(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsCompareExchange(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        rt::object!(assembler = AtomicsCompareExchangeAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsCompareExchange".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            598,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsCompareExchange);
        AtomicsCompareExchangeAssembler::generate_atomics_compare_exchange_impl(assembler);
    }
}

impl AtomicsCompareExchangeAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsCompareExchangeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsCompareExchangeAssembler) { AtomicsCompareExchangeAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.add
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsAddAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsAddAssembler {
    pub unsafe fn generate_atomics_add_impl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.add
        let array = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1926_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1926_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1926_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1926_VALUE.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::atomic_binop_builtin_common(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode::<Object>::from_t_node_js_any(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::atomic_add_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_add64_plain_int_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_add64_plain_uint_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
            ),
            FunctionId::AtomicsAdd,
            c"Atomics.add".as_ptr(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsAdd(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.add
        rt::object!(assembler = AtomicsAddAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsAdd".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            758,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsAdd);
        AtomicsAddAssembler::generate_atomics_add_impl(assembler);
    }
}

impl AtomicsAddAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.add
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.add
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsAddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsAddAssembler) { AtomicsAddAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.sub
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsSubAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsSubAssembler {
    pub unsafe fn generate_atomics_sub_impl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.sub
        let array = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1269_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1269_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1269_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1269_VALUE.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::atomic_binop_builtin_common(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode::<Object>::from_t_node_js_any(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::atomic_sub_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_sub64_plain_int_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_sub64_plain_uint_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
            ),
            FunctionId::AtomicsSub,
            c"Atomics.sub".as_ptr(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsSub(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.sub
        rt::object!(assembler = AtomicsSubAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsSub".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            760,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsSub);
        AtomicsSubAssembler::generate_atomics_sub_impl(assembler);
    }
}

impl AtomicsSubAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.sub
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.sub
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsSubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsSubAssembler) { AtomicsSubAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.and
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsAndAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsAndAssembler {
    pub unsafe fn generate_atomics_and_impl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.and
        let array = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1319_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1319_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1319_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1319_VALUE.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::atomic_binop_builtin_common(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode::<Object>::from_t_node_js_any(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::atomic_and_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_and64_plain_int_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_and64_plain_uint_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
            ),
            FunctionId::AtomicsAnd,
            c"Atomics.and".as_ptr(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsAnd(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.and
        rt::object!(assembler = AtomicsAndAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsAnd".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            762,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsAnd);
        AtomicsAndAssembler::generate_atomics_and_impl(assembler);
    }
}

impl AtomicsAndAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.and
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.and
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsAndAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsAndAssembler) { AtomicsAndAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.or
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsOrAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsOrAssembler {
    pub unsafe fn generate_atomics_or_impl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.or
        let array = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_150_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_150_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_150_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_150_VALUE.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::atomic_binop_builtin_common(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode::<Object>::from_t_node_js_any(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::atomic_or_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_or64_plain_int_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_or64_plain_uint_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
            ),
            FunctionId::AtomicsOr,
            c"Atomics.or".as_ptr(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsOr(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.or
        rt::object!(assembler = AtomicsOrAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsOr".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            764,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsOr);
        AtomicsOrAssembler::generate_atomics_or_impl(assembler);
    }
}

impl AtomicsOrAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.or
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.or
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsOrAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsOrAssembler) { AtomicsOrAssembler::destroy(this) }
}

/// https://tc39.es/ecma262/#sec-atomics.xor
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsXorAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

impl AtomicsXorAssembler {
    pub unsafe fn generate_atomics_xor_impl(this: *mut Self) {
        // https://tc39.es/ecma262/#sec-atomics.xor
        let array = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1085_VALUE.p() }),
        );
        let index = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1085_VALUE.p() }),
        );
        let value = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1085_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1085_VALUE.p() }),
        );
        SharedArrayBufferBuiltinsAssembler::atomic_binop_builtin_common(
            this as *mut SharedArrayBufferBuiltinsAssembler,
            TNode::<Object>::from_t_node_js_any(array),
            index,
            value,
            context,
            rt::MemberFn::new(
                CodeAssembler::atomic_xor_plain
                    as unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_xor64_plain_int_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>,
            ),
            rt::MemberFn::new(
                CodeAssembler::atomic_xor64_plain_uint_ptr_t
                    as unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>,
            ),
            FunctionId::AtomicsXor,
            c"Atomics.xor".as_ptr(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        SharedArrayBufferBuiltinsAssembler::destroy(this as *mut SharedArrayBufferBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn AtomicsXor(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-atomics.xor
        rt::object!(assembler = AtomicsXorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"AtomicsXor".as_ptr(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".as_ptr(),
            766,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::AtomicsXor);
        AtomicsXorAssembler::generate_atomics_xor_impl(assembler);
    }
}

impl AtomicsXorAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        SharedArrayBufferBuiltinsAssembler::construct(this as *mut SharedArrayBufferBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-atomics.xor
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-atomics.xor
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsXorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsXorAssembler) { AtomicsXorAssembler::destroy(this) }
}

impl SharedArrayBufferBuiltinsAssembler {
    /// https://tc39.es/ecma262/#sec-atomicreadmodifywrite
    pub unsafe fn atomic_binop_builtin_common(
        this: *mut Self,
        maybe_array: TNode<Object>,
        index: TNode<UnionHeapNumberBigInt>,
        value: TNode<UnionHeapNumberBigInt>,
        context: TNode<Context>,
        function: rt::MemberFn,
        function_int_64: rt::MemberFn,
        function_uint_64: rt::MemberFn,
        runtime_function: FunctionId,
        method_name: *const i8,
        access_mode: TypedArrayAccessMode,
    ) {
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        Self::validate_integer_typed_array(
            this,
            maybe_array,
            context,
            &raw mut elements_kind,
            &raw mut backing_store,
            validate_failed,
            access_mode,
        );
        let array = <CodeAssemblerCheckedNode<Object, true>>::to_js_typed_array_t_node(
            &mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                maybe_array,
                rt::EMPTY.as_ptr(),
            ),
        );
        let index_word = Self::validate_atomic_access(this, array, index, context, elements_kind);
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            big = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::INT32_ELEMENTS as i32,
                )),
            )),
            big,
            GotoHint::None,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = TorqueGeneratedExportedMacrosAssembler::ToInteger_Inline(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            context,
            value,
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        Self::revalidate_atomic_access(this, array, index_word, context, elements_kind, validate_failed);
        let value_word32 = CodeStubAssembler::truncate_tagged_to_word32(
            this as *mut CodeStubAssembler,
            context,
            TNode::<Object>::from_t_node_number(value_integer),
        );
        // Steps 5-7.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        let mut case_values: [i32; 6] = [
            ElementsKind::INT8_ELEMENTS as i32,
            ElementsKind::UINT8_ELEMENTS as i32,
            ElementsKind::INT16_ELEMENTS as i32,
            ElementsKind::UINT16_ELEMENTS as i32,
            ElementsKind::INT32_ELEMENTS as i32,
            ElementsKind::UINT32_ELEMENTS as i32,
        ];
        let mut case_labels: [*mut CodeAssemblerLabel; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        CodeAssembler::switch_i32(
            &raw mut (*this).base.base_code_assembler,
            elements_kind.to_node_ptr(),
            other,
            &raw mut case_values as *const i32,
            &raw mut case_labels as *mut *mut CodeAssemblerLabel,
            arraysize!(case_labels),
        );
        bind!(this, i8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed(
                    &raw mut (*this).base.base_code_assembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
                        &raw mut (*this).base.base_code_assembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_code_assembler),
                        rt::same_bytes(MachineType::Int8()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::compute_store_offset(this, index_word, 0)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        bind!(this, u8_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed(
                    &raw mut (*this).base.base_code_assembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
                        &raw mut (*this).base.base_code_assembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_code_assembler),
                        rt::same_bytes(MachineType::Uint8()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::compute_store_offset(this, index_word, 0)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        bind!(this, i16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed(
                    &raw mut (*this).base.base_code_assembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
                        &raw mut (*this).base.base_code_assembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_code_assembler),
                        rt::same_bytes(MachineType::Int16()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::compute_store_offset(this, index_word, 1)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        bind!(this, u16_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed(
                    &raw mut (*this).base.base_code_assembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
                        &raw mut (*this).base.base_code_assembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_code_assembler),
                        rt::same_bytes(MachineType::Uint16()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::compute_store_offset(this, index_word, 1)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        bind!(this, i32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_int32_to_tagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::signed(
                    &raw mut (*this).base.base_code_assembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
                        &raw mut (*this).base.base_code_assembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_code_assembler),
                        rt::same_bytes(MachineType::Int32()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::compute_store_offset(this, index_word, 2)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        bind!(this, u32_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_number(CodeStubAssembler::change_uint32_to_tagged(
                this as *mut CodeStubAssembler,
                CodeAssembler::unsigned(
                    &raw mut (*this).base.base_code_assembler,
                    function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
                        &raw mut (*this).base.base_code_assembler,
                    )(
                        function.adjust(&raw mut (*this).base.base_code_assembler),
                        rt::same_bytes(MachineType::Uint32()),
                        rt::same_bytes(backing_store),
                        rt::same_bytes(Self::compute_store_offset(this, index_word, 2)),
                        rt::same_bytes(value_word32),
                    ),
                ),
            )),
        );
        bind!(this, big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint = CodeStubAssembler::to_bigint(
            this as *mut CodeStubAssembler,
            context,
            TNode::<Object>::from_t_node_js_any(value),
        );
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        Self::revalidate_atomic_access(this, array, index_word, context, elements_kind, validate_failed);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeStubAssembler::bigint_to_raw_bytes_with_var_low(
            this as *mut CodeStubAssembler,
            value_bigint,
            var_low,
            var_high,
        );
        let high: TNode<UintPtrT> = if CodeAssembler::is64(&raw const (*this).base.base_code_assembler) {
            TNode::<UintPtrT>::new()
        } else {
            TypedCodeAssemblerVariable::<UintPtrT>::value(var_high)
        };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::BIGINT64_ELEMENTS as i32,
                )),
            )),
            i64_,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    ElementsKind::BIGUINT64_ELEMENTS as i32,
                )),
            )),
            u64_,
            GotoHint::None,
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, i64_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(Self::bigint_from_signed64(
                this,
                function_int_64.get::<unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<IntPtrT>, _>(
                    &raw mut (*this).base.base_code_assembler,
                )(
                    function_int_64.adjust(&raw mut (*this).base.base_code_assembler),
                    rt::same_bytes(backing_store),
                    rt::same_bytes(Self::compute_store_offset(this, index_word, 3)),
                    rt::same_bytes(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
                    rt::same_bytes(high),
                ),
            )),
        );
        bind!(this, u64_);
        CodeAssembler::return_(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Object>::from_t_node_bigint(Self::bigint_from_unsigned64(
                this,
                function_uint_64
                    .get::<unsafe fn(*mut CodeAssembler, usize, usize, usize, usize) -> TNode<UintPtrT>, _>(
                        &raw mut (*this).base.base_code_assembler,
                    )(
                    function_uint_64.adjust(&raw mut (*this).base.base_code_assembler),
                    rt::same_bytes(backing_store),
                    rt::same_bytes(Self::compute_store_offset(this, index_word, 3)),
                    rt::same_bytes(TypedCodeAssemblerVariable::<UintPtrT>::value(var_low)),
                    rt::same_bytes(high),
                ),
            )),
        );
        // // This shouldn't happen, we've already validated the type.
        bind!(this, other);
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, validate_failed);
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                context,
                MessageTemplate::TypedArrayValidateWriteErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        } else {
            CodeStubAssembler::throw_type_error(
                this as *mut CodeStubAssembler,
                context,
                MessageTemplate::TypedArrayValidateErrorOperation,
                method_name,
                std::ptr::null::<i8>(),
            );
        }
    }
}
