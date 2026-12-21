// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler-inl.h, src/codegen/code-stub-assembler.cc, src/codegen/code-stub-assembler.h

use std::marker::PhantomData;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{CppHeapPointerTagRange, HEAP_OBJECT_TAG, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_34, function_5};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::utility::swap_mut;
use crate::opaque::{IsKnownTaggedPointerTag, LoopUnrollingModeTag};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check_le, unreachable};
use crate::src::base::macros::implicit_cast;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1058_VALUE, SOURCE_LOCATION_IMPL_1224_VALUE, SOURCE_LOCATION_IMPL_1234_VALUE,
    SOURCE_LOCATION_IMPL_1259_VALUE, SOURCE_LOCATION_IMPL_1269_VALUE, SOURCE_LOCATION_IMPL_136_VALUE,
    SOURCE_LOCATION_IMPL_1373_VALUE, SOURCE_LOCATION_IMPL_1387_VALUE, SOURCE_LOCATION_IMPL_1467_VALUE,
    SOURCE_LOCATION_IMPL_1562_VALUE, SOURCE_LOCATION_IMPL_165_VALUE, SOURCE_LOCATION_IMPL_1667_VALUE,
    SOURCE_LOCATION_IMPL_1806_VALUE, SOURCE_LOCATION_IMPL_1843_VALUE, SOURCE_LOCATION_IMPL_1870_VALUE,
    SOURCE_LOCATION_IMPL_2047_VALUE, SOURCE_LOCATION_IMPL_2051_VALUE, SOURCE_LOCATION_IMPL_374_VALUE,
    SOURCE_LOCATION_IMPL_465_VALUE, SOURCE_LOCATION_IMPL_501_VALUE, SOURCE_LOCATION_IMPL_652_VALUE,
    SOURCE_LOCATION_IMPL_686_VALUE, SOURCE_LOCATION_IMPL_687_VALUE, SOURCE_LOCATION_IMPL_781_VALUE,
    SOURCE_LOCATION_IMPL_795_VALUE, SOURCE_LOCATION_IMPL_857_VALUE, SOURCE_LOCATION_IMPL_867_VALUE,
    SOURCE_LOCATION_IMPL_870_VALUE, SOURCE_LOCATION_IMPL_962_VALUE, SOURCE_LOCATION_IMPL_993_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, MACHINE_TYPE_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, BuildFastArrayForEachClosure, CodeStubAssembler, CodeStubAssemblerFillFixedArrayWithValueClosure,
    CodeStubAssemblerFillFixedArrayWithValueClosure_2, CodeStubAssemblerFillFixedArrayWithValueClosure_3,
    CodeStubAssemblerFillFixedArrayWithValueClosure_4, FastCloneJSObjectClosure, FeedbackValues, ForEachDirection,
    HoleConversionMode, IndexAdvanceMode, extract_fixed_array_flag,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Float64T, IntPtrT, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf, MachineTypeOfObject,
    MachineTypeOfSmi, MachineTypeOfUnion, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint32T, Uint64T, UintPtrT,
    Word32T, WordT,
};
use crate::src::common::globals::{
    BinaryOperationFeedbackType, BranchHint, ConvertReceiverMode, DOUBLE_SIZE, GotoHint, HOLE_NAN_INT64, INT32_SIZE,
    TAGGED_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel, CodeAssemblerLabelType,
    MessageWithSourceLocation, ScopedExceptionHandler, TypedCodeAssemblerVariable, cast, needs_bounds_check,
};
use crate::src::gen_::intl_wasm::static_roots::STATIC_READ_ONLY_ROOTS_POINTER_TABLE;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{NEXT_ENUMERATION_INDEX_INDEX, NameDictionary};
use crate::src::objects::elements_kind::{ElementsKind, elements_kind_to_shift_size, is_typed_array_elements_kind};
use crate::src::objects::feedback_vector::ClosureFeedbackCellArray;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase, TrustedFixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, HashTableBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{HashFieldType, Name};
use crate::src::objects::objects::{Object, ObjectConversion, WriteBarrierMode};
use crate::src::objects::oddball::Oddball;
use crate::src::objects::ordered_hash_table::{INITIAL_CAPACITY, OrderedHashTable, OrderedNameDictionary};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyKind, PropertyLocation};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{JSAny, MaybeObject, Union, Union3};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::trusted_pointer_tag::WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG;
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl CodeStubAssembler {
    #[inline]
    pub unsafe fn construct_with_target_context(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSReceiver> {
        cast!(
            self,
            self.construct_js(
                builtin::Construct,
                context,
                TNode::from_t_node_js_receiver(target),
                TNode::from_t_node_js_receiver(new_target)
            ),
            JSAny,
            JSReceiver
        )
    }

    #[inline]
    pub unsafe fn construct_with_target_js_any_js_any(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        cast!(
            self,
            self.construct_js_with_3_args(
                builtin::Construct,
                context,
                TNode::from_t_node_js_receiver(target),
                TNode::from_t_node_js_receiver(new_target),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_3))
            ),
            JSAny,
            JSReceiver
        )
    }

    #[inline]
    pub unsafe fn construct_with_target_js_any_context(
        &self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        cast!(
            self,
            self.construct_js_with_2_args(
                builtin::Construct,
                context,
                TNode::from_t_node_js_receiver(target),
                TNode::from_t_node_js_receiver(new_target),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2))
            ),
            JSAny,
            JSReceiver
        )
    }

    #[inline]
    pub unsafe fn construct_context_2(
        &self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSReceiver> {
        self.construct_with_target_context(context, new_target, new_target)
    }

    #[inline]
    pub unsafe fn construct_context_js_any(
        &self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        self.construct_with_target_js_any_js_any(context, new_target, new_target, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn construct_context_context(
        &self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        self.construct_with_target_js_any_context(context, new_target, new_target, args, args_2)
    }

    /// Check if lower_limit <= value <= higher_limit.
    #[inline]
    pub unsafe fn is_in_range_u32(&self, value: TNode<Word32T>, lower_limit: u32, higher_limit: u32) -> TNode<BoolT> {
        // DCHECK_LE(lower_limit, higher_limit);
        if lower_limit == 0 {
            return self.uint32_less_than_or_equal(
                value,
                TNode::from_t_node_int32_t(self.int32_constant(higher_limit as i32)),
            );
        }
        self.uint32_less_than_or_equal(
            self.int32_sub_word32_t(value, TNode::from_t_node_int32_t(self.int32_constant(lower_limit as i32))),
            TNode::from_t_node_int32_t(self.int32_constant(higher_limit.wrapping_sub(lower_limit) as i32)),
        )
    }

    #[inline]
    pub unsafe fn is_in_range_elements_kind(
        &self,
        value: TNode<Word32T>,
        lower_limit: ElementsKind,
        higher_limit: ElementsKind,
    ) -> TNode<BoolT> {
        // DCHECK_LE(lower_limit, higher_limit);
        if matches!(lower_limit, ElementsKind::PACKED_SMI_ELEMENTS) {
            return self.uint32_less_than_or_equal(
                value,
                TNode::from_t_node_int32_t(self.int32_constant(higher_limit as i32)),
            );
        }
        self.uint32_less_than_or_equal(
            self.int32_sub_word32_t(value, TNode::from_t_node_int32_t(self.int32_constant(lower_limit as i32))),
            TNode::from_t_node_int32_t(self.int32_constant(higher_limit as i32 - lower_limit as i32)),
        )
    }

    #[inline]
    pub unsafe fn is_in_range_instance_type(
        &self,
        value: TNode<Word32T>,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> TNode<BoolT> {
        // DCHECK_LE(lower_limit, higher_limit);
        if lower_limit == 0 {
            return self.uint32_less_than_or_equal(
                value,
                TNode::from_t_node_int32_t(self.int32_constant(higher_limit as i32)),
            );
        }
        self.uint32_less_than_or_equal(
            self.int32_sub_word32_t(value, TNode::from_t_node_int32_t(self.int32_constant(lower_limit as i32))),
            TNode::from_t_node_int32_t(self.int32_constant(higher_limit as i32 - lower_limit as i32)),
        )
    }

    #[inline]
    pub unsafe fn bind_code_assembler_exception_handler_label(
        &self,
        label: Ptr<CodeAssemblerExceptionHandlerLabel>,
        phis: Ptr<TNode<JSAny>>,
    ) {
        CodeAssembler::bind_code_assembler_exception_handler_label(self, label, phis);
    }

    #[inline]
    pub unsafe fn load_protected_pointer_field_heap_object(
        &self,
        object: TNode<TrustedObject>,
        offset: i32,
    ) -> TNode<HeapObject> {
        Ptr::to(&mut self.cast(
            self.load_protected_pointer_from_object(
                TNode::<Object>::from_t_node_trusted_object(object),
                self.int_ptr_constant(offset.wrapping_sub(HEAP_OBJECT_TAG) as isize),
            ),
            Ptr::new(rt::EMPTY.as_ptr()),
        ))
        .to_t_node::<HeapObject>()
    }

    /// Load a field from an object on the heap.
    #[inline]
    pub unsafe fn load_object_field_as_map(&self, object: TNode<HeapObject>, offset: i32) -> TNode<Map> {
        let mut machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset = self.int_ptr_constant(offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        // If this is potentially loading a map, we need to check the offset.
        if offset as usize == offset_of!(HeapObject, map) {
            machine_type = MachineType::MapInHeader();
        }
        cast!(self, self.load_from_object(machine_type, TNode::from_t_node_heap_object(object), raw_offset), Map)
    }

    #[inline]
    pub unsafe fn load_word_array_length_closure_feedback_cell_array(
        &self,
        array: TNode<ClosureFeedbackCellArray>,
    ) -> TNode<IntPtrT> {
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.load_object_field_as_2::<Uint32T>(
                TNode::from_t_node_closure_feedback_cell_array(array),
                offset_of!(ClosureFeedbackCellArray, base.base.length) as i32,
            ),
        ))))
    }

    #[inline]
    pub unsafe fn load_word_array_length_regexp_match_info(&self, array: TNode<RegExpMatchInfo>) -> TNode<IntPtrT> {
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.load_object_field_as_2::<Uint32T>(
                TNode::from_t_node_regexp_match_info(array),
                offset_of!(RegExpMatchInfo, base.base.length) as i32,
            ),
        ))))
    }

    #[inline]
    pub unsafe fn load_word_array_length_script_context_table(
        &self,
        array: TNode<ScriptContextTable>,
    ) -> TNode<IntPtrT> {
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.load_object_field_as_2::<Uint32T>(
                TNode::from_t_node_script_context_table(array),
                offset_of!(ScriptContextTable, length) as i32,
            ),
        ))))
    }

    #[inline]
    pub unsafe fn load_word_array_length_trusted_fixed_array(&self, array: TNode<TrustedFixedArray>) -> TNode<IntPtrT> {
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_uint32_t(
            self.load_object_field_as_2::<Uint32T>(
                TNode::from_t_node_trusted_fixed_array(array),
                offset_of!(TrustedFixedArray, base.base.length) as i32,
            ),
        ))))
    }

    #[inline]
    pub unsafe fn unsafe_store_array_element(
        &self,
        object: TNode<RegExpMatchInfo>,
        index: i32,
        value: TNode<Smi>,
        barrier_mode: WriteBarrierMode,
    ) {
        // DCHECK(barrier_mode == SKIP_WRITE_BARRIER || barrier_mode == UNSAFE_SKIP_WRITE_BARRIER || barrier_mode ==
        //     UPDATE_WRITE_BARRIER);
        // TODO(jgruber): This is just a barebones implementation taken from
        // store_fixed_array_or_property_array_element. We can make it more robust and
        // generic if needed.
        let offset = <TaggedArrayBase<RegExpMatchInfo, Smi>>::offset_of_element_at(index);
        if matches!(barrier_mode, WriteBarrierMode::UNSAFE_SKIP_WRITE_BARRIER) {
            self.unsafe_store_object_field_no_write_barrier(
                TNode::from_t_node_regexp_match_info(object),
                offset,
                TNode::from_t_node_smi(value),
            );
        } else if matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            self.store_object_field_no_write_barrier_i32::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_regexp_match_info(object),
                offset,
                value,
            );
        } else if matches!(barrier_mode, WriteBarrierMode::UPDATE_WRITE_BARRIER) {
            self.store_object_field(TNode::from_t_node_regexp_match_info(object), offset, value);
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn unsafe_store_array_element_array_list(
        &self,
        object: TNode<ArrayList>,
        index: TNode<Uint32T>,
        value: TNode<Object>,
        barrier_mode: WriteBarrierMode,
    ) {
        // DCHECK(barrier_mode == SKIP_WRITE_BARRIER || barrier_mode == UPDATE_WRITE_BARRIER);
        // TODO(jgruber): This is just a barebones implementation taken from
        // store_fixed_array_or_property_array_element. We can make it more robust and
        // generic if needed.
        let offset = self.element_offset_from_index(
            self.change_uint32_to_word(TNode::from_t_node_uint32_t(index)),
            ElementsKind::PACKED_ELEMENTS,
            ArrayList::offset_of_data_start(),
        );
        if matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            self.store_object_field_no_write_barrier::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                TNode::from_t_node_array_list(object),
                offset,
                value,
            );
        } else if matches!(barrier_mode, WriteBarrierMode::UPDATE_WRITE_BARRIER) {
            self.store_object_field_int_ptr_t_object(TNode::from_t_node_array_list(object), offset, value);
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn fill_fixed_array_with_value(
        &self,
        kind: ElementsKind,
        array: TNode<FixedArray>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        value_root_index: RootIndex,
    ) {
        self.fill_fixed_array_with_value_fixed_array_base_int_ptr_t(
            kind,
            self.unchecked_cast_t_node::<FixedArrayBase, FixedArray>(array),
            from_index,
            to_index,
            value_root_index,
        );
    }

    /// Copies all elements from |from_array| of |length| size to
    /// |to_array| of the same size respecting the elements kind.
    #[inline]
    pub unsafe fn copy_fixed_array_elements(
        &self,
        kind: ElementsKind,
        from_array: TNode<FixedArrayBase>,
        to_array: TNode<FixedArrayBase>,
        length: TNode<IntPtrT>,
        barrier_mode: WriteBarrierMode,
    ) {
        self.copy_fixed_array_elements_elements_kind_first_element(
            kind,
            from_array,
            kind,
            to_array,
            self.int_ptr_or_smi_constant_int_ptr_t(0),
            length,
            length,
            barrier_mode,
            HoleConversionMode::DontConvert,
            Ptr::null(),
        );
    }

    /// Copies |element_count| elements from |from_array| starting from element
    /// zero to |to_array| of |capacity| size respecting both array's elements
    /// kinds.
    #[inline]
    pub unsafe fn copy_fixed_array_elements_elements_kind(
        &self,
        from_kind: ElementsKind,
        from_array: TNode<FixedArrayBase>,
        to_kind: ElementsKind,
        to_array: TNode<FixedArrayBase>,
        element_count: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        barrier_mode: WriteBarrierMode,
    ) {
        self.copy_fixed_array_elements_elements_kind_first_element(
            from_kind,
            from_array,
            to_kind,
            to_array,
            self.int_ptr_or_smi_constant_int_ptr_t(0),
            element_count,
            capacity,
            barrier_mode,
            HoleConversionMode::DontConvert,
            Ptr::null(),
        );
    }

    /// Returns a node that contains a decoded (unsigned!) value of a bit
    /// field |BitField| in |word32|. Returns result as an uint32 node.
    #[inline]
    pub unsafe fn decode_word32_elements_kind(&self, word32: TNode<Word32T>) -> TNode<Uint32T> {
        self.decode_word32_with_shift(
            word32,
            BIT_FIELD_SHIFT_2 as u32,
            BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32,
        )
    }

    /// Returns a node that contains a decoded (unsigned!) value of a bit
    /// field |BitField| in |word|. Returns result as a word-size node.
    #[inline]
    pub unsafe fn decode_word_i32(&self, word: TNode<WordT>) -> TNode<UintPtrT> {
        self.decode_word_with_shift(word, BIT_FIELD_SHIFT_0 as u32, BitField::<i32, 0, 5, u8>::MASK_I32 as usize)
    }

    /// Returns a node that contains the updated values of a |BitField|.
    #[inline]
    pub unsafe fn update_word32(
        &self,
        word: TNode<Word32T>,
        value: TNode<Uint32T>,
        starts_as_zero: bool,
    ) -> TNode<Word32T> {
        self.update_word32_u32(
            word,
            value,
            BIT_FIELD_SHIFT_0 as u32,
            BitField::<bool, 0, 1, u8>::MASK_BOOL as u32,
            starts_as_zero,
        )
    }

    /// Returns a node that contains the updated values of a |BitField|.
    #[inline]
    pub unsafe fn update_word(&self, word: TNode<WordT>, value: TNode<UintPtrT>, starts_as_zero: bool) -> TNode<WordT> {
        self.update_word_u32(
            word,
            value,
            BIT_FIELD_SHIFT_0 as u32,
            <BitField<ElementsKind, 0, 6>>::MASK_ELEMENTS_KIND as usize,
            starts_as_zero,
        )
    }

    /// Checks if multiple values of non-overlapping bitfields are both set.
    #[inline]
    pub unsafe fn are_equal_in_word32(
        &self,
        word32: TNode<Word32T>,
        values: PropertyKind,
        values_2: PropertyLocation,
    ) -> TNode<BoolT> {
        let combined_mask = <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
            | <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION;
        let combined_encoded_values =
            <BitField<PropertyKind, 0, 1>>::encode(values) | <BitField<PropertyLocation, 5, 1>>::encode(values_2);
        let combined_masked_word32 =
            self.word32_and_2_word32_ts(word32, TNode::from_t_node_int32_t(self.int32_constant(combined_mask as i32)));
        let combined_value = self.int32_constant(combined_encoded_values as i32);
        self.word32_equal_word32_t(combined_masked_word32, TNode::from_t_node_int32_t(combined_value))
    }

    /// Returns true if the bit field |BitField| in |word32| is not equal to a
    /// given constant |value|. Avoids a shift compared to using decode_word32.
    #[inline]
    pub unsafe fn is_not_equal_in_word32(&self, word32: TNode<Word32T>, value: HashFieldType) -> TNode<BoolT> {
        self.word32_binary_not(TNode::from_t_node(
            self.is_equal_in_word32::<_, { <BitField<HashFieldType, 0, 2>>::MASK_HASH_FIELD_TYPE }, 0, 2, 0, 0>(
                word32, value,
            ),
        ))
    }

    /// Returns true if any of the |T|'s bits in given |word| are set.
    #[inline]
    pub unsafe fn is_set_word(&self, word: TNode<WordT>) -> TNode<BoolT> {
        self.is_set_word_with_mask(word, <BitField<bool, 4, 1>>::MASK_BOOL)
    }

    #[inline]
    pub unsafe fn decrement(&self, variable: Ptr<TypedCodeAssemblerVariable<Smi>>, value: i32) {
        self.increment(variable, value.wrapping_neg());
    }

    #[inline]
    pub unsafe fn set_number_of_elements(&self, dictionary: TNode<NameDictionary>, num_elements_smi: TNode<Smi>) {
        // Not supposed to be used for SwissNameDictionary.
        self.store_fixed_array_element_object(
            TNode::from_t_node_name_dictionary(dictionary),
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            TNode::from_t_node_smi(num_elements_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn get_number_of_deleted_elements(&self, dictionary: TNode<NameDictionary>) -> TNode<Smi> {
        // Not supposed to be used for SwissNameDictionary.
        cast!(
            self,
            self.load_fixed_array_element(
                TNode::from_t_node_name_dictionary(dictionary),
                HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
                0
            ),
            Object,
            Smi
        )
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(
        &self,
        dictionary: TNode<NameDictionary>,
        num_deleted_smi: TNode<Smi>,
    ) {
        // Not supposed to be used for SwissNameDictionary.
        self.store_fixed_array_element_object(
            TNode::from_t_node_name_dictionary(dictionary),
            HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
            TNode::from_t_node_smi(num_deleted_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn get_next_enumeration_index(&self, dictionary: TNode<NameDictionary>) -> TNode<Smi> {
        cast!(
            self,
            self.load_fixed_array_element(
                TNode::from_t_node_name_dictionary(dictionary),
                NEXT_ENUMERATION_INDEX_INDEX,
                0
            ),
            Object,
            Smi
        )
    }

    #[inline]
    pub unsafe fn set_next_enumeration_index(
        &self,
        dictionary: TNode<NameDictionary>,
        next_enum_index_smi: TNode<Smi>,
    ) {
        self.store_fixed_array_element_object(
            TNode::from_t_node_name_dictionary(dictionary),
            NEXT_ENUMERATION_INDEX_INDEX,
            TNode::from_t_node_smi(next_enum_index_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn build_fast_loop_typed_code_assembler_variable(
        &self,
        var_index: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        start_index: TNode<IntPtrT>,
        end_index: TNode<IntPtrT>,
        body: Ptr<function<*const __policy_storage, *mut TNode<IntPtrT>>>,
        increment: i32,
        unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        advance_mode: IndexAdvanceMode,
    ) {
        self.build_fast_loop_code_assembler_variable_list_typed_code_assembler_variable(
            Ptr::to(&mut CodeAssemblerVariableList::with_size_usize_zone(0, self.zone())),
            var_index,
            start_index,
            end_index,
            body,
            increment,
            unrolling_mode,
            advance_mode,
        );
    }

    #[inline]
    pub unsafe fn build_fast_loop(
        &self,
        start_index: TNode<IntPtrT>,
        end_index: TNode<IntPtrT>,
        body: Ptr<function<*const __policy_storage, *mut TNode<IntPtrT>>>,
        increment: i32,
        unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        advance_mode: IndexAdvanceMode,
    ) {
        self.build_fast_loop_code_assembler_variable_list::<_, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            Ptr::to(&mut CodeAssemblerVariableList::with_size_usize_zone(0, self.zone())),
            start_index,
            end_index,
            body,
            increment,
            unrolling_mode,
            advance_mode,
        );
    }

    #[inline]
    pub unsafe fn make_type_error_message_template(
        &self,
        message: MessageTemplate,
        context: TNode<Context>,
    ) -> TNode<HeapObject> {
        cast!(
            self,
            self.call_runtime_with_arg_2::<Object, Smi>(
                FunctionId::NewTypeError,
                TNode::from_t_node_context(context),
                self.smi_constant_message_template(message)
            ),
            Object,
            HeapObject
        )
    }

    #[inline]
    pub unsafe fn make_type_error_string(
        &self,
        message: MessageTemplate,
        context: TNode<Context>,
        args: TNode<String>,
        args_2: TNode<Object>,
    ) -> TNode<HeapObject> {
        cast!(
            self,
            self.call_runtime_t_node_function_id::<Smi, String>(
                FunctionId::NewTypeError,
                TNode::from_t_node_context(context),
                self.smi_constant_message_template(message),
                args,
                args_2
            ),
            Object,
            HeapObject
        )
    }

    #[inline]
    pub unsafe fn make_type_error_js_any(
        &self,
        message: MessageTemplate,
        context: TNode<Context>,
        args: TNode<JSAny>,
    ) -> TNode<HeapObject> {
        cast!(
            self,
            self.call_runtime_with_2_args_2::<Object, Smi, JSAny>(
                FunctionId::NewTypeError,
                TNode::from_t_node_context(context),
                self.smi_constant_message_template(message),
                args
            ),
            Object,
            HeapObject
        )
    }

    // Include the non-inl header before the rest of the headers.

    /// The following Call wrappers call an object according to the semantics that
    /// one finds in the ECMAScript spec, operating on a Callable (e.g. a
    /// JSFunction or proxy) rather than an InstructionStream object.
    #[inline]
    pub unsafe fn call_convert_receiver_mode_object_context(
        &self,
        context: TNode<Context>,
        callable: TNode<Object>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if self.is_undefined_constant(TNode::from_t_node_js_any(receiver))
            || self.is_null_constant(TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return self.call_js(Builtins::Call(ConvertReceiverMode::NullOrUndefined), context, callable, receiver);
        }
        self.d_check_receiver(mode, receiver);
        self.call_js(Builtins::Call(mode), context, callable, receiver)
    }

    #[inline]
    pub unsafe fn call_convert_receiver_mode_js_any(
        &self,
        context: TNode<Context>,
        callable: TNode<JSAny>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if self.is_undefined_constant(TNode::from_t_node_js_any(receiver))
            || self.is_null_constant(TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return self.call_js_with_2_args::<JSAny>(
                Builtins::Call(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::from_t_node_js_any(callable),
                receiver,
                args,
                args_2,
            );
        }
        self.d_check_receiver(mode, receiver);
        self.call_js_with_2_args::<JSAny>(
            Builtins::Call(mode),
            context,
            TNode::from_t_node_js_any(callable),
            receiver,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn call_object(
        &self,
        context: TNode<Context>,
        callable: TNode<Object>,
        receiver: TNode<JSReceiver>,
    ) -> TNode<JSAny> {
        self.call_convert_receiver_mode_object_context(
            context,
            callable,
            ConvertReceiverMode::NotNullOrUndefined,
            TNode::from_t_node_js_receiver(receiver),
        )
    }

    #[inline]
    pub unsafe fn call_js_any(
        &self,
        context: TNode<Context>,
        callable: TNode<JSAny>,
        receiver: TNode<JSReceiver>,
    ) -> TNode<JSAny> {
        self.call_convert_receiver_mode(
            context,
            callable,
            ConvertReceiverMode::NotNullOrUndefined,
            TNode::from_t_node_js_receiver(receiver),
        )
    }

    #[inline]
    pub unsafe fn call_js_any_object(
        &self,
        context: TNode<Context>,
        callable: TNode<Object>,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        self.call_convert_receiver_mode_object_context(context, callable, ConvertReceiverMode::Any, receiver)
    }

    #[inline]
    pub unsafe fn call_function_context(
        &self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if self.is_undefined_constant(TNode::from_t_node_js_any(receiver))
            || self.is_null_constant(TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return self.call_js(
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::from_t_node_js_function(callable),
                receiver,
            );
        }
        self.d_check_receiver(mode, receiver);
        self.call_js(Builtins::CallFunction(mode), context, TNode::from_t_node_js_function(callable), receiver)
    }

    #[inline]
    pub unsafe fn call_function_js_any(
        &self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<JSAny>,
        args_2: TNode<Name>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if self.is_undefined_constant(TNode::from_t_node_js_any(receiver))
            || self.is_null_constant(TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return self.call_js_with_3_args::<JSAny, Name, JSAny>(
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::from_t_node_js_function(callable),
                receiver,
                args,
                args_2,
                args_3,
            );
        }
        self.d_check_receiver(mode, receiver);
        self.call_js_with_3_args::<JSAny, Name, JSAny>(
            Builtins::CallFunction(mode),
            context,
            TNode::from_t_node_js_function(callable),
            receiver,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn call_function_js_any_2(
        &self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        receiver: TNode<JSAny>,
        args: TNode<JSAny>,
    ) -> TNode<JSAny> {
        self.call_function(context, callable, ConvertReceiverMode::Any, receiver, args)
    }

    pub unsafe fn fast_clone_js_object(
        &self,
        mut object: TNode<HeapObject>,
        source_map: TNode<Map>,
        target_map: TNode<Map>,
        materialize_target: impl Fn(
            TNode<Map>,
            TNode<Union<FixedArray, PropertyArray>>,
            TNode<FixedArray>,
        ) -> TNode<JSReceiver>
        + Copy,
        target_is_new: bool,
    ) -> TNode<Object> {
        rt::object!(
            done_copy_properties = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_copy_elements = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        // This macro only suport JSObjects.
        // We do not want to deal with slack-tracking here.
        rt::object!(
            TypedCodeAssemblerVariable<Union<FixedArray, PropertyArray>>,
            var_properties =
                TypedCodeAssemblerVariable::<Union<FixedArray, PropertyArray>>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2 as u8 },
                >(
                    TNode::<Union<FixedArray, PropertyArray>>::from_t_node_fixed_array_read_only(
                        self.empty_fixed_array_constant()
                    ),
                    self.p().cast()
                )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements =
                TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
                >(TNode::from_t_node_read_only(self.empty_fixed_array_constant()), self.p().cast())
        );
        // Copy the PropertyArray backing store. The source PropertyArray
        // must be either an Smi, or a PropertyArray.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: cloning properties".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1387_VALUE.p() }),
        ));
        let source_properties = self.load_object_field(object, offset_of!(JSObject, base.properties_or_hash) as i32);
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(source_properties))),
            done_copy_properties,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_empty_fixed_array(
                source_properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_781_VALUE.p() }),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        // This fastcase requires that the source object has fast properties.
        let source_property_array = cast!(self, source_properties, Object, PropertyArray);
        let length = self.load_property_array_length(source_property_array);
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        let property_array = self.allocate_property_array(length);
        self.fill_property_array_with_undefined(property_array, self.int_ptr_constant(0), length);
        self.copy_property_array_values(
            TNode::from_t_node_property_array(source_property_array),
            property_array,
            length,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            StrongAlias::new(false),
        );
        var_properties.assign(TNode::<Union<FixedArray, PropertyArray>>::from_t_node_property_array(property_array));
        self.goto(done_copy_properties);
        self.bind(done_copy_properties);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: cloning elements".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1870_VALUE.p() }),
        ));
        let source_elements = self.load_elements(cast!(self, object, HeapObject, JSObject));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_fixed_array_base(source_elements),
                TNode::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1667_VALUE.p() }),
            )),
            done_copy_elements,
            GotoHint::None,
        );
        var_elements.assign(cast!(
            self,
            self.clone_fixed_array(
                source_elements,
                Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW)
            ),
            FixedArrayBase,
            FixedArray
        ));
        self.goto(done_copy_elements);
        self.bind(done_copy_elements);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: initialize the target object".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1234_VALUE.p() }),
        ));
        let mut target: TNode<JSReceiver> =
            materialize_target(target_map, var_properties.value(), var_elements.value());
        // 1) Initialize unused in-object properties.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: initializing unused in-object properties".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_465_VALUE.p() }),
        ));
        let target_used_payload_end = self.times_tagged_size(self.map_used_instance_size_in_words(target_map));
        let target_payload_end = self.times_tagged_size(self.load_map_instance_size_in_words(target_map));
        self.initialize_fields_with_root(
            TNode::from_t_node_js_receiver(target),
            target_used_payload_end,
            target_payload_end,
            RootIndex::UndefinedValue,
        );
        // 2) Copy all used in-object properties.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: copying used in-object properties".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_993_VALUE.p() }),
        ));
        let source_payload_start = self.times_tagged_size(self.load_map_inobject_properties_start_in_words(source_map));
        let target_payload_start = self.times_tagged_size(self.load_map_inobject_properties_start_in_words(target_map));
        let mut field_offset_difference = self.int_ptr_sub(source_payload_start, target_payload_start);
        rt::object!(
            done_copy_used = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        let emit_copy_loop = {
            let field_offset_difference = field_offset_difference.p();
            let object = object.p();
            let target = target.p();
            move |mut write_barrier: bool| {
                if write_barrier {
                    self.comment_message_with_source_location(MessageWithSourceLocation::new(
                        c"FastCloneJSObject: copying used in-object properties with write barrier".p(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_686_VALUE.p() }),
                    ));
                } else {
                    self.comment_message_with_source_location(MessageWithSourceLocation::new(
                        c"FastCloneJSObject: copying used in-object properties without write barrier".p(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_962_VALUE.p() }),
                    ));
                }
                rt::object!(
                    function<*const __policy_storage, *mut TNode<IntPtrT>>,
                    t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<FastCloneJSObjectClosure>(
                        FastCloneJSObjectClosure {
                            this_: self.p(),
                            field_offset_difference,
                            write_barrier: write_barrier.p(),
                            object,
                            target
                        }
                    )
                );
                self.build_fast_loop(
                    target_payload_start,
                    target_used_payload_end,
                    t,
                    TAGGED_SIZE,
                    Self::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
        };
        if !target_is_new {
            rt::object!(
                if_no_write_barrier =
                    CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_needs_write_barrier =
                    CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
            );
            self.try_skip_write_barrier(TNode::from_t_node_js_receiver(target), if_needs_write_barrier);
            self.goto(if_no_write_barrier);
            self.bind(if_needs_write_barrier);
            emit_copy_loop(true);
            self.goto(done_copy_used);
            self.bind(if_no_write_barrier);
        }
        emit_copy_loop(false);
        self.goto(done_copy_used);
        self.bind(done_copy_used);
        // 3) Duplicate heap number boxes if needed.
        // We need to go through the {object} again here and properly clone
        // them. We use a second loop here to ensure that the GC (and heap
        // verifier) always sees properly initialized objects, i.e. never
        // hits undefined values in double fields.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: cloning heap numbers".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_857_VALUE.p() }),
        ));
        {
            rt::object!(t = ConstructorBuiltinsAssembler::construct(self.state()));
            t.copy_mutable_heap_numbers_in_object(
                TNode::from_t_node_js_receiver(target),
                target_payload_start,
                target_used_payload_end,
            );
        }
        TNode::from_t_node_js_receiver(target)
    }

    pub unsafe fn fast_clone_js_object_2(
        &self,
        mut object: TNode<HeapObject>,
        source_map: TNode<Map>,
        target_map: TNode<Map>,
        materialize_target: impl Fn(TNode<Map>, TNode<HeapObject>, TNode<FixedArray>) -> TNode<JSObject> + Copy,
        target_is_new: bool,
    ) -> TNode<Object> {
        rt::object!(
            done_copy_properties = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_copy_elements = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        // This macro only suport JSObjects.
        // We do not want to deal with slack-tracking here.
        rt::object!(
            TypedCodeAssemblerVariable<Union<FixedArray, PropertyArray>>,
            var_properties =
                TypedCodeAssemblerVariable::<Union<FixedArray, PropertyArray>>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2 as u8 },
                >(
                    TNode::<Union<FixedArray, PropertyArray>>::from_t_node_fixed_array_read_only(
                        self.empty_fixed_array_constant()
                    ),
                    self.p().cast()
                )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements =
                TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
                >(TNode::from_t_node_read_only(self.empty_fixed_array_constant()), self.p().cast())
        );
        // Copy the PropertyArray backing store. The source PropertyArray
        // must be either an Smi, or a PropertyArray.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: cloning properties".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_374_VALUE.p() }),
        ));
        let source_properties = self.load_object_field(object, offset_of!(JSObject, base.properties_or_hash) as i32);
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(source_properties))),
            done_copy_properties,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.is_empty_fixed_array(
                source_properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_795_VALUE.p() }),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        // This fastcase requires that the source object has fast properties.
        let source_property_array = cast!(self, source_properties, Object, PropertyArray);
        let length = self.load_property_array_length(source_property_array);
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        let property_array = self.allocate_property_array(length);
        self.fill_property_array_with_undefined(property_array, self.int_ptr_constant(0), length);
        self.copy_property_array_values(
            TNode::from_t_node_property_array(source_property_array),
            property_array,
            length,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            StrongAlias::new(false),
        );
        var_properties.assign(TNode::<Union<FixedArray, PropertyArray>>::from_t_node_property_array(property_array));
        self.goto(done_copy_properties);
        self.bind(done_copy_properties);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: cloning elements".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1467_VALUE.p() }),
        ));
        let source_elements = self.load_elements(cast!(self, object, HeapObject, JSObject));
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_fixed_array_base(source_elements),
                TNode::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_867_VALUE.p() }),
            )),
            done_copy_elements,
            GotoHint::None,
        );
        var_elements.assign(cast!(
            self,
            self.clone_fixed_array(
                source_elements,
                Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW)
            ),
            FixedArrayBase,
            FixedArray
        ));
        self.goto(done_copy_elements);
        self.bind(done_copy_elements);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: initialize the target object".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1259_VALUE.p() }),
        ));
        let mut target = TNode::<JSReceiver>::from_t_node_js_object(materialize_target(
            target_map,
            TNode::<HeapObject>::from_t_node_fixed_array_union_fixed_array(var_properties.value()),
            var_elements.value(),
        ));
        // 1) Initialize unused in-object properties.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: initializing unused in-object properties".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_652_VALUE.p() }),
        ));
        let target_used_payload_end = self.times_tagged_size(self.map_used_instance_size_in_words(target_map));
        let target_payload_end = self.times_tagged_size(self.load_map_instance_size_in_words(target_map));
        self.initialize_fields_with_root(
            TNode::from_t_node_js_receiver(target),
            target_used_payload_end,
            target_payload_end,
            RootIndex::UndefinedValue,
        );
        // 2) Copy all used in-object properties.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: copying used in-object properties".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1373_VALUE.p() }),
        ));
        let source_payload_start = self.times_tagged_size(self.load_map_inobject_properties_start_in_words(source_map));
        let target_payload_start = self.times_tagged_size(self.load_map_inobject_properties_start_in_words(target_map));
        let mut field_offset_difference = self.int_ptr_sub(source_payload_start, target_payload_start);
        rt::object!(
            done_copy_used = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        let emit_copy_loop = {
            let field_offset_difference = field_offset_difference.p();
            let object = object.p();
            let target = target.p();
            move |mut write_barrier: bool| {
                if write_barrier {
                    self.comment_message_with_source_location(MessageWithSourceLocation::new(
                        c"FastCloneJSObject: copying used in-object properties with write barrier".p(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1562_VALUE.p() }),
                    ));
                } else {
                    self.comment_message_with_source_location(MessageWithSourceLocation::new(
                        c"FastCloneJSObject: copying used in-object properties without write barrier".p(),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1224_VALUE.p() }),
                    ));
                }
                rt::object!(t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct_from_fast_clone_js_object_closure(FastCloneJSObjectClosure { this_: self.p(), field_offset_difference, write_barrier: write_barrier.p(), object, target }));
                self.build_fast_loop(
                    target_payload_start,
                    target_used_payload_end,
                    t,
                    TAGGED_SIZE,
                    Self::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
        };
        if !target_is_new {
            rt::object!(
                if_no_write_barrier =
                    CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_needs_write_barrier =
                    CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
            );
            self.try_skip_write_barrier(TNode::from_t_node_js_receiver(target), if_needs_write_barrier);
            self.goto(if_no_write_barrier);
            self.bind(if_needs_write_barrier);
            emit_copy_loop(true);
            self.goto(done_copy_used);
            self.bind(if_no_write_barrier);
        }
        emit_copy_loop(false);
        self.goto(done_copy_used);
        self.bind(done_copy_used);
        // 3) Duplicate heap number boxes if needed.
        // We need to go through the {object} again here and properly clone
        // them. We use a second loop here to ensure that the GC (and heap
        // verifier) always sees properly initialized objects, i.e. never
        // hits undefined values in double fields.
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"FastCloneJSObject: cloning heap numbers".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1058_VALUE.p() }),
        ));
        {
            rt::object!(t = ConstructorBuiltinsAssembler::construct(self.state()));
            t.copy_mutable_heap_numbers_in_object(
                TNode::from_t_node_js_receiver(target),
                target_payload_start,
                target_used_payload_end,
            );
        }
        TNode::from_t_node_js_receiver(target)
    }

    /// Load a trusted pointer field.
    /// When the sandbox is enabled, these are indirect pointers using the trusted
    /// pointer table. Otherwise they are regular tagged fields.
    #[inline]
    pub unsafe fn load_trusted_pointer_from_object_4_4(
        &self,
        object: TNode<HeapObject>,
        field_offset: i32,
    ) -> TNode<WasmTrustedInstanceData> {
        self.trusted_cast::<WasmTrustedInstanceData, TrustedObject>(
            self.load_trusted_pointer_from_object_with_tag_range(
                object,
                field_offset,
                CppHeapPointerTagRange {
                    first: WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
                    last: WASM_TRUSTED_INSTANCE_DATA_TRUSTED_POINTER_TAG,
                },
            ),
            c"type tagged handle".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
        )
    }

    pub unsafe fn load_fixed_array_element_t_node_uint_ptr_t(
        &self,
        object: TNode<FixedArray>,
        index: TNode<UintPtrT>,
        additional_offset: i32,
        check_bounds: CheckBounds,
    ) -> TNode<Object> {
        // TODO(v8:9708): Do we want to keep both IntPtrT and UintPtrT variants?
        if needs_bounds_check(check_bounds) {
            self.fixed_array_bounds_check_fixed_array_base(
                TNode::from_t_node_fixed_array(object),
                index,
                additional_offset,
            );
        }
        let element = self.load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
            object,
            FixedArray::offset_of_data_start_fixed_array(),
            index,
            additional_offset,
        );
        cast!(self, element, MaybeObject, Object)
    }

    /// Increases the provided capacity to the next valid value, if necessary.
    pub unsafe fn allocate_ordered_hash_table(&self, mut capacity: TNode<IntPtrT>) -> TNode<OrderedNameDictionary> {
        capacity = self.int_ptr_round_up_to_power_of_two32(capacity);
        capacity = self.int_ptr_max(capacity, self.int_ptr_constant(INITIAL_CAPACITY as isize));
        self.allocate_ordered_hash_table_with_capacity::<OrderedNameDictionary, { OrderedHashTable::<OrderedNameDictionary, 3>::ENTRY_SIZE }, 3, { OrderedNameDictionary::PREFIX_SIZE }>(capacity)
    }

    pub unsafe fn allocate_fixed_array_int_ptr_t(
        &self,
        kind: ElementsKind,
        capacity: TNode<IntPtrT>,
        flags: Flags<AllocationFlag, u8>,
        fixed_array_map: optional_3<TNode<Map>>,
    ) -> TNode<FixedArrayBase> {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"AllocateFixedArray".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2051_VALUE.p() }),
        ));
        let max_length = FixedArray::MAX_LENGTH as isize;
        let mut capacity_constant: isize = 0;
        if self.to_parameter_constant_int_ptr_t(capacity, capacity_constant.p()) {
            check_le!(capacity_constant, max_length, c"capacity_constant <= kMaxLength");
        } else {
            rt::object!(
                if_out_of_memory = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(next = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_or_smi_greater_than_int_ptr_t(
                    capacity,
                    self.int_ptr_or_smi_constant_int_ptr_t(max_length as i32),
                )),
                if_out_of_memory,
                next,
                BranchHint::None,
            );
            self.bind(if_out_of_memory);
            self.call_runtime::<Object>(
                FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
                TNode::from_t_node_smi(self.no_context_constant()),
            );
            self.unreachable();
            self.bind(next);
        }
        let total_size = self.get_fixed_array_allocation_size(capacity, kind);
        if self.is_double_elements_kind(kind) {
            flags.bitor_assign(AllocationFlag::DoubleAlignment);
        }
        let array = self.allocate(total_size, flags);
        if fixed_array_map.to_bool() {
            // Conservatively only skip the write barrier if there are no allocation
            // flags, this ensures that the object hasn't ended up in LOS. Note that the
            // fixed array map is currently always immortal and technically wouldn't
            // need the write barrier even in LOS, but it's better to not take chances
            // in case this invariant changes later, since it's difficult to enforce
            // locally here.
            if flags.eq_2(AllocationFlag::None) {
                self.store_map_no_write_barrier_map(array, *fixed_array_map.deref_mut_2());
            } else {
                self.store_map(array, *fixed_array_map.deref_mut_2());
            }
        } else {
            let map_index: RootIndex = if self.is_double_elements_kind(kind) {
                RootIndex::FixedDoubleArrayMap
            } else {
                RootIndex::FixedArrayMap
            };
            // DCHECK(RootsTable::is_immortal_immovable(map_index));
            self.store_map_no_write_barrier(array, map_index);
        }
        self.store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            array,
            FixedArrayBase::LENGTH_OFFSET,
            self.unsigned(TNode::from_t_node_int32_t(self.truncate_int_ptr_to_int32(capacity))),
        );
        self.unchecked_cast_t_node::<FixedArrayBase, HeapObject>(array)
    }

    pub unsafe fn allocate_fixed_array_smi(
        &self,
        kind: ElementsKind,
        capacity: TNode<Smi>,
        flags: Flags<AllocationFlag, u8>,
        fixed_array_map: optional_3<TNode<Map>>,
    ) -> TNode<FixedArrayBase> {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"AllocateFixedArray".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_687_VALUE.p() }),
        ));
        let max_length = FixedArray::MAX_LENGTH as isize;
        let mut capacity_constant: isize = 0;
        if self.to_parameter_constant(capacity, capacity_constant.p()) {
            check_le!(capacity_constant, max_length, c"capacity_constant <= kMaxLength");
        } else {
            rt::object!(
                if_out_of_memory = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(next = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
            self.branch_integral_t(
                TNode::from_t_node(
                    self.int_ptr_or_smi_greater_than(capacity, self.int_ptr_or_smi_constant(max_length as i32)),
                ),
                if_out_of_memory,
                next,
                BranchHint::None,
            );
            self.bind(if_out_of_memory);
            self.call_runtime::<Object>(
                FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
                TNode::from_t_node_smi(self.no_context_constant()),
            );
            self.unreachable();
            self.bind(next);
        }
        let total_size = self.get_fixed_array_allocation_size(capacity, kind);
        if self.is_double_elements_kind(kind) {
            flags.bitor_assign(AllocationFlag::DoubleAlignment);
        }
        let array = self.allocate(total_size, flags);
        if fixed_array_map.to_bool() {
            // Conservatively only skip the write barrier if there are no allocation
            // flags, this ensures that the object hasn't ended up in LOS. Note that the
            // fixed array map is currently always immortal and technically wouldn't
            // need the write barrier even in LOS, but it's better to not take chances
            // in case this invariant changes later, since it's difficult to enforce
            // locally here.
            if flags.eq_2(AllocationFlag::None) {
                self.store_map_no_write_barrier_map(array, *fixed_array_map.deref_mut_2());
            } else {
                self.store_map(array, *fixed_array_map.deref_mut_2());
            }
        } else {
            let map_index: RootIndex = if self.is_double_elements_kind(kind) {
                RootIndex::FixedDoubleArrayMap
            } else {
                RootIndex::FixedArrayMap
            };
            // DCHECK(RootsTable::is_immortal_immovable(map_index));
            self.store_map_no_write_barrier(array, map_index);
        }
        self.store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            array,
            FixedArrayBase::LENGTH_OFFSET,
            self.positive_smi_to_uint32(capacity),
        );
        self.unchecked_cast_t_node::<FixedArrayBase, HeapObject>(array)
    }

    pub unsafe fn fill_fixed_array_with_value_fixed_array_base_int_ptr_t(
        &self,
        kind: ElementsKind,
        array: TNode<FixedArrayBase>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        value_root_index: RootIndex,
    ) {
        // DCHECK(value_root_index == RootIndex::TheHoleValue || value_root_index == RootIndex::UndefinedValue);
        // Determine the value to initialize the {array} based on the
        // {value_root_index} and the elements {kind}.
        let fits_word64: bool = if self.is_double_elements_kind(kind) {
            matches!(value_root_index, RootIndex::TheHoleValue)
        } else {
            TAGGED_SIZE == INT32_SIZE
        };
        // The loops below are unrolled for constant indices.
        let mut constant: isize = 0;
        let has_constant_length = self
            .try_to_int_ptr_constant_integral_t(TNode::from_t_node_int_ptr_t(from_index), constant.p())
            && self.try_to_int_ptr_constant_integral_t(TNode::from_t_node_int_ptr_t(to_index), constant.p());
        if Self::COPY_BY_WORD64 && fits_word64 && !has_constant_length {
            let word: TNode<Uint64T> = if self.is_double_elements_kind(kind) {
                self.uint64_constant(HOLE_NAN_INT64)
            } else {
                // The value twice.

                let value = *STATIC_READ_ONLY_ROOTS_POINTER_TABLE.p().index(value_root_index as usize) as usize;
                self.uint64_constant(value | (value << 32))
            };
            let data_offset: i32 = 7;
            {
                let a = self.element_offset_from_index(from_index, kind, data_offset);
                let a_2 = self.element_offset_from_index(to_index, kind, data_offset);
                rt::object!(
                    function_5<*const __policy_storage, u8, *mut TNode<IntPtrT>>,
                    t = function_5::<*const __policy_storage, u8, *mut TNode<IntPtrT>>::construct::<
                        CodeStubAssemblerFillFixedArrayWithValueClosure<IntPtrT>,
                    >(CodeStubAssemblerFillFixedArrayWithValueClosure::<IntPtrT> {
                        this_: self.p(),
                        array,
                        word,
                        _of: PhantomData
                    })
                );
                self.for_each_word64(a, a_2, t);
            }
            return;
        }
        if self.is_double_elements_kind(kind) {
            if matches!(value_root_index, RootIndex::TheHoleValue) {
                let a = TNode::<Union3<FixedArray, PropertyArray, HeapObject>>::from_t_node_fixed_array_base(array);
                rt::object!(
                    function_34,
                    t = function_34::construct::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<IntPtrT>>(
                        CodeStubAssemblerFillFixedArrayWithValueClosure_2::<IntPtrT> {
                            this_: self.p(),
                            _of: PhantomData
                        }
                    )
                );
                self.build_fast_array_for_each_int_ptr_t(
                    a,
                    kind,
                    from_index,
                    to_index,
                    t,
                    Self::LOOP_UNROLLING,
                    ForEachDirection::Reverse,
                );
            } else {
                // DCHECK_EQ(value_root_index, RootIndex::UndefinedValue);
                let a = TNode::<Union3<FixedArray, PropertyArray, HeapObject>>::from_t_node_fixed_array_base(array);
                rt::object!(
                    function_34,
                    t = function_34::construct::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<IntPtrT>>(
                        CodeStubAssemblerFillFixedArrayWithValueClosure_3::<IntPtrT> {
                            this_: self.p(),
                            _of: PhantomData
                        }
                    )
                );
                self.build_fast_array_for_each_int_ptr_t(
                    a,
                    kind,
                    from_index,
                    to_index,
                    t,
                    Self::LOOP_UNROLLING,
                    ForEachDirection::Reverse,
                );
            }
        } else {
            let value = self.load_root(value_root_index);
            let a = TNode::<Union3<FixedArray, PropertyArray, HeapObject>>::from_t_node_fixed_array_base(array);
            rt::object!(
                function_34,
                t = function_34::construct::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<IntPtrT>>(
                    CodeStubAssemblerFillFixedArrayWithValueClosure_4::<IntPtrT> {
                        this_: self.p(),
                        value,
                        _of: PhantomData
                    }
                )
            );
            self.build_fast_array_for_each_int_ptr_t(
                a,
                kind,
                from_index,
                to_index,
                t,
                Self::LOOP_UNROLLING,
                ForEachDirection::Reverse,
            );
        }
    }

    pub unsafe fn fill_fixed_array_with_value_fixed_array_base_smi(
        &self,
        kind: ElementsKind,
        array: TNode<FixedArrayBase>,
        from_index: TNode<Smi>,
        to_index: TNode<Smi>,
        value_root_index: RootIndex,
    ) {
        // DCHECK(value_root_index == RootIndex::TheHoleValue || value_root_index == RootIndex::UndefinedValue);
        // Determine the value to initialize the {array} based on the
        // {value_root_index} and the elements {kind}.
        let fits_word64: bool = if self.is_double_elements_kind(kind) {
            matches!(value_root_index, RootIndex::TheHoleValue)
        } else {
            TAGGED_SIZE == INT32_SIZE
        };
        // The loops below are unrolled for constant indices.
        let mut constant: isize = 0;
        let has_constant_length = self.try_to_int_ptr_constant(from_index, constant.p())
            && self.try_to_int_ptr_constant(to_index, constant.p());
        if Self::COPY_BY_WORD64 && fits_word64 && !has_constant_length {
            let word: TNode<Uint64T> = if self.is_double_elements_kind(kind) {
                self.uint64_constant(HOLE_NAN_INT64)
            } else {
                // The value twice.

                let value = *STATIC_READ_ONLY_ROOTS_POINTER_TABLE.p().index(value_root_index as usize) as usize;
                self.uint64_constant(value | (value << 32))
            };
            let data_offset: i32 = 7;
            {
                let a = self.element_offset_from_index_smi(from_index, kind, data_offset);
                let a_2 = self.element_offset_from_index_smi(to_index, kind, data_offset);
                rt::object!(
                    function_5<*const __policy_storage, u8, *mut TNode<IntPtrT>>,
                    t = function_5::<*const __policy_storage, u8, *mut TNode<IntPtrT>>::construct::<
                        CodeStubAssemblerFillFixedArrayWithValueClosure<Smi>,
                    >(CodeStubAssemblerFillFixedArrayWithValueClosure::<Smi> {
                        this_: self.p(),
                        array,
                        word,
                        _of: PhantomData
                    })
                );
                self.for_each_word64(a, a_2, t);
            }
            return;
        }
        if self.is_double_elements_kind(kind) {
            if matches!(value_root_index, RootIndex::TheHoleValue) {
                let a = TNode::<Union3<FixedArray, PropertyArray, HeapObject>>::from_t_node_fixed_array_base(array);
                rt::object!(
                    function_34,
                    t = function_34::construct::<CodeStubAssemblerFillFixedArrayWithValueClosure_2<Smi>>(
                        CodeStubAssemblerFillFixedArrayWithValueClosure_2::<Smi> { this_: self.p(), _of: PhantomData }
                    )
                );
                self.build_fast_array_for_each_smi(
                    a,
                    kind,
                    from_index,
                    to_index,
                    t,
                    Self::LOOP_UNROLLING,
                    ForEachDirection::Reverse,
                );
            } else {
                // DCHECK_EQ(value_root_index, RootIndex::UndefinedValue);
                let a = TNode::<Union3<FixedArray, PropertyArray, HeapObject>>::from_t_node_fixed_array_base(array);
                rt::object!(
                    function_34,
                    t = function_34::construct::<CodeStubAssemblerFillFixedArrayWithValueClosure_3<Smi>>(
                        CodeStubAssemblerFillFixedArrayWithValueClosure_3::<Smi> { this_: self.p(), _of: PhantomData }
                    )
                );
                self.build_fast_array_for_each_smi(
                    a,
                    kind,
                    from_index,
                    to_index,
                    t,
                    Self::LOOP_UNROLLING,
                    ForEachDirection::Reverse,
                );
            }
        } else {
            let value = self.load_root(value_root_index);
            let a = TNode::<Union3<FixedArray, PropertyArray, HeapObject>>::from_t_node_fixed_array_base(array);
            rt::object!(
                function_34,
                t = function_34::construct::<CodeStubAssemblerFillFixedArrayWithValueClosure_4<Smi>>(
                    CodeStubAssemblerFillFixedArrayWithValueClosure_4::<Smi> {
                        this_: self.p(),
                        value,
                        _of: PhantomData
                    }
                )
            );
            self.build_fast_array_for_each_smi(
                a,
                kind,
                from_index,
                to_index,
                t,
                Self::LOOP_UNROLLING,
                ForEachDirection::Reverse,
            );
        }
    }

    /// Copies |length_in_tagged| tagged values from |src_object| + |src_offset| to
    /// |dst_object| + |dst_offset|. Offsets are measured from the start of the
    /// object (use offsetof).
    ///
    /// The elements type |T| may be Object or Smi (the latter ignores mode and
    /// always skips the barrier).
    pub unsafe fn copy_range_object(
        &self,
        dst_object: TNode<HeapObject>,
        dst_offset: i32,
        src_object: TNode<HeapObject>,
        src_offset: i32,
        length_in_tagged: TNode<IntPtrT>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(mode == UPDATE_WRITE_BARRIER || mode == SKIP_WRITE_BARRIER);
        let barrier_mode = mode;
        // TODO(jgruber): This could be a lot more involved (e.g. better code when
        // write barriers can be skipped). Extend as needed.
        let a = self.int_ptr_constant(0);
        rt::object!(
            function<*const __policy_storage, *mut TNode<IntPtrT>>,
            t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<CopyRangeClosureObject>(
                CopyRangeClosureObject {
                    this_: self.p(),
                    src_offset,
                    src_object,
                    dst_offset,
                    barrier_mode,
                    dst_object
                }
            )
        );
        self.build_fast_loop(a, length_in_tagged, t, 1, Self::LOOP_UNROLLING, IndexAdvanceMode::Post);
    }

    pub unsafe fn copy_range_smi(
        &self,
        dst_object: TNode<HeapObject>,
        dst_offset: i32,
        src_object: TNode<HeapObject>,
        src_offset: i32,
        length_in_tagged: TNode<IntPtrT>,
        mode: WriteBarrierMode,
    ) {
        // DCHECK(mode == UPDATE_WRITE_BARRIER || mode == SKIP_WRITE_BARRIER);
        // TODO(jgruber): This could be a lot more involved (e.g. better code when
        // write barriers can be skipped). Extend as needed.
        let a = self.int_ptr_constant(0);
        rt::object!(
            function<*const __policy_storage, *mut TNode<IntPtrT>>,
            t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<CopyRangeClosureSmi>(
                CopyRangeClosureSmi { this_: self.p(), src_offset, src_object, dst_offset, dst_object }
            )
        );
        self.build_fast_loop(a, length_in_tagged, t, 1, Self::LOOP_UNROLLING, IndexAdvanceMode::Post);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyRangeClosureObject {
    pub this_: Ptr<CodeStubAssembler>,
    pub src_offset: i32,
    pub src_object: TNode<HeapObject>,
    pub dst_offset: i32,
    pub barrier_mode: WriteBarrierMode,
    pub dst_object: TNode<HeapObject>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyRangeClosureSmi {
    pub this_: Ptr<CodeStubAssembler>,
    pub src_offset: i32,
    pub src_object: TNode<HeapObject>,
    pub dst_offset: i32,
    pub dst_object: TNode<HeapObject>,
}

impl CopyRangeClosureObject {
    #[inline]
    pub unsafe fn call(&self, index: TNode<IntPtrT>) {
        let current_src_offset = self
            .this_
            .int_ptr_add(self.this_.times_tagged_size(index), self.this_.int_ptr_constant(self.src_offset as isize));
        let value =
            self.this_.load_copy_range_element::<Object, MachineTypeOfObject>(self.src_object, current_src_offset);
        let current_dst_offset = self
            .this_
            .int_ptr_add(self.this_.times_tagged_size(index), self.this_.int_ptr_constant(self.dst_offset as isize));
        if matches!(self.barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            self.this_.store_object_field_no_write_barrier::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                self.dst_object,
                current_dst_offset,
                value,
            );
        } else {
            self.this_.store_object_field_int_ptr_t_object(self.dst_object, current_dst_offset, value);
        }
    }
}

impl CopyRangeClosureSmi {
    #[inline]
    pub unsafe fn call(&self, index: TNode<IntPtrT>) {
        let current_src_offset = self
            .this_
            .int_ptr_add(self.this_.times_tagged_size(index), self.this_.int_ptr_constant(self.src_offset as isize));
        let value = self.this_.load_copy_range_element::<Smi, MachineTypeOfSmi>(self.src_object, current_src_offset);
        let current_dst_offset = self
            .this_
            .int_ptr_add(self.this_.times_tagged_size(index), self.this_.int_ptr_constant(self.dst_offset as isize));
        if WriteBarrierMode::SKIP_WRITE_BARRIER == WriteBarrierMode::SKIP_WRITE_BARRIER {
            self.this_.store_object_field_no_write_barrier::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                self.dst_object,
                current_dst_offset,
                value,
            );
        } else {
            self.this_.store_object_field_int_ptr_t(self.dst_object, current_dst_offset, value);
        }
    }
}

impl CodeStubAssembler {
    /// Grows elements capacity of given object. Returns new elements.
    pub unsafe fn grow_elements_capacity(
        &self,
        object: TNode<HeapObject>,
        elements: TNode<FixedArrayBase>,
        from_kind: ElementsKind,
        to_kind: ElementsKind,
        capacity: TNode<IntPtrT>,
        new_capacity: TNode<IntPtrT>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) -> TNode<FixedArrayBase> {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"[ GrowElementsCapacity".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_870_VALUE.p() }),
        ));
        // If size of the allocation for the new capacity doesn't fit in a page
        // that we can bump-pointer allocate from, fall back to the runtime.
        let max_size = FixedArrayBase::get_max_length_for_new_space_allocation(to_kind);
        self.goto_if(
            TNode::from_t_node(
                self.uint_ptr_or_smi_greater_than_or_equal(
                    new_capacity,
                    self.int_ptr_or_smi_constant_int_ptr_t(max_size),
                ),
            ),
            bailout,
            GotoHint::None,
        );
        // Allocate the new backing store.
        let new_elements = self.allocate_fixed_array_int_ptr_t(
            to_kind,
            new_capacity,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional_3::from_nullopt_t(NULLOPT),
        );
        // Copy the elements from the old elements store to the new.
        // The size-check above guarantees that the |new_elements| is allocated
        // in new space so we can skip the write barrier.
        self.copy_fixed_array_elements_elements_kind(
            from_kind,
            elements,
            to_kind,
            new_elements,
            capacity,
            new_capacity,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        self.store_object_field_object(
            object,
            offset_of!(JSObject, elements) as i32,
            TNode::from_t_node_fixed_array_base(new_elements),
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"] GrowElementsCapacity".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1269_VALUE.p() }),
        ));
        new_elements
    }

    pub unsafe fn tagged_to_word32_or_bigint_impl_to_number(
        &self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        if_number: Ptr<CodeAssemblerLabel>,
        var_word32: Ptr<TypedCodeAssemblerVariable<Word32T>>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        feedback: Ptr<FeedbackValues>,
        if_bigint: Ptr<CodeAssemblerLabel>,
        if_bigint64: Ptr<CodeAssemblerLabel>,
        var_maybe_bigint: Ptr<TypedCodeAssemblerVariable<BigInt>>,
    ) {
        // We might need to loop after conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, self.p().cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        self.overwrite_feedback(feedback.var_feedback, BinaryOperationFeedbackType::None as i32);
        let loop_vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[var_value.cast()]), self.zone());
        if !feedback.var_feedback.is_null() {
            loop_vars.push_back(Ptr::to(&mut feedback.var_feedback.cast()));
        }
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                self.p().cast(),
                loop_vars.p(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(if_exception = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        if !*is_known_tagged_pointer.to_ref() {
            self.goto_if(
                TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_object(value))),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            var_word32
                .assign(TNode::<Word32T>::from_t_node_int32_t(self.smi_to_int32(cast!(self, value, Object, Smi))));
            self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            self.goto(if_number);
        } else {
            self.goto(loop_);
        }
        self.bind(loop_);
        value = var_value.value();
        rt::object!(not_smi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            is_heap_number = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(is_oddball = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            maybe_bigint64 = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(is_bigint = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(check_if_smi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let value_heap_object = cast!(self, value, Object, HeapObject);
        let map = self.load_map(value_heap_object);
        self.goto_if(
            TNode::from_t_node(self.is_heap_number_map(
                TNode::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1843_VALUE.p() }),
            )),
            is_heap_number,
            GotoHint::None,
        );
        let instance_type = self.load_map_instance_type(map);
        if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
            if self.is64() && !if_bigint64.is_null() {
                self.goto_if(
                    TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                    maybe_bigint64,
                    GotoHint::None,
                );
            } else {
                self.goto_if(
                    TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                    is_bigint,
                    GotoHint::None,
                );
            }
        }
        // Not HeapNumber (or BigInt if conversion == ToNumeric).
        if !feedback.var_feedback.is_null() {
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a Numeric, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is None.
        }
        self.goto_if(
            TNode::from_t_node(
                self.instance_type_equal(
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                ),
            ),
            is_oddball,
            GotoHint::None,
        );
        // Not an oddball either -> convert.
        let builtin: Builtin = if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
            builtin::NonNumberToNumeric
        } else {
            builtin::NonNumberToNumber
        };
        if !feedback.var_feedback.is_null() {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.p().cast(),
                    if_exception,
                    var_exception
                )
            );
            var_value.assign(self.call_builtin_with_arg::<Object, Object>(
                builtin,
                TNode::from_t_node_context(context),
                value,
            ));
        } else {
            var_value.assign(self.call_builtin_with_arg::<Object, Object>(
                builtin,
                TNode::from_t_node_context(context),
                value,
            ));
        }
        self.overwrite_feedback(feedback.var_feedback, BinaryOperationFeedbackType::Any as i32);
        self.goto(check_if_smi);
        if !feedback.var_feedback.is_null() {
            self.bind(if_exception);
            if !feedback.feedback_updater.is_null() {
                feedback
                    .feedback_updater
                    .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
            } else {
                // DCHECK(feedback.slot != nullptr);
                // DCHECK(feedback.maybe_feedback_vector != nullptr);
                self.update_feedback_heap_object(
                    self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any),
                    feedback.maybe_feedback_vector.call(),
                    *feedback.slot,
                    feedback.update_mode,
                );
            }
            self.call_runtime_with_arg::<Object>(
                FunctionId::ReThrow,
                TNode::from_t_node_context(context),
                var_exception.value(),
            );
            self.unreachable();
        }
        self.bind(is_oddball);
        var_value.assign(self.load_object_field(value_heap_object, offset_of!(Oddball, to_number) as i32));
        self.overwrite_feedback(feedback.var_feedback, BinaryOperationFeedbackType::NumberOrOddball as i32);
        self.goto(check_if_smi);
        self.bind(is_heap_number);
        var_word32.assign(TNode::<Word32T>::from_t_node_int32_t(
            self.truncate_heap_number_value_to_word32(cast!(self, value, Object, HeapNumber)),
        ));
        self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::Number as i32);
        self.goto(if_number);
        if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
            if self.is64() && !if_bigint64.is_null() {
                self.bind(maybe_bigint64);
                self.goto_if_large_bigint(cast!(self, value, Object, BigInt), is_bigint);
                if !var_maybe_bigint.is_null() {
                    var_maybe_bigint.assign(cast!(self, value, Object, BigInt));
                }
                self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::BigInt64 as i32);
                self.goto(if_bigint64);
            }
            self.bind(is_bigint);
            if !var_maybe_bigint.is_null() {
                var_maybe_bigint.assign(cast!(self, value, Object, BigInt));
            }
            self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::BigInt as i32);
            self.goto(if_bigint);
        }
        self.bind(check_if_smi);
        value = var_value.value();
        self.goto_if(
            TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_object(value))),
            loop_,
            GotoHint::None,
        );
        // {value} is a Smi.
        var_word32.assign(TNode::<Word32T>::from_t_node_int32_t(self.smi_to_int32(cast!(self, value, Object, Smi))));
        self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
        self.goto(if_number);
    }

    pub unsafe fn tagged_to_word32_or_bigint_impl_to_numeric(
        &self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        if_number: Ptr<CodeAssemblerLabel>,
        var_word32: Ptr<TypedCodeAssemblerVariable<Word32T>>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        feedback: Ptr<FeedbackValues>,
        if_bigint: Ptr<CodeAssemblerLabel>,
        if_bigint64: Ptr<CodeAssemblerLabel>,
        var_maybe_bigint: Ptr<TypedCodeAssemblerVariable<BigInt>>,
    ) {
        // We might need to loop after conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, self.p().cast())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.p().cast())
        );
        self.overwrite_feedback(feedback.var_feedback, BinaryOperationFeedbackType::None as i32);
        let loop_vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[var_value.cast()]), self.zone());
        if !feedback.var_feedback.is_null() {
            loop_vars.push_back(Ptr::to(&mut feedback.var_feedback.cast()));
        }
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                self.p().cast(),
                loop_vars.p(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(if_exception = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::Deferred));
        if !*is_known_tagged_pointer.to_ref() {
            self.goto_if(
                TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_object(value))),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            var_word32
                .assign(TNode::<Word32T>::from_t_node_int32_t(self.smi_to_int32(cast!(self, value, Object, Smi))));
            self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            self.goto(if_number);
        } else {
            self.goto(loop_);
        }
        self.bind(loop_);
        value = var_value.value();
        rt::object!(not_smi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            is_heap_number = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(is_oddball = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(
            maybe_bigint64 = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(is_bigint = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        rt::object!(check_if_smi = CodeAssemblerLabel::construct(self.p().cast(), CodeAssemblerLabelType::NonDeferred));
        let value_heap_object = cast!(self, value, Object, HeapObject);
        let map = self.load_map(value_heap_object);
        self.goto_if(
            TNode::from_t_node(self.is_heap_number_map(
                TNode::from_t_node_map(map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_165_VALUE.p() }),
            )),
            is_heap_number,
            GotoHint::None,
        );
        let instance_type = self.load_map_instance_type(map);
        if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
            if self.is64() && !if_bigint64.is_null() {
                self.goto_if(
                    TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                    maybe_bigint64,
                    GotoHint::None,
                );
            } else {
                self.goto_if(
                    TNode::from_t_node(self.is_bigint_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                    is_bigint,
                    GotoHint::None,
                );
            }
        }
        // Not HeapNumber (or BigInt if conversion == ToNumeric).
        if !feedback.var_feedback.is_null() {
            // We do not require an Or with earlier feedback here because once we
            // convert the value to a Numeric, we cannot reach this path. We can
            // only reach this path on the first pass when the feedback is None.
        }
        self.goto_if(
            TNode::from_t_node(
                self.instance_type_equal(
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                ),
            ),
            is_oddball,
            GotoHint::None,
        );
        // Not an oddball either -> convert.
        let builtin: Builtin = if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
            builtin::NonNumberToNumeric
        } else {
            builtin::NonNumberToNumber
        };
        if !feedback.var_feedback.is_null() {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.p().cast(),
                    if_exception,
                    var_exception
                )
            );
            var_value.assign(self.call_builtin_with_arg::<Object, Object>(
                builtin,
                TNode::from_t_node_context(context),
                value,
            ));
        } else {
            var_value.assign(self.call_builtin_with_arg::<Object, Object>(
                builtin,
                TNode::from_t_node_context(context),
                value,
            ));
        }
        self.overwrite_feedback(feedback.var_feedback, BinaryOperationFeedbackType::Any as i32);
        self.goto(check_if_smi);
        if !feedback.var_feedback.is_null() {
            self.bind(if_exception);
            if !feedback.feedback_updater.is_null() {
                feedback
                    .feedback_updater
                    .call_2(self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any));
            } else {
                // DCHECK(feedback.slot != nullptr);
                // DCHECK(feedback.maybe_feedback_vector != nullptr);
                self.update_feedback_heap_object(
                    self.smi_constant_binary_operation_feedback_type(BinaryOperationFeedbackType::Any),
                    feedback.maybe_feedback_vector.call(),
                    *feedback.slot,
                    feedback.update_mode,
                );
            }
            self.call_runtime_with_arg::<Object>(
                FunctionId::ReThrow,
                TNode::from_t_node_context(context),
                var_exception.value(),
            );
            self.unreachable();
        }
        self.bind(is_oddball);
        var_value.assign(self.load_object_field(value_heap_object, offset_of!(Oddball, to_number) as i32));
        self.overwrite_feedback(feedback.var_feedback, BinaryOperationFeedbackType::NumberOrOddball as i32);
        self.goto(check_if_smi);
        self.bind(is_heap_number);
        var_word32.assign(TNode::<Word32T>::from_t_node_int32_t(
            self.truncate_heap_number_value_to_word32(cast!(self, value, Object, HeapNumber)),
        ));
        self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::Number as i32);
        self.goto(if_number);
        if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
            if self.is64() && !if_bigint64.is_null() {
                self.bind(maybe_bigint64);
                self.goto_if_large_bigint(cast!(self, value, Object, BigInt), is_bigint);
                if !var_maybe_bigint.is_null() {
                    var_maybe_bigint.assign(cast!(self, value, Object, BigInt));
                }
                self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::BigInt64 as i32);
                self.goto(if_bigint64);
            }
            self.bind(is_bigint);
            if !var_maybe_bigint.is_null() {
                var_maybe_bigint.assign(cast!(self, value, Object, BigInt));
            }
            self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::BigInt as i32);
            self.goto(if_bigint);
        }
        self.bind(check_if_smi);
        value = var_value.value();
        self.goto_if(
            TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_object(value))),
            loop_,
            GotoHint::None,
        );
        // {value} is a Smi.
        var_word32.assign(TNode::<Word32T>::from_t_node_int32_t(self.smi_to_int32(cast!(self, value, Object, Smi))));
        self.combine_feedback(feedback.var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
        self.goto(if_number);
    }

    /// Stores the details for the entry with the given key_index.
    /// |details| must be a Smi.
    pub unsafe fn store_details_by_key_index(
        &self,
        container: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        details: TNode<Smi>,
    ) {
        let key_to_details_offset = (NameDictionary::ENTRY_DETAILS_INDEX - ENTRY_KEY_INDEX) * TAGGED_SIZE;
        self.store_fixed_array_element_t_node(
            TNode::from_t_node_name_dictionary(container),
            key_index,
            details,
            key_to_details_offset,
        );
    }

    /// Stores the value for the entry with the given key_index.
    pub unsafe fn store_value_by_key_index(
        &self,
        container: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        value: TNode<Object>,
        write_barrier: WriteBarrierMode,
    ) {
        let key_to_value_offset = (NameDictionary::ENTRY_VALUE_INDEX - ENTRY_KEY_INDEX) * TAGGED_SIZE;
        self.store_fixed_array_element_t_node_object(
            TNode::from_t_node_name_dictionary(container),
            key_index,
            value,
            write_barrier,
            key_to_value_offset,
            CheckBounds::Always,
        );
    }

    pub unsafe fn add_to_dictionary(
        &self,
        dictionary: TNode<NameDictionary>,
        key: TNode<Name>,
        value: TNode<Object>,
        bailout: Ptr<CodeAssemblerLabel>,
        insertion_index: optional_3<TNode<IntPtrT>>,
    ) {
        let capacity = self.get_capacity(dictionary);
        let nof = self.get_number_of_elements(dictionary);
        let new_nof = self.smi_add(nof, self.smi_constant_i32(1));
        // Require 33% to still be free after adding additional_elements.
        // Computing "x + (x >> 1)" on a Smi x does not return a valid Smi!
        // But that's OK here because it's only used for a comparison.
        let required_capacity_pseudo_smi = self.smi_add(new_nof, self.smi_shr(new_nof, 1));
        self.goto_if(
            TNode::from_t_node(self.smi_below(capacity, required_capacity_pseudo_smi)),
            bailout,
            GotoHint::None,
        );
        // Require rehashing if more than 50% of free elements are deleted elements.
        let deleted = self.get_number_of_deleted_elements(dictionary);
        let half_of_free_elements = self.smi_shr(self.smi_sub(capacity, new_nof), 1);
        self.goto_if(TNode::from_t_node(self.smi_above(deleted, half_of_free_elements)), bailout, GotoHint::None);
        let enum_index = self.get_next_enumeration_index(dictionary);
        let new_enum_index = self.smi_add(enum_index, self.smi_constant_i32(1));
        let max_enum_index = self.smi_constant_i32(BitField::<u32, 8, 23, u32>::MAX as i32);
        self.goto_if(TNode::from_t_node(self.smi_above(new_enum_index, max_enum_index)), bailout, GotoHint::None);
        // No more bailouts after this point.
        // Operations from here on can have side effects.

        self.set_next_enumeration_index(dictionary, new_enum_index);
        self.set_number_of_elements(dictionary, new_nof);
        if insertion_index.base.base.base.base.base.has_value() {
            self.insert_entry(dictionary, key, value, *insertion_index.deref_mut_2(), enum_index);
        } else {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_key_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.p().cast())
            );
            self.find_insertion_entry(dictionary, key, var_key_index);
            self.insert_entry(dictionary, key, value, var_key_index.value(), enum_index);
        }
    }

    /// Implements [Descriptor/Transition]Array::GetKey.
    pub unsafe fn get_key_descriptor_array(
        &self,
        array: TNode<DescriptorArray>,
        entry_index: TNode<Uint32T>,
    ) -> TNode<Name> {
        let key_offset: i32 = 0;
        let element = self.load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
            array,
            DescriptorArray::offset_of_data_start(),
            self.entry_index_to_index::<{ DescriptorArray::ENTRY_SIZE }>(entry_index),
            key_offset,
        );
        cast!(self, element, MaybeObject, Name)
    }

    pub unsafe fn get_key_transition_array(
        &self,
        array: TNode<TransitionArray>,
        entry_index: TNode<Uint32T>,
    ) -> TNode<Name> {
        let key_offset = TransitionArray::to_key_index(0).wrapping_mul(TAGGED_SIZE);
        let element = self.load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
            array,
            WeakFixedArray::offset_of_data_start_transition_array(),
            self.entry_index_to_index::<{ TransitionArray::ENTRY_SIZE }>(entry_index),
            key_offset,
        );
        cast!(self, element, MaybeObject, Name)
    }

    pub unsafe fn load_property_from_dictionary_name_dictionary(
        &self,
        dictionary: TNode<NameDictionary>,
        name_index: TNode<IntPtrT>,
        var_details: Ptr<TypedCodeAssemblerVariable<Uint32T>>,
        var_value: Ptr<TypedCodeAssemblerVariable<Object>>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadPropertyFromNameDictionary".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2047_VALUE.p() }),
        ));
        var_details.assign(
            self.load_details_by_key_index_container::<_, { NameDictionary::ENTRY_DETAILS_INDEX }>(
                dictionary, name_index,
            ),
        );
        var_value.assign(
            self.load_value_by_key_index_container::<_, { NameDictionary::ENTRY_VALUE_INDEX }>(dictionary, name_index),
        );
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"] LoadPropertyFromNameDictionary".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_136_VALUE.p() }),
        ));
    }

    pub unsafe fn load_property_from_dictionary_swiss_name_dictionary(
        &self,
        dictionary: TNode<SwissNameDictionary>,
        name_index: TNode<IntPtrT>,
        var_details: Ptr<TypedCodeAssemblerVariable<Uint32T>>,
        var_value: Ptr<TypedCodeAssemblerVariable<Object>>,
    ) {
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"LoadPropertyFromNameDictionary".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1806_VALUE.p() }),
        ));
        var_details.assign(self.load_details_by_key_index_swiss_name_dictionary(dictionary, name_index));
        var_value.assign(self.load_value_by_key_index_swiss_name_dictionary(dictionary, name_index));
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"] LoadPropertyFromNameDictionary".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_501_VALUE.p() }),
        ));
    }

    pub unsafe fn element_offset_from_index_smi(
        &self,
        index_node: TNode<Smi>,
        kind: ElementsKind,
        base_size: i32,
    ) -> TNode<IntPtrT> {
        // TODO(v8:9708): Remove IntPtrT variant in favor of UintPtrT.
        let mut element_size_shift = elements_kind_to_shift_size(kind);
        let element_size: i32 = 1i32.wrapping_shl(element_size_shift as u32);
        let mut index: isize = 0;
        let mut smi_index_node = self.reinterpret_cast::<Smi>(index_node.to_node_ptr());
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        element_size_shift = element_size_shift.wrapping_sub(smi_shift_bits);
        let mut smi_index = TaggedSmi::new();
        let constant_index = self.try_to_smi_constant(smi_index_node, smi_index.p());
        if constant_index {
            index = smi_index.value() as isize;
        } else {
            smi_index_node = self.normalize_smi_index(smi_index_node);
        }
        let intptr_index_node =
            self.bitcast_tagged_to_word_for_tag_and_smi_bits(TNode::from_t_node_smi(smi_index_node));
        if constant_index {
            return self
                .int_ptr_constant((base_size as isize).wrapping_add((element_size as isize).wrapping_mul(index)));
        }
        let shifted_index: TNode<IntPtrT> = if element_size_shift == 0 {
            intptr_index_node
        } else if element_size_shift > 0 {
            self.word_shl(
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(element_size_shift as isize)),
            )
        } else {
            self.word_sar(
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(element_size_shift.wrapping_neg() as isize)),
            )
        };
        self.int_ptr_add(
            self.int_ptr_constant(base_size as isize),
            self.signed_word_t(TNode::from_t_node_int_ptr_t(shifted_index)),
        )
    }

    pub unsafe fn element_offset_from_index_tagged_index(
        &self,
        index_node: TNode<TaggedIndex>,
        kind: ElementsKind,
        base_size: i32,
    ) -> TNode<IntPtrT> {
        // TODO(v8:9708): Remove IntPtrT variant in favor of UintPtrT.
        let mut element_size_shift = elements_kind_to_shift_size(kind);
        let element_size: i32 = 1i32.wrapping_shl(element_size_shift as u32);
        let mut index: isize = 0;
        let tagged_index_node = self.reinterpret_cast::<TaggedIndex>(index_node.to_node_ptr());
        element_size_shift = element_size_shift.wrapping_sub(SMI_TAG_SIZE);
        let intptr_index_node =
            self.bitcast_tagged_to_word_for_tag_and_smi_bits(TNode::from_t_node_tagged_index(tagged_index_node));
        let constant_index =
            self.try_to_int_ptr_constant_integral_t(TNode::from_t_node_int_ptr_t(intptr_index_node), index.p());
        if constant_index {
            return self
                .int_ptr_constant((base_size as isize).wrapping_add((element_size as isize).wrapping_mul(index)));
        }
        let shifted_index: TNode<IntPtrT> = if element_size_shift == 0 {
            intptr_index_node
        } else if element_size_shift > 0 {
            self.word_shl(
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(element_size_shift as isize)),
            )
        } else {
            self.word_sar(
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(element_size_shift.wrapping_neg() as isize)),
            )
        };
        self.int_ptr_add(
            self.int_ptr_constant(base_size as isize),
            self.signed_word_t(TNode::from_t_node_int_ptr_t(shifted_index)),
        )
    }

    pub unsafe fn store_element(
        &self,
        elements: TNode<FixedArrayBase>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
    ) {
        // DCHECK(!is_double_elements_kind(kind));
        if is_typed_array_elements_kind(kind) {
            self.store_element_typed_array_elements(elements, kind, index, value);
        } else if self.is_smi_elements_kind(kind) {
            let smi_value = cast!(self, value, Object, Smi);
            self.store_fixed_array_element_t_node(
                cast!(self, elements, FixedArrayBase, FixedArray),
                index,
                smi_value,
                0,
            );
        } else {
            self.store_fixed_array_element_t_node_object(
                cast!(self, elements, FixedArrayBase, FixedArray),
                index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
        }
    }

    pub unsafe fn store_element_float64_t(
        &self,
        elements: TNode<FixedArrayBase>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Float64T>,
    ) {
        // DCHECK(is_double_elements_kind(kind));
        self.store_fixed_double_array_element(
            cast!(self, elements, FixedArrayBase, FixedDoubleArray),
            index,
            value,
            CheckBounds::Always,
        );
    }

    pub unsafe fn build_fast_array_for_each_int_ptr_t(
        &self,
        mut array: TNode<Union3<FixedArray, PropertyArray, HeapObject>>,
        kind: ElementsKind,
        first_element_inclusive: TNode<IntPtrT>,
        last_element_exclusive: TNode<IntPtrT>,
        body: Ptr<function_34>,
        loop_unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        direction: ForEachDirection,
    ) {
        let mut first_val: isize = 0;
        let constant_first = self
            .try_to_int_ptr_constant_integral_t(TNode::from_t_node_int_ptr_t(first_element_inclusive), first_val.p());
        let mut last_val: isize = 0;
        let constent_last =
            self.try_to_int_ptr_constant_integral_t(TNode::from_t_node_int_ptr_t(last_element_exclusive), last_val.p());
        if constant_first && constent_last {
            let delta = last_val.wrapping_sub(first_val);
            // DCHECK_GE(delta, 0);
            if delta <= Self::ELEMENT_LOOP_UNROLL_THRESHOLD as isize {
                if matches!(direction, ForEachDirection::Forward) {
                    let mut i = first_val;
                    while i < last_val {
                        let index = self.int_ptr_constant(i);
                        let offset = self.element_offset_from_index(
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        body.call_2(TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array), offset);
                        i += 1;
                    }
                } else {
                    let mut i = last_val.wrapping_sub(1);
                    while i >= first_val {
                        let index = self.int_ptr_constant(i);
                        let offset = self.element_offset_from_index(
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        body.call_2(TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array), offset);
                        i = i.wrapping_sub(1);
                    }
                }
                return;
            }
        }
        let mut start = self.element_offset_from_index(
            first_element_inclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        let mut limit = self.element_offset_from_index(
            last_element_exclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut(start.p(), limit.p());
        }
        let increment: i32 = if self.is_double_elements_kind(kind) { DOUBLE_SIZE } else { TAGGED_SIZE };
        let start_2 = start;
        let limit_2 = limit;
        rt::object!(
            function<*const __policy_storage, *mut TNode<IntPtrT>>,
            t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<
                BuildFastArrayForEachClosure<IntPtrT>,
            >(BuildFastArrayForEachClosure::<IntPtrT> { body, array: array.p(), _of: PhantomData })
        );
        self.build_fast_loop(
            start_2,
            limit_2,
            t,
            if matches!(direction, ForEachDirection::Reverse) { increment.wrapping_neg() } else { increment },
            loop_unrolling_mode,
            if matches!(direction, ForEachDirection::Reverse) { IndexAdvanceMode::Pre } else { IndexAdvanceMode::Post },
        );
    }

    pub unsafe fn build_fast_array_for_each_smi(
        &self,
        mut array: TNode<Union3<FixedArray, PropertyArray, HeapObject>>,
        kind: ElementsKind,
        first_element_inclusive: TNode<Smi>,
        last_element_exclusive: TNode<Smi>,
        body: Ptr<function_34>,
        loop_unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        direction: ForEachDirection,
    ) {
        let mut first_val: isize = 0;
        let constant_first = self.try_to_int_ptr_constant(first_element_inclusive, first_val.p());
        let mut last_val: isize = 0;
        let constent_last = self.try_to_int_ptr_constant(last_element_exclusive, last_val.p());
        if constant_first && constent_last {
            let delta = last_val.wrapping_sub(first_val);
            // DCHECK_GE(delta, 0);
            if delta <= Self::ELEMENT_LOOP_UNROLL_THRESHOLD as isize {
                if matches!(direction, ForEachDirection::Forward) {
                    let mut i = first_val;
                    while i < last_val {
                        let index = self.int_ptr_constant(i);
                        let offset = self.element_offset_from_index(
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        body.call_2(TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array), offset);
                        i += 1;
                    }
                } else {
                    let mut i = last_val.wrapping_sub(1);
                    while i >= first_val {
                        let index = self.int_ptr_constant(i);
                        let offset = self.element_offset_from_index(
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        body.call_2(TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array), offset);
                        i = i.wrapping_sub(1);
                    }
                }
                return;
            }
        }
        let mut start = self.element_offset_from_index_smi(
            first_element_inclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        let mut limit = self.element_offset_from_index_smi(
            last_element_exclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut(start.p(), limit.p());
        }
        let increment: i32 = if self.is_double_elements_kind(kind) { DOUBLE_SIZE } else { TAGGED_SIZE };
        let start_2 = start;
        let limit_2 = limit;
        rt::object!(
            function<*const __policy_storage, *mut TNode<IntPtrT>>,
            t = function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct::<BuildFastArrayForEachClosure<Smi>>(
                BuildFastArrayForEachClosure::<Smi> { body, array: array.p(), _of: PhantomData }
            )
        );
        self.build_fast_loop(
            start_2,
            limit_2,
            t,
            if matches!(direction, ForEachDirection::Reverse) { increment.wrapping_neg() } else { increment },
            loop_unrolling_mode,
            if matches!(direction, ForEachDirection::Reverse) { IndexAdvanceMode::Pre } else { IndexAdvanceMode::Post },
        );
    }
}
