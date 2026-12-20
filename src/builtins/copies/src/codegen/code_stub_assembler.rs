// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/code-stub-assembler-inl.h, src/codegen/code-stub-assembler.cc, src/codegen/code-stub-assembler.h

use std::marker::PhantomData;
use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, SMI_SHIFT_SIZE, SMI_TAG_SIZE};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_2, function_34};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::utility::swap_mut;
use crate::opaque::{IsKnownTaggedPointerTag, LoopUnrollingModeTag};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::macros::implicit_cast;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1091_VALUE, SOURCE_LOCATION_IMPL_1155_VALUE, SOURCE_LOCATION_IMPL_1270_VALUE,
    SOURCE_LOCATION_IMPL_1344_VALUE, SOURCE_LOCATION_IMPL_1394_VALUE, SOURCE_LOCATION_IMPL_1449_VALUE,
    SOURCE_LOCATION_IMPL_1450_VALUE, SOURCE_LOCATION_IMPL_1467_VALUE, SOURCE_LOCATION_IMPL_1551_VALUE,
    SOURCE_LOCATION_IMPL_1673_VALUE, SOURCE_LOCATION_IMPL_1733_VALUE, SOURCE_LOCATION_IMPL_174_VALUE,
    SOURCE_LOCATION_IMPL_1771_VALUE, SOURCE_LOCATION_IMPL_1784_VALUE, SOURCE_LOCATION_IMPL_191_VALUE,
    SOURCE_LOCATION_IMPL_1931_VALUE, SOURCE_LOCATION_IMPL_1950_VALUE, SOURCE_LOCATION_IMPL_205_VALUE,
    SOURCE_LOCATION_IMPL_218_VALUE, SOURCE_LOCATION_IMPL_251_VALUE, SOURCE_LOCATION_IMPL_318_VALUE,
    SOURCE_LOCATION_IMPL_323_VALUE, SOURCE_LOCATION_IMPL_446_VALUE, SOURCE_LOCATION_IMPL_590_VALUE,
    SOURCE_LOCATION_IMPL_596_VALUE, SOURCE_LOCATION_IMPL_732_VALUE, SOURCE_LOCATION_IMPL_73_VALUE,
    SOURCE_LOCATION_IMPL_768_VALUE, SOURCE_LOCATION_IMPL_93_VALUE, SOURCE_LOCATION_IMPL_942_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    MACHINE_REPRESENTATION_OF_VALUE, MACHINE_TYPE_OF_VALUE, PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_UNION_2, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
};
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, BuildFastArrayForEachClosure, CodeStubAssembler, FastCloneJSObjectClosure, FeedbackValues,
    ForEachDirection, HoleConversionMode, IndexAdvanceMode, extract_fixed_array_flag,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Float64T, IntPtrT, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf, MachineTypeOfObject,
    MachineTypeOfSmi, MachineTypeOfUnion, PHI_MACHINE_REPRESENTATION_OF_OBJECT, RawPtrT, TNode, Uint32T, UintPtrT,
    Word32T, WordT,
};
use crate::src::common::globals::{
    BinaryOperationFeedbackType, BranchHint, ConvertReceiverMode, DOUBLE_SIZE, GotoHint, TAGGED_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerExceptionHandlerLabel, CodeAssemblerLabel,
    CodeAssemblerLabelType, CodeAssemblerVariable, MessageWithSourceLocation, ScopedExceptionHandler,
    TypedCodeAssemblerVariable, cast, cast_3, needs_bounds_check,
};
use crate::src::copies::base::logging::cmp_le_impl_isize;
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
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::offset_of;

impl CodeStubAssembler {
    #[inline]
    pub unsafe fn construct_with_target_context(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSReceiver> {
        cast!(
            this as *mut CodeAssembler,
            CodeAssembler::construct_js(
                this as *mut CodeAssembler,
                builtin::Construct,
                context,
                TNode::from_t_node_js_receiver(target),
                TNode::from_t_node_js_receiver(new_target)
            ),
            JSReceiver
        )
    }

    #[inline]
    pub unsafe fn construct_with_target_js_any_js_any(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        cast!(
            this as *mut CodeAssembler,
            CodeAssembler::construct_js_with_3_args(
                this as *mut CodeAssembler,
                builtin::Construct,
                context,
                TNode::from_t_node_js_receiver(target),
                TNode::from_t_node_js_receiver(new_target),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_3))
            ),
            JSReceiver
        )
    }

    #[inline]
    pub unsafe fn construct_with_target_js_any_context(
        this: *mut Self,
        context: TNode<Context>,
        target: TNode<JSReceiver>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        cast!(
            this as *mut CodeAssembler,
            CodeAssembler::construct_js_with_2_args(
                this as *mut CodeAssembler,
                builtin::Construct,
                context,
                TNode::from_t_node_js_receiver(target),
                TNode::from_t_node_js_receiver(new_target),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args)),
                implicit_cast(TNode::<Object>::from_t_node_js_any(args_2))
            ),
            JSReceiver
        )
    }

    #[inline]
    pub unsafe fn construct_context_2(
        this: *mut Self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSReceiver> {
        Self::construct_with_target_context(this, context, new_target, new_target)
    }

    #[inline]
    pub unsafe fn construct_context_js_any(
        this: *mut Self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        Self::construct_with_target_js_any_js_any(this, context, new_target, new_target, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn construct_context_context(
        this: *mut Self,
        context: TNode<Context>,
        new_target: TNode<JSReceiver>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSReceiver> {
        Self::construct_with_target_js_any_context(this, context, new_target, new_target, args, args_2)
    }

    /// Check if lower_limit <= value <= higher_limit.
    #[inline]
    pub unsafe fn is_in_range_u32(
        this: *mut Self,
        value: TNode<Word32T>,
        lower_limit: u32,
        higher_limit: u32,
    ) -> TNode<BoolT> {
        // DCHECK_LE(lower_limit, higher_limit);
        if lower_limit == 0 {
            return CodeAssembler::uint32_less_than_or_equal(
                this as *mut CodeAssembler,
                value,
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    higher_limit as i32,
                )),
            );
        }
        CodeAssembler::uint32_less_than_or_equal(
            this as *mut CodeAssembler,
            CodeAssembler::int32_sub_word32_t(
                this as *mut CodeAssembler,
                value,
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    lower_limit as i32,
                )),
            ),
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                higher_limit.wrapping_sub(lower_limit) as i32,
            )),
        )
    }

    #[inline]
    pub unsafe fn is_in_range_elements_kind(
        this: *mut Self,
        value: TNode<Word32T>,
        lower_limit: ElementsKind,
        higher_limit: ElementsKind,
    ) -> TNode<BoolT> {
        // DCHECK_LE(lower_limit, higher_limit);
        if matches!(lower_limit, ElementsKind::PACKED_SMI_ELEMENTS) {
            return CodeAssembler::uint32_less_than_or_equal(
                this as *mut CodeAssembler,
                value,
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    higher_limit as i32,
                )),
            );
        }
        CodeAssembler::uint32_less_than_or_equal(
            this as *mut CodeAssembler,
            CodeAssembler::int32_sub_word32_t(
                this as *mut CodeAssembler,
                value,
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    lower_limit as i32,
                )),
            ),
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                higher_limit as i32 - lower_limit as i32,
            )),
        )
    }

    #[inline]
    pub unsafe fn is_in_range_instance_type(
        this: *mut Self,
        value: TNode<Word32T>,
        lower_limit: InstanceType,
        higher_limit: InstanceType,
    ) -> TNode<BoolT> {
        // DCHECK_LE(lower_limit, higher_limit);
        if lower_limit == 0 {
            return CodeAssembler::uint32_less_than_or_equal(
                this as *mut CodeAssembler,
                value,
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    higher_limit as i32,
                )),
            );
        }
        CodeAssembler::uint32_less_than_or_equal(
            this as *mut CodeAssembler,
            CodeAssembler::int32_sub_word32_t(
                this as *mut CodeAssembler,
                value,
                TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                    this as *mut CodeAssembler,
                    lower_limit as i32,
                )),
            ),
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                higher_limit as i32 - lower_limit as i32,
            )),
        )
    }

    #[inline]
    pub unsafe fn bind_code_assembler_exception_handler_label(
        this: *mut Self,
        label: *mut CodeAssemblerExceptionHandlerLabel,
        phis: *mut TNode<JSAny>,
    ) {
        CodeAssembler::bind_code_assembler_exception_handler_label(this as *mut CodeAssembler, label, phis);
    }

    #[inline]
    pub unsafe fn load_protected_pointer_field_heap_object(
        this: *mut Self,
        object: TNode<TrustedObject>,
        offset: i32,
    ) -> TNode<HeapObject> {
        CodeAssemblerCheckedNode::to_t_node(&mut CodeAssembler::cast(
            this as *mut CodeAssembler,
            CodeAssembler::load_protected_pointer_from_object(
                this as *mut CodeAssembler,
                TNode::<Object>::from_t_node_trusted_object(object),
                CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    offset.wrapping_sub(HEAP_OBJECT_TAG) as isize,
                ),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Load a field from an object on the heap.
    #[inline]
    pub unsafe fn load_object_field_as_map(this: *mut Self, object: TNode<HeapObject>, offset: i32) -> TNode<Map> {
        let mut machine_type = MACHINE_TYPE_OF_VALUE;
        let raw_offset =
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, offset.wrapping_sub(HEAP_OBJECT_TAG) as isize);
        // Load a tagged field.
        // If this is potentially loading a map, we need to check the offset.
        if offset as usize == offset_of!(HeapObject, map) {
            machine_type = MachineType::MapInHeader();
        }
        cast_3!(
            this as *mut CodeAssembler,
            CodeAssembler::load_from_object(
                this as *mut CodeAssembler,
                machine_type,
                TNode::from_t_node_heap_object(object),
                raw_offset
            ),
            Map
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_closure_feedback_cell_array(
        this: *mut Self,
        array: TNode<ClosureFeedbackCellArray>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint32_t(Self::load_object_field_as_2::<Uint32T>(
                    this,
                    TNode::from_t_node_closure_feedback_cell_array(array),
                    offset_of!(ClosureFeedbackCellArray, base.base.length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_regexp_match_info(
        this: *mut Self,
        array: TNode<RegExpMatchInfo>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint32_t(Self::load_object_field_as_2::<Uint32T>(
                    this,
                    TNode::from_t_node_regexp_match_info(array),
                    offset_of!(RegExpMatchInfo, base.base.length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_script_context_table(
        this: *mut Self,
        array: TNode<ScriptContextTable>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint32_t(Self::load_object_field_as_2::<Uint32T>(
                    this,
                    TNode::from_t_node_script_context_table(array),
                    offset_of!(ScriptContextTable, length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn load_word_array_length_trusted_fixed_array(
        this: *mut Self,
        array: TNode<TrustedFixedArray>,
    ) -> TNode<IntPtrT> {
        CodeAssembler::signed_word_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                this as *mut CodeAssembler,
                TNode::from_t_node_uint32_t(Self::load_object_field_as_2::<Uint32T>(
                    this,
                    TNode::from_t_node_trusted_fixed_array(array),
                    offset_of!(TrustedFixedArray, base.base.length) as i32,
                )),
            )),
        )
    }

    #[inline]
    pub unsafe fn unsafe_store_array_element(
        this: *mut Self,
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
            Self::unsafe_store_object_field_no_write_barrier(
                this,
                TNode::from_t_node_regexp_match_info(object),
                offset,
                TNode::from_t_node_smi(value),
            );
        } else if matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            Self::store_object_field_no_write_barrier_i32::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                this,
                TNode::from_t_node_regexp_match_info(object),
                offset,
                value,
            );
        } else if matches!(barrier_mode, WriteBarrierMode::UPDATE_WRITE_BARRIER) {
            Self::store_object_field(this, TNode::from_t_node_regexp_match_info(object), offset, value);
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn unsafe_store_array_element_array_list(
        this: *mut Self,
        object: TNode<ArrayList>,
        index: TNode<Uint32T>,
        value: TNode<Object>,
        barrier_mode: WriteBarrierMode,
    ) {
        // DCHECK(barrier_mode == SKIP_WRITE_BARRIER || barrier_mode == UPDATE_WRITE_BARRIER);
        // TODO(jgruber): This is just a barebones implementation taken from
        // store_fixed_array_or_property_array_element. We can make it more robust and
        // generic if needed.
        let offset = Self::element_offset_from_index(
            this,
            CodeAssembler::change_uint32_to_word(this as *mut CodeAssembler, TNode::from_t_node_uint32_t(index)),
            ElementsKind::PACKED_ELEMENTS,
            ArrayList::offset_of_data_start(),
        );
        if matches!(barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            Self::store_object_field_no_write_barrier::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                this,
                TNode::from_t_node_array_list(object),
                offset,
                value,
            );
        } else if matches!(barrier_mode, WriteBarrierMode::UPDATE_WRITE_BARRIER) {
            Self::store_object_field_int_ptr_t_object(this, TNode::from_t_node_array_list(object), offset, value);
        } else {
            unreachable!();
        }
    }

    #[inline]
    pub unsafe fn fill_fixed_array_with_value(
        this: *mut Self,
        kind: ElementsKind,
        array: TNode<FixedArray>,
        from_index: TNode<IntPtrT>,
        to_index: TNode<IntPtrT>,
        value_root_index: RootIndex,
    ) {
        Self::fill_fixed_array_with_value_fixed_array_base(
            this,
            kind,
            CodeAssembler::unchecked_cast_t_node::<FixedArrayBase, _>(this as *mut CodeAssembler, array),
            from_index,
            to_index,
            value_root_index,
        );
    }

    /// Copies all elements from |from_array| of |length| size to
    /// |to_array| of the same size respecting the elements kind.
    #[inline]
    pub unsafe fn copy_fixed_array_elements(
        this: *mut Self,
        kind: ElementsKind,
        from_array: TNode<FixedArrayBase>,
        to_array: TNode<FixedArrayBase>,
        length: TNode<IntPtrT>,
        barrier_mode: WriteBarrierMode,
    ) {
        Self::copy_fixed_array_elements_elements_kind_first_element(
            this,
            kind,
            from_array,
            kind,
            to_array,
            Self::int_ptr_or_smi_constant_int_ptr_t(this, 0),
            length,
            length,
            barrier_mode,
            HoleConversionMode::DontConvert,
            ptr::null_mut(),
        );
    }

    /// Copies |element_count| elements from |from_array| starting from element
    /// zero to |to_array| of |capacity| size respecting both array's elements
    /// kinds.
    #[inline]
    pub unsafe fn copy_fixed_array_elements_elements_kind(
        this: *mut Self,
        from_kind: ElementsKind,
        from_array: TNode<FixedArrayBase>,
        to_kind: ElementsKind,
        to_array: TNode<FixedArrayBase>,
        element_count: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        barrier_mode: WriteBarrierMode,
    ) {
        Self::copy_fixed_array_elements_elements_kind_first_element(
            this,
            from_kind,
            from_array,
            to_kind,
            to_array,
            Self::int_ptr_or_smi_constant_int_ptr_t(this, 0),
            element_count,
            capacity,
            barrier_mode,
            HoleConversionMode::DontConvert,
            ptr::null_mut(),
        );
    }

    /// Returns a node that contains a decoded (unsigned!) value of a bit
    /// field |BitField| in |word32|. Returns result as an uint32 node.
    #[inline]
    pub unsafe fn decode_word32_elements_kind(this: *mut Self, word32: TNode<Word32T>) -> TNode<Uint32T> {
        Self::decode_word32_with_shift(
            this,
            word32,
            BIT_FIELD_SHIFT_2 as u32,
            BitField::<ElementsKind, 2, 6, u8>::MASK_ELEMENTS_KIND as u32,
        )
    }

    /// Returns a node that contains a decoded (unsigned!) value of a bit
    /// field |BitField| in |word|. Returns result as a word-size node.
    #[inline]
    pub unsafe fn decode_word_i32(this: *mut Self, word: TNode<WordT>) -> TNode<UintPtrT> {
        Self::decode_word_with_shift(this, word, BIT_FIELD_SHIFT_0 as u32, BitField::<i32, 0, 5, u8>::MASK_I32 as usize)
    }

    /// Returns a node that contains the updated values of a |BitField|.
    #[inline]
    pub unsafe fn update_word32(
        this: *mut Self,
        word: TNode<Word32T>,
        value: TNode<Uint32T>,
        starts_as_zero: bool,
    ) -> TNode<Word32T> {
        Self::update_word32_u32(
            this,
            word,
            value,
            BIT_FIELD_SHIFT_0 as u32,
            BitField::<bool, 0, 1, u8>::MASK_BOOL as u32,
            starts_as_zero,
        )
    }

    /// Returns a node that contains the updated values of a |BitField|.
    #[inline]
    pub unsafe fn update_word(
        this: *mut Self,
        word: TNode<WordT>,
        value: TNode<UintPtrT>,
        starts_as_zero: bool,
    ) -> TNode<WordT> {
        Self::update_word_u32(
            this,
            word,
            value,
            BIT_FIELD_SHIFT_0 as u32,
            <BitField<ElementsKind, 0, 6>>::MASK_ELEMENTS_KIND as usize,
            starts_as_zero,
        )
    }

    /// Returns true if the bit field |BitField| in |word32| is equal to a given
    /// constant |value|. Avoids a shift compared to using decode_word32.
    #[inline]
    pub unsafe fn is_equal_in_word32_hash_field_type(
        this: *mut Self,
        word32: TNode<Word32T>,
        value: HashFieldType,
    ) -> TNode<BoolT> {
        let masked_word32 = CodeAssembler::word32_and_2_word32_ts(
            this as *mut CodeAssembler,
            word32,
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                <BitField<HashFieldType, 0, 2>>::MASK_HASH_FIELD_TYPE as i32,
            )),
        );
        CodeAssembler::word32_equal_word32_t(
            this as *mut CodeAssembler,
            masked_word32,
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(
                this as *mut CodeAssembler,
                <BitField<HashFieldType, 0, 2>>::encode(value) as i32,
            )),
        )
    }

    /// Checks if multiple values of non-overlapping bitfields are both set.
    #[inline]
    pub unsafe fn are_equal_in_word32(
        this: *mut Self,
        word32: TNode<Word32T>,
        values: PropertyKind,
        values_2: PropertyLocation,
    ) -> TNode<BoolT> {
        let combined_mask = <BitField<PropertyKind, 0, 1>>::MASK_PROPERTY_KIND
            | <BitField<PropertyLocation, 5, 1>>::MASK_PROPERTY_LOCATION;
        let combined_encoded_values =
            <BitField<PropertyKind, 0, 1>>::encode(values) | <BitField<PropertyLocation, 5, 1>>::encode(values_2);
        let combined_masked_word32 = CodeAssembler::word32_and_2_word32_ts(
            this as *mut CodeAssembler,
            word32,
            TNode::from_t_node_int32_t(CodeAssembler::int32_constant(this as *mut CodeAssembler, combined_mask as i32)),
        );
        let combined_value = CodeAssembler::int32_constant(this as *mut CodeAssembler, combined_encoded_values as i32);
        CodeAssembler::word32_equal_word32_t(
            this as *mut CodeAssembler,
            combined_masked_word32,
            TNode::from_t_node_int32_t(combined_value),
        )
    }

    /// Returns true if the bit field |BitField| in |word32| is not equal to a
    /// given constant |value|. Avoids a shift compared to using decode_word32.
    #[inline]
    pub unsafe fn is_not_equal_in_word32(
        this: *mut Self,
        word32: TNode<Word32T>,
        value: HashFieldType,
    ) -> TNode<BoolT> {
        CodeAssembler::word32_binary_not(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::is_equal_in_word32_hash_field_type(this, word32, value)),
        )
    }

    /// Returns true if any of the |T|'s bits in given |word| are set.
    #[inline]
    pub unsafe fn is_set_word(this: *mut Self, word: TNode<WordT>) -> TNode<BoolT> {
        Self::is_set_word_with_mask(this, word, <BitField<bool, 4, 1>>::MASK_BOOL)
    }

    #[inline]
    pub unsafe fn decrement(this: *mut Self, variable: *mut TypedCodeAssemblerVariable<Smi>, value: i32) {
        Self::increment(this, variable, value.wrapping_neg());
    }

    #[inline]
    pub unsafe fn set_number_of_elements(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        num_elements_smi: TNode<Smi>,
    ) {
        // Not supposed to be used for SwissNameDictionary.
        Self::store_fixed_array_element_object(
            this,
            TNode::from_t_node_name_dictionary(dictionary),
            HashTableBase::NUMBER_OF_ELEMENTS_INDEX,
            TNode::from_t_node_smi(num_elements_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn get_number_of_deleted_elements(this: *mut Self, dictionary: TNode<NameDictionary>) -> TNode<Smi> {
        // Not supposed to be used for SwissNameDictionary.
        cast!(
            this as *mut CodeAssembler,
            Self::load_fixed_array_element(
                this,
                TNode::from_t_node_name_dictionary(dictionary),
                HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
                0
            ),
            Smi
        )
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        num_deleted_smi: TNode<Smi>,
    ) {
        // Not supposed to be used for SwissNameDictionary.
        Self::store_fixed_array_element_object(
            this,
            TNode::from_t_node_name_dictionary(dictionary),
            HashTableBase::NUMBER_OF_DELETED_ELEMENTS_INDEX,
            TNode::from_t_node_smi(num_deleted_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn get_next_enumeration_index(this: *mut Self, dictionary: TNode<NameDictionary>) -> TNode<Smi> {
        cast!(
            this as *mut CodeAssembler,
            Self::load_fixed_array_element(
                this,
                TNode::from_t_node_name_dictionary(dictionary),
                NEXT_ENUMERATION_INDEX_INDEX,
                0
            ),
            Smi
        )
    }

    #[inline]
    pub unsafe fn set_next_enumeration_index(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        next_enum_index_smi: TNode<Smi>,
    ) {
        Self::store_fixed_array_element_object(
            this,
            TNode::from_t_node_name_dictionary(dictionary),
            NEXT_ENUMERATION_INDEX_INDEX,
            TNode::from_t_node_smi(next_enum_index_smi),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            CheckBounds::Always,
        );
    }

    #[inline]
    pub unsafe fn build_fast_loop_typed_code_assembler_variable(
        this: *mut Self,
        var_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
        start_index: TNode<IntPtrT>,
        end_index: TNode<IntPtrT>,
        body: *const function<*const __policy_storage, *mut TNode<IntPtrT>>,
        increment: i32,
        unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        advance_mode: IndexAdvanceMode,
    ) {
        Self::build_fast_loop_code_assembler_variable_list_typed_code_assembler_variable(
            this,
            &CodeAssemblerVariableList::with_size_usize_zone(0, CodeAssembler::zone(this as *const CodeAssembler)),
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
        this: *mut Self,
        start_index: TNode<IntPtrT>,
        end_index: TNode<IntPtrT>,
        body: *const function<*const __policy_storage, *mut TNode<IntPtrT>>,
        increment: i32,
        unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        advance_mode: IndexAdvanceMode,
    ) {
        Self::build_fast_loop_code_assembler_variable_list::<_, { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 }>(
            this,
            &CodeAssemblerVariableList::with_size_usize_zone(0, CodeAssembler::zone(this as *const CodeAssembler)),
            start_index,
            end_index,
            body,
            increment,
            unrolling_mode,
            advance_mode,
        );
    }

    #[inline]
    pub unsafe fn offset_of_element_at(this: *mut Self, index: TNode<Smi>) -> TNode<IntPtrT> {
        Self::element_offset_from_index_smi(
            this,
            index,
            ElementsKind::PACKED_ELEMENTS,
            RegExpMatchInfo::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG),
        )
    }

    #[inline]
    pub unsafe fn make_type_error_message_template(
        this: *mut Self,
        message: MessageTemplate,
        context: TNode<Context>,
    ) -> TNode<HeapObject> {
        cast!(
            this as *mut CodeAssembler,
            CodeAssembler::call_runtime_with_arg_2::<Object, _>(
                this as *mut CodeAssembler,
                FunctionId::NewTypeError,
                TNode::from_t_node_context(context),
                CodeAssembler::smi_constant_message_template(this as *mut CodeAssembler, message)
            ),
            HeapObject
        )
    }

    #[inline]
    pub unsafe fn make_type_error_string(
        this: *mut Self,
        message: MessageTemplate,
        context: TNode<Context>,
        args: TNode<String>,
        args_2: TNode<Object>,
    ) -> TNode<HeapObject> {
        cast!(
            this as *mut CodeAssembler,
            CodeAssembler::call_runtime_function_id_t_node(
                this as *mut CodeAssembler,
                FunctionId::NewTypeError,
                TNode::from_t_node_context(context),
                CodeAssembler::smi_constant_message_template(this as *mut CodeAssembler, message),
                args,
                args_2
            ),
            HeapObject
        )
    }

    #[inline]
    pub unsafe fn make_type_error_js_any(
        this: *mut Self,
        message: MessageTemplate,
        context: TNode<Context>,
        args: TNode<JSAny>,
    ) -> TNode<HeapObject> {
        cast!(
            this as *mut CodeAssembler,
            CodeAssembler::call_runtime_with_2_args_2::<Object, _, _>(
                this as *mut CodeAssembler,
                FunctionId::NewTypeError,
                TNode::from_t_node_context(context),
                CodeAssembler::smi_constant_message_template(this as *mut CodeAssembler, message),
                args
            ),
            HeapObject
        )
    }

    // Include the non-inl header before the rest of the headers.

    /// The following Call wrappers call an object according to the semantics that
    /// one finds in the ECMAScript spec, operating on a Callable (e.g. a
    /// JSFunction or proxy) rather than an InstructionStream object.
    #[inline]
    pub unsafe fn call_convert_receiver_mode_object_context(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<Object>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
            || CodeAssembler::is_null_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return CodeAssembler::call_js(
                this as *mut CodeAssembler,
                Builtins::Call(ConvertReceiverMode::NullOrUndefined),
                context,
                callable,
                receiver,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js(this as *mut CodeAssembler, Builtins::Call(mode), context, callable, receiver)
    }

    #[inline]
    pub unsafe fn call_convert_receiver_mode_js_any(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSAny>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<JSAny>,
        args_2: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
            || CodeAssembler::is_null_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return CodeAssembler::call_js_with_2_args(
                this as *mut CodeAssembler,
                Builtins::Call(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::from_t_node_js_any(callable),
                receiver,
                args,
                args_2,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js_with_2_args(
            this as *mut CodeAssembler,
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
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<Object>,
        receiver: TNode<JSReceiver>,
    ) -> TNode<JSAny> {
        Self::call_convert_receiver_mode_object_context(
            this,
            context,
            callable,
            ConvertReceiverMode::NotNullOrUndefined,
            TNode::from_t_node_js_receiver(receiver),
        )
    }

    #[inline]
    pub unsafe fn call_js_any(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSAny>,
        receiver: TNode<JSReceiver>,
    ) -> TNode<JSAny> {
        Self::call_convert_receiver_mode(
            this,
            context,
            callable,
            ConvertReceiverMode::NotNullOrUndefined,
            TNode::from_t_node_js_receiver(receiver),
        )
    }

    #[inline]
    pub unsafe fn call_js_any_object(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<Object>,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        Self::call_convert_receiver_mode_object_context(this, context, callable, ConvertReceiverMode::Any, receiver)
    }

    #[inline]
    pub unsafe fn call_function_context(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
            || CodeAssembler::is_null_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return CodeAssembler::call_js(
                this as *mut CodeAssembler,
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::from_t_node_js_function(callable),
                receiver,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js(
            this as *mut CodeAssembler,
            Builtins::CallFunction(mode),
            context,
            TNode::from_t_node_js_function(callable),
            receiver,
        )
    }

    #[inline]
    pub unsafe fn call_function_object(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<Object>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
            || CodeAssembler::is_null_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return CodeAssembler::call_js_with_arg(
                this as *mut CodeAssembler,
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::from_t_node_js_function(callable),
                receiver,
                args,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js_with_arg(
            this as *mut CodeAssembler,
            Builtins::CallFunction(mode),
            context,
            TNode::from_t_node_js_function(callable),
            receiver,
            args,
        )
    }

    #[inline]
    pub unsafe fn call_function_js_any(
        this: *mut Self,
        context: TNode<Context>,
        callable: TNode<JSFunction>,
        mode: ConvertReceiverMode,
        receiver: TNode<JSAny>,
        args: TNode<JSAny>,
        args_2: TNode<Name>,
        args_3: TNode<JSAny>,
    ) -> TNode<JSAny> {
        if CodeAssembler::is_undefined_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
            || CodeAssembler::is_null_constant(this as *mut CodeAssembler, TNode::from_t_node_js_any(receiver))
        {
            // DCHECK_NE(mode, ConvertReceiverMode::NotNullOrUndefined);
            return CodeAssembler::call_js_with_3_args(
                this as *mut CodeAssembler,
                Builtins::CallFunction(ConvertReceiverMode::NullOrUndefined),
                context,
                TNode::from_t_node_js_function(callable),
                receiver,
                args,
                args_2,
                args_3,
            );
        }
        Self::d_check_receiver(this, mode, receiver);
        CodeAssembler::call_js_with_3_args(
            this as *mut CodeAssembler,
            Builtins::CallFunction(mode),
            context,
            TNode::from_t_node_js_function(callable),
            receiver,
            args,
            args_2,
            args_3,
        )
    }

    pub unsafe fn fast_clone_js_object(
        this: *mut Self,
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
            done_copy_properties =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_copy_elements =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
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
                        Self::empty_fixed_array_constant(this)
                    ),
                    this as *mut CodeAssembler
                )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements = TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(
                TNode::from_t_node_read_only(Self::empty_fixed_array_constant(this)),
                this as *mut CodeAssembler
            )
        );
        // Copy the PropertyArray backing store. The source PropertyArray
        // must be either an Smi, or a PropertyArray.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1931_VALUE.p() }),
            ),
        );
        let source_properties =
            Self::load_object_field(this, object, offset_of!(JSObject, base.properties_or_hash) as i32);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::tagged_is_smi(this, TNode::from_t_node_object(source_properties))),
            done_copy_properties,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::is_empty_fixed_array(
                this,
                source_properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_73_VALUE.p() }),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        // This fastcase requires that the source object has fast properties.
        let source_property_array = cast!(this as *mut CodeAssembler, source_properties, PropertyArray);
        let length = Self::load_property_array_length(this, source_property_array);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                this as *mut CodeAssembler,
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        let property_array = Self::allocate_property_array(this, length);
        Self::fill_property_array_with_undefined(
            this,
            property_array,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
            length,
        );
        Self::copy_property_array_values(
            this,
            TNode::from_t_node_property_array(source_property_array),
            property_array,
            length,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            StrongAlias::new(false),
        );
        TypedCodeAssemblerVariable::assign(
            var_properties,
            TNode::<Union<FixedArray, PropertyArray>>::from_t_node_property_array(property_array),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_properties);
        Self::bind(this, done_copy_properties);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning elements".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_942_VALUE.p() }),
            ),
        );
        let source_elements = Self::load_elements(this, cast!(this as *mut CodeAssembler, object, JSObject));
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::tagged_equal(
                this,
                TNode::from_t_node_fixed_array_base(source_elements),
                TNode::from_t_node_fixed_array_read_only(Self::empty_fixed_array_constant(this)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1771_VALUE.p() }),
            )),
            done_copy_elements,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::assign(
            var_elements,
            cast!(
                this as *mut CodeAssembler,
                Self::clone_fixed_array(
                    this,
                    source_elements,
                    Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW)
                ),
                FixedArray
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_elements);
        Self::bind(this, done_copy_elements);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initialize the target object".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_174_VALUE.p() }),
            ),
        );
        let mut target: TNode<JSReceiver> = materialize_target(
            target_map,
            TypedCodeAssemblerVariable::value(var_properties),
            TypedCodeAssemblerVariable::value(var_elements),
        );
        // 1) Initialize unused in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initializing unused in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1270_VALUE.p() }),
            ),
        );
        let target_used_payload_end =
            Self::times_tagged_size(this, Self::map_used_instance_size_in_words(this, target_map));
        let target_payload_end = Self::times_tagged_size(this, Self::load_map_instance_size_in_words(this, target_map));
        Self::initialize_fields_with_root(
            this,
            TNode::from_t_node_js_receiver(target),
            target_used_payload_end,
            target_payload_end,
            RootIndex::UndefinedValue,
        );
        // 2) Copy all used in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: copying used in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1784_VALUE.p() }),
            ),
        );
        let source_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, source_map));
        let target_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, target_map));
        let mut field_offset_difference =
            CodeAssembler::int_ptr_sub(this as *mut CodeAssembler, source_payload_start, target_payload_start);
        rt::object!(
            done_copy_used =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let emit_copy_loop = {
            let field_offset_difference = &raw mut field_offset_difference;
            let object = &raw mut object;
            let target = &raw mut target;
            move |mut write_barrier: bool| {
                if write_barrier {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties with write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1344_VALUE.p() }),
                        ),
                    );
                } else {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties without write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1091_VALUE.p() }),
                        ),
                    );
                }
                {
                    rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct(
                        t.p(),
                        FastCloneJSObjectClosure {
                            this_: this,
                            field_offset_difference,
                            write_barrier: &raw mut write_barrier,
                            object,
                            target,
                        },
                    );
                    Self::build_fast_loop(
                        this,
                        target_payload_start,
                        target_used_payload_end,
                        t.live(),
                        TAGGED_SIZE,
                        Self::LOOP_UNROLLING,
                        IndexAdvanceMode::Post,
                    );
                }
            }
        };
        if !target_is_new {
            rt::object!(
                if_no_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_needs_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            Self::try_skip_write_barrier(this, TNode::from_t_node_js_receiver(target), if_needs_write_barrier);
            CodeAssembler::goto(this as *mut CodeAssembler, if_no_write_barrier);
            Self::bind(this, if_needs_write_barrier);
            emit_copy_loop(true);
            CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
            Self::bind(this, if_no_write_barrier);
        }
        emit_copy_loop(false);
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
        Self::bind(this, done_copy_used);
        // 3) Duplicate heap number boxes if needed.
        // We need to go through the {object} again here and properly clone
        // them. We use a second loop here to ensure that the GC (and heap
        // verifier) always sees properly initialized objects, i.e. never
        // hits undefined values in double fields.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning heap numbers".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_446_VALUE.p() }),
            ),
        );
        {
            rt::temp!(t, ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::construct(t.p(), CodeAssembler::state(this as *mut CodeAssembler));
            ConstructorBuiltinsAssembler::copy_mutable_heap_numbers_in_object(
                t.live(),
                TNode::from_t_node_js_receiver(target),
                target_payload_start,
                target_used_payload_end,
            );
        }
        TNode::from_t_node_js_receiver(target)
    }

    pub unsafe fn fast_clone_js_object_2(
        this: *mut Self,
        mut object: TNode<HeapObject>,
        source_map: TNode<Map>,
        target_map: TNode<Map>,
        materialize_target: impl Fn(TNode<Map>, TNode<HeapObject>, TNode<FixedArray>) -> TNode<JSObject> + Copy,
        target_is_new: bool,
    ) -> TNode<Object> {
        rt::object!(
            done_copy_properties =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_copy_elements =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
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
                        Self::empty_fixed_array_constant(this)
                    ),
                    this as *mut CodeAssembler
                )
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements = TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(
                TNode::from_t_node_read_only(Self::empty_fixed_array_constant(this)),
                this as *mut CodeAssembler
            )
        );
        // Copy the PropertyArray backing store. The source PropertyArray
        // must be either an Smi, or a PropertyArray.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_590_VALUE.p() }),
            ),
        );
        let source_properties =
            Self::load_object_field(this, object, offset_of!(JSObject, base.properties_or_hash) as i32);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::tagged_is_smi(this, TNode::from_t_node_object(source_properties))),
            done_copy_properties,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::is_empty_fixed_array(
                this,
                source_properties,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_318_VALUE.p() }),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        // This fastcase requires that the source object has fast properties.
        let source_property_array = cast!(this as *mut CodeAssembler, source_properties, PropertyArray);
        let length = Self::load_property_array_length(this, source_property_array);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(CodeAssembler::int_ptr_equal(
                this as *mut CodeAssembler,
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0)),
            )),
            done_copy_properties,
            GotoHint::None,
        );
        let property_array = Self::allocate_property_array(this, length);
        Self::fill_property_array_with_undefined(
            this,
            property_array,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
            length,
        );
        Self::copy_property_array_values(
            this,
            TNode::from_t_node_property_array(source_property_array),
            property_array,
            length,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            StrongAlias::new(false),
        );
        TypedCodeAssemblerVariable::assign(
            var_properties,
            TNode::<Union<FixedArray, PropertyArray>>::from_t_node_property_array(property_array),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_properties);
        Self::bind(this, done_copy_properties);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning elements".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_768_VALUE.p() }),
            ),
        );
        let source_elements = Self::load_elements(this, cast!(this as *mut CodeAssembler, object, JSObject));
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::tagged_equal(
                this,
                TNode::from_t_node_fixed_array_base(source_elements),
                TNode::from_t_node_fixed_array_read_only(Self::empty_fixed_array_constant(this)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1467_VALUE.p() }),
            )),
            done_copy_elements,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::assign(
            var_elements,
            cast!(
                this as *mut CodeAssembler,
                Self::clone_fixed_array(
                    this,
                    source_elements,
                    Flags::from_flag(extract_fixed_array_flag::ALL_FIXED_ARRAYS_DONT_COPY_COW)
                ),
                FixedArray
            ),
        );
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_elements);
        Self::bind(this, done_copy_elements);
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initialize the target object".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_205_VALUE.p() }),
            ),
        );
        let mut target = TNode::<JSReceiver>::from_t_node_js_object(materialize_target(
            target_map,
            TNode::<HeapObject>::from_t_node_fixed_array_union_fixed_array(TypedCodeAssemblerVariable::value(
                var_properties,
            )),
            TypedCodeAssemblerVariable::value(var_elements),
        ));
        // 1) Initialize unused in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: initializing unused in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_93_VALUE.p() }),
            ),
        );
        let target_used_payload_end =
            Self::times_tagged_size(this, Self::map_used_instance_size_in_words(this, target_map));
        let target_payload_end = Self::times_tagged_size(this, Self::load_map_instance_size_in_words(this, target_map));
        Self::initialize_fields_with_root(
            this,
            TNode::from_t_node_js_receiver(target),
            target_used_payload_end,
            target_payload_end,
            RootIndex::UndefinedValue,
        );
        // 2) Copy all used in-object properties.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: copying used in-object properties".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_323_VALUE.p() }),
            ),
        );
        let source_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, source_map));
        let target_payload_start =
            Self::times_tagged_size(this, Self::load_map_inobject_properties_start_in_words(this, target_map));
        let mut field_offset_difference =
            CodeAssembler::int_ptr_sub(this as *mut CodeAssembler, source_payload_start, target_payload_start);
        rt::object!(
            done_copy_used =
                CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
        );
        let emit_copy_loop = {
            let field_offset_difference = &raw mut field_offset_difference;
            let object = &raw mut object;
            let target = &raw mut target;
            move |mut write_barrier: bool| {
                if write_barrier {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties with write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1394_VALUE.p() }),
                        ),
                    );
                } else {
                    CodeAssembler::comment_message_with_source_location(
                        this as *mut CodeAssembler,
                        MessageWithSourceLocation::new(
                            c"FastCloneJSObject: copying used in-object properties without write barrier".as_ptr(),
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_596_VALUE.p() }),
                        ),
                    );
                }
                {
                    rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct_from_fast_clone_js_object_closure(t.p(), FastCloneJSObjectClosure { this_: this, field_offset_difference, write_barrier: &raw mut write_barrier, object, target });
                    Self::build_fast_loop(
                        this,
                        target_payload_start,
                        target_used_payload_end,
                        t.live(),
                        TAGGED_SIZE,
                        Self::LOOP_UNROLLING,
                        IndexAdvanceMode::Post,
                    );
                }
            }
        };
        if !target_is_new {
            rt::object!(
                if_no_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_needs_write_barrier =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            Self::try_skip_write_barrier(this, TNode::from_t_node_js_receiver(target), if_needs_write_barrier);
            CodeAssembler::goto(this as *mut CodeAssembler, if_no_write_barrier);
            Self::bind(this, if_needs_write_barrier);
            emit_copy_loop(true);
            CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
            Self::bind(this, if_no_write_barrier);
        }
        emit_copy_loop(false);
        CodeAssembler::goto(this as *mut CodeAssembler, done_copy_used);
        Self::bind(this, done_copy_used);
        // 3) Duplicate heap number boxes if needed.
        // We need to go through the {object} again here and properly clone
        // them. We use a second loop here to ensure that the GC (and heap
        // verifier) always sees properly initialized objects, i.e. never
        // hits undefined values in double fields.
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"FastCloneJSObject: cloning heap numbers".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1449_VALUE.p() }),
            ),
        );
        {
            rt::temp!(t, ConstructorBuiltinsAssembler);
            ConstructorBuiltinsAssembler::construct(t.p(), CodeAssembler::state(this as *mut CodeAssembler));
            ConstructorBuiltinsAssembler::copy_mutable_heap_numbers_in_object(
                t.live(),
                TNode::from_t_node_js_receiver(target),
                target_payload_start,
                target_used_payload_end,
            );
        }
        TNode::from_t_node_js_receiver(target)
    }

    pub unsafe fn load_fixed_array_element_t_node_uint_ptr_t(
        this: *mut Self,
        object: TNode<FixedArray>,
        index: TNode<UintPtrT>,
        additional_offset: i32,
        check_bounds: CheckBounds,
    ) -> TNode<Object> {
        // TODO(v8:9708): Do we want to keep both IntPtrT and UintPtrT variants?
        if needs_bounds_check(check_bounds) {
            Self::fixed_array_bounds_check_fixed_array_base(
                this,
                TNode::from_t_node_fixed_array(object),
                index,
                additional_offset,
            );
        }
        let element = Self::load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
            this,
            object,
            FixedArray::offset_of_data_start_fixed_array(),
            index,
            additional_offset,
        );
        cast!(this as *mut CodeAssembler, element, Object)
    }

    /// Increases the provided capacity to the next valid value, if necessary.
    pub unsafe fn allocate_ordered_hash_table(
        this: *mut Self,
        mut capacity: TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        capacity = Self::int_ptr_round_up_to_power_of_two32(this, capacity);
        capacity = Self::int_ptr_max(
            this,
            capacity,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, INITIAL_CAPACITY as isize),
        );
        Self::allocate_ordered_hash_table_with_capacity::<
            OrderedNameDictionary,
            { OrderedHashTable::<OrderedNameDictionary, 3>::ENTRY_SIZE },
            3,
            { OrderedNameDictionary::PREFIX_SIZE },
        >(this, capacity)
    }

    pub unsafe fn allocate_fixed_array_int_ptr_t(
        this: *mut Self,
        kind: ElementsKind,
        capacity: TNode<IntPtrT>,
        mut flags: Flags<AllocationFlag, u8>,
        mut fixed_array_map: optional<TNode<Map>>,
    ) -> TNode<FixedArrayBase> {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"AllocateFixedArray".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_191_VALUE.p() }),
            ),
        );
        let max_length = FixedArray::MAX_LENGTH as isize;
        let mut capacity_constant: isize = 0;
        if Self::to_parameter_constant_int_ptr_t(this, capacity, &raw mut capacity_constant) {
            let _cmp = cmp_le_impl_isize(capacity_constant, max_length);
            rt::check!(_cmp, v8_fatal, c"capacity_constant <= kMaxLength");
        } else {
            rt::object!(
                if_out_of_memory =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::int_ptr_or_smi_greater_than_int_ptr_t(
                    this,
                    capacity,
                    Self::int_ptr_or_smi_constant_int_ptr_t(this, max_length as i32),
                )),
                if_out_of_memory,
                next,
                BranchHint::None,
            );
            Self::bind(this, if_out_of_memory);
            CodeAssembler::call_runtime::<Object>(
                this as *mut CodeAssembler,
                FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
                TNode::from_t_node_smi(Self::no_context_constant(this)),
            );
            CodeAssembler::unreachable(this as *mut CodeAssembler);
            Self::bind(this, next);
        }
        let total_size = Self::get_fixed_array_allocation_size(this, capacity, kind);
        if Self::is_double_elements_kind(this, kind) {
            Flags::bitor_assign(&raw mut flags, AllocationFlag::DoubleAlignment);
        }
        let array = Self::allocate(this, total_size, flags);
        if fixed_array_map.to_bool() {
            // Conservatively only skip the write barrier if there are no allocation
            // flags, this ensures that the object hasn't ended up in LOS. Note that the
            // fixed array map is currently always immortal and technically wouldn't
            // need the write barrier even in LOS, but it's better to not take chances
            // in case this invariant changes later, since it's difficult to enforce
            // locally here.
            if flags.eq_2(AllocationFlag::None) {
                Self::store_map_no_write_barrier_map(this, array, *optional::deref_mut(&raw mut fixed_array_map));
            } else {
                Self::store_map(this, array, *optional::deref_mut(&raw mut fixed_array_map));
            }
        } else {
            let map_index: RootIndex = if Self::is_double_elements_kind(this, kind) {
                RootIndex::FixedDoubleArrayMap
            } else {
                RootIndex::FixedArrayMap
            };
            // DCHECK(RootsTable::is_immortal_immovable(map_index));
            Self::store_map_no_write_barrier(this, array, map_index);
        }
        Self::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this,
            array,
            FixedArrayBase::LENGTH_OFFSET,
            CodeAssembler::unsigned(
                this as *mut CodeAssembler,
                TNode::from_t_node_int32_t(Self::truncate_int_ptr_to_int32(this, capacity)),
            ),
        );
        CodeAssembler::unchecked_cast_t_node::<FixedArrayBase, _>(this as *mut CodeAssembler, array)
    }

    pub unsafe fn allocate_fixed_array_smi(
        this: *mut Self,
        kind: ElementsKind,
        capacity: TNode<Smi>,
        mut flags: Flags<AllocationFlag, u8>,
        mut fixed_array_map: optional<TNode<Map>>,
    ) -> TNode<FixedArrayBase> {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"AllocateFixedArray".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1450_VALUE.p() }),
            ),
        );
        let max_length = FixedArray::MAX_LENGTH as isize;
        let mut capacity_constant: isize = 0;
        if Self::to_parameter_constant(this, capacity, &raw mut capacity_constant) {
            let _cmp = cmp_le_impl_isize(capacity_constant, max_length);
            rt::check!(_cmp, v8_fatal, c"capacity_constant <= kMaxLength");
        } else {
            rt::object!(
                if_out_of_memory =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            CodeAssembler::branch_integral_t(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::int_ptr_or_smi_greater_than(
                    this,
                    capacity,
                    Self::int_ptr_or_smi_constant(this, max_length as i32),
                )),
                if_out_of_memory,
                next,
                BranchHint::None,
            );
            Self::bind(this, if_out_of_memory);
            CodeAssembler::call_runtime::<Object>(
                this as *mut CodeAssembler,
                FunctionId::FatalProcessOutOfMemoryInvalidArrayLength,
                TNode::from_t_node_smi(Self::no_context_constant(this)),
            );
            CodeAssembler::unreachable(this as *mut CodeAssembler);
            Self::bind(this, next);
        }
        let total_size = Self::get_fixed_array_allocation_size(this, capacity, kind);
        if Self::is_double_elements_kind(this, kind) {
            Flags::bitor_assign(&raw mut flags, AllocationFlag::DoubleAlignment);
        }
        let array = Self::allocate(this, total_size, flags);
        if fixed_array_map.to_bool() {
            // Conservatively only skip the write barrier if there are no allocation
            // flags, this ensures that the object hasn't ended up in LOS. Note that the
            // fixed array map is currently always immortal and technically wouldn't
            // need the write barrier even in LOS, but it's better to not take chances
            // in case this invariant changes later, since it's difficult to enforce
            // locally here.
            if flags.eq_2(AllocationFlag::None) {
                Self::store_map_no_write_barrier_map(this, array, *optional::deref_mut(&raw mut fixed_array_map));
            } else {
                Self::store_map(this, array, *optional::deref_mut(&raw mut fixed_array_map));
            }
        } else {
            let map_index: RootIndex = if Self::is_double_elements_kind(this, kind) {
                RootIndex::FixedDoubleArrayMap
            } else {
                RootIndex::FixedArrayMap
            };
            // DCHECK(RootsTable::is_immortal_immovable(map_index));
            Self::store_map_no_write_barrier(this, array, map_index);
        }
        Self::store_object_field_no_write_barrier_i32::<_, { MACHINE_REPRESENTATION_OF_VALUE as u8 }>(
            this,
            array,
            FixedArrayBase::LENGTH_OFFSET,
            Self::positive_smi_to_uint32(this, capacity),
        );
        CodeAssembler::unchecked_cast_t_node::<FixedArrayBase, _>(this as *mut CodeAssembler, array)
    }

    /// Copies |length_in_tagged| tagged values from |src_object| + |src_offset| to
    /// |dst_object| + |dst_offset|. Offsets are measured from the start of the
    /// object (use offsetof).
    ///
    /// The elements type |T| may be Object or Smi (the latter ignores mode and
    /// always skips the barrier).
    pub unsafe fn copy_range_object(
        this: *mut Self,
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
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
                length_in_tagged,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct(
                        t.p(),
                        CopyRangeClosureObject {
                            this_: this,
                            src_offset,
                            src_object,
                            dst_offset,
                            barrier_mode,
                            dst_object,
                        },
                    );
                    t.live()
                },
                1,
                Self::LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
    }

    pub unsafe fn copy_range_smi(
        this: *mut Self,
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
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 0),
                length_in_tagged,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct(
                        t.p(),
                        CopyRangeClosureSmi { this_: this, src_offset, src_object, dst_offset, dst_object },
                    );
                    t.live()
                },
                1,
                Self::LOOP_UNROLLING,
                IndexAdvanceMode::Post,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyRangeClosureObject {
    pub this_: *mut CodeStubAssembler,
    pub src_offset: i32,
    pub src_object: TNode<HeapObject>,
    pub dst_offset: i32,
    pub barrier_mode: WriteBarrierMode,
    pub dst_object: TNode<HeapObject>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyRangeClosureSmi {
    pub this_: *mut CodeStubAssembler,
    pub src_offset: i32,
    pub src_object: TNode<HeapObject>,
    pub dst_offset: i32,
    pub dst_object: TNode<HeapObject>,
}

impl CopyRangeClosureObject {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let current_src_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).src_offset as isize),
        );
        let value = CodeStubAssembler::load_copy_range_element::<Object, MachineTypeOfObject>(
            (*this).this_,
            (*this).src_object,
            current_src_offset,
        );
        let current_dst_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).dst_offset as isize),
        );
        if matches!((*this).barrier_mode, WriteBarrierMode::SKIP_WRITE_BARRIER) {
            CodeStubAssembler::store_object_field_no_write_barrier::<_, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
                (*this).this_,
                (*this).dst_object,
                current_dst_offset,
                value,
            );
        } else {
            CodeStubAssembler::store_object_field_int_ptr_t_object(
                (*this).this_,
                (*this).dst_object,
                current_dst_offset,
                value,
            );
        }
    }
}

impl CopyRangeClosureSmi {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let current_src_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).src_offset as isize),
        );
        let value = CodeStubAssembler::load_copy_range_element::<Smi, MachineTypeOfSmi>(
            (*this).this_,
            (*this).src_object,
            current_src_offset,
        );
        let current_dst_offset = CodeAssembler::int_ptr_add(
            (*this).this_ as *mut CodeAssembler,
            CodeStubAssembler::times_tagged_size((*this).this_, index),
            CodeAssembler::int_ptr_constant((*this).this_ as *mut CodeAssembler, (*this).dst_offset as isize),
        );
        if WriteBarrierMode::SKIP_WRITE_BARRIER == WriteBarrierMode::SKIP_WRITE_BARRIER {
            CodeStubAssembler::store_object_field_no_write_barrier::<_, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                (*this).this_,
                (*this).dst_object,
                current_dst_offset,
                value,
            );
        } else {
            CodeStubAssembler::store_object_field_int_ptr_t(
                (*this).this_,
                (*this).dst_object,
                current_dst_offset,
                value,
            );
        }
    }
}

impl CodeStubAssembler {
    /// Grows elements capacity of given object. Returns new elements.
    pub unsafe fn grow_elements_capacity(
        this: *mut Self,
        object: TNode<HeapObject>,
        elements: TNode<FixedArrayBase>,
        from_kind: ElementsKind,
        to_kind: ElementsKind,
        capacity: TNode<IntPtrT>,
        new_capacity: TNode<IntPtrT>,
        bailout: *mut CodeAssemblerLabel,
    ) -> TNode<FixedArrayBase> {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"[ GrowElementsCapacity".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1733_VALUE.p() }),
            ),
        );
        // If size of the allocation for the new capacity doesn't fit in a page
        // that we can bump-pointer allocate from, fall back to the runtime.
        let max_size = FixedArrayBase::get_max_length_for_new_space_allocation(to_kind);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::uint_ptr_or_smi_greater_than_or_equal(
                this,
                new_capacity,
                Self::int_ptr_or_smi_constant_int_ptr_t(this, max_size),
            )),
            bailout,
            GotoHint::None,
        );
        // Allocate the new backing store.
        let new_elements = Self::allocate_fixed_array_int_ptr_t(
            this,
            to_kind,
            new_capacity,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            optional::from_nullopt_t(NULLOPT),
        );
        // Copy the elements from the old elements store to the new.
        // The size-check above guarantees that the |new_elements| is allocated
        // in new space so we can skip the write barrier.
        Self::copy_fixed_array_elements_elements_kind(
            this,
            from_kind,
            elements,
            to_kind,
            new_elements,
            capacity,
            new_capacity,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::store_object_field_object(
            this,
            object,
            offset_of!(JSObject, elements) as i32,
            TNode::from_t_node_fixed_array_base(new_elements),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"] GrowElementsCapacity".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1950_VALUE.p() }),
            ),
        );
        new_elements
    }

    pub unsafe fn tagged_to_word32_or_bigint_impl_to_number(
        this: *mut Self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        if_number: *mut CodeAssemblerLabel,
        var_word32: *mut TypedCodeAssemblerVariable<Word32T>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        feedback: *const FeedbackValues,
        if_bigint: *mut CodeAssemblerLabel,
        if_bigint64: *mut CodeAssemblerLabel,
        var_maybe_bigint: *mut TypedCodeAssemblerVariable<BigInt>,
    ) {
        // We might need to loop after conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::None as i32);
        let mut loop_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_value as *mut CodeAssemblerVariable]),
            CodeAssembler::zone(this as *const CodeAssembler),
        );
        if !(*feedback).var_feedback.is_null() {
            CodeAssemblerVariableList::push_back(
                &raw mut loop_vars,
                &mut ((*feedback).var_feedback as *mut CodeAssemblerVariable),
            );
        }
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                this as *mut CodeAssembler,
                &raw const loop_vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        if !*StrongAlias::to_ref(&raw const is_known_tagged_pointer) {
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::tagged_is_not_smi(this, TNode::from_t_node_object(value))),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(
                    this,
                    cast!(this as *mut CodeAssembler, value, Smi),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        } else {
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
        }
        Self::bind(this, loop_);
        {
            value = TypedCodeAssemblerVariable::<Object>::value_object(var_value);
            rt::object!(
                not_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_heap_number =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_oddball =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                maybe_bigint64 =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_bigint =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_if_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            let value_heap_object = cast!(this as *mut CodeAssembler, value, HeapObject);
            let map = Self::load_map(this, value_heap_object);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::is_heap_number_map(
                    this,
                    TNode::from_t_node_map(map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1551_VALUE.p() }),
                )),
                is_heap_number,
                GotoHint::None,
            );
            let instance_type = Self::load_map_instance_type(this, map);
            if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::from_t_node_uint16_t(instance_type),
                        )),
                        maybe_bigint64,
                        GotoHint::None,
                    );
                } else {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::from_t_node_uint16_t(instance_type),
                        )),
                        is_bigint,
                        GotoHint::None,
                    );
                }
            }
            // Not HeapNumber (or BigInt if conversion == ToNumeric).
            if !(*feedback).var_feedback.is_null() {
                // We do not require an Or with earlier feedback here because once we
                // convert the value to a Numeric, we cannot reach this path. We can
                // only reach this path on the first pass when the feedback is None.
            }
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::instance_type_equal(
                    this,
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                )),
                is_oddball,
                GotoHint::None,
            );
            // Not an oddball either -> convert.
            let builtin: Builtin = if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
                builtin::NonNumberToNumeric
            } else {
                builtin::NonNumberToNumber
            };
            if !(*feedback).var_feedback.is_null() {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        this as *mut CodeAssembler,
                        if_exception,
                        var_exception
                    )
                );
                TypedCodeAssemblerVariable::assign(
                    var_value,
                    CodeAssembler::call_builtin_with_arg(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::from_t_node_context(context),
                        value,
                    ),
                );
            } else {
                TypedCodeAssemblerVariable::assign(
                    var_value,
                    CodeAssembler::call_builtin_with_arg(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::from_t_node_context(context),
                        value,
                    ),
                );
            }
            Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Any as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            if !(*feedback).var_feedback.is_null() {
                Self::bind(this, if_exception);
                if !(*feedback).feedback_updater.is_null() {
                    function::<*const __policy_storage, *mut TNode<Smi>>::call(
                        (*feedback).feedback_updater,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                    );
                } else {
                    // DCHECK(feedback.slot != nullptr);
                    // DCHECK(feedback.maybe_feedback_vector != nullptr);
                    Self::update_feedback_heap_object(
                        this,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                        function_2::call((*feedback).maybe_feedback_vector),
                        *(*feedback).slot,
                        (*feedback).update_mode,
                    );
                }
                CodeAssembler::call_runtime_with_arg::<Object>(
                    this as *mut CodeAssembler,
                    FunctionId::ReThrow,
                    TNode::from_t_node_context(context),
                    TypedCodeAssemblerVariable::<Object>::value_object(var_exception),
                );
                CodeAssembler::unreachable(this as *mut CodeAssembler);
            }
            Self::bind(this, is_oddball);
            TypedCodeAssemblerVariable::assign(
                var_value,
                Self::load_object_field(this, value_heap_object, offset_of!(Oddball, to_number) as i32),
            );
            Self::overwrite_feedback(
                this,
                (*feedback).var_feedback,
                BinaryOperationFeedbackType::NumberOrOddball as i32,
            );
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            Self::bind(this, is_heap_number);
            TypedCodeAssemblerVariable::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::truncate_heap_number_value_to_word32(
                    this,
                    cast!(this as *mut CodeAssembler, value, HeapNumber),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Number as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
            if ObjectConversion::ToNumber == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    Self::bind(this, maybe_bigint64);
                    Self::goto_if_large_bigint(this, cast!(this as *mut CodeAssembler, value, BigInt), is_bigint);
                    if !var_maybe_bigint.is_null() {
                        TypedCodeAssemblerVariable::assign(
                            var_maybe_bigint,
                            cast!(this as *mut CodeAssembler, value, BigInt),
                        );
                    }
                    Self::combine_feedback(
                        this,
                        (*feedback).var_feedback,
                        BinaryOperationFeedbackType::BigInt64 as i32,
                    );
                    CodeAssembler::goto(this as *mut CodeAssembler, if_bigint64);
                }
                Self::bind(this, is_bigint);
                if !var_maybe_bigint.is_null() {
                    TypedCodeAssemblerVariable::assign(
                        var_maybe_bigint,
                        cast!(this as *mut CodeAssembler, value, BigInt),
                    );
                }
                Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::BigInt as i32);
                CodeAssembler::goto(this as *mut CodeAssembler, if_bigint);
            }
            Self::bind(this, check_if_smi);
            value = TypedCodeAssemblerVariable::<Object>::value_object(var_value);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::tagged_is_not_smi(this, TNode::from_t_node_object(value))),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(
                    this,
                    cast!(this as *mut CodeAssembler, value, Smi),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        }
    }

    pub unsafe fn tagged_to_word32_or_bigint_impl_to_numeric(
        this: *mut Self,
        context: TNode<Context>,
        mut value: TNode<Object>,
        if_number: *mut CodeAssemblerLabel,
        var_word32: *mut TypedCodeAssemblerVariable<Word32T>,
        is_known_tagged_pointer: StrongAlias<IsKnownTaggedPointerTag, bool>,
        feedback: *const FeedbackValues,
        if_bigint: *mut CodeAssemblerLabel,
        if_bigint64: *mut CodeAssemblerLabel,
        var_maybe_bigint: *mut TypedCodeAssemblerVariable<BigInt>,
    ) {
        // We might need to loop after conversion.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_value = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(value, this as *mut CodeAssembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(this as *mut CodeAssembler)
        );
        Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::None as i32);
        let mut loop_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_value as *mut CodeAssemblerVariable]),
            CodeAssembler::zone(this as *const CodeAssembler),
        );
        if !(*feedback).var_feedback.is_null() {
            CodeAssemblerVariableList::push_back(
                &raw mut loop_vars,
                &mut ((*feedback).var_feedback as *mut CodeAssemblerVariable),
            );
        }
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                this as *mut CodeAssembler,
                &raw const loop_vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::Deferred)
        );
        if !*StrongAlias::to_ref(&raw const is_known_tagged_pointer) {
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::tagged_is_not_smi(this, TNode::from_t_node_object(value))),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(
                    this,
                    cast!(this as *mut CodeAssembler, value, Smi),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        } else {
            CodeAssembler::goto(this as *mut CodeAssembler, loop_);
        }
        Self::bind(this, loop_);
        {
            value = TypedCodeAssemblerVariable::<Object>::value_object(var_value);
            rt::object!(
                not_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_heap_number =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_oddball =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                maybe_bigint64 =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_bigint =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                check_if_smi =
                    CodeAssemblerLabel::construct(this as *mut CodeAssembler, CodeAssemblerLabelType::NonDeferred)
            );
            let value_heap_object = cast!(this as *mut CodeAssembler, value, HeapObject);
            let map = Self::load_map(this, value_heap_object);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::is_heap_number_map(
                    this,
                    TNode::from_t_node_map(map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1155_VALUE.p() }),
                )),
                is_heap_number,
                GotoHint::None,
            );
            let instance_type = Self::load_map_instance_type(this, map);
            if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::from_t_node_uint16_t(instance_type),
                        )),
                        maybe_bigint64,
                        GotoHint::None,
                    );
                } else {
                    CodeAssembler::goto_if(
                        this as *mut CodeAssembler,
                        TNode::from_t_node(Self::is_bigint_instance_type(
                            this,
                            TNode::from_t_node_uint16_t(instance_type),
                        )),
                        is_bigint,
                        GotoHint::None,
                    );
                }
            }
            // Not HeapNumber (or BigInt if conversion == ToNumeric).
            if !(*feedback).var_feedback.is_null() {
                // We do not require an Or with earlier feedback here because once we
                // convert the value to a Numeric, we cannot reach this path. We can
                // only reach this path on the first pass when the feedback is None.
            }
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::instance_type_equal(
                    this,
                    TNode::from_t_node_uint16_t(instance_type),
                    instance_types::ODDBALL_TYPE as i32,
                )),
                is_oddball,
                GotoHint::None,
            );
            // Not an oddball either -> convert.
            let builtin: Builtin = if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                builtin::NonNumberToNumeric
            } else {
                builtin::NonNumberToNumber
            };
            if !(*feedback).var_feedback.is_null() {
                rt::object!(
                    handler = ScopedExceptionHandler::construct_code_assembler_label(
                        this as *mut CodeAssembler,
                        if_exception,
                        var_exception
                    )
                );
                TypedCodeAssemblerVariable::assign(
                    var_value,
                    CodeAssembler::call_builtin_with_arg(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::from_t_node_context(context),
                        value,
                    ),
                );
            } else {
                TypedCodeAssemblerVariable::assign(
                    var_value,
                    CodeAssembler::call_builtin_with_arg(
                        this as *mut CodeAssembler,
                        builtin,
                        TNode::from_t_node_context(context),
                        value,
                    ),
                );
            }
            Self::overwrite_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Any as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            if !(*feedback).var_feedback.is_null() {
                Self::bind(this, if_exception);
                if !(*feedback).feedback_updater.is_null() {
                    function::<*const __policy_storage, *mut TNode<Smi>>::call(
                        (*feedback).feedback_updater,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                    );
                } else {
                    // DCHECK(feedback.slot != nullptr);
                    // DCHECK(feedback.maybe_feedback_vector != nullptr);
                    Self::update_feedback_heap_object(
                        this,
                        CodeAssembler::smi_constant_binary_operation_feedback_type(
                            this as *mut CodeAssembler,
                            BinaryOperationFeedbackType::Any,
                        ),
                        function_2::call((*feedback).maybe_feedback_vector),
                        *(*feedback).slot,
                        (*feedback).update_mode,
                    );
                }
                CodeAssembler::call_runtime_with_arg::<Object>(
                    this as *mut CodeAssembler,
                    FunctionId::ReThrow,
                    TNode::from_t_node_context(context),
                    TypedCodeAssemblerVariable::<Object>::value_object(var_exception),
                );
                CodeAssembler::unreachable(this as *mut CodeAssembler);
            }
            Self::bind(this, is_oddball);
            TypedCodeAssemblerVariable::assign(
                var_value,
                Self::load_object_field(this, value_heap_object, offset_of!(Oddball, to_number) as i32),
            );
            Self::overwrite_feedback(
                this,
                (*feedback).var_feedback,
                BinaryOperationFeedbackType::NumberOrOddball as i32,
            );
            CodeAssembler::goto(this as *mut CodeAssembler, check_if_smi);
            Self::bind(this, is_heap_number);
            TypedCodeAssemblerVariable::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::truncate_heap_number_value_to_word32(
                    this,
                    cast!(this as *mut CodeAssembler, value, HeapNumber),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::Number as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
            if ObjectConversion::ToNumeric == ObjectConversion::ToNumeric {
                if CodeAssembler::is64(this as *const CodeAssembler) && !if_bigint64.is_null() {
                    Self::bind(this, maybe_bigint64);
                    Self::goto_if_large_bigint(this, cast!(this as *mut CodeAssembler, value, BigInt), is_bigint);
                    if !var_maybe_bigint.is_null() {
                        TypedCodeAssemblerVariable::assign(
                            var_maybe_bigint,
                            cast!(this as *mut CodeAssembler, value, BigInt),
                        );
                    }
                    Self::combine_feedback(
                        this,
                        (*feedback).var_feedback,
                        BinaryOperationFeedbackType::BigInt64 as i32,
                    );
                    CodeAssembler::goto(this as *mut CodeAssembler, if_bigint64);
                }
                Self::bind(this, is_bigint);
                if !var_maybe_bigint.is_null() {
                    TypedCodeAssemblerVariable::assign(
                        var_maybe_bigint,
                        cast!(this as *mut CodeAssembler, value, BigInt),
                    );
                }
                Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::BigInt as i32);
                CodeAssembler::goto(this as *mut CodeAssembler, if_bigint);
            }
            Self::bind(this, check_if_smi);
            value = TypedCodeAssemblerVariable::<Object>::value_object(var_value);
            CodeAssembler::goto_if(
                this as *mut CodeAssembler,
                TNode::from_t_node(Self::tagged_is_not_smi(this, TNode::from_t_node_object(value))),
                loop_,
                GotoHint::None,
            );
            // {value} is a Smi.
            TypedCodeAssemblerVariable::assign(
                var_word32,
                TNode::<Word32T>::from_t_node_int32_t(Self::smi_to_int32(
                    this,
                    cast!(this as *mut CodeAssembler, value, Smi),
                )),
            );
            Self::combine_feedback(this, (*feedback).var_feedback, BinaryOperationFeedbackType::SignedSmall as i32);
            CodeAssembler::goto(this as *mut CodeAssembler, if_number);
        }
    }

    /// Stores the details for the entry with the given key_index.
    /// |details| must be a Smi.
    pub unsafe fn store_details_by_key_index(
        this: *mut Self,
        container: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        details: TNode<Smi>,
    ) {
        let key_to_details_offset = (NameDictionary::ENTRY_DETAILS_INDEX - ENTRY_KEY_INDEX) * TAGGED_SIZE;
        Self::store_fixed_array_element_t_node(
            this,
            TNode::from_t_node_name_dictionary(container),
            key_index,
            details,
            key_to_details_offset,
        );
    }

    /// Stores the value for the entry with the given key_index.
    pub unsafe fn store_value_by_key_index(
        this: *mut Self,
        container: TNode<NameDictionary>,
        key_index: TNode<IntPtrT>,
        value: TNode<Object>,
        write_barrier: WriteBarrierMode,
    ) {
        let key_to_value_offset = (NameDictionary::ENTRY_VALUE_INDEX - ENTRY_KEY_INDEX) * TAGGED_SIZE;
        Self::store_fixed_array_element_t_node_object(
            this,
            TNode::from_t_node_name_dictionary(container),
            key_index,
            value,
            write_barrier,
            key_to_value_offset,
            CheckBounds::Always,
        );
    }

    pub unsafe fn add_to_dictionary(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        key: TNode<Name>,
        value: TNode<Object>,
        bailout: *mut CodeAssemblerLabel,
        mut insertion_index: optional<TNode<IntPtrT>>,
    ) {
        let capacity = Self::get_capacity(this, dictionary);
        let nof = Self::get_number_of_elements(this, dictionary);
        let new_nof = Self::smi_add(this, nof, CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 1));
        // Require 33% to still be free after adding additional_elements.
        // Computing "x + (x >> 1)" on a Smi x does not return a valid Smi!
        // But that's OK here because it's only used for a comparison.
        let required_capacity_pseudo_smi = Self::smi_add(this, new_nof, Self::smi_shr(this, new_nof, 1));
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::smi_below(this, capacity, required_capacity_pseudo_smi)),
            bailout,
            GotoHint::None,
        );
        // Require rehashing if more than 50% of free elements are deleted elements.
        let deleted = Self::get_number_of_deleted_elements(this, dictionary);
        let half_of_free_elements = Self::smi_shr(this, Self::smi_sub(this, capacity, new_nof), 1);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::smi_above(this, deleted, half_of_free_elements)),
            bailout,
            GotoHint::None,
        );
        let enum_index = Self::get_next_enumeration_index(this, dictionary);
        let new_enum_index =
            Self::smi_add(this, enum_index, CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, 1));
        let max_enum_index =
            CodeAssembler::smi_constant_i32(this as *mut CodeAssembler, BitField::<u32, 8, 23, u32>::MAX as i32);
        CodeAssembler::goto_if(
            this as *mut CodeAssembler,
            TNode::from_t_node(Self::smi_above(this, new_enum_index, max_enum_index)),
            bailout,
            GotoHint::None,
        );
        // No more bailouts after this point.
        // Operations from here on can have side effects.

        Self::set_next_enumeration_index(this, dictionary, new_enum_index);
        Self::set_number_of_elements(this, dictionary, new_nof);
        if insertion_index.base.base.base.base.base.has_value() {
            Self::insert_entry(
                this,
                dictionary,
                key,
                value,
                *optional::deref_mut(&raw mut insertion_index),
                enum_index,
            );
        } else {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_key_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(this as *mut CodeAssembler)
            );
            Self::find_insertion_entry(this, dictionary, key, var_key_index);
            Self::insert_entry(
                this,
                dictionary,
                key,
                value,
                TypedCodeAssemblerVariable::<IntPtrT>::value_int_ptr_t(var_key_index),
                enum_index,
            );
        }
    }

    /// Implements [Descriptor/Transition]Array::GetKey.
    pub unsafe fn get_key_descriptor_array(
        this: *mut Self,
        array: TNode<DescriptorArray>,
        entry_index: TNode<Uint32T>,
    ) -> TNode<Name> {
        let key_offset: i32 = 0;
        let element = Self::load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
            this,
            array,
            DescriptorArray::offset_of_data_start(),
            Self::entry_index_to_index::<{ DescriptorArray::ENTRY_SIZE }>(this, entry_index),
            key_offset,
        );
        cast!(this as *mut CodeAssembler, element, Name)
    }

    pub unsafe fn get_key_transition_array(
        this: *mut Self,
        array: TNode<TransitionArray>,
        entry_index: TNode<Uint32T>,
    ) -> TNode<Name> {
        let key_offset = TransitionArray::to_key_index(0).wrapping_mul(TAGGED_SIZE);
        let element = Self::load_array_element_i32::<_, _, MaybeObject, MachineTypeOfUnion<MaybeObject>>(
            this,
            array,
            WeakFixedArray::offset_of_data_start_transition_array(),
            Self::entry_index_to_index::<{ TransitionArray::ENTRY_SIZE }>(this, entry_index),
            key_offset,
        );
        cast!(this as *mut CodeAssembler, element, Name)
    }

    pub unsafe fn load_property_from_dictionary_name_dictionary(
        this: *mut Self,
        dictionary: TNode<NameDictionary>,
        name_index: TNode<IntPtrT>,
        var_details: *mut TypedCodeAssemblerVariable<Uint32T>,
        var_value: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1673_VALUE.p() }),
            ),
        );
        TypedCodeAssemblerVariable::assign(
            var_details,
            Self::load_details_by_key_index_container::<_, { NameDictionary::ENTRY_DETAILS_INDEX }>(
                this, dictionary, name_index,
            ),
        );
        TypedCodeAssemblerVariable::assign(
            var_value,
            Self::load_value_by_key_index_container::<_, { NameDictionary::ENTRY_VALUE_INDEX }>(
                this, dictionary, name_index,
            ),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"] LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_732_VALUE.p() }),
            ),
        );
    }

    pub unsafe fn load_property_from_dictionary_swiss_name_dictionary(
        this: *mut Self,
        dictionary: TNode<SwissNameDictionary>,
        name_index: TNode<IntPtrT>,
        var_details: *mut TypedCodeAssemblerVariable<Uint32T>,
        var_value: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_218_VALUE.p() }),
            ),
        );
        TypedCodeAssemblerVariable::assign(
            var_details,
            Self::load_details_by_key_index_swiss_name_dictionary(this, dictionary, name_index),
        );
        TypedCodeAssemblerVariable::assign(
            var_value,
            Self::load_value_by_key_index_swiss_name_dictionary(this, dictionary, name_index),
        );
        CodeAssembler::comment_message_with_source_location(
            this as *mut CodeAssembler,
            MessageWithSourceLocation::new(
                c"] LoadPropertyFromNameDictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_251_VALUE.p() }),
            ),
        );
    }

    pub unsafe fn element_offset_from_index_smi(
        this: *mut Self,
        index_node: TNode<Smi>,
        kind: ElementsKind,
        base_size: i32,
    ) -> TNode<IntPtrT> {
        // TODO(v8:9708): Remove IntPtrT variant in favor of UintPtrT.
        let mut element_size_shift = elements_kind_to_shift_size(kind);
        let element_size: i32 = 1i32.wrapping_shl(element_size_shift as u32);
        let mut index: isize = 0;
        let mut smi_index_node =
            CodeAssembler::reinterpret_cast::<Smi>(this as *mut CodeAssembler, index_node.to_node_ptr());
        let smi_shift_bits = SMI_SHIFT_SIZE + SMI_TAG_SIZE;
        element_size_shift = element_size_shift.wrapping_sub(smi_shift_bits);
        let mut smi_index = TaggedSmi::new();
        let constant_index =
            CodeAssembler::try_to_smi_constant(this as *mut CodeAssembler, smi_index_node, &raw mut smi_index);
        if constant_index {
            index = smi_index.value() as isize;
        } else {
            smi_index_node = Self::normalize_smi_index(this, smi_index_node);
        }
        let intptr_index_node = CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
            this as *mut CodeAssembler,
            TNode::from_t_node_smi(smi_index_node),
        );
        if constant_index {
            return CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                (base_size as isize).wrapping_add((element_size as isize).wrapping_mul(index)),
            );
        }
        let shifted_index: TNode<IntPtrT> = if element_size_shift == 0 {
            intptr_index_node
        } else if element_size_shift > 0 {
            CodeAssembler::word_shl(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift as isize,
                )),
            )
        } else {
            CodeAssembler::word_sar(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift.wrapping_neg() as isize,
                )),
            )
        };
        CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, base_size as isize),
            CodeAssembler::signed_word_t(this as *mut CodeAssembler, TNode::from_t_node_int_ptr_t(shifted_index)),
        )
    }

    pub unsafe fn element_offset_from_index_tagged_index(
        this: *mut Self,
        index_node: TNode<TaggedIndex>,
        kind: ElementsKind,
        base_size: i32,
    ) -> TNode<IntPtrT> {
        // TODO(v8:9708): Remove IntPtrT variant in favor of UintPtrT.
        let mut element_size_shift = elements_kind_to_shift_size(kind);
        let element_size: i32 = 1i32.wrapping_shl(element_size_shift as u32);
        let mut index: isize = 0;
        let tagged_index_node =
            CodeAssembler::reinterpret_cast::<TaggedIndex>(this as *mut CodeAssembler, index_node.to_node_ptr());
        element_size_shift = element_size_shift.wrapping_sub(SMI_TAG_SIZE);
        let intptr_index_node = CodeAssembler::bitcast_tagged_to_word_for_tag_and_smi_bits(
            this as *mut CodeAssembler,
            TNode::from_t_node_tagged_index(tagged_index_node),
        );
        let constant_index = CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_int_ptr_t(intptr_index_node),
            &raw mut index,
        );
        if constant_index {
            return CodeAssembler::int_ptr_constant(
                this as *mut CodeAssembler,
                (base_size as isize).wrapping_add((element_size as isize).wrapping_mul(index)),
            );
        }
        let shifted_index: TNode<IntPtrT> = if element_size_shift == 0 {
            intptr_index_node
        } else if element_size_shift > 0 {
            CodeAssembler::word_shl(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift as isize,
                )),
            )
        } else {
            CodeAssembler::word_sar(
                this as *mut CodeAssembler,
                intptr_index_node,
                TNode::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    this as *mut CodeAssembler,
                    element_size_shift.wrapping_neg() as isize,
                )),
            )
        };
        CodeAssembler::int_ptr_add(
            this as *mut CodeAssembler,
            CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, base_size as isize),
            CodeAssembler::signed_word_t(this as *mut CodeAssembler, TNode::from_t_node_int_ptr_t(shifted_index)),
        )
    }

    pub unsafe fn store_element(
        this: *mut Self,
        elements: TNode<FixedArrayBase>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
    ) {
        // DCHECK(!is_double_elements_kind(kind));
        if is_typed_array_elements_kind(kind) {
            Self::store_element_typed_array_elements(this, elements, kind, index, value);
        } else if Self::is_smi_elements_kind(this, kind) {
            let smi_value = cast!(this as *mut CodeAssembler, value, Smi);
            Self::store_fixed_array_element_t_node(
                this,
                cast!(this as *mut CodeAssembler, elements, FixedArray),
                index,
                smi_value,
                0,
            );
        } else {
            Self::store_fixed_array_element_t_node_object(
                this,
                cast!(this as *mut CodeAssembler, elements, FixedArray),
                index,
                value,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
                CheckBounds::Always,
            );
        }
    }

    pub unsafe fn store_element_float64_t(
        this: *mut Self,
        elements: TNode<FixedArrayBase>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Float64T>,
    ) {
        // DCHECK(is_double_elements_kind(kind));
        Self::store_fixed_double_array_element(
            this,
            cast!(this as *mut CodeAssembler, elements, FixedDoubleArray),
            index,
            value,
            CheckBounds::Always,
        );
    }

    /// Store value to an elements array with given elements kind.
    /// TODO(turbofan): For BIGINT64_ELEMENTS and BIGUINT64_ELEMENTS
    /// we pass {value} as BigInt object instead of int64_t. We should
    /// teach TurboFan to handle int64_t on 32-bit platforms eventually.
    pub unsafe fn store_element_raw_ptr_t_int_ptr_t_bigint(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<BigInt>,
    ) {
        // DCHECK(is_typed_array_elements_kind(kind));
        Self::store_element_typed_array_int_ptr_t(this, elements, kind, index, value);
    }

    pub unsafe fn store_element_raw_ptr_t_int_ptr_t_word32_t(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<IntPtrT>,
        value: TNode<Word32T>,
    ) {
        // DCHECK(is_typed_array_elements_kind(kind));
        Self::store_element_typed_array_int_ptr_t_word32_t(this, elements, kind, index, value);
    }

    pub unsafe fn store_element_raw_ptr_t_uint_ptr_t_bigint(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<UintPtrT>,
        value: TNode<BigInt>,
    ) {
        // DCHECK(is_typed_array_elements_kind(kind));
        Self::store_element_typed_array(this, elements, kind, index, value);
    }

    pub unsafe fn store_element_raw_ptr_t_uint_ptr_t_word32_t(
        this: *mut Self,
        elements: TNode<RawPtrT>,
        kind: ElementsKind,
        index: TNode<UintPtrT>,
        value: TNode<Word32T>,
    ) {
        // DCHECK(is_typed_array_elements_kind(kind));
        Self::store_element_typed_array_word32_t(this, elements, kind, index, value);
    }

    pub unsafe fn build_fast_array_for_each_int_ptr_t(
        this: *mut Self,
        mut array: TNode<Union3<FixedArray, PropertyArray, HeapObject>>,
        kind: ElementsKind,
        first_element_inclusive: TNode<IntPtrT>,
        last_element_exclusive: TNode<IntPtrT>,
        body: *const function_34,
        loop_unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        direction: ForEachDirection,
    ) {
        let mut first_val: isize = 0;
        let constant_first = CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_int_ptr_t(first_element_inclusive),
            &raw mut first_val,
        );
        let mut last_val: isize = 0;
        let constent_last = CodeAssembler::try_to_int_ptr_constant_integral_t(
            this as *mut CodeAssembler,
            TNode::from_t_node_int_ptr_t(last_element_exclusive),
            &raw mut last_val,
        );
        if constant_first && constent_last {
            let delta = last_val.wrapping_sub(first_val);
            // DCHECK_GE(delta, 0);
            if delta <= Self::ELEMENT_LOOP_UNROLL_THRESHOLD as isize {
                if matches!(direction, ForEachDirection::Forward) {
                    let mut i = first_val;
                    while i < last_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i += 1;
                    }
                } else {
                    let mut i = last_val.wrapping_sub(1);
                    while i >= first_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i = i.wrapping_sub(1);
                    }
                }
                return;
            }
        }
        let mut start = Self::element_offset_from_index(
            this,
            first_element_inclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        let mut limit = Self::element_offset_from_index(
            this,
            last_element_exclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut(&raw mut start, &raw mut limit);
        }
        let increment: i32 = if Self::is_double_elements_kind(this, kind) { DOUBLE_SIZE } else { TAGGED_SIZE };
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                start,
                limit,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct(
                        t.p(),
                        BuildFastArrayForEachClosure::<IntPtrT> { body, array: &raw mut array, _of: PhantomData },
                    );
                    t.live()
                },
                if matches!(direction, ForEachDirection::Reverse) { increment.wrapping_neg() } else { increment },
                loop_unrolling_mode,
                if matches!(direction, ForEachDirection::Reverse) {
                    IndexAdvanceMode::Pre
                } else {
                    IndexAdvanceMode::Post
                },
            );
        }
    }

    pub unsafe fn build_fast_array_for_each_smi(
        this: *mut Self,
        mut array: TNode<Union3<FixedArray, PropertyArray, HeapObject>>,
        kind: ElementsKind,
        first_element_inclusive: TNode<Smi>,
        last_element_exclusive: TNode<Smi>,
        body: *const function_34,
        loop_unrolling_mode: StrongAlias<LoopUnrollingModeTag, bool>,
        direction: ForEachDirection,
    ) {
        let mut first_val: isize = 0;
        let constant_first = CodeAssembler::try_to_int_ptr_constant(
            this as *mut CodeAssembler,
            first_element_inclusive,
            &raw mut first_val,
        );
        let mut last_val: isize = 0;
        let constent_last = CodeAssembler::try_to_int_ptr_constant(
            this as *mut CodeAssembler,
            last_element_exclusive,
            &raw mut last_val,
        );
        if constant_first && constent_last {
            let delta = last_val.wrapping_sub(first_val);
            // DCHECK_GE(delta, 0);
            if delta <= Self::ELEMENT_LOOP_UNROLL_THRESHOLD as isize {
                if matches!(direction, ForEachDirection::Forward) {
                    let mut i = first_val;
                    while i < last_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i += 1;
                    }
                } else {
                    let mut i = last_val.wrapping_sub(1);
                    while i >= first_val {
                        let index = CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, i);
                        let offset = Self::element_offset_from_index(
                            this,
                            index,
                            kind,
                            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
                        );
                        function_34::call(
                            body,
                            TNode::<HeapObject>::from_t_node_fixed_array_union_heap_object_2(array),
                            offset,
                        );
                        i = i.wrapping_sub(1);
                    }
                }
                return;
            }
        }
        let mut start = Self::element_offset_from_index_smi(
            this,
            first_element_inclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        let mut limit = Self::element_offset_from_index_smi(
            this,
            last_element_exclusive,
            kind,
            FixedArray::offset_of_data_start_fixed_array().wrapping_sub(HEAP_OBJECT_TAG),
        );
        if matches!(direction, ForEachDirection::Reverse) {
            swap_mut(&raw mut start, &raw mut limit);
        }
        let increment: i32 = if Self::is_double_elements_kind(this, kind) { DOUBLE_SIZE } else { TAGGED_SIZE };
        {
            rt::temp!(t, function<*const __policy_storage, *mut TNode<IntPtrT>>);
            Self::build_fast_loop(
                this,
                start,
                limit,
                {
                    function::<*const __policy_storage, *mut TNode<IntPtrT>>::construct(
                        t.p(),
                        BuildFastArrayForEachClosure::<Smi> { body, array: &raw mut array, _of: PhantomData },
                    );
                    t.live()
                },
                if matches!(direction, ForEachDirection::Reverse) { increment.wrapping_neg() } else { increment },
                loop_unrolling_mode,
                if matches!(direction, ForEachDirection::Reverse) {
                    IndexAdvanceMode::Pre
                } else {
                    IndexAdvanceMode::Post
                },
            );
        }
    }
}
