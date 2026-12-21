// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp-gen.cc, src/builtins/builtins-regexp-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::{
    CppHeapPointerTagRange, HEAP_OBJECT_TAG, NULL_TRUSTED_POINTER_HANDLE, smi_values_are31_bits,
};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_3, function_7};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tie_with_2_args;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2};
use crate::src::base::flags::Flags;
use crate::src::base::strings::UC16_SIZE;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_array_gen::Parameter;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14,
};
use crate::src::builtins::builtins_string_gen::StringBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1032_VALUE, SOURCE_LOCATION_IMPL_1051_VALUE, SOURCE_LOCATION_IMPL_1464_VALUE,
    SOURCE_LOCATION_IMPL_1478_VALUE, SOURCE_LOCATION_IMPL_152_VALUE, SOURCE_LOCATION_IMPL_153_VALUE,
    SOURCE_LOCATION_IMPL_1553_VALUE, SOURCE_LOCATION_IMPL_1564_VALUE, SOURCE_LOCATION_IMPL_1584_VALUE,
    SOURCE_LOCATION_IMPL_1594_VALUE, SOURCE_LOCATION_IMPL_1641_VALUE, SOURCE_LOCATION_IMPL_1712_VALUE,
    SOURCE_LOCATION_IMPL_1713_VALUE, SOURCE_LOCATION_IMPL_1732_VALUE, SOURCE_LOCATION_IMPL_1745_VALUE,
    SOURCE_LOCATION_IMPL_1788_VALUE, SOURCE_LOCATION_IMPL_1846_VALUE, SOURCE_LOCATION_IMPL_1891_VALUE,
    SOURCE_LOCATION_IMPL_1929_VALUE, SOURCE_LOCATION_IMPL_1975_VALUE, SOURCE_LOCATION_IMPL_2011_VALUE,
    SOURCE_LOCATION_IMPL_2058_VALUE, SOURCE_LOCATION_IMPL_211_VALUE, SOURCE_LOCATION_IMPL_23_VALUE,
    SOURCE_LOCATION_IMPL_242_VALUE, SOURCE_LOCATION_IMPL_299_VALUE, SOURCE_LOCATION_IMPL_360_VALUE,
    SOURCE_LOCATION_IMPL_433_VALUE, SOURCE_LOCATION_IMPL_515_VALUE, SOURCE_LOCATION_IMPL_612_VALUE,
    SOURCE_LOCATION_IMPL_713_VALUE, SOURCE_LOCATION_IMPL_728_VALUE, SOURCE_LOCATION_IMPL_754_VALUE,
    SOURCE_LOCATION_IMPL_783_VALUE, SOURCE_LOCATION_IMPL_800_VALUE, SOURCE_LOCATION_IMPL_808_VALUE,
    SOURCE_LOCATION_IMPL_838_VALUE, SOURCE_LOCATION_IMPL_877_VALUE, SOURCE_LOCATION_IMPL_896_VALUE,
    SOURCE_LOCATION_IMPL_904_VALUE, SOURCE_LOCATION_IMPL_951_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY, PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP, PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP_RESULT,
    PHI_MACHINE_REPRESENTATION_OF_NULL, PHI_MACHINE_REPRESENTATION_OF_REGEXP_DATA,
    PHI_MACHINE_REPRESENTATION_OF_REGEXP_MATCH_INFO, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::builtins::growable_fixed_array_gen::GrowableFixedArray;
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubAssembler, DescriptorIndexNameValue, LookupMode, PrototypeCheckAssembler,
    SlackTrackingMode, ToDirectStringAssembler,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_10, ArrayIncludesHoleyDoublesDescriptorParameterIndices_20,
    ArrayIncludesHoleyDoublesDescriptorParameterIndices_33,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, MachineTypeOf, MachineTypeOfSmi, MachineTypeOf_2, PHI_MACHINE_REPRESENTATION_OF,
    PHI_MACHINE_REPRESENTATION_OF_JS_ANY, PHI_MACHINE_REPRESENTATION_OF_NUMBER, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T, PHI_MACHINE_REPRESENTATION_OF_STRING,
    PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT, TNode, TrustedPointerHandleT, Uint16T, Uint32T, Uint8T,
    UintPtrT, Word32T, WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    BITS_PER_BYTE, BITS_PER_BYTE_LOG2, BranchHint, CHAR_SIZE, GotoHint, INT32_SIZE, INT64_SIZE, OBJECT_ALIGNMENT_MASK,
    TAGGED_SIZE, TAGGED_SIZE_LOG2, UINT32_SIZE, UINT8_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType,
    CodeAssemblerState, ScopedExceptionHandler, TypedCodeAssemblerVariable, cast,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpFlag, JSRegExpResult, JSRegExpResultIndices,
    JSRegExpResultWithIndices, RegExpData, RegExpDataType, bitor,
};
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Null, Oddball};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    InternalizedString, SeqOneByteString, SeqTwoByteString, SlicedString, String, StringEncoding,
};
use crate::src::objects::struct_::Tuple2;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{JSAny, Number, Union, Union4, UnionHeapObject};
use crate::src::regexp::regexp::{RegExp, RegExpCallOrigin, ResultsCache};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::code_entrypoint_tag::REGEXP_ENTRYPOINT_TAG;
use crate::src::sandbox::trusted_pointer_tag::CODE_TRUSTED_POINTER_TAG;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::code_assembler::CodeAssemblerVariable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(RegExpBuiltinsAssembler, base: CodeStubAssembler);

impl RegExpBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }
}

/// The characters of a flat subject that lie in a sequential string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatSubject {
    pub string: TNode<String>,
    /// Has the characters: {string}, or what it is a slice of, or what it was
    /// flattened to.
    pub sequential: TNode<String>,
    /// The first character of {string}. As a raw pointer it is only valid until
    /// the next allocation.
    pub characters: TNode<IntPtrT>,
    pub encoding: StringEncoding,
}

/// Matches of a global regexp, as they lie in the offsets vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerMatches {
    /// The registers of the first match. The first two are its start and end.
    pub registers: TNode<RawPtrT>,
    /// The distance in bytes to the registers of the next match.
    pub size: TNode<IntPtrT>,
    pub count: TNode<IntPtrT>,
}

impl RegExpBuiltinsAssembler {
    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }

    #[inline]
    pub unsafe fn fast_load_last_index(&self, regexp: TNode<JSRegExp>) -> TNode<Smi> {
        cast!(self, self.fast_load_last_index_before_smi_check(regexp), Object, Smi)
    }

    #[inline]
    pub unsafe fn fast_flag_getter_global(&self, regexp: TNode<JSRegExp>) -> TNode<BoolT> {
        self.fast_flag_getter(regexp, JSRegExpFlag::Global)
    }

    #[inline]
    pub unsafe fn advance_string_index_fast(
        &self,
        string: TNode<String>,
        index: TNode<Smi>,
        is_unicode: TNode<BoolT>,
    ) -> TNode<Smi> {
        cast!(self, self.advance_string_index(string, TNode::from_t_node_smi(index), is_unicode, true), Number, Smi)
    }

    #[inline]
    pub unsafe fn advance_string_index_slow(
        &self,
        string: TNode<String>,
        index: TNode<Number>,
        is_unicode: TNode<BoolT>,
    ) -> TNode<Number> {
        self.advance_string_index(string, index, is_unicode, false)
    }
}

impl rt::Destroy for RegExpBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpBuiltinsAssembler) { RegExpBuiltinsAssembler::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchAllAssembler {
    pub base: RegExpBuiltinsAssembler,
}

rt::derives!(RegExpMatchAllAssembler, base: RegExpBuiltinsAssembler);

impl RegExpMatchAllAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { RegExpBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { RegExpBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for RegExpMatchAllAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpMatchAllAssembler) { RegExpMatchAllAssembler::destroy(&*this) }
}

impl Generate {
    /// Tail calls the regular expression interpreter.
    pub unsafe fn RegExpInterpreterTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let interpreter_code_entry = ExternalReference::re_match_for_call_from_js();
        masm.jump(interpreter_code_entry.p());
    }

    /// Tail calls the experimental regular expression engine.
    pub unsafe fn RegExpExperimentalTrampoline(masm: *mut MacroAssembler) {
        let masm = Ptr::new(masm);
        let interpreter_code_entry = ExternalReference::re_experimental_match_for_call_from_js();
        masm.jump(interpreter_code_entry.p());
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn smi_zero(&self) -> TNode<Smi> { self.smi_constant_i32(0) }

    pub unsafe fn int_ptr_zero(&self) -> TNode<IntPtrT> { self.int_ptr_constant(0) }

    /// JavaScript builtins run in their native context, and so do the builtins and
    /// macros here that they call. This saves two dependent loads.
    pub unsafe fn cast_to_native_context(&self, context: TNode<Context>) -> TNode<NativeContext> {
        self.unchecked_cast_t_node::<NativeContext, Context>(context)
    }

    /// The native context has all slots, so there is no need for the bounds check
    /// of LoadContextElementNoCell.
    pub unsafe fn load_native_context_element(
        &self,
        native_context: TNode<NativeContext>,
        slot_index: i32,
    ) -> TNode<Object> {
        self.load_object_field(
            TNode::from_t_node_native_context(native_context),
            Context::offset_of_element_at(slot_index),
        )
    }

    // -----------------------------------------------------------------------------
    // ES6 section 21.2 RegExp Objects

    /// Allocate either a JSRegExpResult or a JSRegExpResultWithIndices (depending
    /// on has_indices) with the given length (the number of captures, including
    /// the match itself), index (the index where the match starts), and input
    /// string.
    pub unsafe fn allocate_regexp_result(
        &self,
        context: TNode<Context>,
        length: TNode<Smi>,
        index: TNode<Smi>,
        input: TNode<String>,
        has_indices: TNode<BoolT>,
        elements_out: Ptr<TNode<FixedArray>>,
    ) -> TNode<JSRegExpResult> {
        // Allocate.

        rt::object!(
            result_has_indices =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            allocated =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let elements_kind = ElementsKind::PACKED_ELEMENTS;
        let no_gc_site = optional_3::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT);
        let length_intptr = self.positive_smi_untag(length);
        let native_context = self.cast_to_native_context(context);
        // Note: The returned `var_elements` may be in young large object space, but
        // `var_array` is guaranteed to be in new space so we could skip write
        // barriers below.
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_array = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(self.base_code_assembler.p())
        );
        self.goto_if(TNode::from_t_node(has_indices), result_has_indices, GotoHint::Fallthrough);
        let map = cast!(
            self,
            self.load_native_context_element(native_context, ContextField::REGEXP_RESULT_MAP_INDEX as i32),
            Object,
            Map
        );
        let mut t = self.allocate_uninitialized_js_array_with_elements(
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSRegExpResult::SIZE,
        );
        Ptr::to(&mut tie_with_2_args(var_array, var_elements)).assign_pair(t.p());
        self.goto(allocated);
        self.bind(result_has_indices);
        let map = cast!(
            self,
            self.load_native_context_element(native_context, ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32),
            Object,
            Map
        );
        let mut t_2 = self.allocate_uninitialized_js_array_with_elements(
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSRegExpResultWithIndices::SIZE,
        );
        Ptr::to(&mut tie_with_2_args(var_array, var_elements)).assign_pair(t_2.p());
        self.goto(allocated);
        self.bind(allocated);
        // Finish result initialization.

        let result = self.unchecked_cast_t_node::<JSRegExpResult, JSArray>(var_array.value());
        // Load undefined value once here to avoid multiple LoadRoots.
        let undefined_value =
            self.unchecked_cast_t_node::<Oddball, Object>(CodeAssembler::load_root(self, RootIndex::UndefinedValue));
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_js_regexp_result(result),
            JSRegExpResult::INDEX_OFFSET,
            index,
        );
        // TODO(jgruber,turbofan): Could skip barrier but the MemoryOptimizer
        // complains.
        self.store_object_field_object(
            TNode::from_t_node_js_regexp_result(result),
            JSRegExpResult::INPUT_OFFSET,
            TNode::from_t_node_string(input),
        );
        self.store_object_field_no_write_barrier_i32::<Oddball, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_regexp_result(result),
            JSRegExpResult::GROUPS_OFFSET,
            undefined_value,
        );
        rt::object!(
            finish_initialization =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(TNode::from_t_node(has_indices), finish_initialization, GotoHint::Label);
        self.store_object_field_no_write_barrier_i32::<Oddball, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            TNode::from_t_node_js_regexp_result(result),
            JSRegExpResultWithIndices::INDICES_OFFSET,
            undefined_value,
        );
        self.goto(finish_initialization);
        self.bind(finish_initialization);
        // Finish elements initialization.

        self.fill_fixed_array_with_value_fixed_array_base_int_ptr_t(
            elements_kind,
            var_elements.value(),
            self.int_ptr_zero(),
            length_intptr,
            RootIndex::UndefinedValue,
        );
        if !elements_out.is_null() {
            *elements_out.m() = cast!(self, var_elements.value(), FixedArrayBase, FixedArray);
        }
        result
    }

    pub unsafe fn fast_load_last_index_before_smi_check(&self, regexp: TNode<JSRegExp>) -> TNode<Object> {
        // Load the in-object field.
        self.load_object_field(TNode::from_t_node_js_regexp(regexp), FIELD_OFFSET)
    }
}

/// Load the in-object field.
pub const FIELD_OFFSET: i32 = JSRegExp::LAST_INDEX_OFFSET;

impl RegExpBuiltinsAssembler {
    pub unsafe fn slow_load_last_index(&self, context: TNode<Context>, regexp: TNode<JSAny>) -> TNode<JSAny> {
        self.get_property(context, regexp, Handle_2::from_handle(self.isolate().factory().last_index_string()))
    }

    /// The fast-path of StoreLastIndex when regexp is guaranteed to be an unmodified
    /// JSRegExp instance.
    pub unsafe fn fast_store_last_index(&self, regexp: TNode<JSRegExp>, value: TNode<Smi>) {
        // Store the in-object field.
        self.store_object_field(TNode::from_t_node_js_regexp(regexp), FAST_STORE_LAST_INDEX_FIELD_OFFSET, value);
    }
}

/// Store the in-object field.
pub const FAST_STORE_LAST_INDEX_FIELD_OFFSET: i32 = JSRegExp::LAST_INDEX_OFFSET;

impl RegExpBuiltinsAssembler {
    pub unsafe fn slow_store_last_index(&self, context: TNode<Context>, regexp: TNode<JSAny>, value: TNode<Object>) {
        let name = TNode::<String>::from_t_node_internalized_string(
            self.heap_constant_no_hole::<InternalizedString, Handle_2<InternalizedString>>(
                self.isolate().factory().last_index_string(),
            ),
        );
        self.set_property_strict(context, regexp, TNode::from_t_node_string(name), value);
    }

    pub unsafe fn load_regexp_data_from_object(&self, object: TNode<HeapObject>, offset: i32) -> TNode<RegExpData> {
        self.load_trusted_pointer_from_object::<RegExpData, 16>(object, offset)
    }

    /// On a hit, sets {var_result} to a fresh array over the cached parts and jumps
    /// to {if_found}. On a miss, falls through. Mirrors ResultsCache::lookup.
    pub unsafe fn try_regexp_split_cache_lookup(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        data: TNode<RegExpData>,
        mut string: TNode<String>,
        var_result: Ptr<TypedCodeAssemblerVariable<JSArray>>,
        if_found: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let cache = cast!(self, CodeAssembler::load_root(self, RootIndex::RegExpSplitCache), Object, FixedArray);
        // The cache is allocated on the first Enter; until then there is nothing to
        // probe.
        self.goto_if(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_fixed_array(cache),
                TNode::from_t_node_fixed_array_read_only(self.empty_fixed_array_constant()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1788_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let mut key_pattern =
            self.load_object_field(TNode::from_t_node_regexp_data(data), offset_of!(RegExpData, wrapper) as i32);
        let hash = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
            TNode::from_t_node_uint32_t(self.load_name_hash_assume_computed(TNode::from_t_node_string(string))),
        )));
        let size_mask = ResultsCache::REGEXP_SPLIT_RESULTS_CACHE_SIZE - 1;
        let slots_per_entry = ResultsCache::ARRAY_ENTRIES_PER_CACHE_ENTRY;
        let first_index = self.word_and(
            self.word_and(hash, self.int_ptr_constant(size_mask as isize)),
            self.int_ptr_constant(!(ResultsCache::ARRAY_ENTRIES_PER_CACHE_ENTRY - 1) as isize),
        );
        // Read as part of the probe, so a later eviction cannot be observed.
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements = TypedCodeAssemblerVariable::<FixedArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_last_match_cache = TypedCodeAssemblerVariable::<FixedArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            found = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_elements.cast(), var_last_match_cache.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let probe = {
            let cache = cache.p();
            let string = string.p();
            let key_pattern = key_pattern.p();
            move |index: TNode<IntPtrT>, if_no_match: Ptr<CodeAssemblerLabel>| {
                let key_string =
                    self.unsafe_load_fixed_array_element(*cache, index, ResultsCache::STRING_OFFSET * TAGGED_SIZE);
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_object(key_string),
                        TNode::from_t_node_string(*string),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_211_VALUE.p() }),
                    )),
                    if_no_match,
                    GotoHint::None,
                );
                let pattern =
                    self.unsafe_load_fixed_array_element(*cache, index, ResultsCache::PATTERN_OFFSET * TAGGED_SIZE);
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_object(pattern),
                        TNode::from_t_node_object(*key_pattern),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2011_VALUE.p() }),
                    )),
                    if_no_match,
                    GotoHint::None,
                );
                var_elements.assign(cast!(
                    self,
                    self.unsafe_load_fixed_array_element(*cache, index, ResultsCache::ARRAY_OFFSET * TAGGED_SIZE),
                    Object,
                    FixedArray
                ));
                var_last_match_cache.assign(cast!(
                    self,
                    self.unsafe_load_fixed_array_element(*cache, index, ResultsCache::LAST_MATCH_OFFSET * TAGGED_SIZE),
                    Object,
                    FixedArray
                ));
                self.goto(found);
            }
        };
        rt::object!(
            try_second =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        probe(first_index, try_second);
        self.bind(try_second);
        probe(
            self.word_and(
                self.int_ptr_add(first_index, self.int_ptr_constant(slots_per_entry as isize)),
                self.int_ptr_constant(size_mask as isize),
            ),
            miss,
        );
        self.bind(found);
        self.replay_last_match_info(context, string, var_last_match_cache.value());
        // Enter made the elements copy-on-write, so the result can share them: a
        // write copies the backing store instead of clobbering the entry.
        let elements = var_elements.value();
        let array_map = self
            .load_js_array_elements_map_elements_kind(ElementsKind::PACKED_ELEMENTS, self.load_native_context(context));
        var_result.assign(self.allocate_js_array_map(
            array_map,
            TNode::from_t_node_fixed_array(elements),
            self.smi_tag(self.load_fixed_array_base_length(TNode::from_t_node_fixed_array(elements))),
            optional_3::from_nullopt_t(NULLOPT),
            JSArray::HEADER_SIZE,
        ));
        self.goto(if_found);
        self.bind(miss);
    }

    /// Restores LastMatchInfo from a snapshot_last_match_info result. An empty
    /// snapshot means the split loop never matched, so LastMatchInfo is left alone.
    pub unsafe fn replay_last_match_info(
        &self,
        context: TNode<Context>,
        subject: TNode<String>,
        last_match_cache: TNode<FixedArray>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let register_count = self.load_fixed_array_base_length(TNode::from_t_node_fixed_array(last_match_cache));
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(register_count),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            done,
            GotoHint::None,
        );
        let mut match_info = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32),
            Object,
            RegExpMatchInfo
        );
        match_info =
            self.prepare_match_info(context, match_info, self.truncate_int_ptr_to_int32(register_count), subject);
        // Both sides hold the capture offsets as Smis.
        self.copy_range_smi(
            TNode::from_t_node_regexp_match_info(match_info),
            <TaggedArrayBase<RegExpMatchInfo, Smi>>::offset_of_element_at(0),
            TNode::from_t_node_fixed_array(last_match_cache),
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
            register_count,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.goto(done);
        self.bind(done);
    }

    /// Records the match LastMatchInfo currently holds, for a later hit to replay.
    /// Returns the empty array if the split loop never matched.
    pub unsafe fn snapshot_last_match_info(
        &self,
        context: TNode<Context>,
        did_match: TNode<BoolT>,
    ) -> TNode<FixedArray> {
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_result = TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(
                TNode::from_t_node_read_only(self.empty_fixed_array_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_result.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto_if_not(TNode::from_t_node(did_match), done, GotoHint::None);
        let match_info = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler
                .LoadContextElementNoCell_3(context, ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32),
            Object,
            RegExpMatchInfo
        );
        let register_count = self.positive_smi_untag(self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_regexp_match_info(match_info),
            offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32,
        ));
        let snapshot = cast!(
            self,
            self.allocate_fixed_array_int_ptr_t(
                ElementsKind::PACKED_ELEMENTS,
                register_count,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                optional_3::from_nullopt_t(NULLOPT)
            ),
            FixedArrayBase,
            FixedArray
        );
        // Both sides hold the capture offsets as Smis.
        self.copy_range_smi(
            TNode::from_t_node_fixed_array(snapshot),
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
            TNode::from_t_node_regexp_match_info(match_info),
            <TaggedArrayBase<RegExpMatchInfo, Smi>>::offset_of_element_at(0),
            register_count,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        var_result.assign(snapshot);
        self.goto(done);
        self.bind(done);
        var_result.value()
    }

    pub unsafe fn load_capture_count(&self, data: TNode<RegExpData>) -> TNode<Smi> {
        self.load_object_field_as::<Smi, MachineTypeOfSmi>(
            TNode::from_t_node_regexp_data(data),
            offset_of!(RegExpData, capture_count) as i32,
        )
    }

    /// The number of registers for the match and its captures.
    pub unsafe fn load_register_count(&self, data: TNode<RegExpData>) -> TNode<Int32T> {
        // See also: JSRegExp::registers_for_capture_count.
        let offset = offset_of!(RegExpData, capture_count) as i32;
        // A Smi is twice its value already if it has 31 bits.
        let doubled_capture_count: TNode<Int32T> = if smi_values_are31_bits() && TAGGED_SIZE == INT32_SIZE {
            self.load_object_field_as_2::<Int32T>(TNode::from_t_node_regexp_data(data), offset)
        } else {
            self.word32_shl(self.smi_to_int32(self.load_capture_count(data)), self.int32_constant(1))
        };
        self.int32_add(doubled_capture_count, self.int32_constant(2))
    }

    pub unsafe fn registers_for_capture_count(&self, capture_count: TNode<Smi>) -> TNode<Smi> {
        // See also: JSRegExp::registers_for_capture_count.
        self.smi_shl(self.smi_add(capture_count, self.smi_constant_i32(1)), 1)
    }
}

pub const CAN_BUMP_STRINGS: bool = true;

pub const CHARACTERS_OFFSET: i32 = offset_of!(SeqOneByteString, flexible_array_member_data) as i32;

const _: () = assert!(CHARACTERS_OFFSET == offset_of!(SeqTwoByteString, flexible_array_member_data) as i32);

/// Longer substrings are slices.
pub const MAX_COPIED_LENGTH: i32 = (SlicedString::MIN_LENGTH - 1) as i32;

/// Characters are copied in words of 8 bytes. The last one is read together with
/// what is in front of the characters, which may be the header of the string,
/// but not another object. It is written together with what is behind them,
/// which has to be free space. Behind the last character of a string, up to the
/// next multiple of TAGGED_SIZE, there have to be zeros: comparisons rely on
/// them.
pub const WORD_BYTES: i32 = INT64_SIZE;

const _: () = assert!(CHARACTERS_OFFSET >= WORD_BYTES);

const _: () = assert!(WORD_BYTES % TAGGED_SIZE == 0);

impl RegExpBuiltinsAssembler {
    /// The strings below are made in the linear allocation area, without calls and
    /// write barriers. This says whether that is possible at all.
    pub unsafe fn can_bump_strings() -> bool {
        CAN_BUMP_STRINGS && !FlagValues::SINGLE_GENERATION.to_value() && FlagValues::STRING_SLICES.to_value()
    }

    #[inline]
    pub unsafe fn max_substring_size(encoding: StringEncoding) -> i32 {
        const {
            assert!(
                size_of::<SlicedString>()
                    <= (((size_of::<SeqOneByteString>() + MAX_COPIED_LENGTH as usize * size_of::<u8>()) as i32
                        as isize
                        + OBJECT_ALIGNMENT_MASK)
                        & !OBJECT_ALIGNMENT_MASK) as i32 as usize
            )
        };
        if matches!(encoding, StringEncoding::ONE_BYTE_ENCODING) {
            SeqOneByteString::size_for(MAX_COPIED_LENGTH)
        } else {
            SeqTwoByteString::size_for(MAX_COPIED_LENGTH)
        }
    }

    /// Runs {make}, which has to end with a jump, for the characters of {string}.
    /// External strings, and those that aren't flat, are for {if_other}.
    pub unsafe fn dispatch_flat_subject(
        &self,
        string: TNode<String>,
        make: Ptr<function<*const __policy_storage, *const FlatSubject>>,
        if_other: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_sequential = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(string, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_characters = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            one_byte = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            two_byte = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            not_sequential =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let first_character = move |sequential: TNode<String>| {
            self.int_ptr_add(
                self.bitcast_tagged_to_word(TNode::from_t_node_string(sequential)),
                self.int_ptr_constant((CHARACTERS_OFFSET - HEAP_OBJECT_TAG) as isize),
            )
        };
        let map = self.load_map(TNode::from_t_node_string(string));
        self.goto_if_not(TNode::from_t_node(self.is_sequential_string_map(map)), not_sequential, GotoHint::Fallthrough);
        var_characters.assign(first_character(string));
        self.branch_integral_t(
            TNode::from_t_node(self.is_one_byte_string_map(map)),
            one_byte,
            two_byte,
            BranchHint::None,
        );
        self.bind(not_sequential);
        {
            rt::object!(
                to_direct = ToDirectStringAssembler::construct(self.state(), string, Flags::<u32, u32, u32>::new())
            );
            let direct = to_direct.try_to_direct(if_other);
            self.goto_if(TNode::<IntegralT>::from_t_node_word32_t(to_direct.is_external()), if_other, GotoHint::None);
            var_sequential.assign(direct);
            var_characters.assign(self.int_ptr_add(first_character(direct), (*to_direct).offset()));
            self.goto_if(TNode::from_t_node(to_direct.is_one_byte()), one_byte, GotoHint::None);
            const { assert!(UC16_SIZE == 2) };
            var_characters.assign(self.int_ptr_add(var_characters.value(), (*to_direct).offset()));
            self.goto(two_byte);
        }
        self.bind(one_byte);
        make.call::<Ptr<FlatSubject>>(Ptr::to(&mut FlatSubject {
            string,
            sequential: var_sequential.value(),
            characters: var_characters.value(),
            encoding: StringEncoding::ONE_BYTE_ENCODING,
        }));
        self.bind(two_byte);
        make.call::<Ptr<FlatSubject>>(Ptr::to(&mut FlatSubject {
            string,
            sequential: var_sequential.value(),
            characters: var_characters.value(),
            encoding: StringEncoding::TWO_BYTE_ENCODING,
        }));
    }

    /// The free part of the linear allocation area, if it has at least {size}
    /// bytes. They have to include one word that isn't used: the last string may
    /// be written with more than its characters.
    pub unsafe fn linear_allocation_top(
        &self,
        size: TNode<IntPtrT>,
        if_full: Ptr<CodeAssemblerLabel>,
    ) -> TNode<IntPtrT> {
        let top = self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(
            self.isolate_field(IsolateFieldId::NewAllocationInfoTop).to_node_ptr(),
        );
        let limit = self.load::<IntPtrT, MachineTypeOf<IntPtrT>>(
            self.isolate_field(IsolateFieldId::NewAllocationInfoLimit).to_node_ptr(),
        );
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than(
                TNode::from_t_node_int_ptr_t(limit),
                TNode::from_t_node_int_ptr_t(self.int_ptr_add(top, size)),
            )),
            if_full,
            GotoHint::None,
        );
        top
    }

    pub unsafe fn set_linear_allocation_top(&self, old_top: TNode<IntPtrT>, top: TNode<IntPtrT>) {
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            self.isolate_field(IsolateFieldId::NewAllocationInfoTop).to_node_ptr(),
            top.to_node_ptr(),
        );
        if FlagValues::VERIFY_WRITE_BARRIERS.to_value() {
            self.store_no_write_barrier(
                MachineType::PointerRepresentation(),
                self.isolate_field(IsolateFieldId::LastYoungAllocation).to_node_ptr(),
                old_top.to_node_ptr(),
            );
        }
    }

    pub unsafe fn bump_store(&self, address: TNode<IntPtrT>, offset: i32, value: TNode<Object>) {
        self.unsafe_store_no_write_barrier_with_value(
            MachineRepresentation::Tagged,
            address.to_node_ptr(),
            self.int_ptr_constant(offset as isize).to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    pub unsafe fn bump_store_root(&self, address: TNode<IntPtrT>, offset: i32, root: RootIndex) {
        self.bump_store(address, offset, CodeAssembler::load_root(self, root));
    }

    pub unsafe fn bump_store_int32(&self, address: TNode<IntPtrT>, offset: i32, value: TNode<Word32T>) {
        self.store_no_write_barrier_with_value(
            MachineRepresentation::Word32,
            address.to_node_ptr(),
            self.int_ptr_constant(offset as isize).to_node_ptr(),
            value.to_node_ptr(),
        );
    }

    pub unsafe fn bump_tag(&self, address: TNode<IntPtrT>) -> TNode<Object> {
        self.bitcast_word_to_tagged(TNode::from_t_node_int_ptr_t(
            self.int_ptr_add(address, self.int_ptr_constant(HEAP_OBJECT_TAG as isize)),
        ))
    }

    pub unsafe fn character_address(&self, subject: Ptr<FlatSubject>, index: TNode<Int32T>) -> TNode<IntPtrT> {
        let mut offset = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.change_uint32_to_word(TNode::from_t_node_int32_t(index)),
        ));
        if matches!(subject.encoding, StringEncoding::TWO_BYTE_ENCODING) {
            offset = self.word_shl(offset, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)));
        }
        self.int_ptr_add(subject.characters, offset)
    }

    /// The characters in front of {end}, {size} bytes of them, up to a word, at the
    /// start of the word.
    pub unsafe fn load_last_characters(&self, end: TNode<IntPtrT>, size: TNode<Int32T>) -> TNode<IntPtrT> {
        let missing_bits = self
            .word32_shl(self.int32_sub(self.int32_constant(WORD_BYTES), size), self.int32_constant(BITS_PER_BYTE_LOG2));
        self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.word_shr(
            self.load_with_offset::<UintPtrT, MachineTypeOf<UintPtrT>>(
                end.to_node_ptr(),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(-WORD_BYTES as isize)),
            ),
            TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(TNode::from_t_node_int32_t(missing_bits))),
        )))
    }

    /// The string with the characters from {start} to {end} of {subject}. A new
    /// one starts at {var_free}, which moves behind it, by max_substring_size() at
    /// most. {start} may only be negative with {if_unused}, for captures that
    /// didn't take part in the match.
    pub unsafe fn bump_substring(
        &self,
        subject: Ptr<FlatSubject>,
        start: TNode<Int32T>,
        end: TNode<Int32T>,
        var_free: Ptr<TypedCodeAssemblerVariable<IntPtrT>>,
        if_unused: Ptr<CodeAssemblerLabel>,
    ) -> TNode<String> {
        let one_byte = matches!(subject.encoding, StringEncoding::ONE_BYTE_ENCODING);
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_result.cast(), var_free.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            at_most_one =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            copy_or_slice =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slice = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        if !if_unused.is_null() {
            self.goto_if(
                TNode::from_t_node(self.int32_less_than(
                    TNode::from_t_node_int32_t(start),
                    TNode::from_t_node_int32_t(self.int32_constant(0)),
                )),
                if_unused,
                GotoHint::None,
            );
        }
        let length = self.int32_sub(end, start);
        self.branch_integral_t(
            TNode::from_t_node(self.int32_less_than_or_equal(
                TNode::from_t_node_int32_t(length),
                TNode::from_t_node_int32_t(self.int32_constant(1)),
            )),
            at_most_one,
            copy_or_slice,
            BranchHint::None,
        );
        self.bind(at_most_one);
        var_result.assign(TNode::<String>::from_t_node_internalized_string_read_only(self.empty_string_constant()));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(length),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            done,
            GotoHint::None,
        );
        let address = self.character_address(subject, start);
        if one_byte {
            var_result.assign(self.string_from_single_one_byte_char_code(
                self.load::<Uint8T, MachineTypeOf<Uint8T>>(address.to_node_ptr()),
            ));
        } else {
            let code = self.load::<Uint16T, MachineTypeOf<Uint16T>>(address.to_node_ptr());
            self.goto_if(
                TNode::from_t_node(self.uint32_greater_than(
                    TNode::from_t_node_uint16_t(code),
                    TNode::from_t_node_uint32_t(self.uint32_constant(String::MAX_ONE_BYTE_CHAR_CODE as u32)),
                )),
                copy_or_slice,
                GotoHint::None,
            );
            var_result.assign(
                self.string_from_single_one_byte_char_code(self.unchecked_cast_t_node::<Uint8T, Uint16T>(code)),
            );
        }
        self.goto(done);
        self.bind(copy_or_slice);
        var_result.assign(subject.string);
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(length),
                TNode::from_t_node_uint32_t(self.load_string_length_as_word32(subject.string)),
            )),
            done,
            GotoHint::None,
        );
        let free = var_free.value();
        var_result.assign(self.unchecked_cast_t_node::<String, Object>(self.bump_tag(free)));
        self.bump_store_int32(
            free,
            offset_of!(String, base.raw_hash_field) as i32,
            TNode::from_t_node_int32_t(self.int32_constant(Name::EMPTY_HASH_FIELD)),
        );
        self.bump_store_int32(free, offset_of!(String, length) as i32, TNode::from_t_node_int32_t(length));
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(length),
                TNode::from_t_node_int32_t(self.int32_constant(MAX_COPIED_LENGTH)),
            )),
            slice,
            GotoHint::None,
        );
        {
            self.bump_store_root(
                free,
                offset_of!(HeapObject, map) as i32,
                if one_byte { RootIndex::SeqOneByteStringMap } else { RootIndex::SeqTwoByteStringMap },
            );
            let size: TNode<Int32T> = if one_byte { length } else { self.word32_shl(length, self.int32_constant(1)) };
            let characters_end = self.character_address(subject, end);
            let to = self.int_ptr_add(free, self.int_ptr_constant(CHARACTERS_OFFSET as isize));
            let store_last_word = {
                let size = size.p();
                move |offset: i32| {
                    self.store_no_write_barrier_with_value(
                        MachineRepresentation::Word64,
                        to.to_node_ptr(),
                        self.int_ptr_constant(offset as isize).to_node_ptr(),
                        self.load_last_characters(characters_end, self.int32_sub(*size, self.int32_constant(offset)))
                            .to_node_ptr(),
                    );
                }
            };
            rt::object!(
                more = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                copied =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.int32_greater_than(
                    TNode::from_t_node_int32_t(size),
                    TNode::from_t_node_int32_t(self.int32_constant(WORD_BYTES)),
                )),
                more,
                GotoHint::None,
            );
            store_last_word(0);
            self.goto(copied);
            self.bind(more);
            let from = self.character_address(subject, start);
            let copy_word = move |offset: i32| {
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::Word64,
                    to.to_node_ptr(),
                    self.int_ptr_constant(offset as isize).to_node_ptr(),
                    self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
                        from.to_node_ptr(),
                        TNode::from_t_node_int_ptr_t(self.int_ptr_constant(offset as isize)),
                    )
                    .to_node_ptr(),
                );
            };
            copy_word(0);
            if one_byte {
                const { assert!(MAX_COPIED_LENGTH <= 2 * WORD_BYTES) };
                store_last_word(WORD_BYTES);
            } else {
                const { assert!(MAX_COPIED_LENGTH * UC16_SIZE <= 3 * WORD_BYTES) };
                rt::object!(
                    two_words = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    three_words = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.int32_greater_than(
                        TNode::from_t_node_int32_t(size),
                        TNode::from_t_node_int32_t(self.int32_constant(2 * WORD_BYTES)),
                    )),
                    three_words,
                    two_words,
                    BranchHint::None,
                );
                self.bind(three_words);
                copy_word(WORD_BYTES);
                store_last_word(2 * WORD_BYTES);
                self.goto(copied);
                self.bind(two_words);
                store_last_word(WORD_BYTES);
            }
            self.goto(copied);
            self.bind(copied);
            var_free.assign(self.int_ptr_add(
                free,
                self.align_to_allocation_alignment(self.word_and(
                    self.int_ptr_add(
                        self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                            self.change_uint32_to_word(TNode::from_t_node_int32_t(size)),
                        )),
                        self.int_ptr_constant(CHARACTERS_OFFSET as isize + OBJECT_ALIGNMENT_MASK),
                    ),
                    self.int_ptr_constant(!OBJECT_ALIGNMENT_MASK),
                )),
            ));
            self.goto(done);
        }
        self.bind(slice);
        self.bump_store_root(
            free,
            offset_of!(HeapObject, map) as i32,
            if one_byte { RootIndex::SlicedOneByteStringMap } else { RootIndex::SlicedTwoByteStringMap },
        );
        self.bump_store(free, offset_of!(SlicedString, parent) as i32, TNode::from_t_node_string(subject.sequential));
        let parent_characters = self.int_ptr_add(
            self.bitcast_tagged_to_word(TNode::from_t_node_string(subject.sequential)),
            self.int_ptr_constant((CHARACTERS_OFFSET - HEAP_OBJECT_TAG) as isize),
        );
        let mut offset = self.int_ptr_sub(self.character_address(subject, start), parent_characters);
        if !one_byte {
            offset = self.word_sar(offset, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)));
        }
        self.bump_store(free, offset_of!(SlicedString, offset) as i32, TNode::from_t_node_smi(self.smi_tag(offset)));
        var_free.assign(self.int_ptr_add(free, self.int_ptr_constant(size_of::<SlicedString>() as isize)));
        self.goto(done);
        self.bind(done);
        var_result.value()
    }

    /// The same for a single string. This is what the builtin SubString does, but
    /// the common case is inline.
    pub unsafe fn allocate_substring(
        &self,
        context: TNode<Context>,
        string: TNode<String>,
        start: TNode<Int32T>,
        end: TNode<Int32T>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            call = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        if Self::can_bump_strings() {
            self.dispatch_flat_subject(
                string,
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *const FlatSubject>>(rt::function!(
                        move |subject: Ptr<FlatSubject>| {
                            let top = self.linear_allocation_top(
                                self.int_ptr_constant(
                                    Self::max_substring_size(subject.encoding).wrapping_add(WORD_BYTES) as isize,
                                ),
                                call,
                            );
                            rt::object!(
                                TypedCodeAssemblerVariable<IntPtrT>,
                                var_free = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                                >(top, self.base_code_assembler.p())
                            );
                            var_result.assign(self.bump_substring(subject, start, end, var_free, Ptr::null()));
                            self.set_linear_allocation_top(top, var_free.value());
                            self.goto(out);
                        }
                    ))
                    .0,
                ),
                call,
            );
        } else {
            self.goto(call);
        }
        self.bind(call);
        var_result.assign(cast!(
            self,
            self.call_builtin_with_3_args::<Object, String, Smi, Smi>(
                builtin::SubString,
                TNode::from_t_node_context(context),
                string,
                self.smi_from_int32(start),
                self.smi_from_int32(end)
            ),
            Object,
            String
        ));
        self.goto(out);
        self.bind(out);
        var_result.value()
    }

    /// The result and the strings in it for the common case: a regexp without
    /// indices (/d), a flat subject. The array, its elements and all new strings are
    /// one allocation. Everything else, and a full allocation area, is for
    /// RegExpConstructResult.
    pub unsafe fn construct_new_result_from_match_info(
        &self,
        mut context: TNode<Context>,
        mut regexp: TNode<JSRegExp>,
        mut data: TNode<RegExpData>,
        mut match_info: TNode<RegExpMatchInfo>,
        mut string: TNode<String>,
    ) -> TNode<JSRegExpResult> {
        rt::object!(
            TypedCodeAssemblerVariable<JSRegExpResult>,
            var_result = TypedCodeAssemblerVariable::<JSRegExpResult>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP_RESULT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_result.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let make = ConstructNewResultFromMatchInfoClosure {
            this_: self.p(),
            data: data.p(),
            slow,
            context: context.p(),
            match_info: match_info.p(),
            string: string.p(),
            var_result,
            out,
            regexp: regexp.p(),
        };
        if Self::can_bump_strings() {
            self.goto_if(
                TNode::from_t_node(self.is_set_smi(
                    self.load_object_field_as::<Smi, MachineTypeOfSmi>(
                        TNode::from_t_node_regexp_data(data),
                        offset_of!(RegExpData, flags) as i32,
                    ),
                    JSRegExpFlag::HasIndices as i32,
                )),
                slow,
                GotoHint::None,
            );
            let string_2 = string;
            rt::object!(
                function<*const __policy_storage, *const FlatSubject>,
                t = function::<*const __policy_storage, *const FlatSubject>::construct::<
                    ConstructNewResultFromMatchInfoClosure,
                >(make)
            );
            self.dispatch_flat_subject(string_2, t, slow);
        } else {
            self.goto(slow);
        }
        self.bind(slow);
        var_result.assign(self.unchecked_cast_t_node::<JSRegExpResult, Object>(
            self.call_builtin_with_3_args::<Object, JSRegExp, RegExpMatchInfo, String>(
                builtin::RegExpConstructResult,
                TNode::from_t_node_context(context),
                regexp,
                match_info,
                string,
            ),
        ));
        self.goto(out);
        self.bind(out);
        var_result.value()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructNewResultFromMatchInfoClosure {
    pub this_: Ptr<RegExpBuiltinsAssembler>,
    pub data: Ptr<TNode<RegExpData>>,
    pub slow: Ptr<CodeAssemblerLabel>,
    pub context: Ptr<TNode<Context>>,
    pub match_info: Ptr<TNode<RegExpMatchInfo>>,
    pub string: Ptr<TNode<String>>,
    pub var_result: Ptr<TypedCodeAssemblerVariable<JSRegExpResult>>,
    pub out: Ptr<CodeAssemblerLabel>,
    pub regexp: Ptr<TNode<JSRegExp>>,
}

impl ConstructNewResultFromMatchInfoClosure {
    #[inline]
    pub unsafe fn call(&self, subject: Ptr<FlatSubject>) {
        let elements = JSRegExpResult::SIZE;
        let first_element: i32 = 36;
        let length = self.this_.int_ptr_add(
            self.this_.positive_smi_untag(self.this_.load_capture_count(*self.data)),
            self.this_.int_ptr_constant(1),
        );
        let top = self.this_.linear_allocation_top(
            self.this_.int_ptr_add(
                self.this_.int_ptr_mul(
                    length,
                    self.this_.int_ptr_constant(
                        TAGGED_SIZE.wrapping_add(RegExpBuiltinsAssembler::max_substring_size(subject.encoding))
                            as isize,
                    ),
                ),
                self.this_.int_ptr_constant((first_element + WORD_BYTES) as isize),
            ),
            self.slow,
        );
        self.this_.bump_store(
            top,
            offset_of!(HeapObject, map) as i32,
            self.this_.load_native_context_element(
                self.this_.cast_to_native_context(*self.context),
                ContextField::REGEXP_RESULT_MAP_INDEX as i32,
            ),
        );
        self.this_.bump_store_root(
            top,
            offset_of!(JSRegExpResult, base.base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.this_.bump_store(
            top,
            offset_of!(JSRegExpResult, base.base.elements) as i32,
            self.this_.bump_tag(self.this_.int_ptr_add(top, self.this_.int_ptr_constant(elements as isize))),
        );
        self.this_.bump_store(
            top,
            offset_of!(JSRegExpResult, base.length) as i32,
            TNode::from_t_node_smi(self.this_.smi_tag(length)),
        );
        self.this_.bump_store(
            top,
            JSRegExpResult::INDEX_OFFSET,
            TNode::from_t_node_smi(self.this_.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
                *self.match_info,
                self.this_.int_ptr_constant(0),
                0,
            )),
        );
        self.this_.bump_store(top, JSRegExpResult::INPUT_OFFSET, TNode::from_t_node_string(*self.string));
        self.this_.bump_store_root(top, JSRegExpResult::GROUPS_OFFSET, RootIndex::UndefinedValue);
        self.this_.bump_store_root(
            top,
            JSRegExpResult::SIZE.wrapping_add(offset_of!(HeapObject, map) as i32),
            RootIndex::FixedArrayMap,
        );
        self.this_.bump_store_int32(
            top,
            JSRegExpResult::SIZE.wrapping_add(offset_of!(FixedArray, base.base.length) as i32),
            TNode::from_t_node_int32_t(self.this_.truncate_int_ptr_to_int32(length)),
        );
        // The free space behind the strings so far.
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_free = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.this_.int_ptr_add(
                    self.this_.int_ptr_add(top, self.this_.times_tagged_size(length)),
                    self.this_.int_ptr_constant(first_element as isize)
                ),
                self.this_.base_code_assembler.p()
            )
        );
        let add_string = move |index: TNode<IntPtrT>, if_unused: Ptr<CodeAssemblerLabel>| {
            let registers = self.this_.word_shl(index, TNode::from_t_node_int_ptr_t(self.this_.int_ptr_constant(1)));
            let start = self.this_.smi_to_int32(
                self.this_.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
                    *self.match_info,
                    registers,
                    0,
                ),
            );
            let end = self.this_.smi_to_int32(
                self.this_.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
                    *self.match_info,
                    registers,
                    1 * TAGGED_SIZE,
                ),
            );
            self.this_.bump_store(
                self.this_.int_ptr_add(top, self.this_.times_tagged_size(index)),
                first_element,
                TNode::from_t_node_string(self.this_.bump_substring(subject, start, end, var_free, if_unused)),
            );
        };
        // The first string is the match itself. Many regexps have no captures.
        add_string(self.this_.int_ptr_constant(0), Ptr::null());
        rt::object!(
            no_captures =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            captures =
                CodeAssemblerLabel::construct(self.this_.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.this_.branch_integral_t(
            TNode::from_t_node(self.this_.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.this_.int_ptr_constant(1)),
            )),
            no_captures,
            captures,
            BranchHint::None,
        );
        let commit = move || {
            self.this_.set_linear_allocation_top(top, var_free.value());
            self.var_result
                .assign(self.this_.unchecked_cast_t_node::<JSRegExpResult, Object>(self.this_.bump_tag(top)));
        };
        self.this_.bind(no_captures);
        commit();
        self.this_.goto(self.out);
        self.this_.bind(captures);
        {
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.this_.int_ptr_constant(1), self.this_.base_code_assembler.p())
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    self.this_.base_code_assembler.p(),
                    initializer_list::of(&[var_index.cast(), var_free.cast()]),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                unused = CodeAssemblerLabel::construct(
                    self.this_.base_code_assembler.p(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                next = CodeAssemblerLabel::construct_with_merged_variable(
                    self.this_.base_code_assembler.p(),
                    var_free.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.this_.goto(loop_);
            self.this_.bind(loop_);
            add_string(var_index.value(), unused);
            self.this_.goto(next);
            // The start of captures that didn't take part in the match is -1. The
            // experimental engine may set their end.
            self.this_.bind(unused);
            self.this_.bump_store_root(
                self.this_.int_ptr_add(top, self.this_.times_tagged_size(var_index.value())),
                first_element,
                RootIndex::UndefinedValue,
            );
            self.this_.goto(next);
            self.this_.bind(next);
            self.this_.increment::<IntPtrT>(var_index, 1);
            self.this_.goto_if(
                TNode::from_t_node(self.this_.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(var_index.value()),
                    TNode::from_t_node_int_ptr_t(length),
                )),
                loop_,
                GotoHint::None,
            );
        }
        commit();
        // Only regexps with captures can have names for them, and only irregexp has
        // captures. The field is zero if there are no names.
        self.this_.goto_if(
            TNode::from_t_node(self.this_.tagged_equal(
                TNode::<UnionHeapObject>::from_t_node_smi_union_smi_2(
                    self.this_.load_protected_pointer_field::<Union<Smi, TrustedFixedArray>>(
                        TNode::from_t_node_regexp_data(*self.data),
                        offset_of!(IrRegExpData, capture_name_map) as i32,
                    ),
                ),
                TNode::from_t_node_smi(self.this_.smi_zero()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_808_VALUE.p() }),
            )),
            self.out,
            GotoHint::None,
        );
        self.this_.call_builtin_with_2_args::<Object, JSRegExp, JSRegExpResult>(
            builtin::RegExpAddNamedCaptures,
            TNode::from_t_node_context(*self.context),
            *self.regexp,
            self.var_result.value(),
        );
        self.this_.goto(self.out);
    }
}

impl RegExpBuiltinsAssembler {
    /// The general version of construct_new_result_from_match_info.
    pub unsafe fn construct_any_result_from_match_info(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        match_info: TNode<RegExpMatchInfo>,
        string: TNode<String>,
    ) -> TNode<JSRegExpResult> {
        rt::object!(
            named_captures =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            maybe_build_indices =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let num_indices = self.positive_smi_untag(cast!(
            self,
            self.load_object_field(
                TNode::from_t_node_regexp_match_info(match_info),
                offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32
            ),
            Object,
            Smi
        ));
        let num_results = self.smi_tag(self.word_shr_int_ptr_t(num_indices, 1));
        let start = self.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
            match_info,
            self.int_ptr_constant(0),
            0,
        );
        let end = self.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
            match_info,
            self.int_ptr_constant(1),
            0,
        );
        // Calculate the substring of the first match before creating the result array
        // to avoid an unnecessary write barrier storing the first result.

        let first = cast!(
            self,
            self.call_builtin_with_3_args::<Object, String, Smi, Smi>(
                builtin::SubString,
                TNode::from_t_node_context(context),
                string,
                start,
                end
            ),
            Object,
            String
        );
        // Load flags and check if the result object needs to have indices.
        let flags = cast!(
            self,
            self.load_object_field(TNode::from_t_node_js_regexp(regexp), offset_of!(JSRegExp, flags) as i32),
            Object,
            Smi
        );
        let has_indices = self.is_set_smi(flags, JSRegExpFlag::HasIndices as i32);
        let mut result_elements = TNode::<FixedArray>::new();
        let result = self.allocate_regexp_result(context, num_results, start, string, has_indices, result_elements.p());
        self.unsafe_store_fixed_array_element_object(
            result_elements,
            0,
            TNode::from_t_node_string(first),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // If no captures exist we can skip named capture handling as well.
        self.goto_if(
            TNode::from_t_node(self.smi_equal(num_results, self.smi_constant_i32(1))),
            maybe_build_indices,
            GotoHint::None,
        );
        // Store all remaining captures.
        let limit = num_indices;
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_from_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(2), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_to_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(1), self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_from_cursor.cast(), var_to_cursor.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_);
        self.bind(loop_);
        {
            let from_cursor = var_from_cursor.value();
            let to_cursor = var_to_cursor.value();
            let start_cursor =
                self.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(match_info, from_cursor, 0);
            rt::object!(
                next_iter =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.smi_equal(start_cursor, self.smi_constant_i32(-1))),
                next_iter,
                GotoHint::None,
            );
            let from_cursor_plus1 = self.int_ptr_add(from_cursor, self.int_ptr_constant(1));
            let end_cursor = self.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
                match_info,
                from_cursor_plus1,
                0,
            );
            let capture = cast!(
                self,
                self.call_builtin_with_3_args::<Object, String, Smi, Smi>(
                    builtin::SubString,
                    TNode::from_t_node_context(context),
                    string,
                    start_cursor,
                    end_cursor
                ),
                Object,
                String
            );
            self.unsafe_store_fixed_array_element_int_ptr_t_object(
                result_elements,
                to_cursor,
                TNode::from_t_node_string(capture),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
            );
            self.goto(next_iter);
            self.bind(next_iter);
            var_from_cursor.assign(self.int_ptr_add(from_cursor, self.int_ptr_constant(2)));
            var_to_cursor.assign(self.int_ptr_add(to_cursor, self.int_ptr_constant(1)));
            self.branch_integral_t(
                TNode::from_t_node(self.uint_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(var_from_cursor.value()),
                    TNode::from_t_node_int_ptr_t(limit),
                )),
                loop_,
                named_captures,
                BranchHint::None,
            );
        }
        self.bind(named_captures);
        self.call_builtin_with_2_args::<Object, JSRegExp, JSRegExpResult>(
            builtin::RegExpAddNamedCaptures,
            TNode::from_t_node_context(context),
            regexp,
            result,
        );
        self.goto(maybe_build_indices);
        // Build indices if needed (i.e. if the /d flag is present) after named
        // capture groups are processed.
        self.bind(maybe_build_indices);
        self.goto_if_not(TNode::from_t_node(has_indices), out, GotoHint::Label);
        let indices = self.unchecked_cast_t_node::<JSRegExpResultIndices, Object>(
            self.call_runtime_with_2_args_2::<Object, JSRegExp, RegExpMatchInfo>(
                FunctionId::RegExpBuildIndices,
                TNode::from_t_node_context(context),
                regexp,
                match_info,
            ),
        );
        self.store_object_field_object(
            TNode::from_t_node_js_regexp_result(result),
            JSRegExpResultWithIndices::INDICES_OFFSET,
            TNode::<Object>::from_t_node_js_regexp_result_indices(indices),
        );
        self.goto(out);
        self.bind(out);
        result
    }
}

impl Generate {
    pub unsafe fn RegExpConstructResult(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        rt::object!(assembler = RegExpConstructResultAssembler::construct(state));
        state.set_initial_debug_information(
            c"RegExpConstructResult".p(),
            c"../../src/builtins/builtins-regexp-gen.cc".p(),
            830,
        );
        assembler.emit_builtin_prolog(builtin::RegExpConstructResult);
        assembler.generate_regexp_construct_result_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpConstructResultAssembler {
    pub base: RegExpBuiltinsAssembler,
}

rt::derives!(RegExpConstructResultAssembler, base: RegExpBuiltinsAssembler);

impl RegExpConstructResultAssembler {
    pub unsafe fn generate_regexp_construct_result_impl(&self) {
        let regexp = self.parameter::<JSRegExp>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::RegExp,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_299_VALUE.p() }),
        );
        let match_info = self.parameter::<RegExpMatchInfo>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::MatchInfo,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1846_VALUE.p() }),
        );
        let string = self.parameter::<String>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1891_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_20::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_800_VALUE.p() }),
        );
        self.return_(TNode::from_t_node_js_regexp_result(
            self.construct_any_result_from_match_info(context, regexp, match_info, string),
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegExpBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_20,
        loc: SourceLocation,
    ) -> TNode<T> {
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { RegExpBuiltinsAssembler::construct(self, state); }
}

impl rt::Destroy for RegExpConstructResultAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpConstructResultAssembler) { RegExpConstructResultAssembler::destroy(&*this) }
}

impl Generate {
    /// Adds the "groups" object to a result if the regexp has named captures.
    pub unsafe fn RegExpAddNamedCaptures(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Adds the "groups" object to a result if the regexp has named captures.
        rt::object!(assembler = RegExpAddNamedCapturesAssembler::construct(state));
        state.set_initial_debug_information(
            c"RegExpAddNamedCaptures".p(),
            c"../../src/builtins/builtins-regexp-gen.cc".p(),
            839,
        );
        assembler.emit_builtin_prolog(builtin::RegExpAddNamedCaptures);
        assembler.generate_regexp_add_named_captures_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpAddNamedCapturesAssembler {
    pub base: RegExpBuiltinsAssembler,
}

rt::derives!(RegExpAddNamedCapturesAssembler, base: RegExpBuiltinsAssembler);

impl RegExpAddNamedCapturesAssembler {
    pub unsafe fn generate_regexp_add_named_captures_impl(&self) {
        let regexp = self.parameter::<JSRegExp>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_33::RegExp,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_360_VALUE.p() }),
        );
        let result = self.unchecked_parameter(ArrayIncludesHoleyDoublesDescriptorParameterIndices_33::Result);
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_33::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_838_VALUE.p() }),
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        {
            // Preparations for named capture properties. Exit early if the result does
            // not have any named captures to minimize performance impact.

            let data = self
                .load_regexp_data_from_object(TNode::from_t_node_js_regexp(regexp), offset_of!(JSRegExp, data) as i32);
            // We reach this point only if captures exist, implying that the assigned
            // regexp engine must be able to handle captures.
            self.fast_check(
                self.has_instance_type(TNode::from_t_node_regexp_data(data), instance_types::IR_REG_EXP_DATA_TYPE),
            );
            // The names fixed array associates names at even indices with a capture
            // index at odd indices.
            let maybe_names = self.load_protected_pointer_field::<Union<Smi, TrustedFixedArray>>(
                TNode::from_t_node_regexp_data(data),
                offset_of!(IrRegExpData, capture_name_map) as i32,
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::<UnionHeapObject>::from_t_node_smi_union_smi_2(maybe_names),
                    TNode::from_t_node_smi(self.smi_zero()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1032_VALUE.p() }),
                )),
                out,
                GotoHint::Label,
            );
            // One or more named captures exist, add a property for each one.
            let names = self.trusted_cast::<TrustedFixedArray, Union<Smi, TrustedFixedArray>>(
                maybe_names,
                c"from RegExpData".p(),
                Ptr::new(rt::EMPTY.as_ptr()),
            );
            let names_length = self.load_word_array_length_trusted_fixed_array(names);
            // Allocate a new object to store the named capture properties.
            // TODO(jgruber): Could be optimized by adding the object map to the heap
            // root list.

            let num_properties = self.word_sar_i32(names_length, 1);
            let native_context = self.cast_to_native_context(context);
            let result_elements = cast!(
                self,
                self.load_elements(TNode::from_t_node_js_regexp_result(result)),
                FixedArrayBase,
                FixedArray
            );
            let map = self.load_slow_object_with_null_prototype_map(native_context);
            let properties = TNode::<HeapObject>::from_t_node_name_dictionary(self.allocate_name_dictionary_int_ptr_t(
                num_properties,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ));
            let group_object = self.allocate_js_object_from_map(
                map,
                optional_3::from_value_2(properties),
                optional_3::from_nullopt_t(NULLOPT),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            );
            self.store_object_field_object(
                TNode::from_t_node_js_regexp_result(result),
                JSRegExpResult::GROUPS_OFFSET,
                TNode::from_t_node_js_object(group_object),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_i = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.int_ptr_zero(), self.base_code_assembler.p())
            );
            rt::object!(
                inner_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_i.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.goto(inner_loop);
            self.bind(inner_loop);
            let i = var_i.value();
            let i_plus_1 = self.int_ptr_add(i, self.int_ptr_constant(1));
            let i_plus_2 = self.int_ptr_add(i_plus_1, self.int_ptr_constant(1));
            let name = cast!(
                self,
                self.base_torque_generated_exported_macros_assembler.LoadTrustedFixedArrayObjects(names, i),
                Object,
                String
            );
            let index = cast!(
                self,
                self.base_torque_generated_exported_macros_assembler.LoadTrustedFixedArrayObjects(names, i_plus_1),
                Object,
                Smi
            );
            let capture = cast!(
                self,
                self.load_fixed_array_element_t_node::<IntPtrT>(
                    result_elements,
                    self.smi_untag(index),
                    0,
                    CheckBounds::Always
                ),
                Object,
                HeapObject
            );
            // TODO(v8:8213): For maintainability, we should call a CSA/Torque
            // implementation of create_data_property instead.

            // At this point the spec says to call create_data_property. However, we can
            // skip most of the steps and go straight to adding/updating a dictionary
            // entry because we know a bunch of useful facts:
            // - All keys are non-numeric internalized strings
            // - Receiver has no prototype
            // - Receiver isn't used as a prototype
            // - Receiver isn't any special object like a Promise intrinsic object
            // - Receiver is extensible
            // - Receiver has no interceptors
            rt::object!(
                add_dictionary_property_slow =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                add_name_entry = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                duplicate_name = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(cast!(self, properties, HeapObject, NameDictionary), TNode::from_t_node_string(name), duplicate_name, var_name_index, add_name_entry, LookupMode::FindExistingOrInsertionIndex);
            self.bind(duplicate_name);
            self.goto_if(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_heap_object(capture),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_904_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            self.store_value_by_key_index(
                cast!(self, properties, HeapObject, NameDictionary),
                var_name_index.value(),
                TNode::from_t_node_heap_object(capture),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            self.goto(next);
            self.bind(add_name_entry);
            self.add_to_dictionary(
                cast!(self, properties, HeapObject, NameDictionary),
                TNode::from_t_node_string(name),
                TNode::from_t_node_heap_object(capture),
                add_dictionary_property_slow,
                optional_3::from_value(var_name_index.value()),
            );
            self.goto(next);
            self.bind(next);
            var_i.assign(i_plus_2);
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_greater_than_or_equal(
                    TNode::from_t_node_int_ptr_t(var_i.value()),
                    TNode::from_t_node_int_ptr_t(names_length),
                )),
                out,
                inner_loop,
                BranchHint::None,
            );
            self.bind(add_dictionary_property_slow);
            // If the dictionary needs resizing, the above Add call will jump here
            // before making any changes. This shouldn't happen because we allocated
            // the dictionary with enough space above.
            self.unreachable();
        }
        self.bind(out);
        self.return_(TNode::from_t_node_undefined_read_only(self.undefined_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegExpBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_33,
        loc: SourceLocation,
    ) -> TNode<T> {
        // Adds the "groups" object to a result if the regexp has named captures.
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        RegExpBuiltinsAssembler::construct(self, state);
        // Adds the "groups" object to a result if the regexp has named captures.
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_33,
    ) -> TNode<JSRegExpResult> {
        // Adds the "groups" object to a result if the regexp has named captures.
        CodeAssembler::unchecked_parameter::<JSRegExpResult>(self, index as i32)
    }
}

impl rt::Destroy for RegExpAddNamedCapturesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpAddNamedCapturesAssembler) { RegExpAddNamedCapturesAssembler::destroy(&*this) }
}

impl RegExpBuiltinsAssembler {
    /// Loads {var_string_start} and {var_string_end} with the corresponding
    /// offsets into the given {string_data}.
    pub unsafe fn get_string_pointers(
        &self,
        string_data: TNode<RawPtrT>,
        offset: TNode<IntPtrT>,
        last_index: TNode<IntPtrT>,
        string_length: TNode<IntPtrT>,
        encoding: StringEncoding,
        var_string_start: Ptr<TypedCodeAssemblerVariable<RawPtrT>>,
        var_string_end: Ptr<TypedCodeAssemblerVariable<RawPtrT>>,
    ) {
        rt::dcheck!(CodeAssemblerVariable::rep(&*var_string_start) == MachineType::PointerRepresentation());
        rt::dcheck!(CodeAssemblerVariable::rep(&*var_string_end) == MachineType::PointerRepresentation());
        let kind: ElementsKind = if matches!(encoding, StringEncoding::ONE_BYTE_ENCODING) {
            ElementsKind::UINT8_ELEMENTS
        } else {
            ElementsKind::UINT16_ELEMENTS
        };
        let from_offset = self.element_offset_from_index::<IntPtrT>(self.int_ptr_add(offset, last_index), kind, 0);
        var_string_start.assign(
            self.reinterpret_cast::<RawPtrT>(
                self.int_ptr_add_word_t(
                    TNode::<WordT>::from_t_node_raw_ptr_t(string_data),
                    TNode::from_t_node_int_ptr_t(from_offset),
                )
                .to_node_ptr(),
            ),
        );
        let to_offset = self.element_offset_from_index::<IntPtrT>(self.int_ptr_add(offset, string_length), kind, 0);
        var_string_end.assign(
            self.reinterpret_cast::<RawPtrT>(
                self.int_ptr_add_word_t(
                    TNode::<WordT>::from_t_node_raw_ptr_t(string_data),
                    TNode::from_t_node_int_ptr_t(to_offset),
                )
                .to_node_ptr(),
            ),
        );
    }

    /// Returns the vector and whether the returned vector was dynamically
    /// allocated. Both must be passed to free_regexp_result_vector when done,
    /// even for exceptional control flow.
    pub unsafe fn load_or_allocate_regexp_result_vector(
        &self,
        register_count: TNode<Smi>,
    ) -> pair<TNode<RawPtrT>, TNode<BoolT>> {
        rt::object!(
            if_dynamic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<BoolT>,
            var_is_dynamic = TypedCodeAssemblerVariable::<BoolT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.int32_false_constant(), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_vector = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(
                self.unchecked_cast_t_node::<RawPtrT, IntPtrT>(self.int_ptr_constant(0)),
                self.base_code_assembler.p()
            )
        );
        // Too large?
        self.goto_if(
            TNode::from_t_node(
                self.smi_above(register_count, self.smi_constant_i32(Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE)),
            ),
            if_dynamic,
            GotoHint::Fallthrough,
        );
        let address_of_regexp_static_result_offsets_vector =
            self.external_constant(ExternalReference::address_of_regexp_static_result_offsets_vector(self.isolate()));
        var_vector.assign(self.unchecked_cast::<RawPtrT>(
            self.load_machine_type(
                MachineType::Pointer(),
                address_of_regexp_static_result_offsets_vector.to_node_ptr(),
            ),
        ));
        // Owned by someone else?
        self.goto_if(
            TNode::from_t_node(self.word_equal(
                TNode::<WordT>::from_t_node_raw_ptr_t(var_vector.value()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_dynamic,
            GotoHint::Fallthrough,
        );
        // Take ownership of the static vector. See also:
        // regexp::ResultVectorScope::Initialize.
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            address_of_regexp_static_result_offsets_vector.to_node_ptr(),
            self.int_ptr_constant(0).to_node_ptr(),
        );
        self.goto(out);
        self.bind(if_dynamic);
        var_is_dynamic.assign(self.int32_true_constant());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        var_vector.assign(self.unchecked_cast::<RawPtrT>(
            self.call_c_function_with_2_cargs::<ExternalReference, Int32T>(
                self.external_constant(ExternalReference::allocate_regexp_result_vector()).to_node_ptr(),
                optional_3::from_value(MachineType::Pointer()),
                make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
                make_pair::<MachineType, TNode<Int32T>, _, _, MachineType, TNode<Int32T>>(
                    MachineType::Uint32(),
                    self.smi_to_int32(register_count),
                ),
            ),
        ));
        self.goto(out);
        self.bind(out);
        pair::with_u1(var_vector.value(), var_is_dynamic.value())
    }

    pub unsafe fn free_regexp_result_vector(&self, result_vector: TNode<RawPtrT>, is_dynamic: TNode<BoolT>) {
        rt::object!(
            if_dynamic =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(TNode::from_t_node(is_dynamic), if_dynamic, GotoHint::Fallthrough);
        // The vector must have been allocated.
        // Return ownership of the static vector.
        let address_of_regexp_static_result_offsets_vector =
            self.external_constant(ExternalReference::address_of_regexp_static_result_offsets_vector(self.isolate()));
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            address_of_regexp_static_result_offsets_vector.to_node_ptr(),
            result_vector.to_node_ptr(),
        );
        self.goto(out);
        self.bind(if_dynamic);
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        // void
        self.call_c_function_with_2_cargs::<ExternalReference, RawPtrT>(
            self.external_constant(ExternalReference::free_regexp_result_vector()).to_node_ptr(),
            optional_3::from_value(MachineType::Pointer()),
            make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                MachineType::Pointer(),
                isolate_ptr,
            ),
            make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                MachineType::Pointer(),
                result_vector,
            ),
        );
        self.goto(out);
        self.bind(out);
    }
}

pub const INT32_SIZE_LOG2: i32 = 2;

const _: () = assert!(INT32_SIZE == 1 << INT32_SIZE_LOG2);

impl RegExpBuiltinsAssembler {
    /// Grows {match_info} if it cannot hold {register_count} registers and
    /// initializes its header. The caller fills in the capture offsets.
    pub unsafe fn prepare_match_info(
        &self,
        context: TNode<Context>,
        match_info: TNode<RegExpMatchInfo>,
        register_count: TNode<Int32T>,
        subject: TNode<String>,
    ) -> TNode<RegExpMatchInfo> {
        rt::object!(
            TypedCodeAssemblerVariable<RegExpMatchInfo>,
            var_match_info = TypedCodeAssemblerVariable::<RegExpMatchInfo>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_REGEXP_MATCH_INFO as u8 },
            >(match_info, self.base_code_assembler.p())
        );
        // Check that the last match info has space for the capture registers.
        {
            rt::object!(
                grow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let available_slots =
                self.truncate_int_ptr_to_int32(self.load_word_array_length_regexp_match_info(match_info));
            self.branch_integral_t(
                TNode::from_t_node(self.int32_less_than_or_equal(
                    TNode::from_t_node_int32_t(register_count),
                    TNode::from_t_node_int32_t(available_slots),
                )),
                next,
                grow,
                BranchHint::None,
            );
            self.bind(grow);
            // The captures may still be in the static offsets vector. Own it as long
            // as the runtime has control (see load_or_allocate_regexp_result_vector).
            let address_of_static_vector = self
                .external_constant(ExternalReference::address_of_regexp_static_result_offsets_vector(self.isolate()));
            let static_vector = self.unchecked_cast::<RawPtrT>(
                self.load_machine_type(MachineType::Pointer(), address_of_static_vector.to_node_ptr()),
            );
            self.store_no_write_barrier(
                MachineType::PointerRepresentation(),
                address_of_static_vector.to_node_ptr(),
                self.int_ptr_constant(0).to_node_ptr(),
            );
            var_match_info.assign(cast!(
                self,
                self.call_runtime_with_2_args_2::<Object, RegExpMatchInfo, Smi>(
                    FunctionId::RegExpGrowRegExpMatchInfo,
                    TNode::from_t_node_context(context),
                    match_info,
                    self.smi_from_int32(register_count)
                ),
                Object,
                RegExpMatchInfo
            ));
            self.store_no_write_barrier(
                MachineType::PointerRepresentation(),
                address_of_static_vector.to_node_ptr(),
                static_vector.to_node_ptr(),
            );
            self.goto(next);
            self.bind(next);
        }
        let result = var_match_info.value();
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            TNode::from_t_node_regexp_match_info(result),
            offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32,
            self.smi_from_int32(register_count),
        );
        // Loops match the same subject again and again. Then it is there already, and
        // there is no need for the write barrier either.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let last_subject_offset = offset_of!(RegExpMatchInfo, last_subject) as i32;
            self.goto_if(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(
                        self.load_object_field(TNode::from_t_node_regexp_match_info(result), last_subject_offset),
                    ),
                    TNode::from_t_node_string(subject),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_515_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            self.store_object_field_object(
                TNode::from_t_node_regexp_match_info(result),
                last_subject_offset,
                TNode::from_t_node_string(subject),
            );
            self.goto(next);
            self.bind(next);
        }
        // Undefined stands for the last subject.
        self.store_object_field_root(
            TNode::from_t_node_regexp_match_info(result),
            offset_of!(RegExpMatchInfo, last_input) as i32,
            RootIndex::UndefinedValue,
        );
        result
    }

    pub unsafe fn initialize_match_info_from_registers(
        &self,
        context: TNode<Context>,
        match_info: TNode<RegExpMatchInfo>,
        register_count: TNode<Int32T>,
        subject: TNode<String>,
        result_offsets_vector: TNode<RawPtrT>,
    ) -> TNode<RegExpMatchInfo> {
        let mut prepared_match_info = self.prepare_match_info(context, match_info, register_count, subject);
        // Fill match and capture offsets in match_info. They are located in the
        // region:
        //
        //   result_offsets_vector + 0
        //   ...
        //   result_offsets_vector + register_count * INT32_SIZE.
        //
        // Registers come in pairs. Load each on its own though: irregexp has just
        // stored them one by one, and a load that spans two stores has to wait until
        // both are in the cache.
        let copy_pair = {
            let prepared_match_info = prepared_match_info.p();
            move |index: TNode<IntPtrT>| {
                for i in 0..2i32 {
                    let value = self.load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
                        result_offsets_vector.to_node_ptr(),
                        TNode::from_t_node_int_ptr_t(self.int_ptr_add(
                            self.word_shl(
                                index,
                                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(INT32_SIZE_LOG2 as isize)),
                            ),
                            self.int_ptr_constant((i * INT32_SIZE) as isize),
                        )),
                    );
                    self.store_object_field_no_write_barrier::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                        TNode::from_t_node_regexp_match_info(*prepared_match_info),
                        self.int_ptr_add(
                            self.word_shl(
                                index,
                                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(TAGGED_SIZE_LOG2 as isize)),
                            ),
                            self.int_ptr_constant(
                                <TaggedArrayBase<RegExpMatchInfo, Smi>>::offset_of_element_at(i) as isize
                            ),
                        ),
                        self.smi_from_int32(value),
                    );
                }
            }
        };
        // Many regexps have no captures.
        rt::object!(
            loop_header =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        copy_pair(self.int_ptr_constant(0));
        const { assert!(JSRegExp::ATOM_REGISTER_COUNT == 2) };
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(register_count),
                TNode::from_t_node_int32_t(self.int32_constant(JSRegExp::ATOM_REGISTER_COUNT)),
            )),
            done,
            loop_header,
            BranchHint::None,
        );
        self.bind(loop_header);
        {
            let end = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_int32_t(register_count)),
            ));
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.int_ptr_constant(2), self.base_code_assembler.p())
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.goto(loop_);
            self.bind(loop_);
            copy_pair(var_index.value());
            self.increment::<IntPtrT>(var_index, 2);
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(var_index.value()),
                    TNode::from_t_node_int_ptr_t(end),
                )),
                loop_,
                done,
                BranchHint::None,
            );
        }
        self.bind(done);
        prepared_match_info
    }

    pub unsafe fn regexp_exec_internal_single(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        data: TNode<RegExpData>,
        string: TNode<String>,
        last_index: TNode<Number>,
        if_not_matched: Ptr<CodeAssemblerLabel>,
    ) -> TNode<RegExpMatchInfo> {
        // {last_index} is a canonicalized non-negative number, which implies that any
        // non-Smi last_index is greater than the maximal string length, and the
        // matcher must fail.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_not_smi(TNode::from_t_node_number(last_index))),
            if_not_matched,
            GotoHint::Fallthrough,
        );
        self.regexp_exec_internal_single_smi(
            context,
            regexp,
            data,
            string,
            cast!(self, last_index, Number, Smi),
            if_not_matched,
            Ptr::to(&mut rt::scoped(function::<*const __policy_storage, *mut TNode<RawPtrT>>::new()).0),
        )
    }

    /// Low level logic around the actual call into pattern matching code.
    ///
    /// TODO(jgruber): Callers that either 1. don't need the RegExpMatchInfo, or
    /// 2. need multiple matches, should switch to the new API which passes
    /// results via an offsets vector and allows returning multiple matches per
    /// call. See RegExpExecInternal_Batched.
    ///
    /// {with_registers} can use the registers of the match as the engine left
    /// them.
    pub unsafe fn regexp_exec_internal_single_smi(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        data: TNode<RegExpData>,
        string: TNode<String>,
        last_index: TNode<Smi>,
        if_not_matched: Ptr<CodeAssemblerLabel>,
        with_registers: Ptr<function<*const __policy_storage, *mut TNode<RawPtrT>>>,
    ) -> TNode<RegExpMatchInfo> {
        let register_count = self.load_register_count(data);
        // Space for one match. Unlike the users of load_or_allocate_regexp_result_vector,
        // we don't take ownership of the static vector: the engine writes the
        // captures when it is done, right before it returns, and we copy them before
        // anything else can run. Thus it doesn't matter if regexps that run in
        // between (e.g. in an interrupt handler) use the vector.
        let address_of_static_vector =
            self.external_constant(ExternalReference::address_of_regexp_static_result_offsets_vector(self.isolate()));
        let load_static_vector = move || {
            self.unchecked_cast::<RawPtrT>(
                self.load_machine_type(MachineType::Pointer(), address_of_static_vector.to_node_ptr()),
            )
        };
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_vector = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(load_static_vector(), self.base_code_assembler.p())
        );
        rt::object!(
            allocate = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            exec_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_vector.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Too large, or owned by someone else?
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than(
                TNode::from_t_node_int32_t(register_count),
                TNode::from_t_node_int32_t(self.int32_constant(Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE)),
            )),
            allocate,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word_equal(
                TNode::<WordT>::from_t_node_raw_ptr_t(var_vector.value()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            allocate,
            exec_,
            BranchHint::None,
        );
        self.bind(allocate);
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        var_vector.assign(self.unchecked_cast::<RawPtrT>(
            self.call_c_function_with_2_cargs::<ExternalReference, Int32T>(
                self.external_constant(ExternalReference::allocate_regexp_result_vector()).to_node_ptr(),
                optional_3::from_value(MachineType::Pointer()),
                make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
                make_pair::<MachineType, Ptr<TNode<Int32T>>, _, _, MachineType, TNode<Int32T>>(
                    MachineType::Uint32(),
                    register_count,
                ),
            ),
        ));
        self.goto(exec_);
        self.bind(exec_);
        let mut vector = var_vector.value();
        let free_vector_if_allocated = {
            let vector = vector.p();
            move || {
                rt::object!(
                    free =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.word_equal(
                        TNode::<WordT>::from_t_node_raw_ptr_t(*vector),
                        TNode::<WordT>::from_t_node_raw_ptr_t(load_static_vector()),
                    )),
                    next,
                    free,
                    BranchHint::None,
                );
                self.bind(free);
                let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
                // void
                self.call_c_function_with_2_cargs::<ExternalReference, RawPtrT>(self.external_constant(ExternalReference::free_regexp_result_vector()).to_node_ptr(), optional_3::from_value(MachineType::Pointer()), make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr), make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(MachineType::Pointer(), *vector));
                self.goto(next);
                self.bind(next);
            }
        };
        // Exception handling is necessary to free any allocated memory.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            not_matched =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<RegExpMatchInfo>,
            var_result = TypedCodeAssemblerVariable::<RegExpMatchInfo>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_REGEXP_MATCH_INFO as u8 },
            >(self.base_code_assembler.p())
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            self.regexp_exec_internal(context, regexp, data, string, last_index, vector, register_count, not_matched);
            let last_match_info = cast!(
                self,
                self.load_native_context_element(
                    self.cast_to_native_context(context),
                    ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32
                ),
                Object,
                RegExpMatchInfo
            );
            var_result.assign(self.initialize_match_info_from_registers(
                context,
                last_match_info,
                register_count,
                string,
                vector,
            ));
            if with_registers.to_bool() {
                with_registers.call_2(vector);
            }
            self.goto(out);
        }
        self.bind(if_exception);
        free_vector_if_allocated();
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
        self.bind(not_matched);
        free_vector_if_allocated();
        self.goto(if_not_matched);
        self.bind(out);
        free_vector_if_allocated();
        var_result.value()
    }

    /// Throw out attempts that cannot match without entering the engine, using two
    /// filters built during compilation: (chars & mask) == value over the next four
    /// characters, and a bitset of what a match can start with.  A regexp may have
    /// either, both, or neither, and running both rejects more than either does
    /// alone.  This is RegExpData::quick_check_rejects in CSA.
    ///
    /// {start} points to the first of {length} one-byte characters.
    pub unsafe fn branch_if_quick_check_rejects(
        &self,
        data: TNode<RegExpData>,
        start: TNode<RawPtrT>,
        length: TNode<IntPtrT>,
        if_rejected: Ptr<CodeAssemblerLabel>,
        if_maybe_match: Ptr<CodeAssemblerLabel>,
    ) {
        // Most regexps have neither filter; see RegExpData::HAS_QUICK_CHECK.
        let internal_flags = self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_regexp_data(data),
            offset_of!(RegExpData, internal_flags) as i32,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(
                    self.word32_and_uint32_t(internal_flags, self.uint32_constant(RegExpData::HAS_QUICK_CHECK)),
                ),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            if_maybe_match,
            GotoHint::None,
        );
        rt::object!(
            try_bitset =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Mask first.
        let mask = self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_regexp_data(data),
            offset_of!(RegExpData, quick_check_mask) as i32,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(mask),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            try_bitset,
            GotoHint::None,
        );
        // Four characters have to be left to read four.  The bitset reads only
        // one, so a shorter tail skips ahead to it rather than giving up.
        self.goto_if(
            TNode::from_t_node(self.int_ptr_less_than(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant((UINT32_SIZE / CHAR_SIZE) as isize)),
            )),
            try_bitset,
            GotoHint::None,
        );
        let expected = self.load_object_field_as_2::<Uint32T>(
            TNode::from_t_node_regexp_data(data),
            offset_of!(RegExpData, quick_check_value) as i32,
        );
        let masked_chars = TNode::<Word32T>::from_t_node_uint32_t(
            self.word32_and_uint32_t(self.load::<Uint32T, MachineTypeOf<Uint32T>>(start.to_node_ptr()), mask),
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(masked_chars, TNode::from_t_node_uint32_t(expected))),
            try_bitset,
            if_rejected,
            BranchHint::None,
        );
        // A set bit means "no match can start with this character", so a regexp
        // without a bitset has all zeroes and falls through on its own.  Reads a
        // single character, so unlike the mask it works on a short tail too.
        self.bind(try_bitset);
        self.goto_if(
            TNode::from_t_node(self.int_ptr_equal(
                TNode::from_t_node_int_ptr_t(length),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            )),
            if_maybe_match,
            GotoHint::None,
        );
        let c = TNode::<Uint32T>::from_t_node_uint8_t(self.load::<Uint8T, MachineTypeOf<Uint8T>>(start.to_node_ptr()));
        // RegExpData::quick_check_bitset_bit open-coded, since CSA cannot call it:
        // 'a' (97) is word 3, bit 1, so load at byte offset 12 and shift by 1.
        // This offset is computed rather than constant, and |data| is a trusted
        // object, so the bitset has to cover every value the load above can
        // produce.  It does: |c| is a byte, and the bitset has a bit per byte.
        const { assert!(RegExpData::QUICK_CHECK_BITSET_CHARS == 1 << (UINT8_SIZE * BITS_PER_BYTE)) };
        const { assert!(RegExpData::QUICK_CHECK_BITSET_BITS_PER_WORD == INT32_SIZE * BITS_PER_BYTE) };
        let bits_per_word_log2 = INT32_SIZE_LOG2 + BITS_PER_BYTE_LOG2;
        let word_index = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
            TNode::from_t_node_uint32_t(self.word32_shr(c, self.uint32_constant(bits_per_word_log2 as u32))),
        )));
        let word_offset =
            self.word_shl(word_index, TNode::from_t_node_int_ptr_t(self.int_ptr_constant(INT32_SIZE_LOG2 as isize)));
        let word = self.load_object_field_int_ptr_t_as::<Uint32T>(
            TNode::from_t_node_regexp_data(data),
            self.int_ptr_add(
                self.int_ptr_constant(offset_of!(RegExpData, quick_check_reject_bitset) as isize),
                word_offset,
            ),
        );
        let bit = self.word32_shr(
            word,
            self.word32_and_uint32_t(
                c,
                self.uint32_constant((RegExpData::QUICK_CHECK_BITSET_BITS_PER_WORD - 1) as u32),
            ),
        );
        self.branch_integral_t(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_uint32_t(self.word32_and_uint32_t(bit, self.uint32_constant(1))),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            if_maybe_match,
            if_rejected,
            BranchHint::None,
        );
    }

    /// This is the new API which makes it possible to use the global irregexp
    /// execution mode from within CSA.
    ///
    /// - The result_offsets_vector must be managed by callers.
    /// - This returns the number of matches. Callers must initialize the
    ///   RegExpMatchInfo as needed.
    /// - Subtle: The engine signals 'end of matches' (i.e. there is no further
    ///   match in the string past the last match contained in the
    ///   result_offsets_vector) by returning fewer matches than the
    ///   result_offsets_vector capacity. For example, if the vector could fit 10
    ///   matches, but we return '9', then all matches have been found.
    /// - Subtle: The above point requires that all implementations ALWAYS return
    ///   the maximum number of matches they can.
    /// - With {if_no_match}, this returns only if there is a match.
    pub unsafe fn regexp_exec_internal(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        mut data: TNode<RegExpData>,
        string: TNode<String>,
        last_index: TNode<Smi>,
        result_offsets_vector: TNode<RawPtrT>,
        result_offsets_vector_length: TNode<Int32T>,
        if_no_match: Ptr<CodeAssemblerLabel>,
    ) -> TNode<UintPtrT> {
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_result = TypedCodeAssemblerVariable::<UintPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(self.uint_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<RegExpData>,
            var_data = TypedCodeAssemblerVariable::<RegExpData>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_REGEXP_DATA as u8 },
            >(data, self.base_code_assembler.p())
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            matched = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            no_match = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_irregexp =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            irregexp = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_data.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            retry_experimental =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let traces = false;
        // If lastIndex > string.length then the matcher must fail.

        let int_string_length = self.load_string_length_as_word(string);
        let int_last_index = self.positive_smi_untag(last_index);
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_greater_than(
                TNode::from_t_node_int_ptr_t(int_last_index),
                TNode::from_t_node_int_ptr_t(int_string_length),
            )),
            no_match,
            GotoHint::Fallthrough,
        );
        // Dispatch on the type of the RegExp.
        // Since the type tag is in trusted space, it is safe to interpret
        // RegExpData as IrRegExpData/AtomRegExpData in the respective branches
        // without checks.
        let is_type = {
            let data = data.p();
            move |type_: RegExpDataType| {
                self.smi_equal(
                    self.load_object_field_as::<Smi, MachineTypeOfSmi>(
                        TNode::from_t_node_regexp_data(*data),
                        offset_of!(RegExpData, type_tag) as i32,
                    ),
                    self.smi_constant_regexp_data_type(type_),
                )
            }
        };
        self.branch_integral_t(
            TNode::from_t_node(is_type(RegExpDataType::IRREGEXP)),
            irregexp,
            not_irregexp,
            BranchHint::None,
        );
        self.bind(irregexp);
        // Check (number_of_captures + 1) * 2 <= offsets vector size.
        // Load the irregexp code object and pointers into the subject string. Both
        // depend on whether the string is one- or two-byte.

        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_string_start = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_string_end = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<TrustedPointerHandleT>,
            var_code = TypedCodeAssemblerVariable::<TrustedPointerHandleT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            have_code = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_string_start.cast(), var_string_end.cast(), var_code.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // The first character of {string}.
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_characters = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            one_byte = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_characters.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_direct_one_byte =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        let map = self.load_map(TNode::from_t_node_string(string));
        self.goto_if_not(
            TNode::from_t_node(self.is_sequential_string_map(map)),
            not_direct_one_byte,
            GotoHint::Fallthrough,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_one_byte_string_map(map)),
            not_direct_one_byte,
            GotoHint::Fallthrough,
        );
        var_characters.assign(
            self.reinterpret_cast::<RawPtrT>(
                self.int_ptr_add(
                    self.bitcast_tagged_to_word(TNode::from_t_node_string(string)),
                    self.int_ptr_constant(
                        SeqOneByteString::offset_of_data_start().wrapping_sub(HEAP_OBJECT_TAG) as isize
                    ),
                )
                .to_node_ptr(),
            ),
        );
        self.goto(one_byte);
        self.bind(not_direct_one_byte);
        {
            // Unpack the string. Note that due to SlicedString unpacking (which
            // extracts the parent string and offset), it's not valid to replace
            // `string` with the result of to_direct here. Instead, we rely on in-place
            // flattening done by String::flatten.
            // TODO(jgruber): Consider changing ToDirectStringAssembler behavior here
            // since this aspect is surprising. The result of `to_direct` could always
            // equal the input in length and contents. SlicedString unpacking could
            // happen in `try_to_sequential`.
            rt::object!(
                to_direct = ToDirectStringAssembler::construct(self.state(), string, Flags::<u32, u32, u32>::new())
            );
            to_direct.to_direct();
            let string_data = to_direct.pointer_to_data(runtime);
            rt::object!(
                if_istwobyte =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(TNode::from_t_node(to_direct.is_one_byte()), if_istwobyte, GotoHint::None);
            var_characters.assign(self.raw_ptr_add(string_data, (*to_direct).offset()));
            self.goto(one_byte);
            self.bind(if_istwobyte);
            self.get_string_pointers(
                string_data,
                (*to_direct).offset(),
                int_last_index,
                int_string_length,
                StringEncoding::TWO_BYTE_ENCODING,
                var_string_start,
                var_string_end,
            );
            var_code.assign(self.load_object_field_as_2::<TrustedPointerHandleT>(
                TNode::from_t_node_regexp_data(var_data.value()),
                offset_of!(IrRegExpData, uc16_code) as i32,
            ));
            self.goto(have_code);
        }
        self.bind(one_byte);
        {
            let start = self.raw_ptr_add(var_characters.value(), int_last_index);
            rt::object!(
                maybe_match =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_if_quick_check_rejects(
                var_data.value(),
                start,
                self.int_ptr_sub(int_string_length, int_last_index),
                no_match,
                maybe_match,
            );
            self.bind(maybe_match);
            var_string_start.assign(start);
            var_string_end.assign(self.raw_ptr_add(var_characters.value(), int_string_length));
            var_code.assign(self.load_object_field_as_2::<TrustedPointerHandleT>(
                TNode::from_t_node_regexp_data(var_data.value()),
                offset_of!(IrRegExpData, latin1_code) as i32,
            ));
            self.goto(have_code);
        }
        self.bind(have_code);
        // Check that the irregexp code has been generated for the actual string
        // encoding.

        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_trusted_pointer_handle_t(var_code.value()),
                TNode::from_t_node_int32_t(self.int32_constant(NULL_TRUSTED_POINTER_HANDLE as i32)),
            )),
            runtime,
            GotoHint::None,
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        self.increment_counter(self.isolate().counters().regexp_entry_native(), 1);
        // Set up args for the final call into generated Irregexp code.

        let type_int32 = MachineType::Int32();
        let type_tagged = MachineType::AnyTagged();
        let type_ptr = MachineType::Pointer();
        // Result: A NativeRegExpMacroAssembler::Result return code.
        let retval_type = type_int32;
        // Argument 0: Original subject string.
        let arg0_type = type_tagged;
        let arg0 = string;
        // Argument 1: Previous index.
        let arg1_type = type_int32;
        let arg1 = self.truncate_int_ptr_to_int32(int_last_index);
        // Argument 2: Start of string data. This argument is ignored in the
        // interpreter.
        let arg2_type = type_ptr;
        let arg2 = var_string_start.value();
        // Argument 3: End of string data. This argument is ignored in the
        // interpreter.
        let arg3_type = type_ptr;
        let arg3 = var_string_end.value();
        // Argument 4: result offsets vector.
        let arg4_type = type_ptr;
        let arg4 = result_offsets_vector;
        // Argument 5: Number of capture registers.
        let arg5_type = type_int32;
        let arg5 = result_offsets_vector_length;
        // Argument 6: Indicate that this is a direct call from JavaScript.
        let arg6_type = type_int32;
        let arg6 = self.int32_constant(RegExpCallOrigin::FromJs as i32);
        // Argument 7: Pass current isolate address.
        let isolate_address = self.external_constant(ExternalReference::isolate_address());
        let arg7_type = type_ptr;
        let arg7 = isolate_address;
        // Argument 8: Regular expression data object. This argument is ignored in
        // native irregexp code.
        let arg8_type = type_tagged;
        let arg8 = self.trusted_cast::<IrRegExpData, RegExpData>(
            var_data.value(),
            c"type checked above".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        let code = self.trusted_cast::<Code, TrustedObject>(
            self.resolve_trusted_pointer_handle(
                var_code.value(),
                CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
            ),
            c"from trusted table".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
        );
        let code_entry = self.load_code_instruction_start(code, REGEXP_ENTRYPOINT_TAG);
        // AIX uses function descriptors on CFunction calls. code_entry in this case
        // may also point to a Regex interpreter entry trampoline which does not
        // have a function descriptor. This method is ineffective on other platforms
        // and is equivalent to call_c_function.
        let result = self.unchecked_cast::<Int32T>(self.call_c_function_without_function_descriptor_machine_type(
            code_entry.to_node_ptr(),
            retval_type,
            make_pair::<Ptr<MachineType>, Ptr<TNode<String>>, _, _, _, _>(arg0_type, arg0),
            make_pair::<Ptr<MachineType>, Ptr<TNode<Int32T>>, _, _, _, _>(arg1_type, arg1),
            make_pair::<Ptr<MachineType>, Ptr<TNode<RawPtrT>>, _, _, _, _>(arg2_type, arg2),
            make_pair::<Ptr<MachineType>, Ptr<TNode<RawPtrT>>, _, _, _, _>(arg3_type, arg3),
            make_pair::<Ptr<MachineType>, Ptr<TNode<RawPtrT>>, _, _, _, _>(arg4_type, arg4),
            make_pair::<Ptr<MachineType>, Ptr<TNode<Int32T>>, _, _, _, _>(arg5_type, arg5),
            make_pair::<Ptr<MachineType>, Ptr<TNode<Int32T>>, _, _, _, _>(arg6_type, arg6),
            make_pair::<Ptr<MachineType>, Ptr<TNode<ExternalReference>>, _, _, _, _>(arg7_type, arg7),
            make_pair::<Ptr<MachineType>, Ptr<TNode<IrRegExpData>>, _, _, _, _>(arg8_type, arg8),
        ));
        // Check the result.
        const { assert!(RegExp::INTERNAL_REGEXP_SUCCESS == 1) };
        const { assert!(RegExp::INTERNAL_REGEXP_FAILURE == 0) };
        var_result.assign(self.unsigned_word_t(TNode::from_t_node_int_ptr_t(
            self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(result)),
        )));
        if !if_no_match.is_null() {
            self.goto_if(
                TNode::from_t_node(self.int32_greater_than(
                    TNode::from_t_node_int32_t(result),
                    TNode::from_t_node_int32_t(self.int32_constant(RegExp::INTERNAL_REGEXP_FAILURE)),
                )),
                if traces { out } else { matched },
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(result),
                    TNode::from_t_node_int32_t(self.int32_constant(RegExp::INTERNAL_REGEXP_FAILURE)),
                )),
                no_match,
                GotoHint::None,
            );
        } else {
            self.goto_if(
                TNode::from_t_node(self.int32_greater_than_or_equal(
                    TNode::from_t_node_int32_t(result),
                    TNode::from_t_node_int32_t(self.int32_constant(RegExp::INTERNAL_REGEXP_FAILURE)),
                )),
                out,
                GotoHint::None,
            );
        }
        // GotoHint::Label since the other two states are 1. unlikely and 2. it's
        // okay to be a bit slower there.
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(result),
                TNode::from_t_node_int32_t(self.int32_constant(RegExp::INTERNAL_REGEXP_RETRY)),
            )),
            runtime,
            GotoHint::Label,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(result),
                TNode::from_t_node_int32_t(self.int32_constant(RegExp::INTERNAL_REGEXP_EXCEPTION)),
            )),
            if_exception,
            GotoHint::None,
        );
        self.fast_check(self.word32_equal_word32_t(
            TNode::from_t_node_int32_t(result),
            TNode::from_t_node_int32_t(self.int32_constant(RegExp::INTERNAL_REGEXP_FALLBACK_TO_EXPERIMENTAL)),
        ));
        self.goto(retry_experimental);
        self.bind(if_exception);
        self.call_runtime::<Object>(FunctionId::ThrowStackOverflow, TNode::from_t_node_context(context));
        self.unreachable();
        self.bind(retry_experimental);
        // Set the implicit (untagged) arg.
        let vector_arg = self.external_constant(ExternalReference::create(IsolateFieldId::RegexpExecVectorArgument));
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            vector_arg.to_node_ptr(),
            result_offsets_vector.to_node_ptr(),
        );
        let result_as_smi = cast!(
            self,
            self.call_runtime_with_4_args_2::<Object, RegExpData, String, Smi, Smi>(
                FunctionId::RegExpExperimentalOneshotExec,
                TNode::from_t_node_context(context),
                var_data.value(),
                string,
                last_index,
                self.smi_from_int32(result_offsets_vector_length)
            ),
            Object,
            Smi
        );
        var_result.assign(self.unchecked_cast_t_node::<UintPtrT, IntPtrT>(self.smi_untag(result_as_smi)));
        self.goto(out);
        self.bind(not_irregexp);
        {
            rt::object!(
                atom = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(TNode::from_t_node(is_type(RegExpDataType::ATOM)), atom, GotoHint::None);
            self.goto(irregexp);
            self.bind(atom);
            {
                // A plain pattern that is used often has code. If there is none yet for
                // the encoding of this string, then the runtime compiles it.
                rt::object!(
                    search = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let irregexp_data = self.load_protected_pointer_field::<Union<Smi, IrRegExpData>>(
                    TNode::from_t_node_regexp_data(data),
                    offset_of!(AtomRegExpData, irregexp_data) as i32,
                );
                self.goto_if(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::<UnionHeapObject>::from_t_node_smi_union_smi(irregexp_data),
                        TNode::from_t_node_smi(self.smi_zero()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_23_VALUE.p() }),
                    )),
                    search,
                    GotoHint::None,
                );
                var_data.assign(TNode::<RegExpData>::from_t_node_ir_regexp_data(
                    self.trusted_cast::<IrRegExpData, Union<Smi, IrRegExpData>>(
                        irregexp_data,
                        c"not a Smi".p(),
                        Ptr::new(rt::EMPTY.as_ptr()),
                    ),
                ));
                self.goto(irregexp);
                self.bind(search);
                // The search needs a flat string.
                rt::object!(
                    flat = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    not_sequential =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.is_sequential_string_map(self.load_map(TNode::from_t_node_string(string)))),
                    flat,
                    not_sequential,
                    BranchHint::None,
                );
                self.bind(not_sequential);
                rt::object!(
                    to_direct = ToDirectStringAssembler::construct(self.state(), string, Flags::<u32, u32, u32>::new())
                );
                to_direct.to_direct();
                self.goto(flat);
                self.bind(flat);
            }
            var_result.assign(self.regexp_exec_atom(
                context,
                self.trusted_cast::<AtomRegExpData, RegExpData>(
                    data,
                    c"type checked above".p(),
                    Ptr::new(rt::EMPTY.as_ptr()),
                ),
                string,
                last_index,
                result_offsets_vector,
                result_offsets_vector_length,
            ));
            const { assert!(RegExp::INTERNAL_REGEXP_RETRY < 0) };
            self.branch_integral_t(
                TNode::from_t_node(self.int_ptr_less_than(
                    TNode::from_t_node_int_ptr_t(self.signed_word_t(TNode::from_t_node_uint_ptr_t(var_result.value()))),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_zero()),
                )),
                runtime,
                out,
                BranchHint::None,
            );
        }
        self.bind(runtime);
        // Set the implicit (untagged) arg.
        let vector_arg = self.external_constant(ExternalReference::create(IsolateFieldId::RegexpExecVectorArgument));
        self.store_no_write_barrier(
            MachineType::PointerRepresentation(),
            vector_arg.to_node_ptr(),
            result_offsets_vector.to_node_ptr(),
        );
        let result_as_smi = cast!(
            self,
            self.call_runtime_with_4_args_2::<Object, RegExpData, String, Smi, Smi>(
                FunctionId::RegExpExec,
                TNode::from_t_node_context(context),
                data,
                string,
                last_index,
                self.smi_from_int32(result_offsets_vector_length)
            ),
            Object,
            Smi
        );
        var_result.assign(self.unchecked_cast_t_node::<UintPtrT, IntPtrT>(self.smi_untag(result_as_smi)));
        self.goto(out);
        self.bind(no_match);
        if !if_no_match.is_null() && !traces {
            self.goto(if_no_match);
        } else {
            var_result.assign(self.uint_ptr_constant(0));
            self.goto(out);
        }
        self.bind(out);
        if if_no_match.is_null() {
            return var_result.value();
        }
        self.branch_integral_t(
            TNode::from_t_node(self.word_equal(
                TNode::from_t_node_uint_ptr_t(var_result.value()),
                TNode::from_t_node_uint_ptr_t(self.uint_ptr_constant(0)),
            )),
            if_no_match,
            matched,
            BranchHint::None,
        );
        self.bind(matched);
        var_result.value()
    }

    pub unsafe fn is_fast_regexp_no_prototype_with_map(
        &self,
        context: TNode<Context>,
        object: TNode<Object>,
        map: TNode<Map>,
    ) -> TNode<BoolT> {
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<BoolT>,
            var_result = TypedCodeAssemblerVariable::<BoolT>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                self.base_code_assembler.p()
            )
        );
        var_result.assign(self.int32_false_constant());
        self.goto_if_force_slow_path(out);
        let regexp_fun = cast!(
            self,
            self.load_native_context_element(
                self.cast_to_native_context(context),
                ContextField::REGEXP_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let initial_map = TNode::<Object>::from_t_node_js_receiver_union_t_node(
            self.load_js_function_prototype_or_initial_map(regexp_fun),
        );
        let has_initialmap = self.tagged_equal(
            TNode::from_t_node_map(map),
            TNode::from_t_node_object(initial_map),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_896_VALUE.p() }),
        );
        var_result.assign(has_initialmap);
        self.goto_if_not(TNode::from_t_node(has_initialmap), out, GotoHint::Fallthrough);
        // The smi check is required to omit to_length(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = self.fast_load_last_index_before_smi_check(cast!(self, object, Object, JSRegExp));
        var_result.assign(self.tagged_is_positive_smi(last_index));
        self.goto(out);
        self.bind(out);
        var_result.value()
    }

    /// Performs fast path checks on the given object itself, but omits prototype
    /// checks.
    pub unsafe fn is_fast_regexp_no_prototype(&self, context: TNode<Context>, object: TNode<Object>) -> TNode<BoolT> {
        self.is_fast_regexp_no_prototype_with_map(
            context,
            object,
            self.load_map(cast!(self, object, Object, HeapObject)),
        )
    }

    pub unsafe fn branch_if_fast_regexp(
        &self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        map: TNode<Map>,
        prototype_check_flags: Flags<u32, u32, u32>,
        additional_property_to_check: optional_3<DescriptorIndexNameValue>,
        if_isunmodified: Ptr<CodeAssemblerLabel>,
        if_ismodified: Ptr<CodeAssemblerLabel>,
    ) {
        self.goto_if_force_slow_path(if_ismodified);
        // This should only be needed for String.p.(split||matchAll), but we are
        // conservative here.
        self.goto_if(
            TNode::from_t_node(self.is_regexp_species_protector_cell_invalid()),
            if_ismodified,
            GotoHint::Fallthrough,
        );
        let native_context = self.cast_to_native_context(context);
        let regexp_fun = cast!(
            self,
            self.load_native_context_element(native_context, ContextField::REGEXP_FUNCTION_INDEX as i32),
            Object,
            JSFunction
        );
        let initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(regexp_fun), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
        let has_initialmap = self.tagged_equal(
            TNode::from_t_node_map(map),
            TNode::from_t_node_map(initial_map),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2058_VALUE.p() }),
        );
        self.goto_if_not(TNode::from_t_node(has_initialmap), if_ismodified, GotoHint::Fallthrough);
        // The smi check is required to omit to_length(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = self.fast_load_last_index_before_smi_check(cast!(self, object, HeapObject, JSRegExp));
        self.goto_if_not(
            TNode::from_t_node(self.tagged_is_positive_smi(last_index)),
            if_ismodified,
            GotoHint::Fallthrough,
        );
        // Verify the prototype.

        let initial_proto_initial_map = cast!(
            self,
            self.load_native_context_element(native_context, ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32),
            Object,
            Map
        );
        let mut properties_to_check = rt::room!([DescriptorIndexNameValue; 2]);
        let mut property_count: i32 = 0;
        *properties_to_check.p().cast::<DescriptorIndexNameValue>().offset(property_count as isize).m() =
            DescriptorIndexNameValue {
                descriptor_index: JSRegExp::EXEC_FUNCTION_DESCRIPTOR_INDEX,
                name_root_index: RootIndex::KexecString,
                expected_value_context_index: ContextField::REGEXP_EXEC_FUNCTION_INDEX as i32,
            };
        property_count = property_count.wrapping_add(1);
        if additional_property_to_check.to_bool() {
            *properties_to_check.p().cast::<DescriptorIndexNameValue>().offset(property_count as isize).m() =
                *additional_property_to_check.deref_mut_2();
            property_count = property_count.wrapping_add(1);
        }
        rt::object!(
            prototype_check_assembler = PrototypeCheckAssembler::construct(
                self.state(),
                prototype_check_flags,
                native_context,
                initial_proto_initial_map,
                Vector::with_data(properties_to_check.p().cast(), property_count as usize)
            )
        );
        let prototype = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(map));
        prototype_check_assembler.check_and_branch(prototype, if_isunmodified, if_ismodified);
    }

    pub unsafe fn branch_if_fast_regexp_for_search(
        &self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: Ptr<CodeAssemblerLabel>,
        if_ismodified: Ptr<CodeAssemblerLabel>,
    ) {
        self.branch_if_fast_regexp(
            context,
            object,
            self.load_map(object),
            Flags::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
            optional_3::from_value(DescriptorIndexNameValue {
                descriptor_index: JSRegExp::SYMBOL_SEARCH_FUNCTION_DESCRIPTOR_INDEX,
                name_root_index: RootIndex::KsearchSymbol,
                expected_value_context_index: ContextField::REGEXP_SEARCH_FUNCTION_INDEX as i32,
            }),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn branch_if_fast_regexp_for_match(
        &self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: Ptr<CodeAssemblerLabel>,
        if_ismodified: Ptr<CodeAssemblerLabel>,
    ) {
        self.branch_if_fast_regexp(
            context,
            object,
            self.load_map(object),
            Flags::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
            optional_3::from_value(DescriptorIndexNameValue {
                descriptor_index: JSRegExp::SYMBOL_MATCH_FUNCTION_DESCRIPTOR_INDEX,
                name_root_index: RootIndex::KmatchSymbol,
                expected_value_context_index: ContextField::REGEXP_MATCH_FUNCTION_INDEX as i32,
            }),
            if_isunmodified,
            if_ismodified,
        );
    }

    /// Strict: Does not tolerate any changes to the prototype map.
    /// Permissive: Allows changes to the prototype map except for the exec
    ///             property.
    pub unsafe fn branch_if_fast_regexp_strict(
        &self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: Ptr<CodeAssemblerLabel>,
        if_ismodified: Ptr<CodeAssemblerLabel>,
    ) {
        self.branch_if_fast_regexp(
            context,
            object,
            self.load_map(object),
            Flags::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
            optional_3::from_nullopt_t(NULLOPT),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn branch_if_fast_regexp_permissive(
        &self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: Ptr<CodeAssemblerLabel>,
        if_ismodified: Ptr<CodeAssemblerLabel>,
    ) {
        self.branch_if_fast_regexp(
            context,
            object,
            self.load_map(object),
            Flags::from_flag(PrototypeCheckAssembler::CHECK_FULL),
            optional_3::from_nullopt_t(NULLOPT),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn branch_if_regexp_result(
        &self,
        context: TNode<Context>,
        object: TNode<Object>,
        if_isunmodified: Ptr<CodeAssemblerLabel>,
        if_ismodified: Ptr<CodeAssemblerLabel>,
    ) {
        // Could be a Smi.
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(object))),
            if_ismodified,
            GotoHint::None,
        );
        let map = self.load_map(cast!(self, object, Object, HeapObject));
        let native_context = self.load_native_context(context);
        let initial_regexp_result_map =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::REGEXP_RESULT_MAP_INDEX as i32,
            );
        rt::object!(
            maybe_result_with_indices =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(map),
                TNode::from_t_node_object(initial_regexp_result_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_713_VALUE.p() }),
            )),
            if_isunmodified,
            maybe_result_with_indices,
            BranchHint::True,
        );
        self.bind(maybe_result_with_indices);
        let initial_regexp_result_with_indices_map =
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
            );
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_equal(
                TNode::from_t_node_map(map),
                TNode::from_t_node_object(initial_regexp_result_with_indices_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_754_VALUE.p() }),
            )),
            if_isunmodified,
            if_ismodified,
            BranchHint::None,
        );
    }

    pub unsafe fn regexp_exec_atom(
        &self,
        context: TNode<Context>,
        data: TNode<AtomRegExpData>,
        subject_string: TNode<String>,
        last_index: TNode<Smi>,
        result_offsets_vector: TNode<RawPtrT>,
        result_offsets_vector_length: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        let f = self.external_constant(ExternalReference::re_atom_exec_raw());
        let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
        let result = self.unchecked_cast::<IntPtrT>(
            self.call_c_function_with_6_cargs::<AtomRegExpData, String, Int32T, RawPtrT, Int32T>(
                f.to_node_ptr(),
                optional_3::from_value(MachineType::IntPtr()),
                make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, _, _>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
                make_pair::<MachineType, Ptr<TNode<AtomRegExpData>>, _, _, MachineType, TNode<AtomRegExpData>>(
                    MachineType::TaggedPointer(),
                    data,
                ),
                make_pair::<MachineType, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(
                    MachineType::TaggedPointer(),
                    subject_string,
                ),
                make_pair::<MachineType, TNode<Int32T>, _, _, MachineType, TNode<Int32T>>(
                    MachineType::Int32(),
                    self.smi_to_int32(last_index),
                ),
                make_pair::<MachineType, Ptr<TNode<RawPtrT>>, _, _, MachineType, TNode<RawPtrT>>(
                    MachineType::Pointer(),
                    result_offsets_vector,
                ),
                make_pair::<MachineType, Ptr<TNode<Int32T>>, _, _, MachineType, TNode<Int32T>>(
                    MachineType::Int32(),
                    result_offsets_vector_length,
                ),
            ),
        );
        self.unsigned_word_t(TNode::from_t_node_int_ptr_t(result))
    }
}

impl Generate {
    /// Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
    /// and {match_info} is updated on success.
    /// The slow path is implemented in RegExp::atom_exec.
    pub unsafe fn RegExpExecAtom(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::atom_exec.
        rt::object!(assembler = RegExpExecAtomAssembler::construct(state));
        state.set_initial_debug_information(
            c"RegExpExecAtom".p(),
            c"../../src/builtins/builtins-regexp-gen.cc".p(),
            1911,
        );
        assembler.emit_builtin_prolog(builtin::RegExpExecAtom);
        assembler.generate_regexp_exec_atom_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpExecAtomAssembler {
    pub base: RegExpBuiltinsAssembler,
}

rt::derives!(RegExpExecAtomAssembler, base: RegExpBuiltinsAssembler);

impl RegExpExecAtomAssembler {
    pub unsafe fn generate_regexp_exec_atom_impl(&self) {
        let regexp = self.parameter::<JSRegExp>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::RegExp,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_612_VALUE.p() }),
        );
        let subject_string = self.parameter::<String>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_152_VALUE.p() }),
        );
        let last_index = self.parameter::<Smi>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::LastIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1478_VALUE.p() }),
        );
        let match_info = self.parameter::<RegExpMatchInfo>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::MatchInfo,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1929_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::CONTEXT,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1745_VALUE.p() }),
        );
        let data =
            self.load_regexp_data_from_object(TNode::from_t_node_js_regexp(regexp), offset_of!(JSRegExp, data) as i32);
        self.fast_check(
            self.has_instance_type(TNode::from_t_node_regexp_data(data), instance_types::ATOM_REG_EXP_DATA_TYPE),
        );
        // Callers ensure that last_index is in-bounds.
        let needle_string = self.load_object_field_as::<String, MachineTypeOf_2<String>>(
            TNode::from_t_node_regexp_data(data),
            offset_of!(AtomRegExpData, pattern) as i32,
        );
        // ATOM patterns are guaranteed to not be the empty string (these are
        // intercepted and replaced in JSRegExp::Initialize.
        //
        // This is especially relevant for crbug.com/1075514: atom patterns are
        // non-empty and thus guaranteed not to match at the end of the string.
        let match_from = cast!(
            self,
            self.call_builtin_with_3_args::<Object, String, String, Smi>(
                builtin::StringIndexOf,
                TNode::from_t_node_context(context),
                subject_string,
                needle_string,
                last_index
            ),
            Object,
            Smi
        );
        rt::object!(
            if_failure =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_success =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.branch_integral_t(
            TNode::from_t_node(self.smi_equal(match_from, self.smi_constant_i32(-1))),
            if_failure,
            if_success,
            BranchHint::None,
        );
        self.bind(if_success);
        let num_registers: u32 = 2;
        let match_to = self.smi_add(match_from, self.load_string_length_as_smi(needle_string));
        self.store_object_field(
            TNode::from_t_node_regexp_match_info(match_info),
            offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32,
            self.smi_constant_smi(Smi::from_uint(num_registers)),
        );
        self.store_object_field_object(
            TNode::from_t_node_regexp_match_info(match_info),
            offset_of!(RegExpMatchInfo, last_subject) as i32,
            TNode::from_t_node_string(subject_string),
        );
        self.store_object_field_object(
            TNode::from_t_node_regexp_match_info(match_info),
            offset_of!(RegExpMatchInfo, last_input) as i32,
            TNode::from_t_node_string(subject_string),
        );
        self.unsafe_store_array_element(match_info, 0, match_from, WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.unsafe_store_array_element(match_info, 1, match_to, WriteBarrierMode::SKIP_WRITE_BARRIER);
        self.return_(TNode::from_t_node_regexp_match_info(match_info));
        self.bind(if_failure);
        self.return_(TNode::from_t_node_null_read_only(self.null_constant()));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegExpBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_10,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::atom_exec.
        <CodeAssembler as Parameter<T>>::parameter(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        RegExpBuiltinsAssembler::construct(self, state);
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::atom_exec.
    }
}

impl rt::Destroy for RegExpExecAtomAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpExecAtomAssembler) { RegExpExecAtomAssembler::destroy(&*this) }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn flags_getter(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSAny>,
        is_fastpath: bool,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            result = TypedCodeAssemblerVariable::<String>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                result.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        if is_fastpath {
            self.goto_if_force_slow_path(runtime);
        }
        let isolate = self.isolate();
        let int_one = self.int_ptr_constant(1);
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_length = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.uint32_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_flags = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        // First, count the number of characters we will need and check which flags
        // are set.

        if is_fastpath {
            // Refer to JSRegExp's flag property on the fast-path.
            let flags_smi = cast!(
                self,
                self.load_object_field(cast!(self, regexp, JSAny, HeapObject), offset_of!(JSRegExp, flags) as i32),
                Object,
                Smi
            );
            var_flags.assign(self.smi_untag(flags_smi));
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::HasIndices as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::Global as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::IgnoreCase as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::Linear as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::Multiline as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::DotAll as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::Unicode as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_set_word_with_mask(
                        TNode::from_t_node_int_ptr_t(var_flags.value()),
                        JSRegExpFlag::UnicodeSets as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
                self.goto(next);
                self.bind(next);
            }
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::Sticky as u32,
                )),
                next,
                GotoHint::None,
            );
            var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
            self.goto(next);
            self.bind(next);
        } else {
            rt::dcheck!(!is_fastpath);
            // Fall back to GetProperty stub on the slow-path.
            var_flags.assign(self.int_ptr_zero());
            case_for_flag!(
                self,
                string_view::of(c"hasIndices"),
                JSRegExpFlag::HasIndices as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                self,
                string_view::of(c"global"),
                JSRegExpFlag::Global as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                self,
                string_view::of(c"ignoreCase"),
                JSRegExpFlag::IgnoreCase as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                self,
                string_view::of(c"multiline"),
                JSRegExpFlag::Multiline as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                self,
                string_view::of(c"dotAll"),
                JSRegExpFlag::DotAll as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                self,
                string_view::of(c"unicode"),
                JSRegExpFlag::Unicode as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                self,
                string_view::of(c"sticky"),
                JSRegExpFlag::Sticky as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                self,
                string_view::of(c"unicodeSets"),
                JSRegExpFlag::UnicodeSets as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let flag_value = self.unchecked_cast::<Word32T>(self.load_machine_type(
                MachineType::Uint8(),
                self.external_constant(ExternalReference::address_of_enable_experimental_regexp_engine()).to_node_ptr(),
            ));
            self.goto_if(
                TNode::from_t_node(self.word32_equal_word32_t(
                    self.word32_and_2_word32_ts(flag_value, TNode::from_t_node_int32_t(self.int32_constant(0xFF))),
                    TNode::from_t_node_int32_t(self.int32_constant(0)),
                )),
                next,
                GotoHint::None,
            );
            let flag = TNode::<Object>::from_t_node_js_any(self.get_property(
                context,
                regexp,
                Handle_2::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"linear"))),
            ));
            rt::object!(
                if_isflagset =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_if_to_boolean_is_true(flag, if_isflagset, next);
            self.bind(if_isflagset);
            var_length.assign(self.uint32_add(var_length.value(), self.uint32_constant(1)));
            var_flags.assign(self.signed_word_t(TNode::from_t_node_int_ptr_t(
                self.word_or(var_flags.value(), self.int_ptr_constant(JSRegExpFlag::Linear as isize)),
            )));
            self.goto(next);
            self.bind(next);
        }
        // Allocate a string of the required length and fill it with the
        // corresponding char for each set flag.

        let string = cast!(self, self.base_torque_generated_exported_macros_assembler.AllocateSeqOneByteString(var_length.value()), Union<SeqOneByteString, String>, SeqOneByteString);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.int_ptr_sub(
                    self.base_torque_generated_exported_macros_assembler.FieldSliceSeqOneByteStringChars(string).offset,
                    self.int_ptr_constant(1)
                ),
                self.base_code_assembler.p()
            )
        );
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::HasIndices as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'd' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::Global as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'g' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::IgnoreCase as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'i' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::Linear as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'l' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::Multiline as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'm' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::DotAll as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b's' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::Unicode as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'u' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::UnicodeSets as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'v' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_set_word_with_mask(
                    TNode::from_t_node_int_ptr_t(var_flags.value()),
                    JSRegExpFlag::Sticky as u32,
                )),
                next,
                GotoHint::None,
            );
            let value = self.int32_constant(b'y' as i32);
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word8,
                string.to_node_ptr(),
                var_offset.value().to_node_ptr(),
                value.to_node_ptr(),
            );
            var_offset.assign(self.int_ptr_add(var_offset.value(), int_one));
            self.goto(next);
            self.bind(next);
        }
        if is_fastpath {
            result.assign(TNode::<String>::from_t_node_seq_one_byte_string(string));
            self.goto(done);
            self.bind(runtime);
            result.assign(cast!(
                self,
                self.call_runtime_with_arg_2::<Object, JSAny>(
                    FunctionId::RegExpStringFromFlags,
                    TNode::from_t_node_context(context),
                    regexp
                ),
                Object,
                String
            ));
            self.goto(done);
            self.bind(done);
            result.value()
        } else {
            TNode::<String>::from_t_node_seq_one_byte_string(string)
        }
    }
}

macro_rules! case_for_flag {
    ($this:expr, $name:expr, $flag:expr, $context:expr, $regexp:expr, $isolate:expr, $var_length:expr, $var_flags:expr) => {{
        rt::object!(
            crate::src::compiler::code_assembler::CodeAssemblerLabel,
            next = crate::src::compiler::code_assembler::CodeAssemblerLabel::construct(
                $this.base_code_assembler.p(),
                crate::src::compiler::code_assembler::CodeAssemblerLabelType::NonDeferred
            )
        );
        let flag = crate::src::codegen::tnode::TNode::<crate::src::objects::objects::Object>::from_t_node_js_any(
            $this.get_property(
                $context,
                $regexp,
                crate::src::handles::handles::Handle_2::from_handle($isolate.factory().internalize_utf8_string($name)),
            ),
        );
        rt::object!(
            crate::src::compiler::code_assembler::CodeAssemblerLabel,
            if_isflagset = crate::src::compiler::code_assembler::CodeAssemblerLabel::construct(
                $this.base_code_assembler.p(),
                crate::src::compiler::code_assembler::CodeAssemblerLabelType::NonDeferred
            )
        );
        $this.branch_if_to_boolean_is_true(flag, if_isflagset, next);
        $this.bind(if_isflagset);
        $var_length.assign($this.uint32_add($var_length.value(), $this.uint32_constant(1)));
        $var_flags.assign($this.signed_word_t(crate::src::codegen::tnode::TNode::from_t_node_int_ptr_t(
            $this.word_or($var_flags.value(), $this.int_ptr_constant($flag)),
        )));
        $this.goto(next);
        $this.bind(next);
    }};
}
pub(crate) use case_for_flag;

impl RegExpBuiltinsAssembler {
    /// https://tc39.es/ecma262/#sec-regexpinitialize
    /// Runtime Semantics: regexp_initialize ( obj, pattern, flags )
    pub unsafe fn regexp_initialize(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        maybe_pattern: TNode<Object>,
        maybe_flags: TNode<Object>,
    ) -> TNode<Object> {
        // Normalize pattern.
        let pattern: TNode<Object> = {
            let a = self.is_undefined(
                maybe_pattern,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1713_VALUE.p() }),
            );
            rt::object!(
                function_3<TNode<Object>>,
                t = function_3::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>(
                    RegExpBuiltinsAssemblerRegExpInitializeClosure_3 { this_: self.p() }
                )
            );
            rt::object!(
                function_3<TNode<Object>>,
                t_2 = function_3::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(
                    RegExpBuiltinsAssemblerRegExpInitializeClosure { this_: self.p(), context, maybe_pattern }
                )
            );
            self.select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(a, t, t_2, BranchHint::None)
        };
        // Normalize flags.
        let flags: TNode<Object> = {
            let a = self.is_undefined(
                maybe_flags,
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_877_VALUE.p() }),
            );
            rt::object!(
                function_3<TNode<Object>>,
                t = function_3::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>(
                    RegExpBuiltinsAssemblerRegExpInitializeClosure_4 { this_: self.p() }
                )
            );
            rt::object!(
                function_3<TNode<Object>>,
                t_2 = function_3::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(
                    RegExpBuiltinsAssemblerRegExpInitializeClosure_2 { this_: self.p(), context, maybe_flags }
                )
            );
            self.select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(a, t, t_2, BranchHint::None)
        };
        // Initialize.

        self.call_runtime_object_object::<Object, JSRegExp>(
            FunctionId::RegExpInitializeAndCompile,
            TNode::from_t_node_context(context),
            regexp,
            pattern,
            flags,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure_3 {
    pub this_: Ptr<RegExpBuiltinsAssembler>,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure_3 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<InternalizedString>> { self.this_.empty_string_constant() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure {
    pub this_: Ptr<RegExpBuiltinsAssembler>,
    pub context: TNode<Context>,
    pub maybe_pattern: TNode<Object>,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure {
    #[inline]
    pub unsafe fn call(&self) -> TNode<String> { self.this_.to_string_inline(self.context, self.maybe_pattern) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure_4 {
    pub this_: Ptr<RegExpBuiltinsAssembler>,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure_4 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<ReadOnly<InternalizedString>> { self.this_.empty_string_constant() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure_2 {
    pub this_: Ptr<RegExpBuiltinsAssembler>,
    pub context: TNode<Context>,
    pub maybe_flags: TNode<Object>,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure_2 {
    #[inline]
    pub unsafe fn call(&self) -> TNode<String> { self.this_.to_string_inline(self.context, self.maybe_flags) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-regexp-pattern-flags
    /// RegExp ( pattern, flags )
    pub unsafe fn RegExpConstructor(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
        rt::object!(assembler = RegExpConstructorAssembler::construct(state));
        state.set_initial_debug_information(
            c"RegExpConstructor".p(),
            c"../../src/builtins/builtins-regexp-gen.cc".p(),
            2136,
        );
        assembler.emit_builtin_prolog(builtin::RegExpConstructor);
        assembler.generate_regexp_constructor_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpConstructorAssembler {
    pub base: RegExpBuiltinsAssembler,
}

rt::derives!(RegExpConstructorAssembler, base: RegExpBuiltinsAssembler);

impl RegExpConstructorAssembler {
    pub unsafe fn generate_regexp_constructor_impl(&self) {
        let pattern = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::Pattern,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_728_VALUE.p() }),
        );
        let flags = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1641_VALUE.p() }),
        );
        let new_target = self.parameter::<JSAny>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_242_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1464_VALUE.p() }),
        );
        let isolate = self.isolate();
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            var_flags = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(flags, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            var_pattern = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(pattern, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<JSAny>,
            var_new_target = TypedCodeAssemblerVariable::<JSAny>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(new_target, self.base_code_assembler.p())
        );
        let native_context = self.load_native_context(context);
        let regexp_function = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::REGEXP_FUNCTION_INDEX as i32
            ),
            Object,
            JSFunction
        );
        let pattern_is_regexp = self.base_torque_generated_exported_macros_assembler.IsRegExp(context, pattern);
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_js_any(new_target),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1712_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            var_new_target.assign(TNode::<JSAny>::from_t_node_js_function(regexp_function));
            self.goto_if_not(TNode::from_t_node(pattern_is_regexp), next, GotoHint::None);
            self.goto_if_not(
                TNode::from_t_node(self.is_undefined(
                    TNode::from_t_node_js_any(flags),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1553_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            let value = TNode::<Object>::from_t_node_js_any(self.get_property(
                context,
                pattern,
                Handle_2::from_handle(isolate.factory().constructor_string()),
            ));
            self.goto_if_not(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_object(value),
                    TNode::from_t_node_js_function(regexp_function),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_153_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            self.return_(TNode::from_t_node_js_any(pattern));
            self.bind(next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_patternisfastregexp =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                if_patternisslowregexp =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(pattern))),
                next,
                GotoHint::None,
            );
            self.goto_if(
                TNode::from_t_node(self.is_js_regexp(cast!(self, pattern, JSAny, HeapObject))),
                if_patternisfastregexp,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(pattern_is_regexp),
                if_patternisslowregexp,
                next,
                BranchHint::None,
            );
            self.bind(if_patternisfastregexp);
            let data = self.load_regexp_data_from_object(
                cast!(self, pattern, JSAny, HeapObject),
                offset_of!(JSRegExp, data) as i32,
            );
            let source =
                TNode::<JSAny>::from_t_node_string(self.load_object_field_as::<String, MachineTypeOf_2<String>>(
                    TNode::from_t_node_regexp_data(data),
                    offset_of!(RegExpData, original_source) as i32,
                ));
            var_pattern.assign(source);
            {
                rt::object!(
                    inner_next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_undefined(
                        TNode::from_t_node_js_any(flags),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_951_VALUE.p() }),
                    )),
                    inner_next,
                    GotoHint::None,
                );
                var_flags.assign(TNode::<JSAny>::from_t_node_string(self.flags_getter(context, pattern, true)));
                self.goto(inner_next);
                self.bind(inner_next);
            }
            self.goto(next);
            self.bind(if_patternisslowregexp);
            var_pattern.assign(self.get_property(
                context,
                pattern,
                Handle_2::from_handle(isolate.factory().source_string()),
            ));
            {
                rt::object!(
                    inner_next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.is_undefined(
                        TNode::from_t_node_js_any(flags),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_433_VALUE.p() }),
                    )),
                    inner_next,
                    GotoHint::None,
                );
                var_flags.assign(self.get_property(
                    context,
                    pattern,
                    Handle_2::from_handle(isolate.factory().flags_string()),
                ));
                self.goto(inner_next);
                self.bind(inner_next);
            }
            self.goto(next);
            self.bind(next);
        }
        // Allocate.

        rt::object!(
            TypedCodeAssemblerVariable<JSRegExp>,
            var_regexp = TypedCodeAssemblerVariable::<JSRegExp>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP as u8 },
            >(self.base_code_assembler.p())
        );
        {
            rt::object!(
                allocate_jsregexp =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                allocate_generic =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.branch_integral_t(
                TNode::from_t_node(self.tagged_equal(
                    TNode::from_t_node_js_any(var_new_target.value()),
                    TNode::from_t_node_js_function(regexp_function),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1975_VALUE.p() }),
                )),
                allocate_jsregexp,
                allocate_generic,
                BranchHint::None,
            );
            self.bind(allocate_jsregexp);
            let initial_map = cast!(self, self.load_js_function_prototype_or_initial_map(regexp_function), Union4<JSReceiver, Map, Tuple2, TheHole>, Map);
            var_regexp.assign(cast!(
                self,
                self.allocate_js_object_from_map(
                    initial_map,
                    optional_3::from_nullopt_t(NULLOPT),
                    optional_3::from_nullopt_t(NULLOPT),
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    SlackTrackingMode::NoSlackTracking
                ),
                JSObject,
                JSRegExp
            ));
            self.goto(next);
            self.bind(allocate_generic);
            {
                rt::object!(constructor_assembler = ConstructorBuiltinsAssembler::construct(self.state()));
                var_regexp.assign(cast!(
                    self,
                    constructor_assembler.fast_new_object(
                        context,
                        regexp_function,
                        cast!(self, var_new_target.value(), JSAny, JSReceiver)
                    ),
                    JSObject,
                    JSRegExp
                ));
                self.goto(next);
            }
            self.bind(next);
        }
        // Clear data field, as a GC can be triggered before it is initialized with a
        // correct trusted pointer handle.
        self.clear_trusted_pointer_field(
            TNode::from_t_node_js_regexp(var_regexp.value()),
            offset_of!(JSRegExp, data) as i32,
        );
        let result = self.regexp_initialize(
            context,
            var_regexp.value(),
            TNode::from_t_node_js_any(var_pattern.value()),
            TNode::from_t_node_js_any(var_flags.value()),
        );
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegExpBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        RegExpBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
    }
}

impl rt::Destroy for RegExpConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpConstructorAssembler) { RegExpConstructorAssembler::destroy(&*this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-regexp.prototype.compile
    /// RegExp.prototype.compile ( pattern, flags )
    pub unsafe fn RegExpPrototypeCompile(state: *mut CodeAssemblerState) {
        let state = Ptr::new(state);
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
        rt::object!(assembler = RegExpPrototypeCompileAssembler::construct(state));
        state.set_initial_debug_information(
            c"RegExpPrototypeCompile".p(),
            c"../../src/builtins/builtins-regexp-gen.cc".p(),
            2263,
        );
        assembler.emit_builtin_prolog(builtin::RegExpPrototypeCompile);
        assembler.generate_regexp_prototype_compile_impl();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpPrototypeCompileAssembler {
    pub base: RegExpBuiltinsAssembler,
}

rt::derives!(RegExpPrototypeCompileAssembler, base: RegExpBuiltinsAssembler);

impl RegExpPrototypeCompileAssembler {
    pub unsafe fn generate_regexp_prototype_compile_impl(&self) {
        let maybe_receiver = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1732_VALUE.p() }),
        );
        let maybe_pattern = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Pattern,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1051_VALUE.p() }),
        );
        let maybe_flags = self.parameter::<Object>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1564_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1584_VALUE.p() }),
        );
        // TODO(olivf): Since this is a legacy feature the hope is it is not heavily
        // relied upon. In case it turns out to be too performance critical we might
        // need to do something more clever here (e.g., a self-patching builtin) to
        // avoid the cost of a runtime call.
        self.call_runtime_with_arg_2::<Object, Smi>(
            FunctionId::IncrementUseCounter,
            TNode::from_t_node_context(context),
            self.smi_constant_use_counter_feature(UseCounterFeature::RegExpCompile),
        );
        self.throw_if_not_instance_type(
            context,
            maybe_receiver,
            instance_types::JS_REG_EXP_TYPE,
            c"RegExp.prototype.compile".p(),
        );
        let receiver = cast!(self, maybe_receiver, Object, JSRegExp);
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_flags = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(maybe_flags, self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_pattern = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(maybe_pattern, self.base_code_assembler.p())
        );
        // Handle a JSRegExp pattern.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(maybe_pattern))),
                next,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_js_regexp(cast!(self, maybe_pattern, Object, HeapObject))),
                next,
                GotoHint::None,
            );
            // {maybe_flags} must be undefined in this case, otherwise throw.
            {
                rt::object!(
                    maybe_flags_is_undefined = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if(
                    TNode::from_t_node(self.is_undefined(
                        maybe_flags,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_783_VALUE.p() }),
                    )),
                    maybe_flags_is_undefined,
                    GotoHint::None,
                );
                self.throw_type_error(context, MessageTemplate::RegExpFlags, Ptr::null(), Ptr::null());
                self.bind(maybe_flags_is_undefined);
            }
            let pattern = cast!(self, maybe_pattern, Object, JSRegExp);
            let new_flags = self.flags_getter(context, TNode::from_t_node_js_regexp(pattern), true);
            let data = self
                .load_regexp_data_from_object(TNode::from_t_node_js_regexp(pattern), offset_of!(JSRegExp, data) as i32);
            let new_pattern =
                TNode::<Object>::from_t_node_string(self.load_object_field_as::<String, MachineTypeOf_2<String>>(
                    TNode::from_t_node_regexp_data(data),
                    offset_of!(RegExpData, original_source) as i32,
                ));
            var_flags.assign(TNode::<Object>::from_t_node_string(new_flags));
            var_pattern.assign(new_pattern);
            self.goto(next);
            self.bind(next);
        }
        let result = self.regexp_initialize(context, receiver, var_pattern.value(), var_flags.value());
        self.return_(result);
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegExpBuiltinsAssembler::destroy(self); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        &self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14,
        loc: SourceLocation,
    ) -> TNode<T> {
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
        CodeAssembler::parameter::<T>(self, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) {
        RegExpBuiltinsAssembler::construct(self, state);
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
    }
}

impl rt::Destroy for RegExpPrototypeCompileAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpPrototypeCompileAssembler) { RegExpPrototypeCompileAssembler::destroy(&*this) }
}

impl RegExpBuiltinsAssembler {
    /// Fast-path implementation for flag checks on an unmodified JSRegExp instance.
    pub unsafe fn fast_flag_getter(&self, regexp: TNode<JSRegExp>, flag: JSRegExpFlag) -> TNode<BoolT> {
        self.has_any_flag(regexp, flag as i32)
    }

    pub unsafe fn has_any_flag(&self, regexp: TNode<JSRegExp>, flags: i32) -> TNode<BoolT> {
        self.is_set_smi(
            self.load_object_field_as::<Smi, MachineTypeOfSmi>(
                TNode::from_t_node_js_regexp(regexp),
                offset_of!(JSRegExp, flags) as i32,
            ),
            flags,
        )
    }

    pub unsafe fn advance_string_index(
        &self,
        string: TNode<String>,
        index: TNode<Number>,
        is_unicode: TNode<BoolT>,
        is_fastpath: bool,
    ) -> TNode<Number> {
        // Default to last_index + 1.
        // TODO(pwong): Consider using TrySmiAdd for the fast path to reduce generated
        // code.
        let index_plus_one = self.number_inc(index);
        rt::object!(
            TypedCodeAssemblerVariable<Number>,
            var_result = TypedCodeAssemblerVariable::<Number>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
            >(index_plus_one, self.base_code_assembler.p())
        );
        // TODO(v8:9880): Given that we have to convert index from Number to UintPtrT
        // anyway, consider using UintPtrT index to simplify the code below.

        // Advancing the index has some subtle issues involving the distinction
        // between Smis and HeapNumbers. There's three cases:
        // * {index} is a Smi, {index_plus_one} is a Smi. The standard case.
        // * {index} is a Smi, {index_plus_one} overflows into a HeapNumber.
        //   In this case we can return the result early, because
        //   {index_plus_one} > {string}.length.
        // * {index} is a HeapNumber, {index_plus_one} is a HeapNumber. This can only
        //   occur when {index} is outside the Smi range since we normalize
        //   explicitly. Again we can return early.
        if is_fastpath {
            // Must be in Smi range on the fast path. We control the value of {index}
            // on all call-sites and can never exceed the length of the string.
            const { assert!(String::MAX_LENGTH + 2 < Smi::MAX_VALUE as u32) };
            // CSA_CHECK kept as defense-in-depth against unexpected fast-path overflow.
            self.fast_check(self.tagged_is_positive_smi(TNode::from_t_node_number(index_plus_one)));
        }
        rt::object!(
            if_isunicode =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if_not(TNode::from_t_node(is_unicode), out, GotoHint::None);
        // Keep this unconditional (even on the fast path) just to be safe.
        self.branch_integral_t(
            TNode::from_t_node(self.tagged_is_positive_smi(TNode::from_t_node_number(index_plus_one))),
            if_isunicode,
            out,
            BranchHint::True,
        );
        self.bind(if_isunicode);
        let string_length = self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.load_string_length_as_word(string)));
        let untagged_plus_one = self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.smi_untag(cast!(
            self,
            index_plus_one,
            Number,
            Smi
        ))));
        self.goto_if_not(
            TNode::from_t_node(self.uint_ptr_less_than(
                TNode::from_t_node_uint_ptr_t(untagged_plus_one),
                TNode::from_t_node_uint_ptr_t(string_length),
            )),
            out,
            GotoHint::Fallthrough,
        );
        let lead = TNode::<Int32T>::from_t_node_uint16_t(self.string_char_code_at(
            string,
            self.unsigned_word_t(TNode::from_t_node_int_ptr_t(self.smi_untag(cast!(self, index, Number, Smi)))),
        ));
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.word32_and(lead, self.int32_constant(0xFC00))),
                TNode::from_t_node_int32_t(self.int32_constant(0xD800)),
            )),
            out,
            GotoHint::Label,
        );
        let trail = TNode::<Int32T>::from_t_node_uint16_t(self.string_char_code_at(string, untagged_plus_one));
        self.goto_if_not(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(self.word32_and(trail, self.int32_constant(0xFC00))),
                TNode::from_t_node_int32_t(self.int32_constant(0xDC00)),
            )),
            out,
            GotoHint::None,
        );
        // At a surrogate pair, return index + 2.
        let index_plus_two = self.number_inc(index_plus_one);
        var_result.assign(index_plus_two);
        self.goto(out);
        self.bind(out);
        var_result.value()
    }
}

impl RegExpMatchAllAssembler {
    /// https://tc39.es/ecma262/#sec-createregexpstringiterator
    /// create_regexp_string_iterator ( R, S, global, fullUnicode )
    pub unsafe fn create_regexp_string_iterator(
        &self,
        native_context: TNode<NativeContext>,
        regexp: TNode<JSAny>,
        string: TNode<String>,
        global: TNode<BoolT>,
        full_unicode: TNode<BoolT>,
    ) -> TNode<JSAny> {
        let map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                ContextField::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32
            ),
            Object,
            Map
        );
        // 4. Let iterator be ObjectCreate(%RegExpStringIteratorPrototype%, «
        // [[IteratingRegExp]], [[IteratedString]], [[Global]], [[Unicode]],
        // [[Done]] »).
        let iterator = self.allocate_i32(
            size_of::<JSRegExpStringIterator>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        self.store_map_no_write_barrier_map(iterator, map);
        self.store_object_field_root(
            iterator,
            offset_of!(JSRegExpStringIterator, base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.store_object_field_root(
            iterator,
            offset_of!(JSRegExpStringIterator, base.elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        // 5. Set iterator.[[IteratingRegExp]] to R.
        self.store_object_field_no_write_barrier_i32::<JSAny, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            iterator,
            offset_of!(JSRegExpStringIterator, iterating_reg_exp) as i32,
            regexp,
        );
        // 6. Set iterator.[[IteratedString]] to S.
        self.store_object_field_no_write_barrier_i32::<String, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            iterator,
            offset_of!(JSRegExpStringIterator, iterated_string) as i32,
            string,
        );
        // 7. Set iterator.[[Global]] to global.
        // 8. Set iterator.[[Unicode]] to fullUnicode.
        // 9. Set iterator.[[Done]] to false.
        let global_flag = self
            .word32_shl(self.reinterpret_cast::<Int32T>(global.to_node_ptr()), self.int32_constant(BIT_FIELD_SHIFT_1));
        let unicode_flag = self.word32_shl(
            self.reinterpret_cast::<Int32T>(full_unicode.to_node_ptr()),
            self.int32_constant(BIT_FIELD_SHIFT_2),
        );
        let iterator_flags = self.word32_or(global_flag, unicode_flag);
        self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
            iterator,
            offset_of!(JSRegExpStringIterator, flags) as i32,
            self.smi_from_int32(iterator_flags),
        );
        cast!(self, iterator, HeapObject, JSAny)
    }
}

impl RegExpBuiltinsAssembler {
    /// Generates the fast path for @@split. {regexp} is an unmodified, non-sticky
    /// JSRegExp, {string} is a String, and {limit} is a Smi.
    pub unsafe fn regexp_prototype_split_body(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        string: TNode<String>,
        limit: TNode<Smi>,
    ) -> TNode<JSArray> {
        let int_limit = self.smi_untag(limit);
        let elements_kind = ElementsKind::PACKED_ELEMENTS;
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_result = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            done_no_result_vector = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_result.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_empty_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Exception handling is necessary to free any allocated memory.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        // Allocate the results vector. Allocate space for exactly one result,
        // forcing the engine to return after each match. This is necessary due to
        // the specialized advance_string_index logic below.
        let data =
            self.load_regexp_data_from_object(TNode::from_t_node_js_regexp(regexp), offset_of!(JSRegExp, data) as i32);
        // Only an unlimited split is cacheable, since the cached array holds every
        // part. v8_flags.regexp_results_cache is a mksnapshot-time constant here, so
        // it is checked in ResultsCache::{Lookup,Enter} instead.
        let is_cacheable = self.word32_and_bool_t(
            self.smi_equal(limit, self.smi_constant_i32(Smi::MAX_VALUE)),
            self.is_internalized_string(TNode::from_t_node_string(string)),
        );
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if_not(TNode::from_t_node(is_cacheable), next, GotoHint::None);
            self.try_regexp_split_cache_lookup(context, regexp, data, string, var_result, done_no_result_vector);
            self.goto(next);
            self.bind(next);
        }
        let capture_count = self.load_capture_count(data);
        let register_count_per_match = self.registers_for_capture_count(capture_count);
        let mut result_offsets_vector = TNode::<RawPtrT>::new();
        let mut result_offsets_vector_is_dynamic = TNode::<BoolT>::new();
        let mut t = self.load_or_allocate_regexp_result_vector(register_count_per_match);
        Ptr::to(&mut tie_with_2_args(result_offsets_vector.p(), result_offsets_vector_is_dynamic.p()))
            .assign_pair(t.p());
        let result_offsets_vector_length = self.smi_to_int32(register_count_per_match);
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            // If the limit is zero, return an empty array.
            self.goto_if(
                TNode::from_t_node(self.smi_equal(limit, self.smi_zero())),
                return_empty_array,
                GotoHint::None,
            );
            let string_length = self.load_string_length_as_smi(string);
            // If passed the empty {string}, return either an empty array or a singleton
            // array depending on whether the {regexp} matches.
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_stringisempty =
                        CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.smi_equal(string_length, self.smi_zero())),
                    if_stringisempty,
                    next,
                    BranchHint::False,
                );
                self.bind(if_stringisempty);
                {
                    let num_matches = self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(self.regexp_exec_internal(
                        context,
                        regexp,
                        data,
                        string,
                        self.smi_zero(),
                        result_offsets_vector,
                        result_offsets_vector_length,
                        Ptr::null(),
                    ));
                    rt::object!(
                        if_matched = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        if_not_matched = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    self.branch_integral_t(
                        TNode::from_t_node(self.int_ptr_equal(
                            TNode::from_t_node_int_ptr_t(num_matches),
                            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                        )),
                        if_not_matched,
                        if_matched,
                        BranchHint::None,
                    );
                    self.bind(if_matched);
                    let last_match_info = cast!(
                        self,
                        self.base_torque_generated_exported_macros_assembler
                            .LoadContextElementNoCell_3(context, ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32),
                        Object,
                        RegExpMatchInfo
                    );
                    self.initialize_match_info_from_registers(
                        context,
                        last_match_info,
                        result_offsets_vector_length,
                        string,
                        result_offsets_vector,
                    );
                    self.goto(return_empty_array);
                    self.bind(if_not_matched);
                    let length = self.smi_constant_i32(1);
                    let capacity = self.int_ptr_constant(1);
                    let allocation_site = optional_3::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT);
                    let array_map = self.load_js_array_elements_map_elements_kind(
                        elements_kind,
                        cast!(self, context, Context, NativeContext),
                    );
                    var_result.assign(self.allocate_js_array_int_ptr_t_allocation_site(
                        elements_kind,
                        array_map,
                        capacity,
                        length,
                        allocation_site,
                        <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    ));
                    let fixed_array = cast!(
                        self,
                        self.load_elements(TNode::from_t_node_js_array(var_result.value())),
                        FixedArrayBase,
                        FixedArray
                    );
                    self.unsafe_store_fixed_array_element_object(
                        fixed_array,
                        0,
                        TNode::from_t_node_string(string),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    self.goto(done);
                }
                self.bind(next);
            }
            // Loop preparations.

            rt::object!(array = GrowableFixedArray::construct(self.state()));
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                var_last_matched_until = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
                >(self.smi_zero(), self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                var_next_search_from = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
                >(self.smi_zero(), self.base_code_assembler.p())
            );
            // Whether the loop wrote LastMatchInfo. Only then may a hit replay it.
            rt::object!(
                TypedCodeAssemblerVariable<BoolT>,
                var_did_match = TypedCodeAssemblerVariable::<BoolT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(self.int32_false_constant(), self.base_code_assembler.p())
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    self.base_code_assembler.p(),
                    initializer_list::of(&[
                        array.var_array().cast(),
                        array.var_length().cast(),
                        array.var_capacity().cast(),
                        var_last_matched_until.cast(),
                        var_next_search_from.cast(),
                        var_did_match.cast()
                    ]),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                push_suffix_and_out =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                out_cacheable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto(loop_);
            self.bind(loop_);
            let next_search_from = var_next_search_from.value();
            let last_matched_until = var_last_matched_until.value();
            // We're done if we've reached the end of the string.
            self.goto_if(
                TNode::from_t_node(self.smi_equal(next_search_from, string_length)),
                push_suffix_and_out,
                GotoHint::None,
            );
            // Search for the given {regexp}.

            let num_matches = self.unchecked_cast_t_node::<IntPtrT, UintPtrT>(self.regexp_exec_internal(
                context,
                regexp,
                data,
                string,
                next_search_from,
                result_offsets_vector,
                result_offsets_vector_length,
                Ptr::null(),
            ));
            // We're done if no match was found.
            self.goto_if(
                TNode::from_t_node(self.int_ptr_equal(
                    TNode::from_t_node_int_ptr_t(num_matches),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
                )),
                push_suffix_and_out,
                GotoHint::None,
            );
            let match_from_int32 = self.unchecked_cast::<Int32T>(self.load_machine_type_with_offset(
                MachineType::Int32(),
                result_offsets_vector.to_node_ptr(),
                self.int_ptr_constant(0).to_node_ptr(),
            ));
            let match_from = self.smi_from_int32(match_from_int32);
            // We're also done if the match is at the end of the string.
            self.goto_if(
                TNode::from_t_node(self.smi_equal(match_from, string_length)),
                push_suffix_and_out,
                GotoHint::None,
            );
            // Set the LastMatchInfo.
            // TODO(jgruber): We could elide all but the last of these. BUT this is
            // tricky due to how we omit any match at the end of the string, which
            // makes it hard to tell if we're at the 'last match except for
            // empty-match-at-end-of-string'.
            let mut match_info = cast!(
                self,
                self.base_torque_generated_exported_macros_assembler
                    .LoadContextElementNoCell_3(context, ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32),
                Object,
                RegExpMatchInfo
            );
            match_info = self.initialize_match_info_from_registers(
                context,
                match_info,
                result_offsets_vector_length,
                string,
                result_offsets_vector,
            );
            var_did_match.assign(self.int32_true_constant());
            let match_to = self.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
                match_info,
                self.int_ptr_constant(1),
                0,
            );
            // Advance index and continue if the match is empty.
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(TNode::from_t_node(self.smi_equal(match_to, next_search_from)), next, GotoHint::None);
                self.goto_if_not(
                    TNode::from_t_node(self.smi_equal(match_to, last_matched_until)),
                    next,
                    GotoHint::None,
                );
                let is_unicode = self.word32_or_bool_t(
                    self.fast_flag_getter(regexp, JSRegExpFlag::Unicode),
                    self.fast_flag_getter(regexp, JSRegExpFlag::UnicodeSets),
                );
                let new_next_search_from =
                    self.advance_string_index(string, TNode::from_t_node_smi(next_search_from), is_unicode, true);
                var_next_search_from.assign(cast!(self, new_next_search_from, Number, Smi));
                self.goto(loop_);
                self.bind(next);
            }
            // A valid match was found, add the new substring to the array.
            let from = last_matched_until;
            let to = match_from;
            array.push(TNode::from_t_node_string(self.allocate_substring(
                context,
                string,
                self.smi_to_int32(from),
                self.smi_to_int32(to),
            )));
            self.goto_if(
                TNode::from_t_node(
                    self.word_equal(
                        TNode::from_t_node_int_ptr_t(array.length()),
                        TNode::from_t_node_int_ptr_t(int_limit),
                    ),
                ),
                out,
                GotoHint::None,
            );
            // Add all captures to the array.
            {
                let int_num_registers = self.positive_smi_untag(register_count_per_match);
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_reg = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.int_ptr_constant(2), self.base_code_assembler.p())
                );
                rt::object!(
                    nested_loop = CodeAssemblerLabel::construct_with_vars(
                        self.base_code_assembler.p(),
                        initializer_list::of(&[
                            array.var_array().cast(),
                            array.var_length().cast(),
                            array.var_capacity().cast(),
                            var_reg.cast()
                        ]),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    nested_loop_out = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.branch_integral_t(
                    TNode::from_t_node(self.int_ptr_less_than(
                        TNode::from_t_node_int_ptr_t(var_reg.value()),
                        TNode::from_t_node_int_ptr_t(int_num_registers),
                    )),
                    nested_loop,
                    nested_loop_out,
                    BranchHint::None,
                );
                self.bind(nested_loop);
                {
                    let reg = var_reg.value();
                    let from =
                        self.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(match_info, reg, 0);
                    let to = self.load_array_element::<RegExpMatchInfo, IntPtrT, Smi, MachineTypeOfSmi>(
                        match_info,
                        reg,
                        1 * TAGGED_SIZE,
                    );
                    rt::object!(
                        select_capture = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        select_undefined = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        store_value = CodeAssemblerLabel::construct(
                            self.base_code_assembler.p(),
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        TypedCodeAssemblerVariable<Object>,
                        var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                            { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                        >(self.base_code_assembler.p())
                    );
                    self.branch_integral_t(
                        TNode::from_t_node(self.smi_equal(to, self.smi_constant_i32(-1))),
                        select_undefined,
                        select_capture,
                        BranchHint::None,
                    );
                    self.bind(select_capture);
                    var_value.assign(self.call_builtin_with_3_args::<Object, String, Smi, Smi>(
                        builtin::SubString,
                        TNode::from_t_node_context(context),
                        string,
                        from,
                        to,
                    ));
                    self.goto(store_value);
                    self.bind(select_undefined);
                    var_value.assign(TNode::<Object>::from_t_node_undefined_read_only(self.undefined_constant()));
                    self.goto(store_value);
                    self.bind(store_value);
                    array.push(var_value.value());
                    self.goto_if(
                        TNode::from_t_node(self.word_equal(
                            TNode::from_t_node_int_ptr_t(array.length()),
                            TNode::from_t_node_int_ptr_t(int_limit),
                        )),
                        out,
                        GotoHint::None,
                    );
                    let new_reg = self.int_ptr_add(reg, self.int_ptr_constant(2));
                    var_reg.assign(new_reg);
                    self.branch_integral_t(
                        TNode::from_t_node(self.int_ptr_less_than(
                            TNode::from_t_node_int_ptr_t(new_reg),
                            TNode::from_t_node_int_ptr_t(int_num_registers),
                        )),
                        nested_loop,
                        nested_loop_out,
                        BranchHint::None,
                    );
                }
                self.bind(nested_loop_out);
            }
            var_last_matched_until.assign(match_to);
            var_next_search_from.assign(match_to);
            self.goto(loop_);
            self.bind(push_suffix_and_out);
            let from = var_last_matched_until.value();
            let to = string_length;
            array.push(self.call_builtin_with_3_args::<Object, String, Smi, Smi>(
                builtin::SubString,
                TNode::from_t_node_context(context),
                string,
                from,
                to,
            ));
            self.branch_integral_t(TNode::from_t_node(is_cacheable), out_cacheable, out, BranchHint::None);
            // Only reached when the split ran to the end of the subject. A split cut
            // short by {limit} exits through {out} and must not be cached.
            self.bind(out_cacheable);
            var_result.assign(array.to_js_array(context));
            // Snapshot rather than reconstruct which match was the last one: the
            // final match may contribute no element, e.g. one at the end of the
            // subject.
            let last_match_cache = self.snapshot_last_match_info(context, var_did_match.value());
            let function = self.external_constant(ExternalReference::re_split_cache_enter());
            let isolate_ptr = self.external_constant(ExternalReference::isolate_address());
            self.call_c_function_with_5_cargs::<ExternalReference, String, JSRegExp, JSArray, FixedArray>(
                function.to_node_ptr(),
                optional_3::from_value(MachineType::AnyTagged()),
                make_pair::<MachineType, Ptr<TNode<ExternalReference>>, _, _, MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
                make_pair::<MachineType, Ptr<TNode<String>>, _, _, MachineType, TNode<String>>(
                    MachineType::AnyTagged(),
                    string,
                ),
                make_pair::<MachineType, Ptr<TNode<JSRegExp>>, _, _, MachineType, TNode<JSRegExp>>(
                    MachineType::AnyTagged(),
                    regexp,
                ),
                make_pair::<MachineType, TNode<JSArray>, _, _, MachineType, TNode<JSArray>>(
                    MachineType::AnyTagged(),
                    var_result.value(),
                ),
                make_pair::<MachineType, Ptr<TNode<FixedArray>>, _, _, MachineType, TNode<FixedArray>>(
                    MachineType::AnyTagged(),
                    last_match_cache,
                ),
            );
            self.goto(done);
            self.bind(out);
            var_result.assign(array.to_js_array(context));
            self.goto(done);
            self.bind(return_empty_array);
            let length = self.smi_zero();
            let capacity = self.int_ptr_zero();
            let allocation_site = optional_3::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT);
            let array_map = self
                .load_js_array_elements_map_elements_kind(elements_kind, cast!(self, context, Context, NativeContext));
            var_result.assign(self.allocate_js_array_int_ptr_t_allocation_site(
                elements_kind,
                array_map,
                capacity,
                length,
                allocation_site,
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            ));
            self.goto(done);
        }
        self.bind(if_exception);
        self.free_regexp_result_vector(result_offsets_vector, result_offsets_vector_is_dynamic);
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
        self.bind(done);
        self.free_regexp_result_vector(result_offsets_vector, result_offsets_vector_is_dynamic);
        self.goto(done_no_result_vector);
        self.bind(done_no_result_vector);
        var_result.value()
    }

    pub unsafe fn load_match_start(&self, match_: TNode<RawPtrT>) -> TNode<Int32T> {
        self.load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
            match_.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
        )
    }

    pub unsafe fn load_match_end(&self, match_: TNode<RawPtrT>) -> TNode<Int32T> {
        self.load_with_offset::<Int32T, MachineTypeOf<Int32T>>(
            match_.to_node_ptr(),
            TNode::from_t_node_int_ptr_t(self.int_ptr_constant(INT32_SIZE as isize)),
        )
    }

    /// Calls {body} for each match, in order.
    pub unsafe fn for_each_match(
        &self,
        matches: Ptr<RegExpBuiltinsAssemblerMatches>,
        merge_vars: Ptr<CodeAssemblerVariableList>,
        body: Ptr<function<*const __policy_storage, *mut TNode<RawPtrT>>>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_match = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(matches.registers, self.base_code_assembler.p())
        );
        let end = self.raw_ptr_add(matches.registers, self.int_ptr_mul(matches.size, matches.count));
        let loop_vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[var_match.cast()]), self.zone());
        loop_vars.insert(loop_vars.end_mut(), merge_vars.begin(), merge_vars.end());
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                self.base_code_assembler.p(),
                loop_vars.p(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        body.call_2(var_match.value());
        var_match.assign(self.raw_ptr_add(var_match.value(), matches.size));
        self.branch_integral_t(
            TNode::from_t_node(self.word_equal(
                TNode::<WordT>::from_t_node_raw_ptr_t(var_match.value()),
                TNode::<WordT>::from_t_node_raw_ptr_t(end),
            )),
            done,
            loop_,
            BranchHint::None,
        );
        self.bind(done);
    }

    pub unsafe fn regexp_exec_internal_batched(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        subject: TNode<String>,
        data: TNode<RegExpData>,
        merge_vars: Ptr<CodeAssemblerVariableList>,
        batch: Ptr<function_7<*const RegExpBuiltinsAssemblerMatches, bool, *mut TNode<BoolT>>>,
        if_no_match: Ptr<CodeAssemblerLabel>,
    ) {
        // This calls into irregexp and hands on the returned matches. Roughly:
        //
        // max_matches = .. that fit into the given offsets array;
        // index = 0;
        // do {
        //   num_matches = ExecInternal(..., index);
        //   batch(num_matches);
        //   index = MaybeAdvanceZeroLength(last_end_index)
        // } while (num_matches == max_matches);
        //
        // The first round is outside of the loop, since it is the only one for most
        // subjects.

        // Exception handling is necessary to free any allocated memory.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            if_exception =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            no_match = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        // Determine the number of result slots we want and allocate them.
        // TODO(jgruber): Consider a different length selection that considers the
        // register count per match and can go higher than the current static offsets
        // size. Could be helpful for patterns that 1. have many captures and 2.
        // match many times in the given string.
        let register_count = self.load_register_count(data);
        let vector_length = self.smi_max(
            self.smi_from_int32(register_count),
            self.smi_constant_i32(Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE),
        );
        let mut vector = TNode::<RawPtrT>::new();
        let mut vector_is_dynamic = TNode::<BoolT>::new();
        let mut t = self.load_or_allocate_regexp_result_vector(vector_length);
        Ptr::to(&mut tie_with_2_args(vector.p(), vector_is_dynamic.p())).assign_pair(t.p());
        self.fast_store_last_index(regexp, self.smi_constant_i32(0));
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_last_match = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        let find_batch = {
            let context = context.p();
            let vector = vector.p();
            move |last_index: TNode<Smi>, is_first: bool, if_no_more: Ptr<CodeAssemblerLabel>| {
                let count = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.regexp_exec_internal(
                    *context,
                    regexp,
                    data,
                    subject,
                    last_index,
                    *vector,
                    self.smi_to_int32(vector_length),
                    if_no_more,
                )));
                let size = self.signed_word_t(TNode::from_t_node_uint_ptr_t(self.change_uint32_to_word(
                    TNode::from_t_node_int32_t(self.word32_shl_i32(register_count, INT32_SIZE_LOG2)),
                )));
                // If there is space for another match, then there is no other match.
                let used = self.int_ptr_mul(count, size);
                let is_last = self.int_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(self.int_ptr_add(used, size)),
                    TNode::from_t_node_int_ptr_t(self.word_shl(
                        self.smi_untag(vector_length),
                        TNode::from_t_node_int_ptr_t(self.int_ptr_constant(INT32_SIZE_LOG2 as isize)),
                    )),
                );
                batch.call_regexp_builtins_assembler_matches(
                    Ptr::to(&mut RegExpBuiltinsAssemblerMatches { registers: *vector, size, count }),
                    is_first,
                    is_last,
                );
                var_last_match.assign(self.raw_ptr_add(*vector, self.int_ptr_sub(used, size)));
                self.goto_if(TNode::from_t_node(is_last), done, GotoHint::None);
            }
        };
        let loop_vars =
            CodeAssemblerVariableList::with_list(initializer_list::of(&[var_last_match.cast()]), self.zone());
        loop_vars.insert(loop_vars.end_mut(), merge_vars.begin(), merge_vars.end());
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variables(
                self.base_code_assembler.p(),
                loop_vars.p(),
                CodeAssemblerLabelType::Deferred
            )
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            find_batch(self.smi_constant_i32(0), true, no_match);
            self.goto(loop_);
        }
        self.bind(loop_);
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    self.base_code_assembler.p(),
                    if_exception,
                    var_exception
                )
            );
            let last_end = self.load_match_end(var_last_match.value());
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                var_last_index = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
                >(self.smi_from_int32(last_end), self.base_code_assembler.p())
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(self.word32_not_equal(
                    TNode::from_t_node_int32_t(self.load_match_start(var_last_match.value())),
                    TNode::from_t_node_int32_t(last_end),
                )),
                next,
                GotoHint::None,
            );
            // For zero-length matches we need to run advance_string_index.
            var_last_index.assign(self.advance_string_index_fast(
                subject,
                var_last_index.value(),
                self.has_any_flag(
                    regexp,
                    bitor(JSRegExpFlag::Unicode, JSRegExpFlag::UnicodeSets).to_mask_type() as i32,
                ),
            ));
            self.goto(next);
            self.bind(next);
            // If this doesn't find anything, the vector still has the batch before.
            find_batch(var_last_index.value(), false, done);
            self.goto(loop_);
        }
        self.bind(if_exception);
        self.free_regexp_result_vector(vector, vector_is_dynamic);
        self.call_runtime_with_arg::<Object>(
            FunctionId::ReThrow,
            TNode::from_t_node_context(context),
            var_exception.value(),
        );
        self.unreachable();
        self.bind(no_match);
        self.free_regexp_result_vector(vector, vector_is_dynamic);
        self.goto(if_no_match);
        self.bind(done);
        let last_match_info = cast!(
            self,
            self.load_native_context_element(
                self.cast_to_native_context(context),
                ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32
            ),
            Object,
            RegExpMatchInfo
        );
        self.initialize_match_info_from_registers(
            context,
            last_match_info,
            register_count,
            subject,
            var_last_match.value(),
        );
        self.free_regexp_result_vector(vector, vector_is_dynamic);
    }

    pub unsafe fn regexp_match_global(
        &self,
        mut context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        subject: TNode<String>,
        data: TNode<RegExpData>,
    ) -> TNode<Union<Null, JSArray>> {
        rt::object!(
            TypedCodeAssemblerVariable<Union<Null, JSArray>>,
            var_result = TypedCodeAssemblerVariable::<Union<Null, JSArray>>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NULL as u8 },
            >(
                TNode::<Union<Null, JSArray>>::from_t_node_null_read_only(self.null_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(array = GrowableFixedArray::construct(self.state()));
        let mut merge_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[
                var_result.cast(),
                array.var_array().cast(),
                array.var_length().cast(),
                array.var_capacity().cast(),
            ]),
            self.zone(),
        );
        self.regexp_exec_internal_batched(
            context,
            regexp,
            subject,
            data,
            merge_vars.p(),
            Ptr::to(
                &mut rt::scoped::<function_7<*const RegExpBuiltinsAssemblerMatches, bool, *mut TNode<BoolT>>>(
                    rt::function!({
                        let merge_vars = merge_vars.p();
                        let context = context.p();
                        move |matches: Ptr<RegExpBuiltinsAssemblerMatches>,
                              is_first: bool,
                              is_last: *mut TNode<BoolT>| {
                            let is_last = *is_last;
                            rt::object!(
                                next = CodeAssemblerLabel::construct_with_merged_variables(
                                    self.base_code_assembler.p(),
                                    merge_vars,
                                    CodeAssemblerLabelType::NonDeferred
                                )
                            );
                            rt::object!(
                                collect = CodeAssemblerLabel::construct(
                                    self.base_code_assembler.p(),
                                    CodeAssemblerLabelType::Deferred
                                )
                            );
                            // Most of the time, the first batch has all matches. Then the array,
                            // its elements and all new strings are one allocation.
                            let make = RegExpMatchGlobalClosure {
                                this_: self.p(),
                                matches,
                                collect,
                                context,
                                var_result,
                                next,
                            };
                            if is_first && Self::can_bump_strings() {
                                self.goto_if_not(TNode::from_t_node(is_last), collect, GotoHint::None);
                                rt::object!(
                                    function<*const __policy_storage, *const FlatSubject>,
                                    t = function::<*const __policy_storage, *const FlatSubject>::construct::<
                                        RegExpMatchGlobalClosure,
                                    >(make)
                                );
                                self.dispatch_flat_subject(subject, t, collect);
                            } else {
                                self.goto(collect);
                            }
                            self.bind(collect);
                            array.reserve(self.int_ptr_add(array.length(), matches.count));
                            let vars = CodeAssemblerVariableList::with_list(
                                initializer_list::of(&[
                                    array.var_array().cast(),
                                    array.var_length().cast(),
                                    array.var_capacity().cast(),
                                ]),
                                self.zone(),
                            );
                            self.for_each_match(
                                matches,
                                vars.p(),
                                Ptr::to(
                                    &mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(
                                        rt::function!(move |match_: *mut TNode<RawPtrT>| {
                                            let match_ = *match_;
                                            array.push(TNode::from_t_node_string(self.allocate_substring(
                                                *context,
                                                subject,
                                                self.load_match_start(match_),
                                                self.load_match_end(match_),
                                            )));
                                        }),
                                    )
                                    .0,
                                ),
                            );
                            self.goto(next);
                            self.bind(next);
                        }
                    }),
                )
                .0,
            ),
            out,
        );
        self.goto_if_not(
            TNode::from_t_node(self.is_null(
                TNode::from_t_node_null_union_2(var_result.value()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1594_VALUE.p() }),
            )),
            out,
            GotoHint::None,
        );
        var_result.assign(TNode::<Union<Null, JSArray>>::from_t_node_js_array(array.to_js_array(context)));
        self.goto(out);
        self.bind(out);
        var_result.value()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchGlobalClosure {
    pub this_: Ptr<RegExpBuiltinsAssembler>,
    pub matches: Ptr<RegExpBuiltinsAssemblerMatches>,
    pub collect: Ptr<CodeAssemblerLabel>,
    pub context: Ptr<TNode<Context>>,
    pub var_result: Ptr<TypedCodeAssemblerVariable<Union<Null, JSArray>>>,
    pub next: Ptr<CodeAssemblerLabel>,
}

impl RegExpMatchGlobalClosure {
    #[inline]
    pub unsafe fn call(&self, flat_subject: Ptr<FlatSubject>) {
        let elements = size_of::<JSArray>() as i32;
        let first_element: i32 = 24;
        let top = self.this_.linear_allocation_top(
            self.this_.int_ptr_add(
                self.this_.int_ptr_mul(
                    self.matches.count,
                    self.this_.int_ptr_constant(
                        TAGGED_SIZE.wrapping_add(RegExpBuiltinsAssembler::max_substring_size(flat_subject.encoding))
                            as isize,
                    ),
                ),
                self.this_.int_ptr_constant((first_element + WORD_BYTES) as isize),
            ),
            self.collect,
        );
        self.this_.bump_store(
            top,
            offset_of!(HeapObject, map) as i32,
            TNode::from_t_node_map(self.this_.load_js_array_elements_map_elements_kind(
                ElementsKind::PACKED_ELEMENTS,
                self.this_.cast_to_native_context(*self.context),
            )),
        );
        self.this_.bump_store_root(
            top,
            offset_of!(JSArray, base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        self.this_.bump_store(
            top,
            offset_of!(JSArray, base.elements) as i32,
            self.this_.bump_tag(self.this_.int_ptr_add(top, self.this_.int_ptr_constant(elements as isize))),
        );
        self.this_.bump_store(
            top,
            offset_of!(JSArray, length) as i32,
            TNode::from_t_node_smi(self.this_.smi_tag(self.matches.count)),
        );
        self.this_.bump_store_root(
            top,
            (size_of::<JSArray>() as i32 as usize + offset_of!(HeapObject, map)) as i32,
            RootIndex::FixedArrayMap,
        );
        self.this_.bump_store_int32(
            top,
            (size_of::<JSArray>() as i32 as usize + offset_of!(FixedArray, base.base.length)) as i32,
            TNode::from_t_node_int32_t(self.this_.truncate_int_ptr_to_int32(self.matches.count)),
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_element = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.this_.int_ptr_add(top, self.this_.int_ptr_constant(first_element as isize)),
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_free = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.this_.int_ptr_add(var_element.value(), self.this_.times_tagged_size(self.matches.count)),
                self.this_.base_code_assembler.p()
            )
        );
        let vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_element.cast(), var_free.cast()]),
            self.this_.zone(),
        );
        self.this_.for_each_match(
            self.matches,
            vars.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!(
                    move |match_: *mut TNode<RawPtrT>| {
                        let match_ = *match_;
                        self.this_.bump_store(
                            var_element.value(),
                            0,
                            TNode::from_t_node_string(self.this_.bump_substring(
                                flat_subject,
                                self.this_.load_match_start(match_),
                                self.this_.load_match_end(match_),
                                var_free,
                                Ptr::null(),
                            )),
                        );
                        self.this_.increment::<IntPtrT>(var_element, TAGGED_SIZE);
                    }
                ))
                .0,
            ),
        );
        self.this_.set_linear_allocation_top(top, var_free.value());
        self.var_result.assign(TNode::<Union<Null, JSArray>>::from_t_node_js_array(
            self.this_.unchecked_cast_t_node::<JSArray, Object>(self.this_.bump_tag(top)),
        ));
        self.this_.goto(self.next);
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn append_string_slice(
        &self,
        context: TNode<Context>,
        to_string: TNode<String>,
        from_string: TNode<String>,
        slice_start: TNode<Smi>,
        slice_end: TNode<Smi>,
    ) -> TNode<String> {
        // TODO(jgruber): Consider inlining this.
        let slice = cast!(
            self,
            self.call_builtin_with_3_args::<Object, String, Smi, Smi>(
                builtin::SubString,
                TNode::from_t_node_context(context),
                from_string,
                slice_start,
                slice_end
            ),
            Object,
            String
        );
        cast!(
            self,
            self.call_builtin_with_2_args::<Object, String, String>(
                builtin::StringAdd_NoMapCheck,
                TNode::from_t_node_context(context),
                to_string,
                slice
            ),
            Object,
            String
        )
    }

    /// Copies the characters from {from} to {end}, if need be with some of what is
    /// in front of them. The caller owns another word behind the last character.
    pub unsafe fn bump_copy_characters(&self, to: TNode<IntPtrT>, from: TNode<IntPtrT>, end: TNode<IntPtrT>) {
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            two_words =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            more_words =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let size = self.int_ptr_sub(end, from);
        let copy_word = move |offset: TNode<IntPtrT>| {
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Word64,
                to.to_node_ptr(),
                offset.to_node_ptr(),
                self.load_with_offset::<IntPtrT, MachineTypeOf<IntPtrT>>(
                    from.to_node_ptr(),
                    TNode::from_t_node_int_ptr_t(offset),
                )
                .to_node_ptr(),
            );
        };
        let from_end = {
            let size = size.p();
            move |words: i32| self.int_ptr_sub(*size, self.int_ptr_constant(words.wrapping_mul(WORD_BYTES) as isize))
        };
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than(
                TNode::from_t_node_int_ptr_t(size),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(WORD_BYTES as isize)),
            )),
            two_words,
            GotoHint::None,
        );
        // Without characters, this writes anything into the free space.
        self.store_no_write_barrier(
            MachineRepresentation::Word64,
            to.to_node_ptr(),
            self.load_last_characters(end, self.truncate_int_ptr_to_int32(size)).to_node_ptr(),
        );
        self.goto(done);
        // The last words can overlap those in front of them.
        self.bind(two_words);
        self.goto_if(
            TNode::from_t_node(self.int_ptr_greater_than(
                TNode::from_t_node_int_ptr_t(size),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant((2 * WORD_BYTES) as isize)),
            )),
            more_words,
            GotoHint::None,
        );
        copy_word(self.int_ptr_constant(0));
        copy_word(from_end(1));
        self.goto(done);
        self.bind(more_words);
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.int_ptr_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_offset.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            last_words =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto(loop_);
        self.bind(loop_);
        copy_word(var_offset.value());
        copy_word(self.int_ptr_add(var_offset.value(), self.int_ptr_constant(WORD_BYTES as isize)));
        self.increment::<IntPtrT>(var_offset, 2 * WORD_BYTES);
        self.branch_integral_t(
            TNode::from_t_node(self.int_ptr_less_than(
                TNode::from_t_node_int_ptr_t(var_offset.value()),
                TNode::from_t_node_int_ptr_t(from_end(2)),
            )),
            loop_,
            last_words,
            BranchHint::None,
        );
        self.bind(last_words);
        copy_word(from_end(2));
        copy_word(from_end(1));
        self.goto(done);
        self.bind(done);
    }

    /// The characters of {subject} from {from} to {to}, with {replacement} in place
    /// of each match.
    pub unsafe fn replace_matches(
        &self,
        mut context: TNode<Context>,
        subject: TNode<String>,
        mut from: TNode<Int32T>,
        mut to: TNode<Int32T>,
        matches: Ptr<RegExpBuiltinsAssemblerMatches>,
        mut replacement: TNode<String>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(
                TNode::<String>::from_t_node_internalized_string_read_only(self.empty_string_constant()),
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            pieces = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let mut replacement_length =
            self.signed(TNode::from_t_node_uint32_t(self.load_string_length_as_word32(replacement)));
        if Self::can_bump_strings() {
            // What is left of the subject.
            rt::object!(
                TypedCodeAssemblerVariable<Int32T>,
                var_kept = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(self.int32_constant(0), self.base_code_assembler.p())
            );
            rt::object!(
                TypedCodeAssemblerVariable<Int32T>,
                var_position = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(from, self.base_code_assembler.p())
            );
            let vars = CodeAssemblerVariableList::with_list(
                initializer_list::of(&[var_kept.cast(), var_position.cast()]),
                self.zone(),
            );
            self.for_each_match(
                matches,
                vars.p(),
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!(
                        move |match_: *mut TNode<RawPtrT>| {
                            let match_ = *match_;
                            var_kept.assign(self.int32_add(
                                var_kept.value(),
                                self.int32_sub(self.load_match_start(match_), var_position.value()),
                            ));
                            var_position.assign(self.load_match_end(match_));
                        }
                    ))
                    .0,
                ),
            );
            var_kept.assign(self.int32_add(var_kept.value(), self.int32_sub(to, var_position.value())));
            // If all of it is in one piece, as in a string that is trimmed, then this
            // is a substring.
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    found = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    TypedCodeAssemblerVariable<Int32T>,
                    var_start = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF as u8 },
                    >(from, self.base_code_assembler.p())
                );
                rt::object!(
                    TypedCodeAssemblerVariable<Int32T>,
                    var_end = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF as u8 },
                    >(to, self.base_code_assembler.p())
                );
                self.goto_if_not(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_int32_t(replacement_length),
                        TNode::from_t_node_int32_t(self.int32_constant(0)),
                    )),
                    next,
                    GotoHint::None,
                );
                let vars = CodeAssemblerVariableList::with_list(initializer_list::of(&[var_start.cast()]), self.zone());
                self.for_each_match(
                    matches,
                    vars.p(),
                    Ptr::to(
                        &mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!(
                            move |match_: *mut TNode<RawPtrT>| {
                                let match_ = *match_;
                                rt::object!(
                                    empty = CodeAssemblerLabel::construct(
                                        self.base_code_assembler.p(),
                                        CodeAssemblerLabelType::NonDeferred
                                    )
                                );
                                let start = self.load_match_start(match_);
                                self.goto_if(
                                    TNode::from_t_node(self.word32_equal_word32_t(
                                        TNode::from_t_node_int32_t(start),
                                        TNode::from_t_node_int32_t(var_start.value()),
                                    )),
                                    empty,
                                    GotoHint::None,
                                );
                                var_end.assign(start);
                                self.goto(found);
                                self.bind(empty);
                                var_start.assign(self.load_match_end(match_));
                            }
                        ))
                        .0,
                    ),
                );
                self.goto(found);
                self.bind(found);
                self.goto_if_not(
                    TNode::from_t_node(self.word32_equal_word32_t(
                        TNode::from_t_node_int32_t(self.int32_sub(var_end.value(), var_start.value())),
                        TNode::from_t_node_int32_t(var_kept.value()),
                    )),
                    next,
                    GotoHint::None,
                );
                var_result.assign(self.allocate_substring(context, subject, var_start.value(), var_end.value()));
                self.goto(out);
                self.bind(next);
            }
            let mut length = self.signed_word_t(TNode::from_t_node_int_ptr_t(self.int_ptr_add(
                self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(var_kept.value())),
                self.int_ptr_mul(
                    self.change_int32_to_int_ptr(TNode::from_t_node_int32_t(replacement_length)),
                    matches.count,
                ),
            )));
            self.goto_if(
                TNode::from_t_node(self.int_ptr_less_than_or_equal(
                    TNode::from_t_node_int_ptr_t(length),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_constant(1)),
                )),
                pieces,
                GotoHint::None,
            );
            // A slice and a cons string for a piece take as long as copying this many
            // characters.
            let max_average_length: i32 = 256;
            self.goto_if(
                TNode::from_t_node(self.int_ptr_greater_than(
                    TNode::from_t_node_int_ptr_t(length),
                    TNode::from_t_node_int_ptr_t(self.int_ptr_mul(
                        self.int_ptr_add(matches.count, self.int_ptr_constant(1)),
                        self.int_ptr_constant(max_average_length as isize),
                    )),
                )),
                pieces,
                GotoHint::None,
            );
            let make = ReplaceMatchesClosure {
                this_: self.p(),
                replacement: replacement.p(),
                pieces,
                replacement_length: replacement_length.p(),
                length: length.p(),
                from: from.p(),
                matches,
                to: to.p(),
                var_result,
                out,
            };
            rt::object!(
                function<*const __policy_storage, *const FlatSubject>,
                t = function::<*const __policy_storage, *const FlatSubject>::construct::<ReplaceMatchesClosure>(make)
            );
            self.dispatch_flat_subject(subject, t, pieces);
        } else {
            self.goto(pieces);
        }
        self.bind(pieces);
        {
            var_result.assign(TNode::<String>::from_t_node_internalized_string_read_only(self.empty_string_constant()));
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                var_last_match_end = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
                >(self.smi_from_int32(from), self.base_code_assembler.p())
            );
            let vars = CodeAssemblerVariableList::with_list(
                initializer_list::of(&[var_result.cast(), var_last_match_end.cast()]),
                self.zone(),
            );
            self.for_each_match(
                matches,
                vars.p(),
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!({
                        let context = context.p();
                        let replacement_length = replacement_length.p();
                        let replacement = replacement.p();
                        move |match_: *mut TNode<RawPtrT>| {
                            let match_ = *match_;
                            let start = self.smi_from_int32(self.load_match_start(match_));
                            let end = self.smi_from_int32(self.load_match_end(match_));
                            // Append the slice between this and the previous match.
                            var_result.assign(self.append_string_slice(
                                *context,
                                var_result.value(),
                                subject,
                                var_last_match_end.value(),
                                start,
                            ));
                            // Append the replacement.
                            rt::object!(
                                next = CodeAssemblerLabel::construct(
                                    self.base_code_assembler.p(),
                                    CodeAssemblerLabelType::NonDeferred
                                )
                            );
                            self.goto_if(
                                TNode::from_t_node(self.word32_equal_word32_t(
                                    TNode::from_t_node_int32_t(*replacement_length),
                                    TNode::from_t_node_int32_t(self.int32_constant(0)),
                                )),
                                next,
                                GotoHint::None,
                            );
                            var_result.assign(cast!(
                                self,
                                self.call_builtin_with_2_args::<Object, String, String>(
                                    builtin::StringAdd_NoMapCheck,
                                    TNode::from_t_node_context(*context),
                                    var_result.value(),
                                    *replacement
                                ),
                                Object,
                                String
                            ));
                            self.goto(next);
                            self.bind(next);
                            var_last_match_end.assign(end);
                        }
                    }))
                    .0,
                ),
            );
            var_result.assign(self.append_string_slice(
                context,
                var_result.value(),
                subject,
                var_last_match_end.value(),
                self.smi_from_int32(to),
            ));
            self.goto(out);
        }
        self.bind(out);
        var_result.value()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceMatchesClosure {
    pub this_: Ptr<RegExpBuiltinsAssembler>,
    pub replacement: Ptr<TNode<String>>,
    pub pieces: Ptr<CodeAssemblerLabel>,
    pub replacement_length: Ptr<TNode<Int32T>>,
    pub length: Ptr<TNode<IntPtrT>>,
    pub from: Ptr<TNode<Int32T>>,
    pub matches: Ptr<RegExpBuiltinsAssemblerMatches>,
    pub to: Ptr<TNode<Int32T>>,
    pub var_result: Ptr<TypedCodeAssemblerVariable<String>>,
    pub out: Ptr<CodeAssemblerLabel>,
}

impl ReplaceMatchesClosure {
    #[inline]
    pub unsafe fn call(&self, flat_subject: Ptr<FlatSubject>) {
        let one_byte = matches!(flat_subject.encoding, StringEncoding::ONE_BYTE_ENCODING);
        let replacement_map = self.this_.load_map(TNode::from_t_node_string(*self.replacement));
        self.this_.goto_if_not(
            TNode::from_t_node(self.this_.is_sequential_string_map(replacement_map)),
            self.pieces,
            GotoHint::None,
        );
        let mut replacement_size = self.this_.signed_word_t(TNode::from_t_node_uint_ptr_t(
            self.this_.change_uint32_to_word(TNode::from_t_node_int32_t(*self.replacement_length)),
        ));
        let mut size = *self.length;
        if one_byte {
            self.this_.goto_if_not(
                TNode::from_t_node(self.this_.is_one_byte_string_map(replacement_map)),
                self.pieces,
                GotoHint::None,
            );
        } else {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    self.this_.base_code_assembler.p(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            self.this_.goto_if(
                TNode::from_t_node(self.this_.word32_equal_word32_t(
                    TNode::from_t_node_int32_t(*self.replacement_length),
                    TNode::from_t_node_int32_t(self.this_.int32_constant(0)),
                )),
                next,
                GotoHint::None,
            );
            self.this_.goto_if(
                TNode::from_t_node(self.this_.is_one_byte_string_map(replacement_map)),
                self.pieces,
                GotoHint::None,
            );
            self.this_.goto(next);
            self.this_.bind(next);
            replacement_size =
                self.this_.word_shl(replacement_size, TNode::from_t_node_int_ptr_t(self.this_.int_ptr_constant(1)));
            size = self.this_.word_shl(size, TNode::from_t_node_int_ptr_t(self.this_.int_ptr_constant(1)));
        }
        let object_size = self.this_.align_to_allocation_alignment(
            self.this_.word_and(
                self.this_
                    .int_ptr_add(size, self.this_.int_ptr_constant(CHARACTERS_OFFSET as isize + OBJECT_ALIGNMENT_MASK)),
                self.this_.int_ptr_constant(!OBJECT_ALIGNMENT_MASK),
            ),
        );
        let top = self.this_.linear_allocation_top(
            self.this_.int_ptr_add(object_size, self.this_.int_ptr_constant(WORD_BYTES as isize)),
            self.pieces,
        );
        self.this_.bump_store_root(
            top,
            offset_of!(HeapObject, map) as i32,
            if one_byte { RootIndex::SeqOneByteStringMap } else { RootIndex::SeqTwoByteStringMap },
        );
        self.this_.bump_store_int32(
            top,
            offset_of!(String, base.raw_hash_field) as i32,
            TNode::from_t_node_int32_t(self.this_.int32_constant(Name::EMPTY_HASH_FIELD)),
        );
        self.this_.bump_store_int32(
            top,
            offset_of!(String, length) as i32,
            TNode::from_t_node_int32_t(self.this_.truncate_int_ptr_to_int32(*self.length)),
        );
        let replacement_start = self.this_.int_ptr_add(
            self.this_.bitcast_tagged_to_word(TNode::from_t_node_string(*self.replacement)),
            self.this_.int_ptr_constant((CHARACTERS_OFFSET - HEAP_OBJECT_TAG) as isize),
        );
        let replacement_end = self.this_.int_ptr_add(replacement_start, replacement_size);
        let replacement_word =
            self.this_.load_last_characters(replacement_end, self.this_.truncate_int_ptr_to_int32(replacement_size));
        let mut is_word = self.this_.int_ptr_less_than_or_equal(
            TNode::from_t_node_int_ptr_t(replacement_size),
            TNode::from_t_node_int_ptr_t(self.this_.int_ptr_constant(WORD_BYTES as isize)),
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_to = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.this_.int_ptr_add(top, self.this_.int_ptr_constant(CHARACTERS_OFFSET as isize)),
                self.this_.base_code_assembler.p()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_from = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                self.this_.character_address(flat_subject, *self.from), self.this_.base_code_assembler.p()
            )
        );
        let copy_piece = move |end: TNode<IntPtrT>| {
            self.this_.bump_copy_characters(var_to.value(), var_from.value(), end);
            var_to.assign(self.this_.int_ptr_add(var_to.value(), self.this_.int_ptr_sub(end, var_from.value())));
        };
        let vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_to.cast(), var_from.cast()]),
            self.this_.zone(),
        );
        self.this_.for_each_match(
            self.matches,
            vars.p(),
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!({
                    let is_word = is_word.p();
                    let replacement_size = replacement_size.p();
                    move |match_: *mut TNode<RawPtrT>| {
                        let match_ = *match_;
                        copy_piece(self.this_.character_address(flat_subject, self.this_.load_match_start(match_)));
                        rt::object!(
                            word = CodeAssemblerLabel::construct(
                                self.this_.base_code_assembler.p(),
                                CodeAssemblerLabelType::NonDeferred
                            )
                        );
                        rt::object!(
                            more = CodeAssemblerLabel::construct(
                                self.this_.base_code_assembler.p(),
                                CodeAssemblerLabelType::NonDeferred
                            )
                        );
                        rt::object!(
                            next = CodeAssemblerLabel::construct(
                                self.this_.base_code_assembler.p(),
                                CodeAssemblerLabelType::NonDeferred
                            )
                        );
                        self.this_.branch_integral_t(TNode::from_t_node(*is_word), word, more, BranchHint::None);
                        self.this_.bind(word);
                        self.this_.store_no_write_barrier(
                            MachineRepresentation::Word64,
                            var_to.value().to_node_ptr(),
                            replacement_word.to_node_ptr(),
                        );
                        self.this_.goto(next);
                        self.this_.bind(more);
                        self.this_.bump_copy_characters(var_to.value(), replacement_start, replacement_end);
                        self.this_.goto(next);
                        self.this_.bind(next);
                        var_to.assign(self.this_.int_ptr_add(var_to.value(), *replacement_size));
                        var_from.assign(self.this_.character_address(flat_subject, self.this_.load_match_end(match_)));
                    }
                }))
                .0,
            ),
        );
        copy_piece(self.this_.character_address(flat_subject, *self.to));
        // Comparisons of strings rely on zeros behind the last character.
        const { assert!(WORD_BYTES >= TAGGED_SIZE) };
        self.this_.store_no_write_barrier(
            MachineRepresentation::Word64,
            var_to.value().to_node_ptr(),
            self.this_.int_ptr_constant(0).to_node_ptr(),
        );
        self.this_.set_linear_allocation_top(top, self.this_.int_ptr_add(top, object_size));
        self.var_result.assign(self.this_.unchecked_cast_t_node::<String, Object>(self.this_.bump_tag(top)));
        self.this_.goto(self.out);
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn has_dollar_sign(&self, context: TNode<Context>, string: TNode<String>) -> TNode<BoolT> {
        rt::object!(
            TypedCodeAssemblerVariable<BoolT>,
            var_result = TypedCodeAssemblerVariable::<BoolT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.int32_false_constant(), self.base_code_assembler.p())
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            search = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let length = self.signed(TNode::from_t_node_uint32_t(self.load_string_length_as_word32(string)));
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(length),
                TNode::from_t_node_int32_t(self.int32_constant(0)),
            )),
            out,
            GotoHint::None,
        );
        if CAN_BUMP_STRINGS {
            // Test all characters of a short string at once: with the dollar sign
            // turned to zero, a zero byte is the first one that borrows.
            self.goto_if(
                TNode::from_t_node(self.int32_greater_than(
                    TNode::from_t_node_int32_t(length),
                    TNode::from_t_node_int32_t(self.int32_constant(WORD_BYTES)),
                )),
                search,
                GotoHint::None,
            );
            let map = self.load_map(TNode::from_t_node_string(string));
            self.goto_if_not(TNode::from_t_node(self.is_sequential_string_map(map)), search, GotoHint::None);
            self.goto_if_not(TNode::from_t_node(self.is_one_byte_string_map(map)), search, GotoHint::None);
            let size = self.signed_word_t(TNode::from_t_node_uint_ptr_t(
                self.change_uint32_to_word(TNode::from_t_node_int32_t(length)),
            ));
            let end = self.int_ptr_add(
                self.int_ptr_add(self.bitcast_tagged_to_word(TNode::from_t_node_string(string)), size),
                self.int_ptr_constant((CHARACTERS_OFFSET - HEAP_OBJECT_TAG) as isize),
            );
            let ones: usize = 0x0101010101010101;
            let bytes = move |value: u8| self.int_ptr_constant((ones * value as usize) as isize);
            let characters = self.signed_word_t(self.word_xor(
                TNode::from_t_node_int_ptr_t(self.load_last_characters(end, length)),
                TNode::from_t_node_int_ptr_t(bytes(b'$')),
            ));
            let borrows = self.signed_word_t(TNode::from_t_node_int_ptr_t(self.word_and(
                self.int_ptr_sub(characters, bytes(1)),
                self.signed_word_t(TNode::from_t_node_int_ptr_t(self.word_not(characters))),
            )));
            var_result.assign(self.word_not_equal(
                TNode::from_t_node_int_ptr_t(self.word_and(borrows, bytes(0x80))),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(0)),
            ));
            self.goto(out);
        } else {
            self.goto(search);
        }
        self.bind(search);
        {
            rt::object!(t = StringBuiltinsAssembler::construct(self.state()));
            var_result.assign(self.word32_not_equal(
                TNode::from_t_node_int32_t(self.smi_to_int32(t.index_of_dollar_char(context, string))),
                TNode::from_t_node_int32_t(self.int32_constant(-1)),
            ));
        }
        self.goto(out);
        self.bind(out);
        var_result.value()
    }

    /// The replace_string is 'simple' if it doesn't contain a '$' character.
    pub unsafe fn regexp_replace_global_simple_string(
        &self,
        mut context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        subject: TNode<String>,
        data: TNode<RegExpData>,
        replace_string: TNode<String>,
    ) -> TNode<String> {
        // Without a match it is the subject.
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(subject, self.base_code_assembler.p())
        );
        // The result has the characters in front of this.
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_done = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(self.int32_constant(0), self.base_code_assembler.p())
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let subject_length = self.signed(TNode::from_t_node_uint32_t(self.load_string_length_as_word32(subject)));
        let merge_vars = CodeAssemblerVariableList::with_list(
            initializer_list::of(&[var_result.cast(), var_done.cast()]),
            self.zone(),
        );
        self.regexp_exec_internal_batched(
            context,
            regexp,
            subject,
            data,
            merge_vars.p(),
            Ptr::to(
                &mut rt::scoped::<function_7<*const RegExpBuiltinsAssemblerMatches, bool, *mut TNode<BoolT>>>(
                    rt::function!({
                        let subject_length = subject_length.p();
                        let context = context.p();
                        move |matches: Ptr<RegExpBuiltinsAssemblerMatches>,
                              is_first: bool,
                              is_last: *mut TNode<BoolT>| {
                            let is_last = *is_last;
                            rt::object!(
                                TypedCodeAssemblerVariable<Int32T>,
                                var_to =
                                    TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                                        { PHI_MACHINE_REPRESENTATION_OF as u8 },
                                    >(*subject_length, self.base_code_assembler.p())
                            );
                            rt::object!(
                                replace = CodeAssemblerLabel::construct(
                                    self.base_code_assembler.p(),
                                    CodeAssemblerLabelType::NonDeferred
                                )
                            );
                            self.goto_if(TNode::from_t_node(is_last), replace, GotoHint::None);
                            var_to.assign(self.load_match_end(self.raw_ptr_add(
                                matches.registers,
                                self.int_ptr_mul(
                                    matches.size,
                                    self.int_ptr_sub(matches.count, self.int_ptr_constant(1)),
                                ),
                            )));
                            self.goto(replace);
                            self.bind(replace);
                            let part = self.replace_matches(
                                *context,
                                subject,
                                var_done.value(),
                                var_to.value(),
                                matches,
                                replace_string,
                            );
                            var_done.assign(var_to.value());
                            let mut t = rt::room!(CodeAssemblerCheckedNode<Object, true>);
                            var_result.assign(if is_first {
                                part
                            } else {
                                t = self.cast_t_node::<Object>(
                                    self.call_builtin_with_2_args::<Object, String, String>(
                                        builtin::StringAdd_NoMapCheck,
                                        TNode::from_t_node_context(*context),
                                        var_result.value(),
                                        part,
                                    ),
                                    Ptr::new(rt::EMPTY.as_ptr()),
                                );
                                t.to_t_node::<String>()
                            });
                        }
                    }),
                )
                .0,
            ),
            out,
        );
        // The rest, if the last batch was full.
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(var_done.value()),
                TNode::from_t_node_int32_t(subject_length),
            )),
            out,
            GotoHint::None,
        );
        var_result.assign(self.append_string_slice(
            context,
            var_result.value(),
            subject,
            self.smi_from_int32(var_done.value()),
            self.smi_from_int32(subject_length),
        ));
        self.goto(out);
        self.bind(out);
        var_result.value()
    }

    pub unsafe fn regexp_replace_once_simple_string(
        &self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        subject: TNode<String>,
        data: TNode<RegExpData>,
        replace_string: TNode<String>,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(subject, self.base_code_assembler.p())
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.regexp_exec_internal_single_smi(
            context,
            regexp,
            data,
            subject,
            self.smi_constant_i32(0),
            out,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut TNode<RawPtrT>>>(rt::function!(
                    move |registers: *mut TNode<RawPtrT>| {
                        let registers = *registers;
                        // One match, so its size doesn't matter.
                        var_result.assign(self.replace_matches(
                            context,
                            subject,
                            self.int32_constant(0),
                            self.signed(TNode::from_t_node_uint32_t(self.load_string_length_as_word32(subject))),
                            Ptr::to(&mut RegExpBuiltinsAssemblerMatches {
                                registers,
                                size: self.int_ptr_constant(INT32_SIZE as isize),
                                count: self.int_ptr_constant(1),
                            }),
                            replace_string,
                        ));
                    }
                ))
                .0,
            ),
        );
        self.goto(out);
        self.bind(out);
        var_result.value()
    }
}
