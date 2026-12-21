// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-sharedarraybuffer-gen.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{BOUNDED_SIZE_MASK, REQUIRES_TYPED_ARRAY_ACCESS_MASKS};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::{NULLOPT, optional_3};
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
    SOURCE_LOCATION_IMPL_1096_VALUE, SOURCE_LOCATION_IMPL_1519_VALUE, SOURCE_LOCATION_IMPL_1526_VALUE,
    SOURCE_LOCATION_IMPL_1534_VALUE, SOURCE_LOCATION_IMPL_155_VALUE, SOURCE_LOCATION_IMPL_1776_VALUE,
    SOURCE_LOCATION_IMPL_2029_VALUE, SOURCE_LOCATION_IMPL_202_VALUE, SOURCE_LOCATION_IMPL_2072_VALUE,
    SOURCE_LOCATION_IMPL_245_VALUE, SOURCE_LOCATION_IMPL_332_VALUE, SOURCE_LOCATION_IMPL_343_VALUE,
    SOURCE_LOCATION_IMPL_497_VALUE, SOURCE_LOCATION_IMPL_507_VALUE, SOURCE_LOCATION_IMPL_550_VALUE,
    SOURCE_LOCATION_IMPL_558_VALUE, SOURCE_LOCATION_IMPL_568_VALUE, SOURCE_LOCATION_IMPL_625_VALUE,
    SOURCE_LOCATION_IMPL_791_VALUE, SOURCE_LOCATION_IMPL_792_VALUE, SOURCE_LOCATION_IMPL_954_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::PHI_MACHINE_REPRESENTATION_OF_WORD_T;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    Int16T, Int32T, Int8T, IntPtrT, PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT, TNode, Uint16T, Uint32T, Uint8T,
    UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint, TypedArrayAccessMode};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, TypedCodeAssemblerVariable, cast,
};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::objects::Object;
use crate::src::objects::union::{JSAny, Number};
use crate::src::runtime::runtime::FunctionId;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedArrayBufferBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(SharedArrayBufferBuiltinsAssembler, base: CodeStubAssembler);

impl SharedArrayBufferBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn compute_store_offset(&self, index_word: TNode<UintPtrT>, shift: i32) -> TNode<UintPtrT> {
        let mut offset = self.word_shl_word_t_i32(TNode::from_t_node_uint_ptr_t(index_word), shift);
        if shift != 0 {
            // If the ElementsKind is concurrently modified between the bound check
            // and the store, we might write outside of the sandbox. To prevent this
            // ElementsKind switcheroo, mask the offset such that it is at most
            // MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX.
            rt::object!(
                TypedCodeAssemblerVariable<WordT>,
                offset_var = TypedCodeAssemblerVariable::<WordT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_WORD_T as u8 },
                >(offset, self.base_code_assembler.p())
            );
            rt::object!(
                no_mask =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // Use unique_int32_constant instead of BoolConstant here in order to ensure
            // that the graph structure does not depend on the value of the predicate
            // (BoolConstant uses cached nodes).
            self.goto_if_not(
                TNode::from_t_node_int32_t(self.unique_int32_constant(REQUIRES_TYPED_ARRAY_ACCESS_MASKS as i32)),
                no_mask,
                GotoHint::None,
            );
            offset_var.assign(self.word_and_word_t(
                offset_var.value(),
                TNode::from_t_node_uint_ptr_t(self.uint_ptr_constant(BOUNDED_SIZE_MASK)),
            ));
            self.goto(no_mask);
            self.bind(no_mask);
            offset = offset_var.value();
        }
        self.unsigned_word_t(offset)
    }

    /// https://tc39.es/ecma262/#sec-validateintegertypedarray
    pub unsafe fn validate_integer_typed_array(
        &self,
        maybe_array: TNode<Object>,
        context: TNode<Context>,
        out_elements_kind: Ptr<TNode<Int32T>>,
        out_backing_store: Ptr<TNode<RawPtrT>>,
        fail: Ptr<CodeAssemblerLabel>,
        access_mode: TypedArrayAccessMode,
    ) {
        rt::object!(
            not_float_or_clamped =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            invalid = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // The logic of TypedArrayBuiltinsAssembler::ValidateTypedArrayBuffer is
        // inlined to avoid duplicate error branches.

        // Fail if it is not a heap object.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_array))),
            invalid,
            GotoHint::None,
        );
        // Fail if the array's instance type is not JSTypedArray.
        let map = self.load_map(cast!(self, maybe_array, Object, HeapObject));
        self.goto_if_not(TNode::from_t_node(self.is_js_typed_array_map(map)), invalid, GotoHint::None);
        let array = cast!(self, maybe_array, Object, JSTypedArray);
        // Fail if the array's JSArrayBuffer is detached / out of bounds / immutable.

        rt::object!(
            ok = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.is_js_array_buffer_view_valid(TNode::from_t_node_js_typed_array(array), access_mode, ok, fail);
        self.bind(ok);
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

        let elements_kind = self.get_non_rab_gsab_elements_kind(self.load_map_elements_kind(map));
        self.branch_integral_t(
            TNode::from_t_node(self.int32_less_than_or_equal(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(
                    self.int32_constant(ElementsKind::LAST_VALID_ATOMICS_TYPED_ARRAY_ELEMENTS_KIND as i32),
                ),
            )),
            not_float_or_clamped,
            invalid,
            BranchHint::None,
        );
        self.bind(invalid);
        self.throw_type_error_object(
            context,
            MessageTemplate::NotIntegerTypedArray,
            optional_3::from_value_2(maybe_array),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(not_float_or_clamped);
        *out_elements_kind.m() = elements_kind;
        let array_buffer = self.get_typed_array_buffer(context, array);
        let backing_store = self.load_js_array_buffer_backing_store_ptr(array_buffer);
        let byte_offset = self.load_js_array_buffer_view_byte_offset(TNode::from_t_node_js_typed_array(array));
        *out_backing_store.m() =
            self.raw_ptr_add(backing_store, self.signed_word_t(TNode::from_t_node_uint_ptr_t(byte_offset)));
    }

    /// https://tc39.es/ecma262/#sec-validateatomicaccess
    /// validate_atomic_access( taRecord, requestIndex )
    pub unsafe fn validate_atomic_access(
        &self,
        array: TNode<JSTypedArray>,
        index: TNode<JSAny>,
        context: TNode<Context>,
        elements_kind: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            range_error =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            unreachable =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // 1. Let length be TypedArrayLength(taRecord).
        let array_length = self.load_js_typed_array_length_and_validate(
            array,
            TypedArrayAccessMode::Read,
            unreachable,
            optional_3::from_value_2(elements_kind),
        );
        // 2. Let accessIndex be ? ToIndex(requestIndex).
        let index_uintptr = self.base_torque_generated_exported_macros_assembler.ToIndex(context, index, range_error);
        // 3. Assert: accessIndex ≥ 0.
        // 4. If accessIndex ≥ length, throw a RangeError exception.
        self.branch_integral_t(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_uint_ptr_t(index_uintptr),
                TNode::from_t_node_uint_ptr_t(array_length),
            )),
            done,
            range_error,
            BranchHint::None,
        );
        self.bind(unreachable);
        // This should not happen, since we've just called validate_integer_typed_array.
        self.unreachable();
        self.bind(range_error);
        self.throw_range_error(
            context,
            MessageTemplate::InvalidAtomicAccessIndex,
            optional_3::from_value_3::<_, JSAny>(index),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        // Steps 5-7 compute byteIndexInBuffer. We return accessIndex and compute the
        // offset at the operation site.
        // 8. Return accessIndex.
        self.bind(done);
        index_uintptr
    }

    /// https://tc39.es/ecma262/#sec-revalidateatomicaccess
    pub unsafe fn revalidate_atomic_access(
        &self,
        array: TNode<JSTypedArray>,
        index_word: TNode<UintPtrT>,
        context: TNode<Context>,
        elements_kind: TNode<Int32T>,
        detached_or_out_of_bounds: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            range_error = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // 2. Let taRecord be ? ValidateTypedArrayBounds(typedArray, ~unordered~).
        let array_length = self.load_js_typed_array_length_and_validate(
            array,
            TypedArrayAccessMode::Read,
            detached_or_out_of_bounds,
            optional_3::from_value_2(elements_kind),
        );
        // 4. If byteIndexInBuffer ≥ taRecord.[[CachedBufferByteLength]],
        //    throw a range_error exception.
        self.branch_integral_t(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_uint_ptr_t(index_word),
                TNode::from_t_node_uint_ptr_t(array_length),
            )),
            done,
            range_error,
            BranchHint::None,
        );
        self.bind(range_error);
        self.throw_range_error(
            context,
            MessageTemplate::InvalidAtomicAccessIndex,
            optional_3::from_value_3::<_, Number>(self.change_uint_ptr_to_tagged(index_word)),
            optional_3::from_nullopt_t(NULLOPT),
            optional_3::from_nullopt_t(NULLOPT),
        );
        self.bind(done);
    }

    /// Create a BigInt from the result of a 64-bit atomic operation, using
    /// projections on 32-bit platforms.
    pub unsafe fn bigint_from_signed64(&self, signed64: TNode<IntPtrT>) -> TNode<BigInt> {
        self.bigint_from_int64(signed64)
    }

    pub unsafe fn bigint_from_unsigned64(&self, unsigned64: TNode<UintPtrT>) -> TNode<BigInt> {
        self.bigint_from_uint64(unsigned64)
    }
}

/// https://tc39.es/ecma262/#sec-atomicload
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsLoadAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsLoadAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsLoadAssembler {
    pub unsafe fn generate_atomics_load_impl(&self) {
        let maybe_array = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_332_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1534_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_550_VALUE.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        self.validate_integer_typed_array(
            maybe_array,
            context,
            elements_kind.p(),
            backing_store.p(),
            validate_failed,
            TypedArrayAccessMode::Read,
        );
        let array = cast!(self, maybe_array, Object, JSTypedArray);
        let index_word = self.validate_atomic_access(array, index, context, elements_kind);
        // 2. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        // Steps 3-5.
        //
        // (Not copied from ecma262 due to the axiomatic nature of the memory model.)
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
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
        let mut case_labels: [Ptr<CodeAssemblerLabel>; 8] = [i8_, u8_, i16_, u16_, i32_, u32_, i64_, u64_];
        self.switch_i32(
            elements_kind.to_node_ptr(),
            other,
            case_values.p().cast(),
            case_labels.p().cast(),
            arraysize!(case_labels),
        );
        self.bind(i8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(TNode::from_t_node_int8_t(
            self.atomic_load::<Int8T>(
                atomic_memory_order::SEQ_CST,
                backing_store,
                TNode::from_t_node_uint_ptr_t(index_word),
            ),
        ))));
        self.bind(u8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(TNode::from_t_node_uint8_t(
            self.atomic_load::<Uint8T>(
                atomic_memory_order::SEQ_CST,
                backing_store,
                TNode::from_t_node_uint_ptr_t(index_word),
            ),
        ))));
        self.bind(i16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(TNode::<Int32T>::from_t_node_int16_t(
            self.atomic_load::<Int16T>(
                atomic_memory_order::SEQ_CST,
                backing_store,
                self.word_shl_word_t_i32(TNode::from_t_node_uint_ptr_t(index_word), 1),
            ),
        ))));
        self.bind(u16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(TNode::from_t_node_uint16_t(
            self.atomic_load::<Uint16T>(
                atomic_memory_order::SEQ_CST,
                backing_store,
                self.word_shl_word_t_i32(TNode::from_t_node_uint_ptr_t(index_word), 1),
            ),
        ))));
        self.bind(i32_);
        self.return_(TNode::from_t_node_number(self.change_int32_to_tagged(self.atomic_load::<Int32T>(
            atomic_memory_order::SEQ_CST,
            backing_store,
            self.word_shl_word_t_i32(TNode::from_t_node_uint_ptr_t(index_word), 2),
        ))));
        self.bind(u32_);
        self.return_(TNode::from_t_node_number(self.change_uint32_to_tagged(self.atomic_load::<Uint32T>(
            atomic_memory_order::SEQ_CST,
            backing_store,
            self.word_shl_word_t_i32(TNode::from_t_node_uint_ptr_t(index_word), 2),
        ))));
        self.bind(i64_);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_signed64(self.atomic_load64::<IntPtrT>(
            atomic_memory_order::SEQ_CST,
            backing_store,
            self.word_shl_word_t_i32(TNode::from_t_node_uint_ptr_t(index_word), 3),
        ))));
        self.bind(u64_);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_unsigned64(self.atomic_load64::<UintPtrT>(
            atomic_memory_order::SEQ_CST,
            backing_store,
            self.word_shl_word_t_i32(TNode::from_t_node_uint_ptr_t(index_word), 3),
        ))));
        // This shouldn't happen, we've already validated the type.
        self.bind(other);
        self.unreachable();
        self.bind(validate_failed);
        self.throw_type_error(
            context,
            MessageTemplate::TypedArrayValidateErrorOperation,
            c"Atomics.load".p(),
            Ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsLoad(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomicload
        rt::object!(assembler = AtomicsLoadAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsLoad".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            287,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsLoad);
        assembler.generate_atomics_load_impl();
    }
}

impl AtomicsLoadAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomicload
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_20,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomicload
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsLoadAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsLoadAssembler) { AtomicsLoadAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.store
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsStoreAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsStoreAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsStoreAssembler {
    pub unsafe fn generate_atomics_store_impl(&self) {
        let maybe_array = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_343_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1519_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_791_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_558_VALUE.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        self.validate_integer_typed_array(
            maybe_array,
            context,
            elements_kind.p(),
            backing_store.p(),
            validate_failed,
            TypedArrayAccessMode::Write,
        );
        let array = cast!(self, maybe_array, Object, JSTypedArray);
        let index_word = self.validate_atomic_access(array, index, context, elements_kind);
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::INT32_ELEMENTS as i32)),
            )),
            u64_,
            GotoHint::None,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = self.base_torque_generated_exported_macros_assembler.ToInteger_Inline(context, value);
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        let value_word32 = self.truncate_tagged_to_word32(context, TNode::from_t_node_number(value_integer));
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
        let mut case_labels: [Ptr<CodeAssemblerLabel>; 6] = [u8_, u8_, u16_, u16_, u32_, u32_];
        self.switch_i32(
            elements_kind.to_node_ptr(),
            other,
            case_values.p().cast(),
            case_labels.p().cast(),
            arraysize!(case_labels),
        );
        self.bind(u8_);
        self.atomic_store(
            MachineRepresentation::Word8,
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 0)),
            value_word32,
        );
        self.return_(TNode::from_t_node_number(value_integer));
        self.bind(u16_);
        self.atomic_store(
            MachineRepresentation::Word16,
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 1)),
            value_word32,
        );
        self.return_(TNode::from_t_node_number(value_integer));
        self.bind(u32_);
        self.atomic_store(
            MachineRepresentation::Word32,
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 2)),
            value_word32,
        );
        self.return_(TNode::from_t_node_number(value_integer));
        self.bind(u64_);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint = self.to_bigint(context, TNode::from_t_node_js_any(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.bigint_to_raw_bytes_with_var_low(value_bigint, var_low, var_high);
        let high: TNode<UintPtrT> = if self.is64() { TNode::<UintPtrT>::new() } else { var_high.value() };
        self.atomic_store64(
            atomic_memory_order::SEQ_CST,
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 3)),
            var_low.value(),
            high,
        );
        self.return_(TNode::from_t_node_bigint(value_bigint));
        // This shouldn't happen, we've already validated the type.
        self.bind(other);
        self.unreachable();
        self.bind(validate_failed);
        self.throw_type_error(
            context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            c"Atomics.store".p(),
            Ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsStore(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.store
        rt::object!(assembler = AtomicsStoreAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsStore".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            366,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsStore);
        assembler.generate_atomics_store_impl();
    }
}

impl AtomicsStoreAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.store
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_6,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.store
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsStoreAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsStoreAssembler) { AtomicsStoreAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.exchange
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsExchangeAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsExchangeAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsExchangeAssembler {
    pub unsafe fn generate_atomics_exchange_impl(&self) {
        let maybe_array = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_245_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1526_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1096_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_202_VALUE.p() }),
        );
        // Inlines AtomicReadModifyWrite
        // https://tc39.es/ecma262/#sec-atomicreadmodifywrite

        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        self.validate_integer_typed_array(
            maybe_array,
            context,
            elements_kind.p(),
            backing_store.p(),
            validate_failed,
            TypedArrayAccessMode::Write,
        );
        let array = cast!(self, maybe_array, Object, JSTypedArray);
        let index_word = self.validate_atomic_access(array, index, context, elements_kind);
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            big = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::INT32_ELEMENTS as i32)),
            )),
            big,
            GotoHint::None,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = self.base_torque_generated_exported_macros_assembler.ToInteger_Inline(context, value);
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        let value_word32 = self.truncate_tagged_to_word32(context, TNode::from_t_node_number(value_integer));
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
        let mut case_labels: [Ptr<CodeAssemblerLabel>; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        self.switch_i32(
            elements_kind.to_node_ptr(),
            other,
            case_values.p().cast(),
            case_labels.p().cast(),
            arraysize!(case_labels),
        );
        self.bind(i8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_exchange(
            MachineType::Int8(),
            backing_store,
            self.compute_store_offset(index_word, 0),
            value_word32,
        )))));
        self.bind(u8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_exchange(
            MachineType::Uint8(),
            backing_store,
            self.compute_store_offset(index_word, 0),
            value_word32,
        )))));
        self.bind(i16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_exchange(
            MachineType::Int16(),
            backing_store,
            self.compute_store_offset(index_word, 1),
            value_word32,
        )))));
        self.bind(u16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_exchange(
            MachineType::Uint16(),
            backing_store,
            self.compute_store_offset(index_word, 1),
            value_word32,
        )))));
        self.bind(i32_);
        self.return_(TNode::from_t_node_number(self.change_int32_to_tagged(self.signed(self.atomic_exchange(
            MachineType::Int32(),
            backing_store,
            self.compute_store_offset(index_word, 2),
            value_word32,
        )))));
        self.bind(u32_);
        self.return_(TNode::from_t_node_number(self.change_uint32_to_tagged(self.unsigned(self.atomic_exchange(
            MachineType::Uint32(),
            backing_store,
            self.compute_store_offset(index_word, 2),
            value_word32,
        )))));
        self.bind(big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint = self.to_bigint(context, TNode::from_t_node_js_any(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.bigint_to_raw_bytes_with_var_low(value_bigint, var_low, var_high);
        let high: TNode<UintPtrT> = if self.is64() { TNode::<UintPtrT>::new() } else { var_high.value() };
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::BIGINT64_ELEMENTS as i32)),
            )),
            i64_,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::BIGUINT64_ELEMENTS as i32)),
            )),
            u64_,
            GotoHint::None,
        );
        self.unreachable();
        self.bind(i64_);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_signed64(self.atomic_exchange64::<IntPtrT>(
            backing_store,
            self.compute_store_offset(index_word, 3),
            var_low.value(),
            high,
        ))));
        self.bind(u64_);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_unsigned64(self.atomic_exchange64::<UintPtrT>(
            backing_store,
            self.compute_store_offset(index_word, 3),
            var_low.value(),
            high,
        ))));
        // This shouldn't happen, we've already validated the type.
        self.bind(other);
        self.unreachable();
        self.bind(validate_failed);
        self.throw_type_error(
            context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            c"Atomics.exchange".p(),
            Ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsExchange(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.exchange
        rt::object!(assembler = AtomicsExchangeAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsExchange".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            463,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsExchange);
        assembler.generate_atomics_exchange_impl();
    }
}

impl AtomicsExchangeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.exchange
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_4,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.exchange
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsExchangeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsExchangeAssembler) { AtomicsExchangeAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.compareexchange
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsCompareExchangeAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsCompareExchangeAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsCompareExchangeAssembler {
    pub unsafe fn generate_atomics_compare_exchange_impl(&self) {
        let maybe_array = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1776_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2029_VALUE.p() }),
        );
        let old_value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::OldValue,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_625_VALUE.p() }),
        );
        let new_value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::NewValue,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_507_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_954_VALUE.p() }),
        );
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        self.validate_integer_typed_array(
            maybe_array,
            context,
            elements_kind.p(),
            backing_store.p(),
            validate_failed,
            TypedArrayAccessMode::Write,
        );
        let array = cast!(self, maybe_array, Object, JSTypedArray);
        let index_word = self.validate_atomic_access(array, index, context, elements_kind);
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            big = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::INT32_ELEMENTS as i32)),
            )),
            big,
            GotoHint::None,
        );
        // 5. Else,
        //   a. Let expected be 𝔽(? ToIntegerOrInfinity(expectedValue)).
        //   b. Let replacement be 𝔽(? ToIntegerOrInfinity(replacementValue)).
        let old_value_integer =
            self.base_torque_generated_exported_macros_assembler.ToInteger_Inline(context, old_value);
        let new_value_integer =
            self.base_torque_generated_exported_macros_assembler.ToInteger_Inline(context, new_value);
        // 6. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        let old_value_word32 = self.truncate_tagged_to_word32(context, TNode::from_t_node_number(old_value_integer));
        let new_value_word32 = self.truncate_tagged_to_word32(context, TNode::from_t_node_number(new_value_integer));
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
        let mut case_labels: [Ptr<CodeAssemblerLabel>; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        self.switch_i32(
            elements_kind.to_node_ptr(),
            other,
            case_values.p().cast(),
            case_labels.p().cast(),
            arraysize!(case_labels),
        );
        self.bind(i8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_compare_exchange(
            MachineType::Int8(),
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 0)),
            old_value_word32,
            new_value_word32,
        )))));
        self.bind(u8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_compare_exchange(
            MachineType::Uint8(),
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 0)),
            old_value_word32,
            new_value_word32,
        )))));
        self.bind(i16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_compare_exchange(
            MachineType::Int16(),
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 1)),
            old_value_word32,
            new_value_word32,
        )))));
        self.bind(u16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(self.atomic_compare_exchange(
            MachineType::Uint16(),
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 1)),
            old_value_word32,
            new_value_word32,
        )))));
        self.bind(i32_);
        self.return_(TNode::from_t_node_number(self.change_int32_to_tagged(self.signed(
            self.atomic_compare_exchange(
                MachineType::Int32(),
                backing_store,
                TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 2)),
                old_value_word32,
                new_value_word32,
            ),
        ))));
        self.bind(u32_);
        self.return_(TNode::from_t_node_number(self.change_uint32_to_tagged(self.unsigned(
            self.atomic_compare_exchange(
                MachineType::Uint32(),
                backing_store,
                TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 2)),
                old_value_word32,
                new_value_word32,
            ),
        ))));
        self.bind(big);
        // 4. If typedArray.[[ContentType]] is ~bigint~, then
        //   a. Let expected be ? ToBigInt(expectedValue).
        //   b. Let replacement be ? ToBigInt(replacementValue).
        let old_value_bigint = self.to_bigint(context, TNode::from_t_node_js_any(old_value));
        let new_value_bigint = self.to_bigint(context, TNode::from_t_node_js_any(new_value));
        // 6. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_old_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_old_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_new_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_new_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.bigint_to_raw_bytes_with_var_low(old_value_bigint, var_old_low, var_old_high);
        self.bigint_to_raw_bytes_with_var_low(new_value_bigint, var_new_low, var_new_high);
        let old_high: TNode<UintPtrT> = if self.is64() { TNode::<UintPtrT>::new() } else { var_old_high.value() };
        let new_high: TNode<UintPtrT> = if self.is64() { TNode::<UintPtrT>::new() } else { var_new_high.value() };
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::BIGINT64_ELEMENTS as i32)),
            )),
            i64_,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::BIGUINT64_ELEMENTS as i32)),
            )),
            u64_,
            GotoHint::None,
        );
        self.unreachable();
        self.bind(i64_);
        // This uses uint64() intentionally: atomic_compare_exchange is not implemented
        // for int64(), which is fine because the machine instruction only cares
        // about words.
        self.return_(TNode::from_t_node_bigint(self.bigint_from_signed64(self.atomic_compare_exchange64::<IntPtrT>(
            backing_store,
            TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 3)),
            var_old_low.value(),
            var_new_low.value(),
            old_high,
            new_high,
        ))));
        self.bind(u64_);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_unsigned64(
            self.atomic_compare_exchange64::<UintPtrT>(
                backing_store,
                TNode::from_t_node_uint_ptr_t(self.compute_store_offset(index_word, 3)),
                var_old_low.value(),
                var_new_low.value(),
                old_high,
                new_high,
            ),
        )));
        // This shouldn't happen, we've already validated the type.
        self.bind(other);
        self.unreachable();
        self.bind(validate_failed);
        self.throw_type_error(
            context,
            MessageTemplate::TypedArrayValidateWriteErrorOperation,
            c"Atomics.compareExchange".p(),
            Ptr::null(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsCompareExchange(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        rt::object!(assembler = AtomicsCompareExchangeAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsCompareExchange".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            598,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsCompareExchange);
        assembler.generate_atomics_compare_exchange_impl();
    }
}

impl AtomicsCompareExchangeAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.compareexchange
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsCompareExchangeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsCompareExchangeAssembler) { AtomicsCompareExchangeAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.add
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsAddAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsAddAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsAddAssembler {
    pub unsafe fn generate_atomics_add_impl(&self) {
        // https://tc39.es/ecma262/#sec-atomics.add
        let array = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_792_VALUE.p() }),
        );
        self.atomic_binop_builtin_common(
            TNode::from_t_node_js_any(array),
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
            c"Atomics.add".p(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsAdd(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.add
        rt::object!(assembler = AtomicsAddAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsAdd".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            758,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsAdd);
        assembler.generate_atomics_add_impl();
    }
}

impl AtomicsAddAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.add
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_2,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.add
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsAddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsAddAssembler) { AtomicsAddAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.sub
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsSubAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsSubAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsSubAssembler {
    pub unsafe fn generate_atomics_sub_impl(&self) {
        // https://tc39.es/ecma262/#sec-atomics.sub
        let array = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_568_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_568_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_568_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_568_VALUE.p() }),
        );
        self.atomic_binop_builtin_common(
            TNode::from_t_node_js_any(array),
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
            c"Atomics.sub".p(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsSub(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.sub
        rt::object!(assembler = AtomicsSubAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsSub".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            760,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsSub);
        assembler.generate_atomics_sub_impl();
    }
}

impl AtomicsSubAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.sub
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_7,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.sub
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsSubAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsSubAssembler) { AtomicsSubAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.and
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsAndAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsAndAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsAndAssembler {
    pub unsafe fn generate_atomics_and_impl(&self) {
        // https://tc39.es/ecma262/#sec-atomics.and
        let array = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_497_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_497_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_497_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_497_VALUE.p() }),
        );
        self.atomic_binop_builtin_common(
            TNode::from_t_node_js_any(array),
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
            c"Atomics.and".p(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsAnd(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.and
        rt::object!(assembler = AtomicsAndAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsAnd".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            762,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsAnd);
        assembler.generate_atomics_and_impl();
    }
}

impl AtomicsAndAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.and
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_3,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.and
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsAndAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsAndAssembler) { AtomicsAndAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.or
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsOrAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsOrAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsOrAssembler {
    pub unsafe fn generate_atomics_or_impl(&self) {
        // https://tc39.es/ecma262/#sec-atomics.or
        let array = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2072_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2072_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2072_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2072_VALUE.p() }),
        );
        self.atomic_binop_builtin_common(
            TNode::from_t_node_js_any(array),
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
            c"Atomics.or".p(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsOr(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.or
        rt::object!(assembler = AtomicsOrAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsOr".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            764,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsOr);
        assembler.generate_atomics_or_impl();
    }
}

impl AtomicsOrAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.or
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_5,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.or
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsOrAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsOrAssembler) { AtomicsOrAssembler::destroy(&*this) }
}

/// https://tc39.es/ecma262/#sec-atomics.xor
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicsXorAssembler {
    pub base: SharedArrayBufferBuiltinsAssembler,
}

rt::derives!(AtomicsXorAssembler, base: SharedArrayBufferBuiltinsAssembler);

impl AtomicsXorAssembler {
    pub unsafe fn generate_atomics_xor_impl(&self) {
        // https://tc39.es/ecma262/#sec-atomics.xor
        let array = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Array,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
        );
        let index = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Index,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
        );
        let value = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Value,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() }),
        );
        self.atomic_binop_builtin_common(
            TNode::from_t_node_js_any(array),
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
            c"Atomics.xor".p(),
            TypedArrayAccessMode::Write,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { SharedArrayBufferBuiltinsAssembler::destroy(self); }
}

impl Generate {
    pub unsafe fn AtomicsXor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-atomics.xor
        rt::object!(assembler = AtomicsXorAssembler::construct(state));
        state.set_initial_debug_information(
            c"AtomicsXor".p(),
            c"../../src/builtins/builtins-sharedarraybuffer-gen.cc".p(),
            766,
        );
        assembler.emit_builtin_prolog(builtin::AtomicsXor);
        assembler.generate_atomics_xor_impl();
    }
}

impl AtomicsXorAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        SharedArrayBufferBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-atomics.xor
    }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_8,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-atomics.xor
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }
}

impl rt::Destroy for AtomicsXorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut AtomicsXorAssembler) { AtomicsXorAssembler::destroy(&*this) }
}

impl SharedArrayBufferBuiltinsAssembler {
    /// https://tc39.es/ecma262/#sec-atomicreadmodifywrite
    pub unsafe fn atomic_binop_builtin_common(
        &self,
        maybe_array: TNode<Object>,
        index: TNode<JSAny>,
        value: TNode<JSAny>,
        context: TNode<Context>,
        function: rt::MemberFn,
        function_int_64: rt::MemberFn,
        function_uint_64: rt::MemberFn,
        runtime_function: FunctionId,
        method_name: Ptr<i8>,
        access_mode: TypedArrayAccessMode,
    ) {
        // 1. Let byteIndexInBuffer be ?
        // ValidateAtomicAccessOnIntegerTypedArray(typedArray, index).
        // Inlined: validate_integer_typed_array + validate_atomic_access.
        rt::object!(
            validate_failed =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut elements_kind = TNode::<Int32T>::new();
        let mut backing_store = TNode::<RawPtrT>::new();
        self.validate_integer_typed_array(
            maybe_array,
            context,
            elements_kind.p(),
            backing_store.p(),
            validate_failed,
            access_mode,
        );
        let array = cast!(self, maybe_array, Object, JSTypedArray);
        let index_word = self.validate_atomic_access(array, index, context, elements_kind);
        rt::object!(
            i8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u8_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u16_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u32_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            i64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            u64_ = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            big = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            other = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        const { assert!(ElementsKind::BIGINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        const { assert!(ElementsKind::BIGUINT64_ELEMENTS as i32 > ElementsKind::INT32_ELEMENTS as i32) };
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::INT32_ELEMENTS as i32)),
            )),
            big,
            GotoHint::None,
        );
        // 3. Else, let coerced be 𝔽(? ToIntegerOrInfinity(value)).
        let value_integer = self.base_torque_generated_exported_macros_assembler.ToInteger_Inline(context, value);
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        let value_word32 = self.truncate_tagged_to_word32(context, TNode::from_t_node_number(value_integer));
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
        let mut case_labels: [Ptr<CodeAssemblerLabel>; 6] = [i8_, u8_, i16_, u16_, i32_, u32_];
        self.switch_i32(
            elements_kind.to_node_ptr(),
            other,
            case_values.p().cast(),
            case_labels.p().cast(),
            arraysize!(case_labels),
        );
        self.bind(i8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(function.get::<unsafe fn(
            *mut CodeAssembler,
            u16,
            usize,
            usize,
            usize,
        )
            -> TNode<Word32T>, _>(
            self.base_code_assembler.p()
        )(
            function.adjust(self.base_code_assembler.p()).raw(),
            rt::same_bytes(MachineType::Int8()),
            rt::same_bytes(backing_store),
            rt::same_bytes(self.compute_store_offset(index_word, 0)),
            rt::same_bytes(value_word32),
        )))));
        self.bind(u8_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(function.get::<unsafe fn(
            *mut CodeAssembler,
            u16,
            usize,
            usize,
            usize,
        )
            -> TNode<Word32T>, _>(
            self.base_code_assembler.p()
        )(
            function.adjust(self.base_code_assembler.p()).raw(),
            rt::same_bytes(MachineType::Uint8()),
            rt::same_bytes(backing_store),
            rt::same_bytes(self.compute_store_offset(index_word, 0)),
            rt::same_bytes(value_word32),
        )))));
        self.bind(i16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(function.get::<unsafe fn(
            *mut CodeAssembler,
            u16,
            usize,
            usize,
            usize,
        )
            -> TNode<Word32T>, _>(
            self.base_code_assembler.p()
        )(
            function.adjust(self.base_code_assembler.p()).raw(),
            rt::same_bytes(MachineType::Int16()),
            rt::same_bytes(backing_store),
            rt::same_bytes(self.compute_store_offset(index_word, 1)),
            rt::same_bytes(value_word32),
        )))));
        self.bind(u16_);
        self.return_(TNode::from_t_node_smi(self.smi_from_int32(self.signed(function.get::<unsafe fn(
            *mut CodeAssembler,
            u16,
            usize,
            usize,
            usize,
        )
            -> TNode<Word32T>, _>(
            self.base_code_assembler.p()
        )(
            function.adjust(self.base_code_assembler.p()).raw(),
            rt::same_bytes(MachineType::Uint16()),
            rt::same_bytes(backing_store),
            rt::same_bytes(self.compute_store_offset(index_word, 1)),
            rt::same_bytes(value_word32),
        )))));
        self.bind(i32_);
        self.return_(TNode::from_t_node_number(self.change_int32_to_tagged(self.signed(function.get::<unsafe fn(
            *mut CodeAssembler,
            u16,
            usize,
            usize,
            usize,
        )
            -> TNode<
            Word32T,
        >, _>(
            self.base_code_assembler.p(),
        )(
            function.adjust(self.base_code_assembler.p()).raw(),
            rt::same_bytes(MachineType::Int32()),
            rt::same_bytes(backing_store),
            rt::same_bytes(self.compute_store_offset(index_word, 2)),
            rt::same_bytes(value_word32),
        )))));
        self.bind(u32_);
        self.return_(TNode::from_t_node_number(self.change_uint32_to_tagged(self.unsigned(
            function.get::<unsafe fn(*mut CodeAssembler, u16, usize, usize, usize) -> TNode<Word32T>, _>(
                self.base_code_assembler.p(),
            )(
                function.adjust(self.base_code_assembler.p()).raw(),
                rt::same_bytes(MachineType::Uint32()),
                rt::same_bytes(backing_store),
                rt::same_bytes(self.compute_store_offset(index_word, 2)),
                rt::same_bytes(value_word32),
            ),
        ))));
        self.bind(big);
        // 2. If typedArray.[[ContentType]] is ~bigint~, let coerced be ?
        // ToBigInt(value).
        let value_bigint = self.to_bigint(context, TNode::from_t_node_js_any(value));
        // 4. Perform ? RevalidateAtomicAccess(typedArray, byteIndexInBuffer).
        self.revalidate_atomic_access(array, index_word, context, elements_kind, validate_failed);
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_low = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_high = TypedCodeAssemblerVariable::<UintPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        self.bigint_to_raw_bytes_with_var_low(value_bigint, var_low, var_high);
        let high: TNode<UintPtrT> = if self.is64() { TNode::<UintPtrT>::new() } else { var_high.value() };
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::BIGINT64_ELEMENTS as i32)),
            )),
            i64_,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::BIGUINT64_ELEMENTS as i32)),
            )),
            u64_,
            GotoHint::None,
        );
        self.unreachable();
        self.bind(i64_);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_signed64(function_int_64.get::<unsafe fn(
            *mut CodeAssembler,
            usize,
            usize,
            usize,
            usize,
        )
            -> TNode<IntPtrT>, _>(
            self.base_code_assembler.p(),
        )(
            function_int_64.adjust(self.base_code_assembler.p()).raw(),
            rt::same_bytes(backing_store),
            rt::same_bytes(self.compute_store_offset(index_word, 3)),
            rt::same_bytes(var_low.value()),
            rt::same_bytes(high),
        ))));
        self.bind(u64_);
        self.return_(TNode::from_t_node_bigint(self.bigint_from_unsigned64(function_uint_64.get::<unsafe fn(
            *mut CodeAssembler,
            usize,
            usize,
            usize,
            usize,
        )
            -> TNode<
            UintPtrT,
        >, _>(
            self.base_code_assembler.p(),
        )(
            function_uint_64.adjust(self.base_code_assembler.p()).raw(),
            rt::same_bytes(backing_store),
            rt::same_bytes(self.compute_store_offset(index_word, 3)),
            rt::same_bytes(var_low.value()),
            rt::same_bytes(high),
        ))));
        // // This shouldn't happen, we've already validated the type.
        self.bind(other);
        self.unreachable();
        self.bind(validate_failed);
        if matches!(access_mode, TypedArrayAccessMode::Write) {
            self.throw_type_error(
                context,
                MessageTemplate::TypedArrayValidateWriteErrorOperation,
                method_name,
                Ptr::null(),
            );
        } else {
            self.throw_type_error(context, MessageTemplate::TypedArrayValidateErrorOperation, method_name, Ptr::null());
        }
    }
}
