// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp-gen.cc, src/builtins/builtins-regexp-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{NULL_TRUSTED_POINTER_HANDLE, TagRange};
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_101, function_2, function_91};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleBoolT, TupleFixedArrayBaseTypedCodeAssemblerVariableRef, tie};
use crate::lib::utility::{PairRawPtrT, make_pair};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_2};
use crate::src::base::flags::{Flags, FlagsFooEnum};
use crate::src::base::macros::arraysize;
use crate::src::base::vector::Vector;
use crate::src::builtins::{builtins_array_gen, builtins_collections_gen};
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14,
};
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1149_VALUE, SOURCE_LOCATION_IMPL_1175_VALUE, SOURCE_LOCATION_IMPL_1258_VALUE,
    SOURCE_LOCATION_IMPL_134_VALUE, SOURCE_LOCATION_IMPL_1428_VALUE, SOURCE_LOCATION_IMPL_1483_VALUE,
    SOURCE_LOCATION_IMPL_149_VALUE, SOURCE_LOCATION_IMPL_1579_VALUE, SOURCE_LOCATION_IMPL_1581_VALUE,
    SOURCE_LOCATION_IMPL_1693_VALUE, SOURCE_LOCATION_IMPL_1949_VALUE, SOURCE_LOCATION_IMPL_23_VALUE,
    SOURCE_LOCATION_IMPL_264_VALUE, SOURCE_LOCATION_IMPL_286_VALUE, SOURCE_LOCATION_IMPL_314_VALUE,
    SOURCE_LOCATION_IMPL_402_VALUE, SOURCE_LOCATION_IMPL_458_VALUE, SOURCE_LOCATION_IMPL_459_VALUE,
    SOURCE_LOCATION_IMPL_46_VALUE, SOURCE_LOCATION_IMPL_487_VALUE, SOURCE_LOCATION_IMPL_572_VALUE,
    SOURCE_LOCATION_IMPL_573_VALUE, SOURCE_LOCATION_IMPL_631_VALUE, SOURCE_LOCATION_IMPL_64_VALUE,
    SOURCE_LOCATION_IMPL_670_VALUE, SOURCE_LOCATION_IMPL_739_VALUE, SOURCE_LOCATION_IMPL_781_VALUE,
    SOURCE_LOCATION_IMPL_845_VALUE, SOURCE_LOCATION_IMPL_851_VALUE, SOURCE_LOCATION_IMPL_858_VALUE,
    SOURCE_LOCATION_IMPL_972_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY, PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE,
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY,
    PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP, PHI_MACHINE_REPRESENTATION_OF_NULL,
    PHI_MACHINE_REPRESENTATION_OF_REGEXP_MATCH_INFO, PHI_MACHINE_REPRESENTATION_OF_SMI,
};
use crate::src::builtins::growable_fixed_array_gen::GrowableFixedArray;
use crate::src::codegen::code_stub_assembler::{
    AllocationFlag, CodeStubAssembler, DescriptorIndexNameValue, IndexAdvanceDirection, IndexAdvanceMode, LookupMode,
    PrototypeCheckAssembler, SlackTrackingMode, ToDirectStringAssembler,
};
use crate::src::codegen::define_code_stub_assembler_macros::{bind, bind_2, bind_4};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::ArrayIncludesHoleyDoublesDescriptorParameterIndices_10;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_2, MACHINE_REPRESENTATION_OF_VALUE_3,
    MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF, PHI_MACHINE_REPRESENTATION_OF_JS_ANY,
    PHI_MACHINE_REPRESENTATION_OF_NUMBER, PHI_MACHINE_REPRESENTATION_OF_OBJECT,
    PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T, PHI_MACHINE_REPRESENTATION_OF_STRING,
    PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T, RawPtrT, TNode, TNodeNullJSArray, TNodeNumber, TrustedPointerHandleT,
    Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    BITS_PER_BYTE, BITS_PER_BYTE_LOG2, BranchHint, CHAR_SIZE, GotoHint, INT32_SIZE, TAGGED_SIZE, UINT32_SIZE,
    UINT8_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerCheckedNodeNumber,
    CodeAssemblerCheckedNodeSeqOneByteString, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, Parameter, ScopedExceptionHandler, TypedCodeAssemblerVariable,
    TypedCodeAssemblerVariableHeapNumber, TypedCodeAssemblerVariableJSArray, cast_2, cast_4,
};
use crate::src::copies::base::bits::count_trailing_zeros_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::IsolateFieldId;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::Counters;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::dictionary::{NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpFlag, JSRegExpResult, JSRegExpResultIndices,
    JSRegExpResultWithIndices, RegExpData, RegExpDataType,
};
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Oddball;
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String, StringEncoding};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt, UnionHeapObject, UnionMapTheHole, UnionObject};
use crate::src::regexp::regexp::{RegExp, RegExpCallOrigin, ResultsCache};
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::code_entrypoint_tag::REGEXP_ENTRYPOINT_TAG;
use crate::src::sandbox::trusted_pointer_tag::{CODE_TRUSTED_POINTER_TAG, REGEXP_DATA_TRUSTED_POINTER_TAG};
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl RegExpBuiltinsAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn fast_load_last_index(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<Smi> {
        <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            Self::fast_load_last_index_before_smi_check(this, regexp),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn fast_flag_getter_global(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<BoolT> {
        Self::fast_flag_getter(this, regexp, JSRegExpFlag::Global)
    }

    #[inline]
    pub unsafe fn fast_flag_getter_unicode(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<BoolT> {
        Self::fast_flag_getter(this, regexp, JSRegExpFlag::Unicode)
    }

    #[inline]
    pub unsafe fn fast_flag_getter_unicode_sets(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<BoolT> {
        Self::fast_flag_getter(this, regexp, JSRegExpFlag::UnicodeSets)
    }

    #[inline]
    pub unsafe fn advance_string_index_fast(
        this: *mut Self,
        string: TNode<String>,
        index: TNode<Smi>,
        is_unicode: TNode<BoolT>,
    ) -> TNode<Smi> {
        CodeAssemblerCheckedNodeNumber::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Union<Smi, HeapNumber>>(
            &raw mut (*this).base.base_code_assembler,
            Self::advance_string_index(this, string, TNodeNumber::from_t_node_smi(index), is_unicode, true),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn advance_string_index_slow(
        this: *mut Self,
        string: TNode<String>,
        index: TNodeNumber,
        is_unicode: TNode<BoolT>,
    ) -> TNodeNumber {
        Self::advance_string_index(this, string, index, is_unicode, false)
    }
}

impl rt::Destroy for RegExpBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpBuiltinsAssembler) { RegExpBuiltinsAssembler::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchAllAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl RegExpMatchAllAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegExpBuiltinsAssembler::destroy(this as *mut RegExpBuiltinsAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::construct(this as *mut RegExpBuiltinsAssembler, state);
    }
}

impl rt::Destroy for RegExpMatchAllAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpMatchAllAssembler) { RegExpMatchAllAssembler::destroy(this) }
}

impl Generate {
    /// Tail calls the regular expression interpreter.
    /// static
    pub unsafe fn RegExpInterpreterTrampoline(masm: *mut MacroAssembler) {
        let interpreter_code_entry = ExternalReference::re_match_for_call_from_js();
        MacroAssembler::jump(masm, &raw const interpreter_code_entry);
    }

    /// Tail calls the experimental regular expression engine.
    /// static
    pub unsafe fn RegExpExperimentalTrampoline(masm: *mut MacroAssembler) {
        let interpreter_code_entry = ExternalReference::re_experimental_match_for_call_from_js();
        MacroAssembler::jump(masm, &raw const interpreter_code_entry);
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn smi_zero(this: *mut Self) -> TNode<Smi> {
        CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0)
    }

    pub unsafe fn int_ptr_zero(this: *mut Self) -> TNode<IntPtrT> {
        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0)
    }

    // -----------------------------------------------------------------------------
    // ES6 section 21.2 RegExp Objects

    /// Allocate either a JSRegExpResult or a JSRegExpResultWithIndices (depending
    /// on has_indices) with the given length (the number of captures, including
    /// the match itself), index (the index where the match starts), and input
    /// string.
    pub unsafe fn allocate_regexp_result(
        this: *mut Self,
        context: TNode<Context>,
        length: TNode<Smi>,
        index: TNode<Smi>,
        input: TNode<String>,
        regexp: TNode<JSRegExp>,
        last_index: TNodeNumber,
        has_indices: TNode<BoolT>,
        elements_out: *mut TNode<FixedArray>,
    ) -> TNode<JSRegExpResult> {
        // Allocate.

        rt::object!(
            result_has_indices = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            allocated = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let elements_kind = ElementsKind::PACKED_ELEMENTS;
        let no_gc_site = optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT);
        let length_intptr = CodeStubAssembler::positive_smi_untag(this as *mut CodeStubAssembler, length);
        // Note: The returned `var_elements` may be in young large object space, but
        // `var_array` is guaranteed to be in new space so we could skip write
        // barriers below.
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_array = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArrayBase>,
            var_elements = TypedCodeAssemblerVariable::<FixedArrayBase>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY_BASE as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(has_indices),
            result_has_indices,
            GotoHint::Fallthrough,
        );
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(CodeStubAssembler::load_native_context(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                ContextField::REGEXP_RESULT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut t = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
            this as *mut CodeStubAssembler,
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSRegExpResult::SIZE,
        );
        TupleFixedArrayBaseTypedCodeAssemblerVariableRef::assign_pair_js_array(
            &mut tie::<*mut TypedCodeAssemblerVariable<JSArray>, *mut TypedCodeAssemblerVariable<FixedArrayBase>>(
                var_array,
                var_elements,
            ),
            &raw mut t,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocated);
        bind!(this, result_has_indices);
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(CodeStubAssembler::load_native_context(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut t_2 = CodeStubAssembler::allocate_uninitialized_js_array_with_elements(
            this as *mut CodeStubAssembler,
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
            JSRegExpResultWithIndices::SIZE,
        );
        TupleFixedArrayBaseTypedCodeAssemblerVariableRef::assign_pair_js_array(
            &mut tie::<*mut TypedCodeAssemblerVariable<JSArray>, *mut TypedCodeAssemblerVariable<FixedArrayBase>>(
                var_array,
                var_elements,
            ),
            &raw mut t_2,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, allocated);
        bind!(this, allocated);
        // Finish result initialization.

        let result = CodeAssembler::unchecked_cast_t_node::<JSArray, JSRegExpResult>(
            &raw mut (*this).base.base_code_assembler,
            TypedCodeAssemblerVariable::<JSArray>::value(var_array),
        );
        // Load undefined value once here to avoid multiple LoadRoots.
        let undefined_value = CodeAssembler::unchecked_cast_t_node::<Object, Oddball>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::load_root(&raw mut (*this).base.base_code_assembler, RootIndex::UndefinedValue),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp_result(result),
            JSRegExpResult::INDEX_OFFSET,
            index,
        );
        // TODO(jgruber,turbofan): Could skip barrier but the MemoryOptimizer
        // complains.
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp_result(result),
            JSRegExpResult::INPUT_OFFSET,
            TNode::<Object>::from_t_node_string(input),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Oddball,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp_result(result),
            JSRegExpResult::GROUPS_OFFSET,
            undefined_value,
        );
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp_result(result),
            JSRegExpResult::REGEXP_INPUT_OFFSET,
            TNode::<Object>::from_t_node_string(input),
        );
        // If non-smi last_index then store an smi_zero instead.
        let last_index_smi: TNode<Smi> = {
            rt::temp!(t_3, function_2<TNode<Smi>>);
            rt::temp!(t_4, function_2<TNode<Smi>>);
            CodeStubAssembler::select::<Smi, { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_is_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionHeapObject>::from_t_node_number(last_index),
                ),
                {
                    function_2::<TNode<Smi>>::construct::<RegExpBuiltinsAssemblerAllocateRegExpResultClosure>(
                        t_3.p(),
                        RegExpBuiltinsAssemblerAllocateRegExpResultClosure { this_: this, last_index },
                    );
                    t_3.live()
                },
                {
                    function_2::<TNode<Smi>>::construct::<RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2>(
                        t_4.p(),
                        RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2 { this_: this },
                    );
                    t_4.live()
                },
                BranchHint::None,
            )
        };
        CodeStubAssembler::store_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp_result(result),
            JSRegExpResult::REGEXP_LAST_INDEX_OFFSET,
            last_index_smi,
        );
        rt::object!(
            finish_initialization = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(has_indices),
            finish_initialization,
            GotoHint::Label,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Oddball,
            { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp_result(result),
            JSRegExpResultWithIndices::INDICES_OFFSET,
            undefined_value,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, finish_initialization);
        bind!(this, finish_initialization);
        // Finish elements initialization.

        CodeStubAssembler::fill_fixed_array_with_value_fixed_array_base::<IntPtrT>(
            this as *mut CodeStubAssembler,
            elements_kind,
            TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
            Self::int_ptr_zero(this),
            length_intptr,
            RootIndex::UndefinedValue,
        );
        if !elements_out.is_null() {
            *elements_out = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
                    rt::EMPTY.as_ptr(),
                ),
            );
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerAllocateRegExpResultClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub last_index: TNodeNumber,
}

impl RegExpBuiltinsAssemblerAllocateRegExpResultClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNodeNumber {
        CodeAssembler::cast_t_node::<Union<Smi, HeapNumber>>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            (*this).last_index,
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2 {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> { RegExpBuiltinsAssembler::smi_zero((*this).this_) }
}

impl Call<CodeAssemblerCheckedNodeNumber, 0> for RegExpBuiltinsAssemblerAllocateRegExpResultClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> CodeAssemblerCheckedNodeNumber {
        RegExpBuiltinsAssemblerAllocateRegExpResultClosure::call(this)
    }
}

impl Call<TNode<Smi>, 0> for RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> { RegExpBuiltinsAssemblerAllocateRegExpResultClosure_2::call(this) }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn fast_load_last_index_before_smi_check(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<Object> {
        // Load the in-object field.
        CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp(regexp),
            FIELD_OFFSET,
        )
    }
}

/// Load the in-object field.
pub const FIELD_OFFSET: i32 = JSRegExp::LAST_INDEX_OFFSET;

impl RegExpBuiltinsAssembler {
    pub unsafe fn slow_load_last_index(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<UnionHeapNumberBigInt>,
    ) -> TNode<UnionHeapNumberBigInt> {
        CodeStubAssembler::get_property(
            this as *mut CodeStubAssembler,
            context,
            regexp,
            Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::last_index_string::<Isolate>(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base_code_assembler))
                    as *mut FactoryBase<Factory>,
            )),
        )
    }

    /// The fast-path of StoreLastIndex when regexp is guaranteed to be an unmodified
    /// JSRegExp instance.
    pub unsafe fn fast_store_last_index(this: *mut Self, regexp: TNode<JSRegExp>, value: TNode<Smi>) {
        // Store the in-object field.
        CodeStubAssembler::store_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp(regexp),
            FAST_STORE_LAST_INDEX_FIELD_OFFSET,
            value,
        );
    }
}

/// Store the in-object field.
pub const FAST_STORE_LAST_INDEX_FIELD_OFFSET: i32 = JSRegExp::LAST_INDEX_OFFSET;

impl RegExpBuiltinsAssembler {
    pub unsafe fn slow_store_last_index(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<UnionHeapNumberBigInt>,
        value: TNode<Object>,
    ) {
        let name = TNode::<String>::from_t_node_internalized_string(CodeAssembler::heap_constant_no_hole::<
            InternalizedString,
        >(
            &raw mut (*this).base.base_code_assembler,
            FactoryBase::<Factory>::last_index_string::<Isolate>(Isolate::factory(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )) as *mut FactoryBase<Factory>),
        ));
        CodeStubAssembler::set_property_strict(
            this as *mut CodeStubAssembler,
            context,
            regexp,
            TNode::<Object>::from_t_node_string(name),
            value,
        );
    }

    pub unsafe fn load_regexp_data_from_object(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<RegExpData> {
        CodeStubAssembler::load_trusted_pointer_from_object_2::<RegExpData, { REGEXP_DATA_TRUSTED_POINTER_TAG }>(
            this as *mut CodeStubAssembler,
            object,
            offset,
        )
    }

    /// On a hit, sets {var_result} to a fresh array over the cached parts and jumps
    /// to {if_found}. On a miss, falls through. Mirrors ResultsCache::lookup.
    pub unsafe fn try_regexp_split_cache_lookup(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        data: TNode<RegExpData>,
        mut string: TNode<String>,
        var_result: *mut TypedCodeAssemblerVariable<JSArray>,
        if_found: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let mut cache =
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::load_root(&raw mut (*this).base.base_code_assembler, RootIndex::RegExpSplitCache),
                rt::EMPTY.as_ptr(),
            ));
        // The cache is allocated on the first Enter; until then there is nothing to
        // probe.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_fixed_array(cache),
                TNode::<UnionObject>::from_t_node_fixed_array_read_only(CodeStubAssembler::empty_fixed_array_constant(
                    this as *mut CodeStubAssembler,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1175_VALUE.p() }),
            )),
            miss,
            GotoHint::None,
        );
        let mut key_pattern = CodeStubAssembler::load_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_regexp_data(data),
            offset_of!(RegExpData, wrapper) as i32,
        );
        let hash = CodeAssembler::signed_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::load_name_hash_assume_computed(
                    this as *mut CodeStubAssembler,
                    TNode::<Name>::from_t_node_string(string),
                )),
            )),
        );
        let size_mask = ResultsCache::REGEXP_SPLIT_RESULTS_CACHE_SIZE - 1;
        let slots_per_entry = ResultsCache::ARRAY_ENTRIES_PER_CACHE_ENTRY;
        let first_index = CodeAssembler::word_and(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::word_and(
                &raw mut (*this).base.base_code_assembler,
                hash,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, size_mask as isize),
            ),
            CodeAssembler::int_ptr_constant(
                &raw mut (*this).base.base_code_assembler,
                !(ResultsCache::ARRAY_ENTRIES_PER_CACHE_ENTRY - 1) as isize,
            ),
        );
        // Read as part of the probe, so a later eviction cannot be observed.
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_elements = TypedCodeAssemblerVariable::<FixedArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_last_match_cache = TypedCodeAssemblerVariable::<FixedArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            found = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[
                        var_elements as *mut CodeAssemblerVariable,
                        var_last_match_cache as *mut CodeAssemblerVariable
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let probe = TryRegExpSplitCacheLookupClosure {
            this_: this,
            cache: &raw mut cache,
            string: &raw mut string,
            key_pattern: &raw mut key_pattern,
            var_elements,
            var_last_match_cache,
            found,
        };
        rt::object!(
            try_second = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        TryRegExpSplitCacheLookupClosure::call(&raw const probe, first_index, try_second);
        bind!(this, try_second);
        TryRegExpSplitCacheLookupClosure::call(
            &raw const probe,
            CodeAssembler::word_and(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    first_index,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        slots_per_entry as isize,
                    ),
                ),
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, size_mask as isize),
            ),
            miss,
        );
        bind!(this, found);
        Self::replay_last_match_info(
            this,
            context,
            string,
            TypedCodeAssemblerVariable::<FixedArray>::value(var_last_match_cache),
        );
        // Enter made the elements copy-on-write, so the result can share them: a
        // write copies the backing store instead of clobbering the entry.
        let elements = TypedCodeAssemblerVariable::<FixedArray>::value(var_elements);
        let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            this as *mut CodeStubAssembler,
            ElementsKind::PACKED_ELEMENTS,
            CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context),
        );
        TypedCodeAssemblerVariable::<JSArray>::assign(
            var_result,
            CodeStubAssembler::allocate_js_array_map(
                this as *mut CodeStubAssembler,
                array_map,
                TNode::<FixedArrayBase>::from_t_node_fixed_array(elements),
                CodeStubAssembler::smi_tag(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::load_fixed_array_base_length(
                        this as *mut CodeStubAssembler,
                        TNode::<FixedArrayBase>::from_t_node_fixed_array(elements),
                    ),
                ),
                optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT),
                JSArray::HEADER_SIZE,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_found);
        bind!(this, miss);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryRegExpSplitCacheLookupClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub cache: *mut TNode<FixedArray>,
    pub string: *mut TNode<String>,
    pub key_pattern: *mut TNode<Object>,
    pub var_elements: *mut TypedCodeAssemblerVariable<FixedArray>,
    pub var_last_match_cache: *mut TypedCodeAssemblerVariable<FixedArray>,
    pub found: *mut CodeAssemblerLabel,
}

impl TryRegExpSplitCacheLookupClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>, if_no_match: *mut CodeAssemblerLabel) {
        let key_string = CodeStubAssembler::unsafe_load_fixed_array_element(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).cache,
            index,
            ResultsCache::STRING_OFFSET * TAGGED_SIZE,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(key_string),
                TNode::<UnionObject>::from_t_node_string(*(*this).string),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_739_VALUE.p() }),
            )),
            if_no_match,
            GotoHint::None,
        );
        let pattern = CodeStubAssembler::unsafe_load_fixed_array_element(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).cache,
            index,
            ResultsCache::PATTERN_OFFSET * TAGGED_SIZE,
        );
        CodeAssembler::goto_if_not(
            &raw mut (*(*this).this_).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_object(pattern),
                TNode::<UnionObject>::from_t_node_object(*(*this).key_pattern),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1258_VALUE.p() }),
            )),
            if_no_match,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<FixedArray>::assign(
            (*this).var_elements,
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element(
                    (*this).this_ as *mut CodeStubAssembler,
                    *(*this).cache,
                    index,
                    ResultsCache::ARRAY_OFFSET * TAGGED_SIZE,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<FixedArray>::assign(
            (*this).var_last_match_cache,
            <CodeAssemblerCheckedNode<Object, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeStubAssembler::unsafe_load_fixed_array_element(
                    (*this).this_ as *mut CodeStubAssembler,
                    *(*this).cache,
                    index,
                    ResultsCache::LAST_MATCH_OFFSET * TAGGED_SIZE,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, (*this).found);
    }
}

impl RegExpBuiltinsAssembler {
    /// Restores LastMatchInfo from a snapshot_last_match_info result. An empty
    /// snapshot means the split loop never matched, so LastMatchInfo is left alone.
    pub unsafe fn replay_last_match_info(
        this: *mut Self,
        context: TNode<Context>,
        subject: TNode<String>,
        last_match_cache: TNode<FixedArray>,
    ) {
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let register_count = CodeStubAssembler::load_fixed_array_base_length(
            this as *mut CodeStubAssembler,
            TNode::<FixedArrayBase>::from_t_node_fixed_array(last_match_cache),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(register_count),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            done,
            GotoHint::None,
        );
        let mut match_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_regexp_match_info_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        match_info = Self::prepare_match_info(
            this,
            context,
            match_info,
            CodeStubAssembler::smi_tag(this as *mut CodeStubAssembler, register_count),
            subject,
        );
        // Both sides hold the capture offsets as Smis.
        CodeStubAssembler::copy_range_smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_regexp_match_info(match_info),
            <TaggedArrayBase<RegExpMatchInfo, Smi>>::offset_of_element_at(0),
            TNode::<HeapObject>::from_t_node_fixed_array(last_match_cache),
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
            register_count,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
    }

    /// Records the match LastMatchInfo currently holds, for a later hit to replay.
    /// Returns the empty array if the split loop never matched.
    pub unsafe fn snapshot_last_match_info(
        this: *mut Self,
        context: TNode<Context>,
        did_match: TNode<BoolT>,
    ) -> TNode<FixedArray> {
        rt::object!(
            TypedCodeAssemblerVariable<FixedArray>,
            var_result = TypedCodeAssemblerVariable::<FixedArray>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_FIXED_ARRAY as u8 },
            >(
                TNode::<FixedArray>::from_t_node_read_only(CodeStubAssembler::empty_fixed_array_constant(
                    this as *mut CodeStubAssembler
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_result as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(did_match),
            done,
            GotoHint::None,
        );
        let match_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_regexp_match_info_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let register_count = CodeStubAssembler::positive_smi_untag(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::load_object_field_smi(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_regexp_match_info(match_info),
                offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32,
            ),
        );
        let snapshot =
            <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(&mut CodeAssembler::cast_t_node::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::allocate_fixed_array_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    ElementsKind::PACKED_ELEMENTS,
                    register_count,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                    optional::<TNode<Map>>::from_nullopt_t(NULLOPT),
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Both sides hold the capture offsets as Smis.
        CodeStubAssembler::copy_range_smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_fixed_array(snapshot),
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(0),
            TNode::<HeapObject>::from_t_node_regexp_match_info(match_info),
            <TaggedArrayBase<RegExpMatchInfo, Smi>>::offset_of_element_at(0),
            register_count,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        TypedCodeAssemblerVariable::<FixedArray>::assign(var_result, snapshot);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        bind!(this, done);
        TypedCodeAssemblerVariable::<FixedArray>::value(var_result)
    }

    pub unsafe fn load_capture_count(this: *mut Self, data: TNode<RegExpData>) -> TNode<Smi> {
        rt::temp!(t, function_2<TNode<Smi>>);
        rt::temp!(t_2, function_2<TNode<Smi>>);
        CodeStubAssembler::select::<Smi, { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 }>(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::smi_equal(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_object_field_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    offset_of!(RegExpData, type_tag) as i32,
                ),
                CodeAssembler::smi_constant_regexp_data_type(
                    &raw mut (*this).base.base_code_assembler,
                    RegExpDataType::ATOM,
                ),
            ),
            {
                function_2::<TNode<Smi>>::construct::<RegExpBuiltinsAssemblerLoadCaptureCountClosure>(
                    t.p(),
                    RegExpBuiltinsAssemblerLoadCaptureCountClosure { this_: this },
                );
                t.live()
            },
            {
                function_2::<TNode<Smi>>::construct::<RegExpBuiltinsAssemblerLoadCaptureCountClosure_2>(
                    t_2.p(),
                    RegExpBuiltinsAssemblerLoadCaptureCountClosure_2 { this_: this, data },
                );
                t_2.live()
            },
            BranchHint::None,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerLoadCaptureCountClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssemblerLoadCaptureCountClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeAssembler::smi_constant_i32(
            &raw mut (*(*this).this_).base.base_code_assembler,
            JSRegExp::ATOM_CAPTURE_COUNT,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerLoadCaptureCountClosure_2 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub data: TNode<RegExpData>,
}

impl RegExpBuiltinsAssemblerLoadCaptureCountClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeStubAssembler::load_object_field_smi(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_regexp_data((*this).data),
            offset_of!(IrRegExpData, capture_count) as i32,
        )
    }
}

impl Call<TNode<Smi>, 0> for RegExpBuiltinsAssemblerLoadCaptureCountClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> { RegExpBuiltinsAssemblerLoadCaptureCountClosure::call(this) }
}

impl Call<TNode<Smi>, 0> for RegExpBuiltinsAssemblerLoadCaptureCountClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> { RegExpBuiltinsAssemblerLoadCaptureCountClosure_2::call(this) }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn registers_for_capture_count(this: *mut Self, capture_count: TNode<Smi>) -> TNode<Smi> {
        // See also: JSRegExp::registers_for_capture_count.
        CodeStubAssembler::smi_shl(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::smi_add(
                this as *mut CodeStubAssembler,
                capture_count,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 1),
            ),
            1,
        )
    }

    pub unsafe fn construct_new_result_from_match_info(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        match_info: TNode<RegExpMatchInfo>,
        string: TNode<String>,
        last_index: TNodeNumber,
    ) -> TNode<JSRegExpResult> {
        rt::object!(
            named_captures = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            maybe_build_indices = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let num_indices = CodeStubAssembler::positive_smi_untag(
            this as *mut CodeStubAssembler,
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_match_info(match_info),
                    offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let num_results = CodeStubAssembler::smi_tag(
            this as *mut CodeStubAssembler,
            CodeAssembler::word_shr_int_ptr_t(&raw mut (*this).base.base_code_assembler, num_indices, 1),
        );
        let start = CodeStubAssembler::load_array_element_regexp_match_info(
            this as *mut CodeStubAssembler,
            match_info,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
            0,
        );
        let end = CodeStubAssembler::load_array_element_regexp_match_info(
            this as *mut CodeStubAssembler,
            match_info,
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
            0,
        );
        // Calculate the substring of the first match before creating the result array
        // to avoid an unnecessary write barrier storing the first result.

        let first =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_object::<String, Smi, Smi, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::SubString,
                    TNode::<Object>::from_t_node_context(context),
                    string,
                    start,
                    end,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Load flags and check if the result object needs to have indices.
        let flags = <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_regexp(regexp),
                offset_of!(JSRegExp, flags) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let has_indices =
            CodeStubAssembler::is_set_smi(this as *mut CodeStubAssembler, flags, JSRegExpFlag::HasIndices as i32);
        let mut result_elements = TNode::<FixedArray>::new();
        let result = Self::allocate_regexp_result(
            this,
            context,
            num_results,
            start,
            string,
            regexp,
            last_index,
            has_indices,
            &raw mut result_elements,
        );
        CodeStubAssembler::unsafe_store_fixed_array_element_object(
            this as *mut CodeStubAssembler,
            result_elements,
            0,
            TNode::<Object>::from_t_node_string(first),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // If no captures exist we can skip named capture handling as well.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                this as *mut CodeStubAssembler,
                num_results,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 1),
            )),
            maybe_build_indices,
            GotoHint::None,
        );
        // Store all remaining captures.
        let limit = num_indices;
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_from_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 2),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_to_cursor = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[
                        var_from_cursor as *mut CodeAssemblerVariable,
                        var_to_cursor as *mut CodeAssemblerVariable
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
        bind!(this, loop_);
        {
            let from_cursor = TypedCodeAssemblerVariable::<IntPtrT>::value(var_from_cursor);
            let to_cursor = TypedCodeAssemblerVariable::<IntPtrT>::value(var_to_cursor);
            let start_cursor = CodeStubAssembler::load_array_element_regexp_match_info(
                this as *mut CodeStubAssembler,
                match_info,
                from_cursor,
                0,
            );
            rt::object!(
                next_iter = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    start_cursor,
                    CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, -1),
                )),
                next_iter,
                GotoHint::None,
            );
            let from_cursor_plus1 = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                from_cursor,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
            );
            let end_cursor = CodeStubAssembler::load_array_element_regexp_match_info(
                this as *mut CodeStubAssembler,
                match_info,
                from_cursor_plus1,
                0,
            );
            let capture =
                <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::call_builtin_t_node_object::<String, Smi, Smi, Object>(
                        &raw mut (*this).base.base_code_assembler,
                        builtin::SubString,
                        TNode::<Object>::from_t_node_context(context),
                        string,
                        start_cursor,
                        end_cursor,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::unsafe_store_fixed_array_element_int_ptr_t_object(
                this as *mut CodeStubAssembler,
                result_elements,
                to_cursor,
                TNode::<Object>::from_t_node_string(capture),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
                0,
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next_iter);
            bind!(this, next_iter);
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_from_cursor,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    from_cursor,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 2),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_to_cursor,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    to_cursor,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                        var_from_cursor,
                    )),
                    TNode::<WordT>::from_t_node_int_ptr_t(limit),
                )),
                loop_,
                named_captures,
                BranchHint::None,
            );
        }
        bind!(this, named_captures);
        {
            // Preparations for named capture properties. Exit early if the result does
            // not have any named captures to minimize performance impact.

            let data = Self::load_regexp_data_from_object(
                this,
                TNode::<HeapObject>::from_t_node_js_regexp(regexp),
                offset_of!(JSRegExp, data) as i32,
            );
            // We reach this point only if captures exist, implying that the assigned
            // regexp engine must be able to handle captures.
            CodeStubAssembler::fast_check(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::has_instance_type(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    instance_types::IR_REG_EXP_DATA_TYPE,
                ),
            );
            // The names fixed array associates names at even indices with a capture
            // index at odd indices.
            let maybe_names = CodeStubAssembler::load_protected_pointer_field::<Union<Smi, TrustedFixedArray>>(
                this as *mut CodeStubAssembler,
                TNode::<TrustedObject>::from_t_node_regexp_data(data),
                offset_of!(IrRegExpData, capture_name_map) as i32,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    this as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_smi_union_smi_union(maybe_names),
                    TNode::<UnionObject>::from_t_node_smi(Self::smi_zero(this)),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_858_VALUE.p() }),
                )),
                maybe_build_indices,
                GotoHint::Label,
            );
            // One or more named captures exist, add a property for each one.
            let names = CodeAssembler::trusted_cast_trusted_fixed_array(
                &raw mut (*this).base.base_code_assembler,
                maybe_names,
                c"from RegExpData".as_ptr(),
                rt::EMPTY.as_ptr(),
            );
            let names_length =
                CodeStubAssembler::load_word_array_length_trusted_fixed_array(this as *mut CodeStubAssembler, names);
            // Allocate a new object to store the named capture properties.
            // TODO(jgruber): Could be optimized by adding the object map to the heap
            // root list.

            let num_properties =
                CodeAssembler::word_sar_i32(&raw mut (*this).base.base_code_assembler, names_length, 1);
            let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
            let map = CodeStubAssembler::load_slow_object_with_null_prototype_map(
                this as *mut CodeStubAssembler,
                native_context,
            );
            let properties = TNode::<HeapObject>::from_t_node_name_dictionary(
                CodeStubAssembler::allocate_name_dictionary_int_ptr_t(
                    this as *mut CodeStubAssembler,
                    num_properties,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                ),
            );
            let group_object = CodeStubAssembler::allocate_js_object_from_map(
                this as *mut CodeStubAssembler,
                map,
                optional::<TNode<HeapObject>>::from_v_ref(properties),
                optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
                <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                SlackTrackingMode::NoSlackTracking,
            );
            CodeStubAssembler::store_object_field_object(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_regexp_result(result),
                JSRegExpResult::GROUPS_OFFSET,
                TNode::<Object>::from_t_node_js_object(group_object),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_i = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(Self::int_ptr_zero(this), &raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                inner_loop = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base_code_assembler,
                    var_i as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, inner_loop);
            bind!(this, inner_loop);
            {
                let i = TypedCodeAssemblerVariable::<IntPtrT>::value(var_i);
                let i_plus_1 = CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    i,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                );
                let i_plus_2 = CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    i_plus_1,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                );
                let name = <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        TorqueGeneratedExportedMacrosAssembler::LoadTrustedFixedArrayObjects(
                            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                            names,
                            i,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let index =
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        TorqueGeneratedExportedMacrosAssembler::LoadTrustedFixedArrayObjects(
                            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                            names,
                            i_plus_1,
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                let capture = cast_2!(
                    this,
                    CodeStubAssembler::load_fixed_array_element_t_node::<IntPtrT>(
                        this as *mut CodeStubAssembler,
                        result_elements,
                        CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, index),
                        0,
                        CheckBounds::Always
                    )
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
                    add_dictionary_property_slow = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                rt::object!(
                    add_name_entry = CodeAssemblerLabel::construct_with_merged_variable(
                        &raw mut (*this).base.base_code_assembler,
                        var_name_index as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    duplicate_name = CodeAssemblerLabel::construct_with_merged_variable(
                        &raw mut (*this).base.base_code_assembler,
                        var_name_index as *mut CodeAssemblerVariable,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::name_dictionary_lookup::<
                    NameDictionary,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                >(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode::<Name>::from_t_node_string(name),
                    duplicate_name,
                    var_name_index,
                    add_name_entry,
                    LookupMode::FindExistingOrInsertionIndex,
                );
                bind!(this, duplicate_name);
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        this as *mut CodeStubAssembler,
                        TNode::<Object>::from_t_node_heap_object(capture),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_458_VALUE.p() }),
                    )),
                    next,
                    GotoHint::None,
                );
                CodeStubAssembler::store_value_by_key_index(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    TNode::<Object>::from_t_node_heap_object(capture),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                bind!(this, add_name_entry);
                CodeStubAssembler::add_to_dictionary(
                    this as *mut CodeStubAssembler,
                    <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                        &mut CodeAssembler::cast_t_node::<HeapObject>(
                            &raw mut (*this).base.base_code_assembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode::<Name>::from_t_node_string(name),
                    TNode::<Object>::from_t_node_heap_object(capture),
                    add_dictionary_property_slow,
                    optional::<TNode<IntPtrT>>::from_v(TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index)),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                bind!(this, next);
                TypedCodeAssemblerVariable::<IntPtrT>::assign(var_i, i_plus_2);
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_i)),
                        TNode::<WordT>::from_t_node_int_ptr_t(names_length),
                    )),
                    maybe_build_indices,
                    inner_loop,
                    BranchHint::None,
                );
                bind!(this, add_dictionary_property_slow);
                // If the dictionary needs resizing, the above Add call will jump here
                // before making any changes. This shouldn't happen because we allocated
                // the dictionary with enough space above.
                CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            }
        }
        // Build indices if needed (i.e. if the /d flag is present) after named
        // capture groups are processed.
        bind!(this, maybe_build_indices);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(has_indices),
            out,
            GotoHint::Label,
        );
        let indices = CodeAssembler::unchecked_cast_t_node::<Object, JSRegExpResultIndices>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_runtime_function_id::<JSRegExp, RegExpMatchInfo, Object>(
                &raw mut (*this).base.base_code_assembler,
                FunctionId::RegExpBuildIndices,
                TNode::<Object>::from_t_node_context(context),
                regexp,
                match_info,
            ),
        );
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp_result(result),
            JSRegExpResultWithIndices::INDICES_OFFSET,
            TNode::<Object>::from_t_node_js_regexp_result_indices(indices),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        result
    }

    /// Loads {var_string_start} and {var_string_end} with the corresponding
    /// offsets into the given {string_data}.
    pub unsafe fn get_string_pointers(
        this: *mut Self,
        string_data: TNode<RawPtrT>,
        offset: TNode<IntPtrT>,
        last_index: TNode<IntPtrT>,
        string_length: TNode<IntPtrT>,
        encoding: StringEncoding,
        var_string_start: *mut TypedCodeAssemblerVariable<RawPtrT>,
        var_string_end: *mut TypedCodeAssemblerVariable<RawPtrT>,
    ) {
        let kind: ElementsKind = if matches!(encoding, StringEncoding::ONE_BYTE_ENCODING) {
            ElementsKind::UINT8_ELEMENTS
        } else {
            ElementsKind::UINT16_ELEMENTS
        };
        let from_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            this as *mut CodeStubAssembler,
            CodeAssembler::int_ptr_add(&raw mut (*this).base.base_code_assembler, offset, last_index),
            kind,
            0,
        );
        TypedCodeAssemblerVariable::<RawPtrT>::assign(
            var_string_start,
            CodeAssembler::reinterpret_cast::<RawPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::int_ptr_add_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_raw_ptr_t(string_data),
                    TNode::<WordT>::from_t_node_int_ptr_t(from_offset),
                )
                .to_node_ptr(),
            ),
        );
        let to_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            this as *mut CodeStubAssembler,
            CodeAssembler::int_ptr_add(&raw mut (*this).base.base_code_assembler, offset, string_length),
            kind,
            0,
        );
        TypedCodeAssemblerVariable::<RawPtrT>::assign(
            var_string_end,
            CodeAssembler::reinterpret_cast::<RawPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::int_ptr_add_word_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_raw_ptr_t(string_data),
                    TNode::<WordT>::from_t_node_int_ptr_t(to_offset),
                )
                .to_node_ptr(),
            ),
        );
    }

    /// Returns the vector and whether the returned vector was dynamically
    /// allocated. Both must be passed to free_regexp_result_vector when done,
    /// even for exceptional control flow.
    pub unsafe fn load_or_allocate_regexp_result_vector(this: *mut Self, register_count: TNode<Smi>) -> PairRawPtrT {
        rt::object!(
            if_dynamic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<BoolT>,
            var_is_dynamic = TypedCodeAssemblerVariable::<BoolT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeAssembler::int32_false_constant(&raw mut (*this).base.base_code_assembler),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_vector = TypedCodeAssemblerVariable::<RawPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(
                CodeAssembler::unchecked_cast_t_node::<IntPtrT, RawPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0)
                ),
                &raw mut (*this).base.base_code_assembler
            )
        );
        // Too large?
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_above(
                this as *mut CodeStubAssembler,
                register_count,
                CodeAssembler::smi_constant_i32(
                    &raw mut (*this).base.base_code_assembler,
                    Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE,
                ),
            )),
            if_dynamic,
            GotoHint::Fallthrough,
        );
        let address_of_regexp_static_result_offsets_vector = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::address_of_regexp_static_result_offsets_vector(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )),
        );
        TypedCodeAssemblerVariable::<RawPtrT>::assign(
            var_vector,
            CodeAssembler::unchecked_cast::<RawPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::load_machine_type(
                    &raw mut (*this).base.base_code_assembler,
                    MachineType::Pointer(),
                    address_of_regexp_static_result_offsets_vector.to_node_ptr(),
                ),
            ),
        );
        // Owned by someone else?
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_raw_ptr_t(TypedCodeAssemblerVariable::<RawPtrT>::value(var_vector)),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            if_dynamic,
            GotoHint::Fallthrough,
        );
        // Take ownership of the static vector. See also:
        // regexp::ResultVectorScope::Initialize.
        CodeAssembler::store_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            address_of_regexp_static_result_offsets_vector.to_node_ptr(),
            CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0).to_node_ptr(),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, if_dynamic);
        TypedCodeAssemblerVariable::<BoolT>::assign(
            var_is_dynamic,
            CodeAssembler::int32_true_constant(&raw mut (*this).base.base_code_assembler),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        TypedCodeAssemblerVariable::<RawPtrT>::assign(
            var_vector,
            CodeAssembler::unchecked_cast::<RawPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_c_function_node::<ExternalReference, Int32T>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::external_constant(
                        &raw mut (*this).base.base_code_assembler,
                        ExternalReference::allocate_regexp_result_vector(),
                    )
                    .to_node_ptr(),
                    optional::<MachineType>::from_v(MachineType::Pointer()),
                    make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
                    make_pair::<MachineType, TNode<Int32T>>(
                        MachineType::Uint32(),
                        CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, register_count),
                    ),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        PairRawPtrT::with_u1(
            TypedCodeAssemblerVariable::<RawPtrT>::value(var_vector),
            TypedCodeAssemblerVariable::<BoolT>::value(var_is_dynamic),
        )
    }

    pub unsafe fn free_regexp_result_vector(this: *mut Self, result_vector: TNode<RawPtrT>, is_dynamic: TNode<BoolT>) {
        rt::object!(
            if_dynamic = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(is_dynamic),
            if_dynamic,
            GotoHint::Fallthrough,
        );
        // The vector must have been allocated.
        // Return ownership of the static vector.
        let address_of_regexp_static_result_offsets_vector = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::address_of_regexp_static_result_offsets_vector(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            )),
        );
        CodeAssembler::store_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            address_of_regexp_static_result_offsets_vector.to_node_ptr(),
            result_vector.to_node_ptr(),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, if_dynamic);
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        // void
        CodeAssembler::call_c_function_node::<ExternalReference, RawPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::external_constant(
                &raw mut (*this).base.base_code_assembler,
                ExternalReference::free_regexp_result_vector(),
            )
            .to_node_ptr(),
            optional::<MachineType>::from_v(MachineType::Pointer()),
            make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
            make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), result_vector),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
    }
}

pub const INT32_SIZE_LOG2: i32 = 2;

const _: () = assert!(INT32_SIZE == 1 << INT32_SIZE_LOG2);

impl RegExpBuiltinsAssembler {
    /// Grows {match_info} if it cannot hold {register_count} registers and
    /// initializes its header. The caller fills in the capture offsets.
    pub unsafe fn prepare_match_info(
        this: *mut Self,
        context: TNode<Context>,
        match_info: TNode<RegExpMatchInfo>,
        register_count: TNode<Smi>,
        subject: TNode<String>,
    ) -> TNode<RegExpMatchInfo> {
        rt::object!(
            TypedCodeAssemblerVariable<RegExpMatchInfo>,
            var_match_info = TypedCodeAssemblerVariable::<RegExpMatchInfo>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_REGEXP_MATCH_INFO as u8 },
            >(match_info, &raw mut (*this).base.base_code_assembler)
        );
        // Check that the last match info has space for the capture registers.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let available_slots = CodeStubAssembler::load_word_array_length_regexp_match_info(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(var_match_info),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than_or_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                        this as *mut CodeStubAssembler,
                        register_count,
                    )),
                    TNode::<WordT>::from_t_node_int_ptr_t(available_slots),
                )),
                next,
                GotoHint::Label,
            );
            // Grow.
            TypedCodeAssemblerVariable::<RegExpMatchInfo>::assign(
                var_match_info,
                <CodeAssemblerCheckedNode<Object, true>>::to_regexp_match_info_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::call_runtime_function_id::<RegExpMatchInfo, Smi, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            FunctionId::RegExpGrowRegExpMatchInfo,
                            TNode::<Object>::from_t_node_context(context),
                            TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(var_match_info),
                            register_count,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
            bind!(this, next);
        }
        CodeStubAssembler::store_object_field(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_regexp_match_info(TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(
                var_match_info,
            )),
            offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32,
            register_count,
        );
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_regexp_match_info(TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(
                var_match_info,
            )),
            offset_of!(RegExpMatchInfo, last_subject) as i32,
            TNode::<Object>::from_t_node_string(subject),
        );
        CodeStubAssembler::store_object_field_object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::from_t_node_regexp_match_info(TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(
                var_match_info,
            )),
            offset_of!(RegExpMatchInfo, last_input) as i32,
            TNode::<Object>::from_t_node_string(subject),
        );
        TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(var_match_info)
    }

    pub unsafe fn initialize_match_info_from_registers(
        this: *mut Self,
        context: TNode<Context>,
        match_info: TNode<RegExpMatchInfo>,
        register_count: TNode<Smi>,
        subject: TNode<String>,
        result_offsets_vector: TNode<RawPtrT>,
    ) -> TNode<RegExpMatchInfo> {
        let mut prepared_match_info = Self::prepare_match_info(this, context, match_info, register_count, subject);
        // Fill match and capture offsets in match_info. They are located in the
        // region:
        //
        //   result_offsets_vector + 0
        //   ...
        //   result_offsets_vector + register_count * INT32_SIZE.
        {
            // The offset within result_offsets_vector.
            let loop_start = CodeAssembler::unchecked_cast_t_node::<RawPtrT, IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                result_offsets_vector,
            );
            let loop_end = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                loop_start,
                CodeStubAssembler::smi_untag(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::smi_shl(this as *mut CodeStubAssembler, register_count, INT32_SIZE_LOG2),
                ),
            );
            // The offset within RegExpMatchInfo.
            let to_offset = CodeStubAssembler::offset_of_element_at(
                this as *mut CodeStubAssembler,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_to_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(to_offset, &raw mut (*this).base.base_code_assembler)
            );
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_to_offset as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
            );
            {
                rt::temp!(t, function_91);
                function_91::construct::<InitializeMatchInfoFromRegistersClosure>(
                    t.p(),
                    InitializeMatchInfoFromRegistersClosure {
                        this_: this,
                        prepared_match_info: &raw mut prepared_match_info,
                        var_to_offset,
                    },
                );
                CodeStubAssembler::build_fast_loop_code_assembler_variable::<
                    IntPtrT,
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    loop_start,
                    loop_end,
                    t.live(),
                    INT32_SIZE,
                    CodeStubAssembler::LOOP_UNROLLING,
                    IndexAdvanceMode::Post,
                );
            }
        }
        prepared_match_info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitializeMatchInfoFromRegistersClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub prepared_match_info: *mut TNode<RegExpMatchInfo>,
    pub var_to_offset: *mut TypedCodeAssemblerVariable<IntPtrT>,
}

impl InitializeMatchInfoFromRegistersClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, current_register_address: TNode<IntPtrT>) {
        let value = CodeAssembler::unchecked_cast::<Int32T>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::load_machine_type(
                &raw mut (*(*this).this_).base.base_code_assembler,
                MachineType::Int32(),
                current_register_address.to_node_ptr(),
            ),
        );
        let smi_value = CodeStubAssembler::smi_from_int32((*this).this_ as *mut CodeStubAssembler, value);
        CodeAssembler::store_no_write_barrier_with_value(
            &raw mut (*(*this).this_).base.base_code_assembler,
            MachineRepresentation::Tagged,
            (*(*this).prepared_match_info).to_node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_to_offset).to_node_ptr(),
            smi_value.to_node_ptr(),
        );
        CodeStubAssembler::increment::<IntPtrT>(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).var_to_offset,
            TAGGED_SIZE,
        );
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for InitializeMatchInfoFromRegistersClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, current_register_address: TNode<IntPtrT>) {
        InitializeMatchInfoFromRegistersClosure::call(this, current_register_address)
    }
}

impl RegExpBuiltinsAssembler {
    /// Low level logic around the actual call into pattern matching code.
    ///
    /// TODO(jgruber): Callers that either 1. don't need the RegExpMatchInfo, or
    /// 2. need multiple matches, should switch to the new API which passes
    /// results via an offsets vector and allows returning multiple matches per
    /// call. See RegExpExecInternal_Batched.
    pub unsafe fn regexp_exec_internal_single(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        string: TNode<String>,
        last_index: TNodeNumber,
        if_not_matched: *mut CodeAssemblerLabel,
    ) -> TNode<RegExpMatchInfo> {
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_matched = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<RegExpMatchInfo>,
            var_result = TypedCodeAssemblerVariable::<RegExpMatchInfo>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_REGEXP_MATCH_INFO as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        let data = Self::load_regexp_data_from_object(
            this,
            TNode::<HeapObject>::from_t_node_js_regexp(regexp),
            offset_of!(JSRegExp, data) as i32,
        );
        let register_count_per_match = Self::registers_for_capture_count(this, Self::load_capture_count(this, data));
        // Allocate space for one match.
        let result_offsets_vector_length = register_count_per_match;
        let mut result_offsets_vector = TNode::<RawPtrT>::new();
        let mut result_offsets_vector_is_dynamic = TNode::<BoolT>::new();
        let mut t = Self::load_or_allocate_regexp_result_vector(this, result_offsets_vector_length);
        TupleBoolT::assign_pair(
            &mut tie::<*mut TNode<RawPtrT>, *mut TNode<BoolT>>(
                &raw mut result_offsets_vector,
                &raw mut result_offsets_vector_is_dynamic,
            ),
            &raw mut t,
        );
        // Exception handling is necessary to free any allocated memory.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            let num_matches = Self::regexp_exec_internal(
                this,
                context,
                regexp,
                data,
                string,
                last_index,
                result_offsets_vector,
                CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, result_offsets_vector_length),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_uint_ptr_t(num_matches),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                not_matched,
                GotoHint::None,
            );
            let last_match_info = <CodeAssemblerCheckedNode<Object, true>>::to_regexp_match_info_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        context,
                        ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            TypedCodeAssemblerVariable::<RegExpMatchInfo>::assign(
                var_result,
                Self::initialize_match_info_from_registers(
                    this,
                    context,
                    last_match_info,
                    register_count_per_match,
                    string,
                    result_offsets_vector,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        }
        bind!(this, if_exception);
        Self::free_regexp_result_vector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, not_matched);
        Self::free_regexp_result_vector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, if_not_matched);
        bind!(this, out);
        Self::free_regexp_result_vector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(var_result)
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
    pub unsafe fn regexp_exec_internal(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        data: TNode<RegExpData>,
        string: TNode<String>,
        last_index: TNodeNumber,
        result_offsets_vector: TNode<RawPtrT>,
        result_offsets_vector_length: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        rt::object!(
            to_direct = ToDirectStringAssembler::construct(
                CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                string,
                FlagsFooEnum::new()
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<UintPtrT>,
            var_result = TypedCodeAssemblerVariable::<UintPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_UINT_PTR_T as u8 },
            >(
                CodeAssembler::uint_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            atom = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            retry_experimental = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // At this point, last_index is definitely a canonicalized non-negative
        // number, which implies that any non-Smi last_index is greater than
        // the maximal string length. If lastIndex > string.length then the matcher
        // must fail.

        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_not_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_number(last_index),
            )),
            out,
            GotoHint::Fallthrough,
        );
        let int_string_length = CodeStubAssembler::load_string_length_as_word(this as *mut CodeStubAssembler, string);
        let int_last_index = CodeStubAssembler::positive_smi_untag(
            this as *mut CodeStubAssembler,
            CodeAssemblerCheckedNodeNumber::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Union<Smi, HeapNumber>>(
                &raw mut (*this).base.base_code_assembler,
                last_index,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_greater_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(int_last_index),
                TNode::<WordT>::from_t_node_int_ptr_t(int_string_length),
            )),
            out,
            GotoHint::Fallthrough,
        );
        // Unpack the string. Note that due to SlicedString unpacking (which extracts
        // the parent string and offset), it's not valid to replace `string` with the
        // result of to_direct here. Instead, we rely on in-place flattening done by
        // String::flatten.
        // TODO(jgruber): Consider changing ToDirectStringAssembler behavior here
        // since this aspect is surprising. The result of `to_direct` could always
        // equal the input in length and contents. SlicedString unpacking could
        // happen in `try_to_sequential`.
        ToDirectStringAssembler::to_direct(to_direct);
        // Dispatch on the type of the RegExp.
        // Since the type tag is in trusted space, it is safe to interpret
        // RegExpData as IrRegExpData/AtomRegExpData in the respective branches
        // without checks.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                unreachable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            let tag = CodeStubAssembler::smi_to_int32(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::load_object_field_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    offset_of!(RegExpData, type_tag) as i32,
                ),
            );
            let mut values: [i32; 3] =
                [RegExpDataType::IRREGEXP as i32, RegExpDataType::ATOM as i32, RegExpDataType::EXPERIMENTAL as i32];
            let mut labels: [*mut CodeAssemblerLabel; 3] = [next, atom, next];
            CodeAssembler::switch_i32(
                &raw mut (*this).base.base_code_assembler,
                tag.to_node_ptr(),
                unreachable,
                &raw mut values as *const i32,
                &raw mut labels as *mut *mut CodeAssemblerLabel,
                arraysize!(values),
            );
            bind!(this, unreachable);
            CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
            bind!(this, next);
        }
        // Throw out attempts that cannot match without entering the engine, using
        // two filters built during compilation: (chars & mask) == value over the
        // next four characters, and a bitset of what a match can start with.  A
        // regexp may have either, both, or neither, and running both rejects more
        // than either does alone.  This is RegExpData::quick_check_rejects in CSA.
        {
            rt::object!(
                try_bitset = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                proceed = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // Most regexps have neither filter; see RegExpData::HAS_QUICK_CHECK.
            let internal_flags = CodeStubAssembler::load_object_field_uint32_t(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_regexp_data(data),
                offset_of!(RegExpData, internal_flags) as i32,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                        &raw mut (*this).base.base_code_assembler,
                        internal_flags,
                        CodeAssembler::uint32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            RegExpData::HAS_QUICK_CHECK,
                        ),
                    )),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                proceed,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(ToDirectStringAssembler::is_one_byte(to_direct)),
                proceed,
                GotoHint::None,
            );
            let actual_index = CodeAssembler::int_ptr_add(
                &raw mut (*this).base.base_code_assembler,
                int_last_index,
                ToDirectStringAssembler::offset(to_direct),
            );
            let remaining = CodeAssembler::int_ptr_sub(
                &raw mut (*this).base.base_code_assembler,
                int_string_length,
                int_last_index,
            );
            let string_data = ToDirectStringAssembler::pointer_to_data(to_direct, proceed);
            // Mask first.
            let mask = CodeStubAssembler::load_object_field_uint32_t(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_regexp_data(data),
                offset_of!(RegExpData, quick_check_mask) as i32,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(mask),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                try_bitset,
                GotoHint::None,
            );
            // Four characters have to be left to read four.  The bitset reads only
            // one, so a shorter tail skips ahead to it rather than giving up.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(remaining),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (UINT32_SIZE / CHAR_SIZE) as isize,
                    )),
                )),
                try_bitset,
                GotoHint::None,
            );
            let expected = CodeStubAssembler::load_object_field_uint32_t(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_regexp_data(data),
                offset_of!(RegExpData, quick_check_value) as i32,
            );
            let loaded_word = CodeAssembler::load_with_offset_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                string_data.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(actual_index),
            );
            let masked_chars = TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                loaded_word,
                mask,
            ));
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    masked_chars,
                    TNode::<Word32T>::from_t_node_uint32_t(expected),
                )),
                try_bitset,
                out,
                BranchHint::None,
            );
            // A set bit means "no match can start with this character", so a regexp
            // without a bitset has all zeroes and falls through on its own.  Reads a
            // single character, so unlike the mask it works on a short tail too.
            bind!(this, try_bitset);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(remaining),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                proceed,
                GotoHint::None,
            );
            let c = TNode::<Uint32T>::from_t_node_uint8_t(CodeAssembler::load_with_offset_uint8_t(
                &raw mut (*this).base.base_code_assembler,
                string_data.to_node_ptr(),
                TNode::<WordT>::from_t_node_int_ptr_t(actual_index),
            ));
            // RegExpData::quick_check_bitset_bit open-coded, since CSA cannot call it:
            // 'a' (97) is word 3, bit 1, so load at byte offset 12 and test 1 << 1.
            // This offset is computed rather than constant, and |data| is a trusted
            // object, so the bitset has to cover every value the load above can
            // produce.  It does: |c| is a byte, and the bitset has a bit per byte.
            const { assert!(RegExpData::QUICK_CHECK_BITSET_CHARS == 1 << (UINT8_SIZE * BITS_PER_BYTE)) };
            const { assert!(RegExpData::QUICK_CHECK_BITSET_BITS_PER_WORD == INT32_SIZE * BITS_PER_BYTE) };
            let bits_per_word_log2 = INT32_SIZE_LOG2 + BITS_PER_BYTE_LOG2;
            let word_index = CodeAssembler::signed_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::word_shr(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::change_uint32_to_word(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<Word32T>::from_t_node_uint32_t(c),
                    ),
                    TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        bits_per_word_log2 as isize,
                    )),
                )),
            );
            let word_offset = CodeAssembler::word_shl(
                &raw mut (*this).base.base_code_assembler,
                word_index,
                TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    INT32_SIZE_LOG2 as isize,
                )),
            );
            let word = CodeStubAssembler::load_object_field_int_ptr_t_uint32_t(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_regexp_data(data),
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        offset_of!(RegExpData, quick_check_reject_bitset) as isize,
                    ),
                    word_offset,
                ),
            );
            let bit = CodeAssembler::word32_shl_uint32_t(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                CodeAssembler::word32_and_uint32_t(
                    &raw mut (*this).base.base_code_assembler,
                    c,
                    CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        (RegExpData::QUICK_CHECK_BITSET_BITS_PER_WORD - 1) as u32,
                    ),
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::word32_and_uint32_t(
                        &raw mut (*this).base.base_code_assembler,
                        word,
                        bit,
                    )),
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                proceed,
                out,
                BranchHint::None,
            );
            bind!(this, proceed);
        }
        // Check (number_of_captures + 1) * 2 <= offsets vector size.
        // Load the irregexp code or bytecode object and offsets into the subject
        // string. Both depend on whether the string is one- or two-byte.

        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_string_start = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<RawPtrT>,
            var_string_end = TypedCodeAssemblerVariable::<RawPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_RAW_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<TrustedPointerHandleT>,
            var_code = TypedCodeAssemblerVariable::<TrustedPointerHandleT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_bytecode = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        {
            let direct_string_data = ToDirectStringAssembler::pointer_to_data(to_direct, runtime);
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_isonebyte = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_istwobyte = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(ToDirectStringAssembler::is_one_byte(to_direct)),
                if_isonebyte,
                if_istwobyte,
                BranchHint::None,
            );
            bind!(this, if_isonebyte);
            Self::get_string_pointers(
                this,
                direct_string_data,
                ToDirectStringAssembler::offset(to_direct),
                int_last_index,
                int_string_length,
                StringEncoding::ONE_BYTE_ENCODING,
                var_string_start,
                var_string_end,
            );
            TypedCodeAssemblerVariable::<TrustedPointerHandleT>::assign(
                var_code,
                CodeStubAssembler::load_object_field_trusted_pointer_handle_t(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    offset_of!(IrRegExpData, latin1_code) as i32,
                ),
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                var_bytecode,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    offset_of!(IrRegExpData, latin1_bytecode) as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
            bind!(this, if_istwobyte);
            Self::get_string_pointers(
                this,
                direct_string_data,
                ToDirectStringAssembler::offset(to_direct),
                int_last_index,
                int_string_length,
                StringEncoding::TWO_BYTE_ENCODING,
                var_string_start,
                var_string_end,
            );
            TypedCodeAssemblerVariable::<TrustedPointerHandleT>::assign(
                var_code,
                CodeStubAssembler::load_object_field_trusted_pointer_handle_t(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    offset_of!(IrRegExpData, uc16_code) as i32,
                ),
            );
            TypedCodeAssemblerVariable::<Object>::assign(
                var_bytecode,
                CodeStubAssembler::load_object_field(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    offset_of!(IrRegExpData, uc16_bytecode) as i32,
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
            bind!(this, next);
        }
        // Check that the irregexp code has been generated for the actual string
        // encoding.

        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_trusted_pointer_handle_t(TypedCodeAssemblerVariable::<
                    TrustedPointerHandleT,
                >::value(var_code)),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    NULL_TRUSTED_POINTER_HANDLE as i32,
                )),
            )),
            runtime,
            GotoHint::None,
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeStubAssembler::increment_counter(
            this as *mut CodeStubAssembler,
            Counters::regexp_entry_native(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_code_assembler,
            ))),
            1,
        );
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
        let arg1 = CodeStubAssembler::truncate_int_ptr_to_int32(this as *mut CodeStubAssembler, int_last_index);
        // Argument 2: Start of string data. This argument is ignored in the
        // interpreter.
        let arg2_type = type_ptr;
        let arg2 = TypedCodeAssemblerVariable::<RawPtrT>::value(var_string_start);
        // Argument 3: End of string data. This argument is ignored in the
        // interpreter.
        let arg3_type = type_ptr;
        let arg3 = TypedCodeAssemblerVariable::<RawPtrT>::value(var_string_end);
        // Argument 4: result offsets vector.
        let arg4_type = type_ptr;
        let arg4 = result_offsets_vector;
        // Argument 5: Number of capture registers.
        let arg5_type = type_int32;
        let arg5 = result_offsets_vector_length;
        // Argument 6: Indicate that this is a direct call from JavaScript.
        let arg6_type = type_int32;
        let arg6 =
            CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, RegExpCallOrigin::FromJs as i32);
        // Argument 7: Pass current isolate address.
        let isolate_address = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let arg7_type = type_ptr;
        let arg7 = isolate_address;
        // Argument 8: Regular expression data object. This argument is ignored in
        // native irregexp code.
        let arg8_type = type_tagged;
        let arg8 = CodeAssembler::trusted_cast_ir_regexp_data(
            &raw mut (*this).base.base_code_assembler,
            data,
            c"type checked above".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        let code = CodeAssembler::trusted_cast::<TrustedObject>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::resolve_trusted_pointer_handle(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<TrustedPointerHandleT>::value(var_code),
                TagRange::new(CODE_TRUSTED_POINTER_TAG),
            ),
            c"from trusted table".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        let code_entry =
            CodeStubAssembler::load_code_instruction_start(this as *mut CodeStubAssembler, code, REGEXP_ENTRYPOINT_TAG);
        // AIX uses function descriptors on CFunction calls. code_entry in this case
        // may also point to a Regex interpreter entry trampoline which does not
        // have a function descriptor. This method is ineffective on other platforms
        // and is equivalent to call_c_function.
        let result = CodeAssembler::unchecked_cast::<Int32T>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_without_function_descriptor_machine_type(
                &raw mut (*this).base.base_code_assembler,
                code_entry.to_node_ptr(),
                retval_type,
                make_pair::<MachineType, TNode<String>>(arg0_type, arg0),
                make_pair::<MachineType, TNode<Int32T>>(arg1_type, arg1),
                make_pair::<MachineType, TNode<RawPtrT>>(arg2_type, arg2),
                make_pair::<MachineType, TNode<RawPtrT>>(arg3_type, arg3),
                make_pair::<MachineType, TNode<RawPtrT>>(arg4_type, arg4),
                make_pair::<MachineType, TNode<Int32T>>(arg5_type, arg5),
                make_pair::<MachineType, TNode<Int32T>>(arg6_type, arg6),
                make_pair::<MachineType, TNode<ExternalReference>>(arg7_type, arg7),
                make_pair::<MachineType, TNode<IrRegExpData>>(arg8_type, arg8),
            ),
        );
        // Check the result.
        let int_result = CodeAssembler::change_int32_to_int_ptr(
            &raw mut (*this).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(result),
        );
        TypedCodeAssemblerVariable::<UintPtrT>::assign(
            var_result,
            CodeAssembler::unchecked_cast_t_node::<IntPtrT, UintPtrT>(
                &raw mut (*this).base.base_code_assembler,
                int_result,
            ),
        );
        const { assert!(RegExp::INTERNAL_REGEXP_SUCCESS == 1) };
        const { assert!(RegExp::INTERNAL_REGEXP_FAILURE == 0) };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_greater_than_or_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(int_result),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RegExp::INTERNAL_REGEXP_FAILURE as isize,
                )),
            )),
            out,
            GotoHint::None,
        );
        // GotoHint::Label since the other two states are 1. unlikely and 2. it's
        // okay to be a bit slower there.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(int_result),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RegExp::INTERNAL_REGEXP_RETRY as isize,
                )),
            )),
            runtime,
            GotoHint::Label,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(int_result),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RegExp::INTERNAL_REGEXP_EXCEPTION as isize,
                )),
            )),
            if_exception,
            GotoHint::None,
        );
        CodeStubAssembler::fast_check(
            this as *mut CodeStubAssembler,
            CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(int_result),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    RegExp::INTERNAL_REGEXP_FALLBACK_TO_EXPERIMENTAL as isize,
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, retry_experimental);
        bind!(this, if_exception);
        CodeAssembler::call_runtime::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ThrowStackOverflow,
            TNode::<Object>::from_t_node_context(context),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, retry_experimental);
        // Set the implicit (untagged) arg.
        let vector_arg = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::create(IsolateFieldId::RegexpExecVectorArgument),
        );
        CodeAssembler::store_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            vector_arg.to_node_ptr(),
            result_offsets_vector.to_node_ptr(),
        );
        let result_as_smi =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_t_node::<RegExpData, String, Union<Smi, HeapNumber>, Smi, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::RegExpExperimentalOneshotExec,
                    TNode::<Object>::from_t_node_context(context),
                    data,
                    string,
                    last_index,
                    CodeStubAssembler::smi_from_int32(this as *mut CodeStubAssembler, result_offsets_vector_length),
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<UintPtrT>::assign(
            var_result,
            CodeAssembler::unchecked_cast_t_node::<IntPtrT, UintPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, result_as_smi),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, runtime);
        // Set the implicit (untagged) arg.
        let vector_arg = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::create(IsolateFieldId::RegexpExecVectorArgument),
        );
        CodeAssembler::store_no_write_barrier(
            &raw mut (*this).base.base_code_assembler,
            MachineType::PointerRepresentation(),
            vector_arg.to_node_ptr(),
            result_offsets_vector.to_node_ptr(),
        );
        let result_as_smi =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_runtime_t_node::<RegExpData, String, Union<Smi, HeapNumber>, Smi, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    FunctionId::RegExpExec,
                    TNode::<Object>::from_t_node_context(context),
                    data,
                    string,
                    last_index,
                    CodeStubAssembler::smi_from_int32(this as *mut CodeStubAssembler, result_offsets_vector_length),
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<UintPtrT>::assign(
            var_result,
            CodeAssembler::unchecked_cast_t_node::<IntPtrT, UintPtrT>(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, result_as_smi),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, atom);
        TypedCodeAssemblerVariable::<UintPtrT>::assign(
            var_result,
            Self::regexp_exec_atom(
                this,
                context,
                CodeAssembler::trusted_cast_atom_regexp_data(
                    &raw mut (*this).base.base_code_assembler,
                    data,
                    c"type checked above".as_ptr(),
                    rt::EMPTY.as_ptr(),
                ),
                string,
                CodeAssemblerCheckedNodeNumber::to_smi_t_node(
                    &mut CodeAssembler::cast_t_node::<Union<Smi, HeapNumber>>(
                        &raw mut (*this).base.base_code_assembler,
                        last_index,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                result_offsets_vector,
                result_offsets_vector_length,
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        TypedCodeAssemblerVariable::<UintPtrT>::value(var_result)
    }

    pub unsafe fn is_fast_regexp_no_prototype_with_map(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<Object>,
        map: TNode<Map>,
    ) -> TNode<BoolT> {
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<BoolT>,
            var_result = TypedCodeAssemblerVariable::<BoolT>::construct::<{ PHI_MACHINE_REPRESENTATION_OF as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        TypedCodeAssemblerVariable::<BoolT>::assign(
            var_result,
            CodeAssembler::int32_false_constant(&raw mut (*this).base.base_code_assembler),
        );
        CodeStubAssembler::goto_if_force_slow_path(this as *mut CodeStubAssembler, out);
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let regexp_fun =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map = TNode::<Object>::from_t_node_js_receiver_union_js_receiver_union_t_node(
            CodeStubAssembler::load_js_function_prototype_or_initial_map(this as *mut CodeStubAssembler, regexp_fun),
        );
        let has_initialmap = CodeStubAssembler::tagged_equal(
            this as *mut CodeStubAssembler,
            TNode::<UnionObject>::from_t_node_map(map),
            TNode::<UnionObject>::from_t_node_object(initial_map),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_402_VALUE.p() }),
        );
        TypedCodeAssemblerVariable::<BoolT>::assign(var_result, has_initialmap);
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(has_initialmap),
            out,
            GotoHint::Fallthrough,
        );
        // The smi check is required to omit to_length(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = Self::fast_load_last_index_before_smi_check(
            this,
            <CodeAssemblerCheckedNode<Object, true>>::to_js_regexp_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<BoolT>::assign(
            var_result,
            CodeStubAssembler::tagged_is_positive_smi(this as *mut CodeStubAssembler, last_index),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        TypedCodeAssemblerVariable::<BoolT>::value(var_result)
    }

    /// Performs fast path checks on the given object itself, but omits prototype
    /// checks.
    pub unsafe fn is_fast_regexp_no_prototype(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<Object>,
    ) -> TNode<BoolT> {
        Self::is_fast_regexp_no_prototype_with_map(
            this,
            context,
            object,
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, object)),
        )
    }

    pub unsafe fn branch_if_fast_regexp(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        map: TNode<Map>,
        prototype_check_flags: FlagsFooEnum,
        mut additional_property_to_check: optional<DescriptorIndexNameValue>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        CodeStubAssembler::goto_if_force_slow_path(this as *mut CodeStubAssembler, if_ismodified);
        // This should only be needed for String.p.(split||matchAll), but we are
        // conservative here.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_regexp_species_protector_cell_invalid(
                this as *mut CodeStubAssembler,
            )),
            if_ismodified,
            GotoHint::Fallthrough,
        );
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let regexp_fun =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map =
            <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                UnionMapTheHole,
            >(
                &raw mut (*this).base.base_code_assembler,
                CodeStubAssembler::load_js_function_prototype_or_initial_map(
                    this as *mut CodeStubAssembler,
                    regexp_fun,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let has_initialmap = CodeStubAssembler::tagged_equal(
            this as *mut CodeStubAssembler,
            TNode::<UnionObject>::from_t_node_map(map),
            TNode::<UnionObject>::from_t_node_map(initial_map),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_781_VALUE.p() }),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(has_initialmap),
            if_ismodified,
            GotoHint::Fallthrough,
        );
        // The smi check is required to omit to_length(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = Self::fast_load_last_index_before_smi_check(
            this,
            <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_regexp_t_node(&mut CodeAssembler::cast_t_node::<
                HeapObject,
            >(
                &raw mut (*this).base.base_code_assembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_positive_smi(
                this as *mut CodeStubAssembler,
                last_index,
            )),
            if_ismodified,
            GotoHint::Fallthrough,
        );
        // Verify the prototype.

        let initial_proto_initial_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::REGEXP_PROTOTYPE_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let mut properties_to_check = rt::room!([DescriptorIndexNameValue; 2]);
        let mut property_count: i32 = 0;
        *(&raw mut properties_to_check as *mut DescriptorIndexNameValue).offset(property_count as isize) =
            DescriptorIndexNameValue {
                descriptor_index: JSRegExp::EXEC_FUNCTION_DESCRIPTOR_INDEX,
                name_root_index: RootIndex::kexec_string,
                expected_value_context_index: ContextField::REGEXP_EXEC_FUNCTION_INDEX as i32,
            };
        property_count = property_count.wrapping_add(1);
        if additional_property_to_check.to_bool() {
            *(&raw mut properties_to_check as *mut DescriptorIndexNameValue).offset(property_count as isize) =
                *optional::<DescriptorIndexNameValue>::deref_mut(&raw mut additional_property_to_check);
            property_count = property_count.wrapping_add(1);
        }
        rt::object!(
            prototype_check_assembler = PrototypeCheckAssembler::construct(
                CodeAssembler::state(&raw mut (*this).base.base_code_assembler),
                prototype_check_flags,
                native_context,
                initial_proto_initial_map,
                Vector::<DescriptorIndexNameValue>::with_data(
                    &raw mut properties_to_check as *mut DescriptorIndexNameValue,
                    property_count as usize
                )
            )
        );
        let prototype = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            this as *mut CodeStubAssembler,
            map,
        ));
        PrototypeCheckAssembler::check_and_branch(prototype_check_assembler, prototype, if_isunmodified, if_ismodified);
    }

    pub unsafe fn branch_if_fast_regexp_for_search(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::branch_if_fast_regexp(
            this,
            context,
            object,
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, object),
            FlagsFooEnum::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
            optional::<DescriptorIndexNameValue>::from_v(DescriptorIndexNameValue {
                descriptor_index: JSRegExp::SYMBOL_SEARCH_FUNCTION_DESCRIPTOR_INDEX,
                name_root_index: RootIndex::ksearch_symbol,
                expected_value_context_index: ContextField::REGEXP_SEARCH_FUNCTION_INDEX as i32,
            }),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn branch_if_fast_regexp_for_match(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::branch_if_fast_regexp(
            this,
            context,
            object,
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, object),
            FlagsFooEnum::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
            optional::<DescriptorIndexNameValue>::from_v(DescriptorIndexNameValue {
                descriptor_index: JSRegExp::SYMBOL_MATCH_FUNCTION_DESCRIPTOR_INDEX,
                name_root_index: RootIndex::kmatch_symbol,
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
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::branch_if_fast_regexp(
            this,
            context,
            object,
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, object),
            FlagsFooEnum::from_flag(PrototypeCheckAssembler::CHECK_PROTOTYPE_PROPERTY_CONSTNESS),
            optional::<DescriptorIndexNameValue>::from_nullopt_t(NULLOPT),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn branch_if_fast_regexp_permissive(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::branch_if_fast_regexp(
            this,
            context,
            object,
            CodeStubAssembler::load_map(this as *mut CodeStubAssembler, object),
            FlagsFooEnum::from_flag(PrototypeCheckAssembler::CHECK_FULL),
            optional::<DescriptorIndexNameValue>::from_nullopt_t(NULLOPT),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn branch_if_regexp_result(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<Object>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        // Could be a Smi.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                this as *mut CodeStubAssembler,
                TNode::<UnionHeapObject>::from_t_node_object(object),
            )),
            if_ismodified,
            GotoHint::None,
        );
        let map = CodeStubAssembler::load_map(this as *mut CodeStubAssembler, cast_2!(this, object));
        let native_context = CodeStubAssembler::load_native_context(this as *mut CodeStubAssembler, context);
        let initial_regexp_result_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::REGEXP_RESULT_MAP_INDEX as i32,
        );
        rt::object!(
            maybe_result_with_indices = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_map(map),
                TNode::<UnionObject>::from_t_node_object(initial_regexp_result_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1949_VALUE.p() }),
            )),
            if_isunmodified,
            maybe_result_with_indices,
            BranchHint::True,
        );
        bind!(this, maybe_result_with_indices);
        let initial_regexp_result_with_indices_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            ContextField::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                this as *mut CodeStubAssembler,
                TNode::<UnionObject>::from_t_node_map(map),
                TNode::<UnionObject>::from_t_node_object(initial_regexp_result_with_indices_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_459_VALUE.p() }),
            )),
            if_isunmodified,
            if_ismodified,
            BranchHint::None,
        );
    }

    pub unsafe fn regexp_exec_atom(
        this: *mut Self,
        context: TNode<Context>,
        data: TNode<AtomRegExpData>,
        subject_string: TNode<String>,
        last_index: TNode<Smi>,
        result_offsets_vector: TNode<RawPtrT>,
        result_offsets_vector_length: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        let f = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::re_atom_exec_raw(),
        );
        let isolate_ptr = CodeAssembler::external_constant(
            &raw mut (*this).base.base_code_assembler,
            ExternalReference::isolate_address(),
        );
        let result = CodeAssembler::unchecked_cast::<IntPtrT>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_c_function_machine_type_pair_machine_type_pair_node::<
                AtomRegExpData,
                String,
                Int32T,
                RawPtrT,
                Int32T,
            >(
                &raw mut (*this).base.base_code_assembler,
                f.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::IntPtr()),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
                make_pair::<MachineType, TNode<AtomRegExpData>>(MachineType::TaggedPointer(), data),
                make_pair::<MachineType, TNode<String>>(MachineType::TaggedPointer(), subject_string),
                make_pair::<MachineType, TNode<Int32T>>(
                    MachineType::Int32(),
                    CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, last_index),
                ),
                make_pair::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), result_offsets_vector),
                make_pair::<MachineType, TNode<Int32T>>(MachineType::Int32(), result_offsets_vector_length),
            ),
        );
        CodeAssembler::unsigned_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(result),
        )
    }
}

impl Generate {
    /// Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
    /// and {match_info} is updated on success.
    /// The slow path is implemented in RegExp::atom_exec.
    pub unsafe fn RegExpExecAtom(state: *mut CodeAssemblerState) {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::atom_exec.
        rt::object!(assembler = RegExpExecAtomAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"RegExpExecAtom".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1340,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::RegExpExecAtom);
        RegExpExecAtomAssembler::generate_regexp_exec_atom_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpExecAtomAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl RegExpExecAtomAssembler {
    pub unsafe fn generate_regexp_exec_atom_impl(this: *mut Self) {
        let regexp = Self::parameter::<JSRegExp>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::RegExp,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_845_VALUE.p() }),
        );
        let subject_string = Self::parameter::<String>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::String,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1149_VALUE.p() }),
        );
        let last_index = Self::parameter::<Smi>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::LastIndex,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_670_VALUE.p() }),
        );
        let match_info = Self::parameter::<RegExpMatchInfo>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::MatchInfo,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_23_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            ArrayIncludesHoleyDoublesDescriptorParameterIndices_10::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_573_VALUE.p() }),
        );
        let data = RegExpBuiltinsAssembler::load_regexp_data_from_object(
            this as *mut RegExpBuiltinsAssembler,
            TNode::<HeapObject>::from_t_node_js_regexp(regexp),
            offset_of!(JSRegExp, data) as i32,
        );
        CodeStubAssembler::fast_check(
            &raw mut (*this).base.base,
            CodeStubAssembler::has_instance_type(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_regexp_data(data),
                instance_types::ATOM_REG_EXP_DATA_TYPE,
            ),
        );
        // Callers ensure that last_index is in-bounds.
        let needle_string = CodeStubAssembler::load_object_field_string(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_regexp_data(data),
            offset_of!(AtomRegExpData, pattern) as i32,
        );
        // ATOM patterns are guaranteed to not be the empty string (these are
        // intercepted and replaced in JSRegExp::Initialize.
        //
        // This is especially relevant for crbug.com/1075514: atom patterns are
        // non-empty and thus guaranteed not to match at the end of the string.
        let match_from =
            <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_object::<String, String, Smi, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    builtin::StringIndexOf,
                    TNode::<Object>::from_t_node_context(context),
                    subject_string,
                    needle_string,
                    last_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            if_failure = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_success = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                &raw mut (*this).base.base,
                match_from,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, -1),
            )),
            if_failure,
            if_success,
            BranchHint::None,
        );
        bind_2!(this, if_success);
        let num_registers: u32 = 2;
        let match_to = CodeStubAssembler::smi_add(
            &raw mut (*this).base.base,
            match_from,
            CodeStubAssembler::load_string_length_as_smi(&raw mut (*this).base.base, needle_string),
        );
        CodeStubAssembler::store_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_regexp_match_info(match_info),
            offset_of!(RegExpMatchInfo, number_of_capture_registers) as i32,
            CodeAssembler::smi_constant_smi(
                &raw mut (*this).base.base.base_code_assembler,
                Smi::from_uint(num_registers),
            ),
        );
        CodeStubAssembler::store_object_field_object(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_regexp_match_info(match_info),
            offset_of!(RegExpMatchInfo, last_subject) as i32,
            TNode::<Object>::from_t_node_string(subject_string),
        );
        CodeStubAssembler::store_object_field_object(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_regexp_match_info(match_info),
            offset_of!(RegExpMatchInfo, last_input) as i32,
            TNode::<Object>::from_t_node_string(subject_string),
        );
        CodeStubAssembler::unsafe_store_array_element(
            &raw mut (*this).base.base,
            match_info,
            0,
            match_from,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        CodeStubAssembler::unsafe_store_array_element(
            &raw mut (*this).base.base,
            match_info,
            1,
            match_to,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_regexp_match_info(match_info),
        );
        bind_2!(this, if_failure);
        CodeAssembler::return_(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegExpBuiltinsAssembler::destroy(this as *mut RegExpBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: ArrayIncludesHoleyDoublesDescriptorParameterIndices_10,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::atom_exec.
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::construct(this as *mut RegExpBuiltinsAssembler, state);
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::atom_exec.
    }
}

impl rt::Destroy for RegExpExecAtomAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpExecAtomAssembler) { RegExpExecAtomAssembler::destroy(this) }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn flags_getter(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<UnionHeapNumberBigInt>,
        is_fastpath: bool,
    ) -> TNode<String> {
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            result = TypedCodeAssemblerVariable::<String>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_STRING as u8 }>(
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            runtime = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            done = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                result as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        if is_fastpath {
            CodeStubAssembler::goto_if_force_slow_path(this as *mut CodeStubAssembler, runtime);
        }
        let isolate = CodeAssembler::isolate(&raw const (*this).base.base_code_assembler);
        let int_one = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1);
        rt::object!(
            TypedCodeAssemblerVariable<Uint32T>,
            var_length = TypedCodeAssemblerVariable::<Uint32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_flags = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        // First, count the number of characters we will need and check which flags
        // are set.

        if is_fastpath {
            // Refer to JSRegExp's flag property on the fast-path.
            let flags_smi =
                <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeStubAssembler::load_object_field(
                        this as *mut CodeStubAssembler,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base_code_assembler,
                                regexp,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        offset_of!(JSRegExp, flags) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_flags,
                CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, flags_smi),
            );
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::HasIndices as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Global as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::IgnoreCase as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Linear as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Multiline as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::DotAll as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Unicode as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::UnicodeSets as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Sticky as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
        } else {
            // Fall back to GetProperty stub on the slow-path.
            TypedCodeAssemblerVariable::<IntPtrT>::assign(var_flags, Self::int_ptr_zero(this));
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"hasIndices".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::HasIndices as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"global".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::Global as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ignoreCase".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::IgnoreCase as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"multiline".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::Multiline as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dotAll".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::DotAll as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unicode".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::Unicode as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"sticky".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::Sticky as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            case_for_flag!(
                next,
                flag,
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unicodeSets".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData
                },
                JSRegExpFlag::UnicodeSets as isize,
                context,
                regexp,
                isolate,
                var_length,
                var_flags
            );
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let flag_value = CodeAssembler::unchecked_cast::<Word32T>(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssembler::load_machine_type(
                        &raw mut (*this).base.base_code_assembler,
                        MachineType::Uint8(),
                        CodeAssembler::external_constant(
                            &raw mut (*this).base.base_code_assembler,
                            ExternalReference::address_of_enable_experimental_regexp_engine(),
                        )
                        .to_node_ptr(),
                    ),
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssembler::word32_and_word32_t_word32_t(
                            &raw mut (*this).base.base_code_assembler,
                            flag_value,
                            TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                                &raw mut (*this).base.base_code_assembler,
                                0xFF,
                            )),
                        ),
                        TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                            &raw mut (*this).base.base_code_assembler,
                            0,
                        )),
                    )),
                    next,
                    GotoHint::None,
                );
                let flag = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::from_handle::<String>(Factory::internalize_utf8_string(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"linear".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::object!(
                    if_isflagset = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeStubAssembler::branch_if_to_boolean_is_true(
                    this as *mut CodeStubAssembler,
                    flag,
                    if_isflagset,
                    next,
                );
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::assign(
                    var_length,
                    CodeAssembler::uint32_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::uint32_constant(&raw mut (*this).base.base_code_assembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_flags,
                    CodeAssembler::signed_word_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::word_or(
                            &raw mut (*this).base.base_code_assembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::int_ptr_constant(
                                &raw mut (*this).base.base_code_assembler,
                                JSRegExpFlag::Linear as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
        }
        // Allocate a string of the required length and fill it with the
        // corresponding char for each set flag.

        {
            let string = CodeAssemblerCheckedNodeSeqOneByteString::to_seq_one_byte_string_t_node(
                &mut CodeAssembler::cast_t_node::<Union<SeqOneByteString, String>>(
                    &raw mut (*this).base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_offset = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(
                    CodeAssembler::int_ptr_sub(
                        &raw mut (*this).base.base_code_assembler,
                        TorqueGeneratedExportedMacrosAssembler::FieldSliceSeqOneByteStringChars(
                            &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                            string
                        )
                        .offset,
                        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1)
                    ),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::HasIndices as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'd' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Global as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'g' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::IgnoreCase as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'i' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Linear as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'l' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Multiline as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'm' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::DotAll as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b's' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Unicode as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'u' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::UnicodeSets as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'v' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word_with_mask(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExpFlag::Sticky as u32,
                    )),
                    next,
                    GotoHint::None,
                );
                let value = CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, b'y' as i32);
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base_code_assembler,
                    MachineRepresentation::Word8,
                    string.to_node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_node_ptr(),
                    value.to_node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::assign(
                    var_offset,
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
                CodeStubAssembler::bind(this as *mut CodeStubAssembler, next);
            }
            if is_fastpath {
                TypedCodeAssemblerVariable::<String>::assign(
                    result,
                    TNode::<String>::from_t_node_seq_one_byte_string(string),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                bind!(this, runtime);
                TypedCodeAssemblerVariable::<String>::assign(
                    result,
                    <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssembler::call_runtime_object_function_id::<UnionHeapNumberBigInt, Object>(
                                &raw mut (*this).base.base_code_assembler,
                                FunctionId::RegExpStringFromFlags,
                                TNode::<Object>::from_t_node_context(context),
                                regexp,
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                bind!(this, done);
                TypedCodeAssemblerVariable::<String>::value(result)
            } else {
                TNode::<String>::from_t_node_seq_one_byte_string(string)
            }
        }
    }
}

macro_rules! case_for_flag {
    ($next:ident, $flag:ident, $this:expr, $name:expr, $flag_2:expr, $context:expr, $regexp:expr, $isolate:expr, $var_length:expr, $var_flags:expr) => {
        {
            rt::object!(crate::src::compiler::code_assembler::CodeAssemblerLabel, $next = crate::src::compiler::code_assembler::CodeAssemblerLabel::construct(&raw mut (*$this).base.base_code_assembler, crate::src::compiler::code_assembler::CodeAssemblerLabelType::NonDeferred));
            let $flag = crate::src::codegen::tnode::TNode::<crate::src::objects::objects::Object>::from_t_node_js_any(crate::src::codegen::code_stub_assembler::CodeStubAssembler::get_property($this as *mut crate::src::codegen::code_stub_assembler::CodeStubAssembler, $context, $regexp, crate::src::handles::handles::Handle::<crate::src::objects::name::Name>::from_handle::<crate::src::objects::string::String>(crate::src::heap::factory::Factory::internalize_utf8_string(crate::src::execution::isolate::Isolate::factory($isolate), $name))));
            rt::object!(crate::src::compiler::code_assembler::CodeAssemblerLabel, if_isflagset = crate::src::compiler::code_assembler::CodeAssemblerLabel::construct(&raw mut (*$this).base.base_code_assembler, crate::src::compiler::code_assembler::CodeAssemblerLabelType::NonDeferred));
            crate::src::codegen::code_stub_assembler::CodeStubAssembler::branch_if_to_boolean_is_true($this as *mut crate::src::codegen::code_stub_assembler::CodeStubAssembler, $flag, if_isflagset, $next);
            crate::src::codegen::code_stub_assembler::CodeStubAssembler::bind($this as *mut crate::src::codegen::code_stub_assembler::CodeStubAssembler, if_isflagset);
            crate::src::compiler::code_assembler::TypedCodeAssemblerVariable::<crate::src::codegen::tnode::Uint32T>::assign($var_length, crate::src::compiler::code_assembler::CodeAssembler::uint32_add(&raw mut (*$this).base.base_code_assembler, crate::src::compiler::code_assembler::TypedCodeAssemblerVariable::<crate::src::codegen::tnode::Uint32T>::value($var_length), crate::src::compiler::code_assembler::CodeAssembler::uint32_constant(&raw mut (*$this).base.base_code_assembler, 1)));
            crate::src::compiler::code_assembler::TypedCodeAssemblerVariable::<crate::src::codegen::tnode::IntPtrT>::assign($var_flags, crate::src::compiler::code_assembler::CodeAssembler::signed_word_t(&raw mut (*$this).base.base_code_assembler, crate::src::codegen::tnode::TNode::<crate::src::codegen::tnode::WordT>::from_t_node_int_ptr_t(crate::src::compiler::code_assembler::CodeAssembler::word_or(&raw mut (*$this).base.base_code_assembler, crate::src::compiler::code_assembler::TypedCodeAssemblerVariable::<crate::src::codegen::tnode::IntPtrT>::value($var_flags), crate::src::compiler::code_assembler::CodeAssembler::int_ptr_constant(&raw mut (*$this).base.base_code_assembler, $flag_2)))));
            crate::src::compiler::code_assembler::CodeAssembler::goto(&raw mut (*$this).base.base_code_assembler, $next);
            crate::src::codegen::code_stub_assembler::CodeStubAssembler::bind($this as *mut crate::src::codegen::code_stub_assembler::CodeStubAssembler, $next);
        }
    };
}
pub(crate) use case_for_flag;

impl RegExpBuiltinsAssembler {
    /// https://tc39.es/ecma262/#sec-regexpinitialize
    /// Runtime Semantics: regexp_initialize ( obj, pattern, flags )
    pub unsafe fn regexp_initialize(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        maybe_pattern: TNode<Object>,
        maybe_flags: TNode<Object>,
    ) -> TNode<Object> {
        // Normalize pattern.
        let pattern: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            CodeStubAssembler::select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    maybe_pattern,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_134_VALUE.p() }),
                ),
                {
                    function_2::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure_3>(
                        t.p(),
                        RegExpBuiltinsAssemblerRegExpInitializeClosure_3 { this_: this },
                    );
                    t.live()
                },
                {
                    function_2::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure>(
                        t_2.p(),
                        RegExpBuiltinsAssemblerRegExpInitializeClosure { this_: this, context, maybe_pattern },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        // Normalize flags.
        let flags: TNode<Object> = {
            rt::temp!(t, function_2<TNode<Object>>);
            rt::temp!(t_2, function_2<TNode<Object>>);
            CodeStubAssembler::select::<Object, { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 }>(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::is_undefined(
                    this as *mut CodeStubAssembler,
                    maybe_flags,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_149_VALUE.p() }),
                ),
                {
                    function_2::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure_4>(
                        t.p(),
                        RegExpBuiltinsAssemblerRegExpInitializeClosure_4 { this_: this },
                    );
                    t.live()
                },
                {
                    function_2::<TNode<Object>>::construct::<RegExpBuiltinsAssemblerRegExpInitializeClosure_2>(
                        t_2.p(),
                        RegExpBuiltinsAssemblerRegExpInitializeClosure_2 { this_: this, context, maybe_flags },
                    );
                    t_2.live()
                },
                BranchHint::None,
            )
        };
        // Initialize.

        CodeAssembler::call_runtime_object_object::<JSRegExp, Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::RegExpInitializeAndCompile,
            TNode::<Object>::from_t_node_context(context),
            regexp,
            pattern,
            flags,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure_3 {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        CodeStubAssembler::empty_string_constant((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: TNode<Context>,
    pub maybe_pattern: TNode<Object>,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        CodeStubAssembler::to_string_inline(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).maybe_pattern,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure_4 {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        CodeStubAssembler::empty_string_constant((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpInitializeClosure_2 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: TNode<Context>,
    pub maybe_flags: TNode<Object>,
}

impl RegExpBuiltinsAssemblerRegExpInitializeClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String> {
        CodeStubAssembler::to_string_inline(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).maybe_flags,
        )
    }
}

impl Call<TNode<ReadOnly<InternalizedString>>, 0> for RegExpBuiltinsAssemblerRegExpInitializeClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        RegExpBuiltinsAssemblerRegExpInitializeClosure_3::call(this)
    }
}

impl Call<TNode<String>, 0> for RegExpBuiltinsAssemblerRegExpInitializeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> { RegExpBuiltinsAssemblerRegExpInitializeClosure::call(this) }
}

impl Call<TNode<ReadOnly<InternalizedString>>, 0> for RegExpBuiltinsAssemblerRegExpInitializeClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        RegExpBuiltinsAssemblerRegExpInitializeClosure_4::call(this)
    }
}

impl Call<TNode<String>, 0> for RegExpBuiltinsAssemblerRegExpInitializeClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<String> { RegExpBuiltinsAssemblerRegExpInitializeClosure_2::call(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-regexp-pattern-flags
    /// RegExp ( pattern, flags )
    pub unsafe fn RegExpConstructor(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
        rt::object!(assembler = RegExpConstructorAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"RegExpConstructor".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1565,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::RegExpConstructor);
        RegExpConstructorAssembler::generate_regexp_constructor_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpConstructorAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl RegExpConstructorAssembler {
    pub unsafe fn generate_regexp_constructor_impl(this: *mut Self) {
        let pattern = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::Pattern,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_314_VALUE.p() }),
        );
        let flags = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_631_VALUE.p() }),
        );
        let new_target = Self::parameter::<UnionHeapNumberBigInt>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::JSNewTarget,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1428_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_972_VALUE.p() }),
        );
        let isolate = CodeAssembler::isolate(&raw const (*this).base.base.base_code_assembler);
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            var_flags = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(flags, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            var_pattern = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(pattern, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<UnionHeapNumberBigInt>,
            var_new_target = TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ANY as u8 },
            >(new_target, &raw mut (*this).base.base.base_code_assembler)
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let regexp_function =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_function_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    ContextField::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let pattern_is_regexp = TorqueGeneratedExportedMacrosAssembler::IsRegExp(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            context,
            pattern,
        );
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_js_any(new_target),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1483_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                var_new_target,
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_function(regexp_function),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(pattern_is_regexp),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_js_any(flags),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_851_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            let value = TNode::<Object>::from_t_node_js_any(CodeStubAssembler::get_property(
                &raw mut (*this).base.base,
                context,
                pattern,
                Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::constructor_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
            ));
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_object(value),
                    TNode::<UnionObject>::from_t_node_js_function(regexp_function),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_286_VALUE.p() }),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::return_(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Object>::from_t_node_js_any(pattern),
            );
            bind_2!(this, next);
        }
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_patternisfastregexp = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                if_patternisslowregexp = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_js_any(pattern),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_regexp(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                        &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                            &raw mut (*this).base.base.base_code_assembler,
                            pattern,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                if_patternisfastregexp,
                GotoHint::None,
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(pattern_is_regexp),
                if_patternisslowregexp,
                next,
                BranchHint::None,
            );
            bind_2!(this, if_patternisfastregexp);
            let data = RegExpBuiltinsAssembler::load_regexp_data_from_object(
                this as *mut RegExpBuiltinsAssembler,
                <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                        &raw mut (*this).base.base.base_code_assembler,
                        pattern,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                offset_of!(JSRegExp, data) as i32,
            );
            let source =
                TNode::<UnionHeapNumberBigInt>::from_t_node_string(CodeStubAssembler::load_object_field_string(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_regexp_data(data),
                    offset_of!(RegExpData, original_source) as i32,
                ));
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(var_pattern, source);
            {
                rt::object!(
                    inner_next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        &raw mut (*this).base.base,
                        TNode::<Object>::from_t_node_js_any(flags),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_487_VALUE.p() }),
                    )),
                    inner_next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                    var_flags,
                    TNode::<UnionHeapNumberBigInt>::from_t_node_string(RegExpBuiltinsAssembler::flags_getter(
                        this as *mut RegExpBuiltinsAssembler,
                        context,
                        pattern,
                        true,
                    )),
                );
                CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, inner_next);
                bind_2!(this, inner_next);
            }
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, if_patternisslowregexp);
            TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                var_pattern,
                CodeStubAssembler::get_property(
                    &raw mut (*this).base.base,
                    context,
                    pattern,
                    Handle::<Name>::from_handle::<InternalizedString>(
                        FactoryBase::<Factory>::source_string::<Isolate>(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                ),
            );
            {
                rt::object!(
                    inner_next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        &raw mut (*this).base.base,
                        TNode::<Object>::from_t_node_js_any(flags),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_46_VALUE.p() }),
                    )),
                    inner_next,
                    GotoHint::None,
                );
                TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::assign(
                    var_flags,
                    CodeStubAssembler::get_property(
                        &raw mut (*this).base.base,
                        context,
                        pattern,
                        Handle::<Name>::from_handle::<InternalizedString>(FactoryBase::<Factory>::flags_string::<
                            Isolate,
                        >(Isolate::factory(
                            isolate,
                        )
                            as *mut FactoryBase<Factory>)),
                    ),
                );
                CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, inner_next);
                bind_2!(this, inner_next);
            }
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, next);
        }
        // Allocate.

        rt::object!(
            TypedCodeAssemblerVariable<JSRegExp>,
            var_regexp = TypedCodeAssemblerVariable::<JSRegExp>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_REGEXP as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        {
            rt::object!(
                allocate_jsregexp = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                allocate_generic = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::Deferred
                )
            );
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                    &raw mut (*this).base.base,
                    TNode::<UnionObject>::from_t_node_js_any(
                        TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_new_target),
                    ),
                    TNode::<UnionObject>::from_t_node_js_function(regexp_function),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_264_VALUE.p() }),
                )),
                allocate_jsregexp,
                allocate_generic,
                BranchHint::None,
            );
            bind_2!(this, allocate_jsregexp);
            let initial_map =
                <CodeAssemblerCheckedNode<UnionMapTheHole, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    UnionMapTheHole,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::load_js_function_prototype_or_initial_map(
                        &raw mut (*this).base.base,
                        regexp_function,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<JSRegExp>::assign(
                var_regexp,
                <CodeAssemblerCheckedNode<JSObject, true>>::to_js_regexp_t_node(&mut CodeAssembler::cast_t_node::<
                    JSObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::allocate_js_object_from_map(
                        &raw mut (*this).base.base,
                        initial_map,
                        optional::<TNode<HeapObject>>::from_nullopt_t(NULLOPT),
                        optional::<TNode<FixedArray>>::from_nullopt_t(NULLOPT),
                        <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                        SlackTrackingMode::NoSlackTracking,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, allocate_generic);
            {
                rt::object!(
                    constructor_assembler = ConstructorBuiltinsAssembler::construct(CodeAssembler::state(
                        &raw mut (*this).base.base.base_code_assembler
                    ))
                );
                TypedCodeAssemblerVariable::<JSRegExp>::assign(
                    var_regexp,
                    <CodeAssemblerCheckedNode<JSObject, true>>::to_js_regexp_t_node(&mut CodeAssembler::cast_t_node::<
                        JSObject,
                    >(
                        &raw mut (*this).base.base.base_code_assembler,
                        ConstructorBuiltinsAssembler::fast_new_object(
                            constructor_assembler,
                            context,
                            regexp_function,
                            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_receiver_t_node(
                                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                    &raw mut (*this).base.base.base_code_assembler,
                                    TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_new_target),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            }
            bind_2!(this, next);
        }
        // Clear data field, as a GC can be triggered before it is initialized with a
        // correct trusted pointer handle.
        CodeStubAssembler::clear_trusted_pointer_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_regexp(TypedCodeAssemblerVariable::<JSRegExp>::value(var_regexp)),
            offset_of!(JSRegExp, data) as i32,
        );
        let result = RegExpBuiltinsAssembler::regexp_initialize(
            this as *mut RegExpBuiltinsAssembler,
            context,
            TypedCodeAssemblerVariable::<JSRegExp>::value(var_regexp),
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(
                var_pattern,
            )),
            TNode::<Object>::from_t_node_js_any(TypedCodeAssemblerVariable::<UnionHeapNumberBigInt>::value(var_flags)),
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegExpBuiltinsAssembler::destroy(this as *mut RegExpBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_13,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::construct(this as *mut RegExpBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
    }
}

impl rt::Destroy for RegExpConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpConstructorAssembler) { RegExpConstructorAssembler::destroy(this) }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-regexp.prototype.compile
    /// RegExp.prototype.compile ( pattern, flags )
    pub unsafe fn RegExpPrototypeCompile(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
        rt::object!(assembler = RegExpPrototypeCompileAssembler::construct(state));
        CodeAssemblerState::set_initial_debug_information(
            state,
            c"RegExpPrototypeCompile".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1692,
        );
        CodeStubAssembler::emit_builtin_prolog(&raw mut (*assembler).base.base, builtin::RegExpPrototypeCompile);
        RegExpPrototypeCompileAssembler::generate_regexp_prototype_compile_impl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpPrototypeCompileAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl RegExpPrototypeCompileAssembler {
    pub unsafe fn generate_regexp_prototype_compile_impl(this: *mut Self) {
        let maybe_receiver = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Receiver,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1693_VALUE.p() }),
        );
        let maybe_pattern = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Pattern,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1581_VALUE.p() }),
        );
        let maybe_flags = Self::parameter::<Object>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Flags,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_572_VALUE.p() }),
        );
        let context = Self::parameter::<Context>(
            this,
            BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14::Context,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1579_VALUE.p() }),
        );
        // TODO(olivf): Since this is a legacy feature the hope is it is not heavily
        // relied upon. In case it turns out to be too performance critical we might
        // need to do something more clever here (e.g., a self-patching builtin) to
        // avoid the cost of a runtime call.
        CodeAssembler::call_runtime_object_function_id::<Smi, Object>(
            &raw mut (*this).base.base.base_code_assembler,
            FunctionId::IncrementUseCounter,
            TNode::<Object>::from_t_node_context(context),
            CodeAssembler::smi_constant_use_counter_feature(
                &raw mut (*this).base.base.base_code_assembler,
                UseCounterFeature::RegExpCompile,
            ),
        );
        CodeStubAssembler::throw_if_not_instance_type(
            &raw mut (*this).base.base,
            context,
            maybe_receiver,
            instance_types::JS_REG_EXP_TYPE,
            c"RegExp.prototype.compile".as_ptr(),
        );
        let receiver =
            <CodeAssemblerCheckedNode<Object, true>>::to_js_regexp_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            ));
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_flags = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(maybe_flags, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_pattern = TypedCodeAssemblerVariable::<Object>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(maybe_pattern, &raw mut (*this).base.base.base_code_assembler)
        );
        // Handle a JSRegExp pattern.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(maybe_pattern),
                )),
                next,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_regexp(
                    &raw mut (*this).base.base,
                    cast_4!(this, maybe_pattern),
                )),
                next,
                GotoHint::None,
            );
            // {maybe_flags} must be undefined in this case, otherwise throw.
            {
                rt::object!(
                    maybe_flags_is_undefined = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                        &raw mut (*this).base.base,
                        maybe_flags,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_64_VALUE.p() }),
                    )),
                    maybe_flags_is_undefined,
                    GotoHint::None,
                );
                CodeStubAssembler::throw_type_error(
                    &raw mut (*this).base.base,
                    context,
                    MessageTemplate::RegExpFlags,
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                bind_2!(this, maybe_flags_is_undefined);
            }
            let pattern = <CodeAssemblerCheckedNode<Object, true>>::to_js_regexp_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    maybe_pattern,
                    rt::EMPTY.as_ptr(),
                ),
            );
            let new_flags = RegExpBuiltinsAssembler::flags_getter(
                this as *mut RegExpBuiltinsAssembler,
                context,
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_regexp(pattern),
                true,
            );
            let data = RegExpBuiltinsAssembler::load_regexp_data_from_object(
                this as *mut RegExpBuiltinsAssembler,
                TNode::<HeapObject>::from_t_node_js_regexp(pattern),
                offset_of!(JSRegExp, data) as i32,
            );
            let new_pattern = TNode::<Object>::from_t_node_string(CodeStubAssembler::load_object_field_string(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_regexp_data(data),
                offset_of!(RegExpData, original_source) as i32,
            ));
            TypedCodeAssemblerVariable::<Object>::assign(var_flags, TNode::<Object>::from_t_node_string(new_flags));
            TypedCodeAssemblerVariable::<Object>::assign(var_pattern, new_pattern);
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, next);
            bind_2!(this, next);
        }
        let result = RegExpBuiltinsAssembler::regexp_initialize(
            this as *mut RegExpBuiltinsAssembler,
            context,
            receiver,
            TypedCodeAssemblerVariable::<Object>::value(var_pattern),
            TypedCodeAssemblerVariable::<Object>::value(var_flags),
        );
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, result);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegExpBuiltinsAssembler::destroy(this as *mut RegExpBuiltinsAssembler); }

    #[inline]
    pub unsafe fn parameter<T: Copy>(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_14,
        loc: SourceLocation,
    ) -> TNode<T>
    where
        CodeAssembler: Parameter<T>,
    {
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
        <CodeAssembler as Parameter<T>>::parameter(&raw mut (*this).base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::construct(this as *mut RegExpBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
    }
}

impl rt::Destroy for RegExpPrototypeCompileAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpPrototypeCompileAssembler) { RegExpPrototypeCompileAssembler::destroy(this) }
}

impl RegExpBuiltinsAssembler {
    /// Fast-path implementation for flag checks on an unmodified JSRegExp instance.
    pub unsafe fn fast_flag_getter(this: *mut Self, regexp: TNode<JSRegExp>, flag: JSRegExpFlag) -> TNode<BoolT> {
        let flags = <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::load_object_field(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_js_regexp(regexp),
                offset_of!(JSRegExp, flags) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mask = CodeAssembler::smi_constant_js_regexp_flag(&raw mut (*this).base.base_code_assembler, flag);
        CodeAssembler::reinterpret_cast::<BoolT>(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::smi_to_int32(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::smi_shr(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::smi_and(this as *mut CodeStubAssembler, flags, mask),
                    count_trailing_zeros_i32(flag as i32) as i32,
                ),
            )
            .to_node_ptr(),
        )
    }

    pub unsafe fn advance_string_index(
        this: *mut Self,
        string: TNode<String>,
        index: TNodeNumber,
        is_unicode: TNode<BoolT>,
        is_fastpath: bool,
    ) -> TNodeNumber {
        // Default to last_index + 1.
        // TODO(pwong): Consider using TrySmiAdd for the fast path to reduce generated
        // code.
        let index_plus_one = CodeStubAssembler::number_inc(this as *mut CodeStubAssembler, index);
        rt::object!(
            TypedCodeAssemblerVariableHeapNumber,
            var_result = TypedCodeAssemblerVariableHeapNumber::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NUMBER as u8 },
            >(index_plus_one, &raw mut (*this).base.base_code_assembler)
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
            CodeStubAssembler::fast_check(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_is_positive_smi(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::from_t_node_number(index_plus_one),
                ),
            );
        }
        rt::object!(
            if_isunicode = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(is_unicode),
            out,
            GotoHint::None,
        );
        // Keep this unconditional (even on the fast path) just to be safe.
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_positive_smi(
                this as *mut CodeStubAssembler,
                TNode::<Object>::from_t_node_number(index_plus_one),
            )),
            if_isunicode,
            out,
            BranchHint::True,
        );
        bind!(this, if_isunicode);
        let string_length = CodeAssembler::unsigned_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::load_string_length_as_word(
                this as *mut CodeStubAssembler,
                string,
            )),
        );
        let untagged_plus_one = CodeAssembler::unsigned_word_t(
            &raw mut (*this).base.base_code_assembler,
            TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                this as *mut CodeStubAssembler,
                CodeAssemblerCheckedNodeNumber::to_smi_t_node(
                    &mut CodeAssembler::cast_t_node::<Union<Smi, HeapNumber>>(
                        &raw mut (*this).base.base_code_assembler,
                        index_plus_one,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            )),
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(untagged_plus_one),
                TNode::<WordT>::from_t_node_uint_ptr_t(string_length),
            )),
            out,
            GotoHint::Fallthrough,
        );
        let lead = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::string_char_code_at(
            this as *mut CodeStubAssembler,
            string,
            CodeAssembler::unsigned_word_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(CodeStubAssembler::smi_untag(
                    this as *mut CodeStubAssembler,
                    CodeAssemblerCheckedNodeNumber::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                        Union<Smi, HeapNumber>,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        index,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            ),
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    lead,
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0xFC00),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0xD800,
                )),
            )),
            out,
            GotoHint::Label,
        );
        let trail = TNode::<Int32T>::from_t_node_uint16_t(CodeStubAssembler::string_char_code_at(
            this as *mut CodeStubAssembler,
            string,
            untagged_plus_one,
        ));
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::word32_and(
                    &raw mut (*this).base.base_code_assembler,
                    trail,
                    CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0xFC00),
                )),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0xDC00,
                )),
            )),
            out,
            GotoHint::None,
        );
        // At a surrogate pair, return index + 2.
        let index_plus_two = CodeStubAssembler::number_inc(this as *mut CodeStubAssembler, index_plus_one);
        TypedCodeAssemblerVariableHeapNumber::assign(var_result, index_plus_two);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        TypedCodeAssemblerVariableHeapNumber::value(var_result)
    }
}

impl RegExpMatchAllAssembler {
    /// https://tc39.es/ecma262/#sec-createregexpstringiterator
    /// create_regexp_string_iterator ( R, S, global, fullUnicode )
    pub unsafe fn create_regexp_string_iterator(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        regexp: TNode<UnionHeapNumberBigInt>,
        string: TNode<String>,
        global: TNode<BoolT>,
        full_unicode: TNode<BoolT>,
    ) -> TNode<UnionHeapNumberBigInt> {
        let map = <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                TNode::<Context>::from_t_node_native_context(native_context),
                ContextField::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // 4. Let iterator be ObjectCreate(%RegExpStringIteratorPrototype%, «
        // [[IteratingRegExp]], [[IteratedString]], [[Global]], [[Unicode]],
        // [[Done]] »).
        let iterator = CodeStubAssembler::allocate_i32(
            &raw mut (*this).base.base,
            size_of::<JSRegExpStringIterator>() as i32,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(&raw mut (*this).base.base, iterator, map);
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, base.elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        // 5. Set iterator.[[IteratingRegExp]] to R.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            UnionHeapNumberBigInt,
            { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 },
        >(
            &raw mut (*this).base.base, iterator, offset_of!(JSRegExpStringIterator, iterating_reg_exp) as i32, regexp
        );
        // 6. Set iterator.[[IteratedString]] to S.
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<String, { MACHINE_REPRESENTATION_OF_VALUE_2 as u8 }>(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, iterated_string) as i32,
            string,
        );
        // 7. Set iterator.[[Global]] to global.
        // 8. Set iterator.[[Unicode]] to fullUnicode.
        // 9. Set iterator.[[Done]] to false.
        let global_flag = CodeAssembler::word32_shl(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::reinterpret_cast::<Int32T>(
                &raw mut (*this).base.base.base_code_assembler,
                global.to_node_ptr(),
            ),
            CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, BIT_FIELD_SHIFT_1),
        );
        let unicode_flag = CodeAssembler::word32_shl(
            &raw mut (*this).base.base.base_code_assembler,
            CodeAssembler::reinterpret_cast::<Int32T>(
                &raw mut (*this).base.base.base_code_assembler,
                full_unicode.to_node_ptr(),
            ),
            CodeAssembler::int32_constant(&raw mut (*this).base.base.base_code_assembler, BIT_FIELD_SHIFT_2),
        );
        let iterator_flags =
            CodeAssembler::word32_or(&raw mut (*this).base.base.base_code_assembler, global_flag, unicode_flag);
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, flags) as i32,
            CodeStubAssembler::smi_from_int32(&raw mut (*this).base.base, iterator_flags),
        );
        <CodeAssemblerCheckedNode<HeapObject, true>>::to_js_any_t_node(&mut CodeAssembler::cast_t_node::<HeapObject>(
            &raw mut (*this).base.base.base_code_assembler,
            iterator,
            rt::EMPTY.as_ptr(),
        ))
    }
}

impl RegExpBuiltinsAssembler {
    /// Generates the fast path for @@split. {regexp} is an unmodified, non-sticky
    /// JSRegExp, {string} is a String, and {limit} is a Smi.
    pub unsafe fn regexp_prototype_split_body(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        string: TNode<String>,
        limit: TNode<Smi>,
    ) -> TNode<JSArray> {
        let int_limit = CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, limit);
        let elements_kind = ElementsKind::PACKED_ELEMENTS;
        rt::object!(
            TypedCodeAssemblerVariable<JSArray>,
            var_result = TypedCodeAssemblerVariable::<JSArray>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_JS_ARRAY as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            done_no_result_vector = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base_code_assembler,
                var_result as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            return_empty_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Exception handling is necessary to free any allocated memory.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Allocate the results vector. Allocate space for exactly one result,
        // forcing the engine to return after each match. This is necessary due to
        // the specialized advance_string_index logic below.
        let data = Self::load_regexp_data_from_object(
            this,
            TNode::<HeapObject>::from_t_node_js_regexp(regexp),
            offset_of!(JSRegExp, data) as i32,
        );
        // Only an unlimited split is cacheable, since the cached array holds every
        // part. v8_flags.regexp_results_cache is a mksnapshot-time constant here, so
        // it is checked in ResultsCache::{Lookup,Enter} instead.
        let is_cacheable = CodeAssembler::word32_and_bool_t(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::smi_equal(
                this as *mut CodeStubAssembler,
                limit,
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, Smi::MAX_VALUE),
            ),
            CodeStubAssembler::is_internalized_string(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::from_t_node_string(string),
            ),
        );
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(is_cacheable),
                next,
                GotoHint::None,
            );
            Self::try_regexp_split_cache_lookup(this, context, regexp, data, string, var_result, done_no_result_vector);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, next);
            bind!(this, next);
        }
        let capture_count = Self::load_capture_count(this, data);
        let register_count_per_match = Self::registers_for_capture_count(this, capture_count);
        let mut result_offsets_vector = TNode::<RawPtrT>::new();
        let mut result_offsets_vector_is_dynamic = TNode::<BoolT>::new();
        let mut t = Self::load_or_allocate_regexp_result_vector(this, register_count_per_match);
        TupleBoolT::assign_pair(
            &mut tie::<*mut TNode<RawPtrT>, *mut TNode<BoolT>>(
                &raw mut result_offsets_vector,
                &raw mut result_offsets_vector_is_dynamic,
            ),
            &raw mut t,
        );
        let result_offsets_vector_length =
            CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, register_count_per_match);
        {
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            // If the limit is zero, return an empty array.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    limit,
                    Self::smi_zero(this),
                )),
                return_empty_array,
                GotoHint::None,
            );
            let string_length = CodeStubAssembler::load_string_length_as_smi(this as *mut CodeStubAssembler, string);
            // If passed the empty {string}, return either an empty array or a singleton
            // array depending on whether the {regexp} matches.
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    if_stringisempty = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::Deferred
                    )
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                        this as *mut CodeStubAssembler,
                        string_length,
                        Self::smi_zero(this),
                    )),
                    if_stringisempty,
                    next,
                    BranchHint::False,
                );
                bind!(this, if_stringisempty);
                {
                    let num_matches = CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                        &raw mut (*this).base.base_code_assembler,
                        Self::regexp_exec_internal(
                            this,
                            context,
                            regexp,
                            data,
                            string,
                            TNodeNumber::from_t_node_smi(Self::smi_zero(this)),
                            result_offsets_vector,
                            result_offsets_vector_length,
                        ),
                    );
                    rt::object!(
                        if_matched = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        if_not_matched = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    CodeAssembler::branch_integral_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(num_matches),
                            TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                                &raw mut (*this).base.base_code_assembler,
                                0,
                            )),
                        )),
                        if_not_matched,
                        if_matched,
                        BranchHint::None,
                    );
                    bind!(this, if_matched);
                    let last_match_info = <CodeAssemblerCheckedNode<Object, true>>::to_regexp_match_info_t_node(
                        &mut CodeAssembler::cast_t_node::<Object>(
                            &raw mut (*this).base.base_code_assembler,
                            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                                &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                                context,
                                ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    Self::initialize_match_info_from_registers(
                        this,
                        context,
                        last_match_info,
                        register_count_per_match,
                        string,
                        result_offsets_vector,
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, return_empty_array);
                    bind!(this, if_not_matched);
                    let length = CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 1);
                    let capacity = CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1);
                    let allocation_site = optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT);
                    let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
                        this as *mut CodeStubAssembler,
                        elements_kind,
                        <CodeAssemblerCheckedNode<Context, true>>::to_native_context_t_node(
                            &mut CodeAssembler::cast_t_node::<Context>(
                                &raw mut (*this).base.base_code_assembler,
                                context,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    );
                    TypedCodeAssemblerVariable::<JSArray>::assign(
                        var_result,
                        CodeStubAssembler::allocate_js_array_int_ptr_t_allocation_site(
                            this as *mut CodeStubAssembler,
                            elements_kind,
                            array_map,
                            capacity,
                            length,
                            allocation_site,
                            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                        ),
                    );
                    let fixed_array = <CodeAssemblerCheckedNode<FixedArrayBase, true>>::to_fixed_array_t_node(
                        &mut CodeAssembler::cast_t_node::<FixedArrayBase>(
                            &raw mut (*this).base.base_code_assembler,
                            CodeStubAssembler::load_elements(
                                this as *mut CodeStubAssembler,
                                TNode::<JSObject>::from_t_node_js_array(TypedCodeAssemblerVariable::<JSArray>::value(
                                    var_result,
                                )),
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    CodeStubAssembler::unsafe_store_fixed_array_element_object(
                        this as *mut CodeStubAssembler,
                        fixed_array,
                        0,
                        TNode::<Object>::from_t_node_string(string),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
                }
                bind!(this, next);
            }
            // Loop preparations.

            rt::object!(
                array = GrowableFixedArray::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
            );
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                var_last_matched_until =
                    TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
                    >(Self::smi_zero(this), &raw mut (*this).base.base_code_assembler)
            );
            rt::object!(
                TypedCodeAssemblerVariable<Smi>,
                var_next_search_from =
                    TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
                    >(Self::smi_zero(this), &raw mut (*this).base.base_code_assembler)
            );
            // Whether the loop wrote LastMatchInfo. Only then may a hit replay it.
            rt::object!(
                TypedCodeAssemblerVariable<BoolT>,
                var_did_match = TypedCodeAssemblerVariable::<BoolT>::construct_with_initial_value::<
                    { PHI_MACHINE_REPRESENTATION_OF as u8 },
                >(
                    CodeAssembler::int32_false_constant(&raw mut (*this).base.base_code_assembler),
                    &raw mut (*this).base.base_code_assembler
                )
            );
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[
                            GrowableFixedArray::var_array(array) as *mut CodeAssemblerVariable,
                            GrowableFixedArray::var_length(array) as *mut CodeAssemblerVariable,
                            GrowableFixedArray::var_capacity(array) as *mut CodeAssemblerVariable,
                            var_last_matched_until as *mut CodeAssemblerVariable,
                            var_next_search_from as *mut CodeAssemblerVariable,
                            var_did_match as *mut CodeAssemblerVariable
                        ] as *const [*mut CodeAssemblerVariable; 6]
                            as *const *mut CodeAssemblerVariable,
                        __size: 6
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                push_suffix_and_out = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                out = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                out_cacheable = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
            bind!(this, loop_);
            let next_search_from = TypedCodeAssemblerVariable::<Smi>::value(var_next_search_from);
            let last_matched_until = TypedCodeAssemblerVariable::<Smi>::value(var_last_matched_until);
            // We're done if we've reached the end of the string.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    next_search_from,
                    string_length,
                )),
                push_suffix_and_out,
                GotoHint::None,
            );
            // Search for the given {regexp}.

            let num_matches = CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                &raw mut (*this).base.base_code_assembler,
                Self::regexp_exec_internal(
                    this,
                    context,
                    regexp,
                    data,
                    string,
                    TNodeNumber::from_t_node_smi(next_search_from),
                    result_offsets_vector,
                    result_offsets_vector_length,
                ),
            );
            // We're done if no match was found.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(num_matches),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                push_suffix_and_out,
                GotoHint::None,
            );
            let match_from_int32 = CodeAssembler::unchecked_cast::<Int32T>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::load_machine_type_with_offset(
                    &raw mut (*this).base.base_code_assembler,
                    MachineType::Int32(),
                    result_offsets_vector.to_node_ptr(),
                    CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0).to_node_ptr(),
                ),
            );
            let match_from = CodeStubAssembler::smi_from_int32(this as *mut CodeStubAssembler, match_from_int32);
            // We're also done if the match is at the end of the string.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    this as *mut CodeStubAssembler,
                    match_from,
                    string_length,
                )),
                push_suffix_and_out,
                GotoHint::None,
            );
            // Set the LastMatchInfo.
            // TODO(jgruber): We could elide all but the last of these. BUT this is
            // tricky due to how we omit any match at the end of the string, which
            // makes it hard to tell if we're at the 'last match except for
            // empty-match-at-end-of-string'.
            let mut match_info = <CodeAssemblerCheckedNode<Object, true>>::to_regexp_match_info_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base_code_assembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                        &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                        context,
                        ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            match_info = Self::initialize_match_info_from_registers(
                this,
                context,
                match_info,
                register_count_per_match,
                string,
                result_offsets_vector,
            );
            TypedCodeAssemblerVariable::<BoolT>::assign(
                var_did_match,
                CodeAssembler::int32_true_constant(&raw mut (*this).base.base_code_assembler),
            );
            let match_to = CodeStubAssembler::load_array_element_regexp_match_info(
                this as *mut CodeStubAssembler,
                match_info,
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 1),
                0,
            );
            // Advance index and continue if the match is empty.
            {
                rt::object!(
                    next = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                        this as *mut CodeStubAssembler,
                        match_to,
                        next_search_from,
                    )),
                    next,
                    GotoHint::None,
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                        this as *mut CodeStubAssembler,
                        match_to,
                        last_matched_until,
                    )),
                    next,
                    GotoHint::None,
                );
                let is_unicode = CodeAssembler::word32_or_bool_t(
                    &raw mut (*this).base.base_code_assembler,
                    Self::fast_flag_getter(this, regexp, JSRegExpFlag::Unicode),
                    Self::fast_flag_getter(this, regexp, JSRegExpFlag::UnicodeSets),
                );
                let new_next_search_from = Self::advance_string_index(
                    this,
                    string,
                    TNodeNumber::from_t_node_smi(next_search_from),
                    is_unicode,
                    true,
                );
                TypedCodeAssemblerVariable::<Smi>::assign(
                    var_next_search_from,
                    CodeAssemblerCheckedNodeNumber::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                        Union<Smi, HeapNumber>,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        new_next_search_from,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
                bind!(this, next);
            }
            // A valid match was found, add the new substring to the array.
            let from = last_matched_until;
            let to = match_from;
            GrowableFixedArray::push(
                array,
                CodeAssembler::call_builtin_t_node_object::<String, Smi, Smi, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::SubString,
                    TNode::<Object>::from_t_node_context(context),
                    string,
                    from,
                    to,
                ),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(GrowableFixedArray::length(array)),
                    TNode::<WordT>::from_t_node_int_ptr_t(int_limit),
                )),
                out,
                GotoHint::None,
            );
            // Add all captures to the array.
            {
                let int_num_registers =
                    CodeStubAssembler::positive_smi_untag(this as *mut CodeStubAssembler, register_count_per_match);
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_reg = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(
                        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 2),
                        &raw mut (*this).base.base_code_assembler
                    )
                );
                rt::object!(
                    nested_loop = CodeAssemblerLabel::construct_with_vars(
                        &raw mut (*this).base.base_code_assembler,
                        initializer_list::<*mut CodeAssemblerVariable> {
                            __begin: &[
                                GrowableFixedArray::var_array(array) as *mut CodeAssemblerVariable,
                                GrowableFixedArray::var_length(array) as *mut CodeAssemblerVariable,
                                GrowableFixedArray::var_capacity(array) as *mut CodeAssemblerVariable,
                                var_reg as *mut CodeAssemblerVariable
                            ] as *const [*mut CodeAssemblerVariable; 4]
                                as *const *mut CodeAssemblerVariable,
                            __size: 4
                        },
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    nested_loop_out = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_reg)),
                        TNode::<WordT>::from_t_node_int_ptr_t(int_num_registers),
                    )),
                    nested_loop,
                    nested_loop_out,
                    BranchHint::None,
                );
                bind!(this, nested_loop);
                {
                    let reg = TypedCodeAssemblerVariable::<IntPtrT>::value(var_reg);
                    let from = CodeStubAssembler::load_array_element_regexp_match_info(
                        this as *mut CodeStubAssembler,
                        match_info,
                        reg,
                        0,
                    );
                    let to = CodeStubAssembler::load_array_element_regexp_match_info(
                        this as *mut CodeStubAssembler,
                        match_info,
                        reg,
                        1 * TAGGED_SIZE,
                    );
                    rt::object!(
                        select_capture = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        select_undefined = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        store_value = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        TypedCodeAssemblerVariable<Object>,
                        var_value = TypedCodeAssemblerVariable::<Object>::construct::<
                            { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
                        >(&raw mut (*this).base.base_code_assembler)
                    );
                    CodeAssembler::branch_integral_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                            this as *mut CodeStubAssembler,
                            to,
                            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, -1),
                        )),
                        select_undefined,
                        select_capture,
                        BranchHint::None,
                    );
                    bind!(this, select_capture);
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_value,
                        CodeAssembler::call_builtin_t_node_object::<String, Smi, Smi, Object>(
                            &raw mut (*this).base.base_code_assembler,
                            builtin::SubString,
                            TNode::<Object>::from_t_node_context(context),
                            string,
                            from,
                            to,
                        ),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, store_value);
                    bind!(this, select_undefined);
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_value,
                        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, store_value);
                    bind!(this, store_value);
                    GrowableFixedArray::push(array, TypedCodeAssemblerVariable::<Object>::value(var_value));
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(GrowableFixedArray::length(array)),
                            TNode::<WordT>::from_t_node_int_ptr_t(int_limit),
                        )),
                        out,
                        GotoHint::None,
                    );
                    let new_reg = CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base_code_assembler,
                        reg,
                        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 2),
                    );
                    TypedCodeAssemblerVariable::<IntPtrT>::assign(var_reg, new_reg);
                    CodeAssembler::branch_integral_t(
                        &raw mut (*this).base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                            &raw mut (*this).base.base_code_assembler,
                            TNode::<WordT>::from_t_node_int_ptr_t(new_reg),
                            TNode::<WordT>::from_t_node_int_ptr_t(int_num_registers),
                        )),
                        nested_loop,
                        nested_loop_out,
                        BranchHint::None,
                    );
                }
                bind!(this, nested_loop_out);
            }
            TypedCodeAssemblerVariable::<Smi>::assign(var_last_matched_until, match_to);
            TypedCodeAssemblerVariable::<Smi>::assign(var_next_search_from, match_to);
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, loop_);
            bind!(this, push_suffix_and_out);
            let from = TypedCodeAssemblerVariable::<Smi>::value(var_last_matched_until);
            let to = string_length;
            GrowableFixedArray::push(
                array,
                CodeAssembler::call_builtin_t_node_object::<String, Smi, Smi, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::SubString,
                    TNode::<Object>::from_t_node_context(context),
                    string,
                    from,
                    to,
                ),
            );
            CodeAssembler::branch_integral_t(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(is_cacheable),
                out_cacheable,
                out,
                BranchHint::None,
            );
            // Only reached when the split ran to the end of the subject. A split cut
            // short by {limit} exits through {out} and must not be cached.
            bind!(this, out_cacheable);
            TypedCodeAssemblerVariable::<JSArray>::assign(var_result, GrowableFixedArray::to_js_array(array, context));
            // Snapshot rather than reconstruct which match was the last one: the
            // final match may contribute no element, e.g. one at the end of the
            // subject.
            let last_match_cache = Self::snapshot_last_match_info(
                this,
                context,
                TypedCodeAssemblerVariable::<BoolT>::value(var_did_match),
            );
            let function = CodeAssembler::external_constant(
                &raw mut (*this).base.base_code_assembler,
                ExternalReference::re_split_cache_enter(),
            );
            let isolate_ptr = CodeAssembler::external_constant(
                &raw mut (*this).base.base_code_assembler,
                ExternalReference::isolate_address(),
            );
            CodeAssembler::call_c_function_machine_type_pair_node::<
                ExternalReference,
                String,
                JSRegExp,
                JSArray,
                FixedArray,
            >(
                &raw mut (*this).base.base_code_assembler,
                function.to_node_ptr(),
                optional::<MachineType>::from_v(MachineType::AnyTagged()),
                make_pair::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
                make_pair::<MachineType, TNode<String>>(MachineType::AnyTagged(), string),
                make_pair::<MachineType, TNode<JSRegExp>>(MachineType::AnyTagged(), regexp),
                make_pair::<MachineType, TNode<JSArray>>(
                    MachineType::AnyTagged(),
                    TypedCodeAssemblerVariable::<JSArray>::value(var_result),
                ),
                make_pair::<MachineType, TNode<FixedArray>>(MachineType::AnyTagged(), last_match_cache),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, out);
            TypedCodeAssemblerVariable::<JSArray>::assign(var_result, GrowableFixedArray::to_js_array(array, context));
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
            bind!(this, return_empty_array);
            let length = Self::smi_zero(this);
            let capacity = Self::int_ptr_zero(this);
            let allocation_site = optional::<TNode<AllocationSite>>::from_nullopt_t(NULLOPT);
            let array_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
                this as *mut CodeStubAssembler,
                elements_kind,
                <CodeAssemblerCheckedNode<Context, true>>::to_native_context_t_node(&mut CodeAssembler::cast_t_node::<
                    Context,
                >(
                    &raw mut (*this).base.base_code_assembler,
                    context,
                    rt::EMPTY.as_ptr(),
                )),
            );
            TypedCodeAssemblerVariable::<JSArray>::assign(
                var_result,
                CodeStubAssembler::allocate_js_array_int_ptr_t_allocation_site(
                    this as *mut CodeStubAssembler,
                    elements_kind,
                    array_map,
                    capacity,
                    length,
                    allocation_site,
                    <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done);
        }
        bind!(this, if_exception);
        Self::free_regexp_result_vector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, done);
        Self::free_regexp_result_vector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, done_no_result_vector);
        bind!(this, done_no_result_vector);
        TypedCodeAssemblerVariable::<JSArray>::value(var_result)
    }

    pub unsafe fn regexp_exec_internal_batched(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        subject: TNode<String>,
        data: TNode<RegExpData>,
        merge_vars: *const ZoneVector<*mut CodeAssemblerVariable>,
        once_per_batch: *mut function_91,
        once_per_match: *mut function_101,
    ) -> TNode<IntPtrT> {
        // This calls into irregexp and loops over the returned result. Roughly:
        //
        // max_matches = .. that fit into the given offsets array;
        // num_matches_in_batch = max_matches;
        // index = 0;
        // while (num_matches_in_batch == max_matches) {
        //   num_matches_in_batch = ExecInternal(..., index);
        //   for (i = 0; i < num_matches_in_batch; i++) {
        //     .. handle match i
        //   }
        //   index = MaybeAdvanceZeroLength(last_end_index)
        // }

        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        // Exception handling is necessary to free any allocated memory.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_exception = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            if_exception = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        // Determine the number of result slots we want and allocate them.
        let register_count_per_match = Self::registers_for_capture_count(this, Self::load_capture_count(this, data));
        // TODO(jgruber): Consider a different length selection that considers the
        // register count per match and can go higher than the current static offsets
        // size. Could be helpful for patterns that 1. have many captures and 2.
        // match many times in the given string.
        let result_offsets_vector_length = CodeStubAssembler::smi_max(
            this as *mut CodeStubAssembler,
            register_count_per_match,
            CodeAssembler::smi_constant_i32(
                &raw mut (*this).base.base_code_assembler,
                Isolate::JS_REGEXP_STATIC_OFFSETS_VECTOR_SIZE,
            ),
        );
        let mut result_offsets_vector = TNode::<RawPtrT>::new();
        let mut result_offsets_vector_is_dynamic = TNode::<BoolT>::new();
        let mut t = Self::load_or_allocate_regexp_result_vector(this, result_offsets_vector_length);
        TupleBoolT::assign_pair(
            &mut tie::<*mut TNode<RawPtrT>, *mut TNode<BoolT>>(
                &raw mut result_offsets_vector,
                &raw mut result_offsets_vector_is_dynamic,
            ),
            &raw mut t,
        );
        let is_unicode = CodeAssembler::word32_or_bool_t(
            &raw mut (*this).base.base_code_assembler,
            Self::fast_flag_getter(this, regexp, JSRegExpFlag::Unicode),
            Self::fast_flag_getter(this, regexp, JSRegExpFlag::UnicodeSets),
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_last_match_offsets_vector = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_start_of_last_match = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Int32T>,
            var_last_index = TypedCodeAssemblerVariable::<Int32T>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF as u8 },
            >(
                CodeAssembler::int32_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        Self::fast_store_last_index(
            this,
            regexp,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
        );
        let max_matches_in_batch = CodeAssembler::int_ptr_div(
            &raw mut (*this).base.base_code_assembler,
            CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, result_offsets_vector_length),
            CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, register_count_per_match),
        );
        // Initialize such that we always enter the loop initially:
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_num_matches_in_batch = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(max_matches_in_batch, &raw mut (*this).base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_num_matches = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        // Loop over multiple batch executions:
        let mut outer_loop_merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[
                    var_num_matches_in_batch as *mut CodeAssemblerVariable,
                    var_num_matches as *mut CodeAssemblerVariable,
                    var_last_index as *mut CodeAssemblerVariable,
                    var_start_of_last_match as *mut CodeAssemblerVariable,
                    var_last_match_offsets_vector as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 5]
                    as *const *mut CodeAssemblerVariable,
                __size: 5,
            },
            CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
        );
        ZoneVector::<*mut CodeAssemblerVariable>::insert_ptr(
            &raw mut outer_loop_merge_vars,
            ZoneVector::<*mut CodeAssemblerVariable>::end(&raw mut outer_loop_merge_vars),
            ZoneVector::<*mut CodeAssemblerVariable>::begin_const(merge_vars),
            ZoneVector::<*mut CodeAssemblerVariable>::end_const(merge_vars),
        );
        rt::object!(
            outer_loop = CodeAssemblerLabel::construct_with_merged_variables(
                &raw mut (*this).base.base_code_assembler,
                &raw const outer_loop_merge_vars,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            outer_loop_exit = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, outer_loop);
        bind!(this, outer_loop);
        {
            // Loop condition:
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_less_than(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                        var_num_matches_in_batch,
                    )),
                    TNode::<WordT>::from_t_node_int_ptr_t(max_matches_in_batch),
                )),
                outer_loop_exit,
                GotoHint::None,
            );
            rt::object!(
                handler = ScopedExceptionHandler::construct_code_assembler_label(
                    &raw mut (*this).base.base_code_assembler,
                    if_exception,
                    var_exception
                )
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_num_matches_in_batch,
                CodeAssembler::unchecked_cast_t_node::<UintPtrT, IntPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    Self::regexp_exec_internal(
                        this,
                        context,
                        regexp,
                        data,
                        subject,
                        TNodeNumber::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                            this as *mut CodeStubAssembler,
                            TypedCodeAssemblerVariable::<Int32T>::value(var_last_index),
                        )),
                        result_offsets_vector,
                        CodeStubAssembler::smi_to_int32(this as *mut CodeStubAssembler, result_offsets_vector_length),
                    ),
                ),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                        var_num_matches_in_batch,
                    )),
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        0,
                    )),
                )),
                outer_loop_exit,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_num_matches,
                CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches_in_batch),
                ),
            );
            // At least one match was found. Construct the result array.
            //
            // Loop over the current batch of results:
            {
                function_91::call(
                    once_per_batch,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches_in_batch),
                );
                let register_count_per_match_intptr =
                    CodeStubAssembler::smi_untag(this as *mut CodeStubAssembler, register_count_per_match);
                let mut inner_loop_merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[
                            var_last_index as *mut CodeAssemblerVariable,
                            var_start_of_last_match as *mut CodeAssemblerVariable,
                            var_last_match_offsets_vector as *mut CodeAssemblerVariable,
                        ] as *const [*mut CodeAssemblerVariable; 3]
                            as *const *mut CodeAssemblerVariable,
                        __size: 3,
                    },
                    CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
                );
                ZoneVector::<*mut CodeAssemblerVariable>::insert_ptr(
                    &raw mut inner_loop_merge_vars,
                    ZoneVector::<*mut CodeAssemblerVariable>::end(&raw mut inner_loop_merge_vars),
                    ZoneVector::<*mut CodeAssemblerVariable>::begin_const(merge_vars),
                    ZoneVector::<*mut CodeAssemblerVariable>::end_const(merge_vars),
                );
                // Has to be IntPtrT for build_fast_loop.
                let inner_loop_start = CodeAssembler::unchecked_cast_t_node::<RawPtrT, IntPtrT>(
                    &raw mut (*this).base.base_code_assembler,
                    result_offsets_vector,
                );
                let inner_loop_increment = CodeAssembler::word_shl(
                    &raw mut (*this).base.base_code_assembler,
                    register_count_per_match_intptr,
                    TNode::<IntegralT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                        &raw mut (*this).base.base_code_assembler,
                        INT32_SIZE_LOG2 as isize,
                    )),
                );
                let inner_loop_end = CodeAssembler::int_ptr_add(
                    &raw mut (*this).base.base_code_assembler,
                    inner_loop_start,
                    CodeAssembler::int_ptr_mul(
                        &raw mut (*this).base.base_code_assembler,
                        inner_loop_increment,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches_in_batch),
                    ),
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_inner_loop_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(&raw mut (*this).base.base_code_assembler)
                );
                {
                    rt::temp!(t_2, function_91);
                    function_91::construct::<RegExpExecInternalBatchedClosure>(
                        t_2.p(),
                        RegExpExecInternalBatchedClosure {
                            this_: this,
                            once_per_match,
                            var_last_match_offsets_vector,
                            var_start_of_last_match,
                            var_last_index,
                        },
                    );
                    CodeStubAssembler::build_fast_loop_code_assembler_variable_typed_code_assembler_variable_t_node::<
                        IntPtrT,
                    >(
                        this as *mut CodeStubAssembler,
                        &raw const inner_loop_merge_vars,
                        var_inner_loop_index,
                        inner_loop_start,
                        inner_loop_end,
                        t_2.live(),
                        inner_loop_increment,
                        CodeStubAssembler::LOOP_UNROLLING,
                        IndexAdvanceMode::Post,
                        IndexAdvanceDirection::Up,
                    );
                }
            }
            CodeAssembler::goto_if(
                &raw mut (*this).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::word32_not_equal(
                    &raw mut (*this).base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(
                        var_start_of_last_match,
                    )),
                    TNode::<Word32T>::from_t_node_int32_t(TypedCodeAssemblerVariable::<Int32T>::value(var_last_index)),
                )),
                outer_loop,
                GotoHint::Label,
            );
            // For zero-length matches we need to run advance_string_index.
            TypedCodeAssemblerVariable::<Int32T>::assign(
                var_last_index,
                CodeStubAssembler::smi_to_int32(
                    this as *mut CodeStubAssembler,
                    CodeAssemblerCheckedNodeNumber::to_smi_t_node(&mut CodeAssembler::cast_t_node::<
                        Union<Smi, HeapNumber>,
                    >(
                        &raw mut (*this).base.base_code_assembler,
                        Self::advance_string_index(
                            this,
                            subject,
                            TNodeNumber::from_t_node_smi(CodeStubAssembler::smi_from_int32(
                                this as *mut CodeStubAssembler,
                                TypedCodeAssemblerVariable::<Int32T>::value(var_last_index),
                            )),
                            is_unicode,
                            true,
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, outer_loop);
        }
        bind!(this, outer_loop_exit);
        // If there were no matches, just return.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches)),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            out,
            GotoHint::None,
        );
        // Otherwise initialize the last match info and the result JSArray.
        let last_match_info =
            <CodeAssemblerCheckedNode<Object, true>>::to_regexp_match_info_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base_torque_generated_exported_macros_assembler,
                    context,
                    ContextField::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        Self::initialize_match_info_from_registers(
            this,
            context,
            last_match_info,
            register_count_per_match,
            subject,
            TNode::<RawPtrT>::from_t_node_int_ptr_t(TypedCodeAssemblerVariable::<IntPtrT>::value(
                var_last_match_offsets_vector,
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, if_exception);
        Self::free_regexp_result_vector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::call_runtime_object_function_id_2::<Object>(
            &raw mut (*this).base.base_code_assembler,
            FunctionId::ReThrow,
            TNode::<Object>::from_t_node_context(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::unreachable(&raw mut (*this).base.base_code_assembler);
        bind!(this, out);
        Self::free_regexp_result_vector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpExecInternalBatchedClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub once_per_match: *mut function_101,
    pub var_last_match_offsets_vector: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub var_start_of_last_match: *mut TypedCodeAssemblerVariable<Int32T>,
    pub var_last_index: *mut TypedCodeAssemblerVariable<Int32T>,
}

impl RegExpExecInternalBatchedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, current_match_offsets_vector: TNode<IntPtrT>) {
        let start = CodeAssembler::unchecked_cast::<Int32T>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*(*this).this_).base.base_code_assembler,
                MachineType::Int32(),
                current_match_offsets_vector.to_node_ptr(),
                CodeAssembler::int_ptr_constant(&raw mut (*(*this).this_).base.base_code_assembler, 0).to_node_ptr(),
            ),
        );
        let end = CodeAssembler::unchecked_cast::<Int32T>(
            &raw mut (*(*this).this_).base.base_code_assembler,
            CodeAssembler::load_machine_type_with_offset(
                &raw mut (*(*this).this_).base.base_code_assembler,
                MachineType::Int32(),
                current_match_offsets_vector.to_node_ptr(),
                CodeAssembler::int_ptr_constant(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    INT32_SIZE as isize,
                )
                .to_node_ptr(),
            ),
        );
        function_101::call_2(
            (*this).once_per_match,
            CodeAssembler::unchecked_cast_t_node::<IntPtrT, RawPtrT>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                current_match_offsets_vector,
            ),
            start,
            end,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            (*this).var_last_match_offsets_vector,
            current_match_offsets_vector,
        );
        TypedCodeAssemblerVariable::<Int32T>::assign((*this).var_start_of_last_match, start);
        TypedCodeAssemblerVariable::<Int32T>::assign((*this).var_last_index, end);
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for RegExpExecInternalBatchedClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, current_match_offsets_vector: TNode<IntPtrT>) {
        RegExpExecInternalBatchedClosure::call(this, current_match_offsets_vector)
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn regexp_match_global(
        this: *mut Self,
        mut context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        mut subject: TNode<String>,
        data: TNode<RegExpData>,
    ) -> TNodeNullJSArray {
        rt::object!(
            TypedCodeAssemblerVariableJSArray,
            var_result = TypedCodeAssemblerVariableJSArray::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_NULL as u8 },
            >(
                TNodeNullJSArray::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                    this as *mut CodeStubAssembler
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            out = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            array = GrowableFixedArray::construct(CodeAssembler::state(&raw mut (*this).base.base_code_assembler))
        );
        let merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[
                    GrowableFixedArray::var_array(array) as *mut CodeAssemblerVariable,
                    GrowableFixedArray::var_length(array) as *mut CodeAssemblerVariable,
                    GrowableFixedArray::var_capacity(array) as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 3]
                    as *const *mut CodeAssemblerVariable,
                __size: 3,
            },
            CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
        );
        let num_matches: TNode<IntPtrT> = {
            rt::temp!(t, function_91);
            rt::temp!(t_2, function_101);
            Self::regexp_exec_internal_batched(
                this,
                context,
                regexp,
                subject,
                data,
                &raw const merge_vars,
                {
                    function_91::construct::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2>(
                        t.p(),
                        RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2 { array, this_: this },
                    );
                    t.live()
                },
                {
                    function_101::construct::<RegExpBuiltinsAssemblerRegExpMatchGlobalClosure>(
                        t_2.p(),
                        RegExpBuiltinsAssemblerRegExpMatchGlobalClosure {
                            this_: this,
                            context: &raw mut context,
                            subject: &raw mut subject,
                            array,
                        },
                    );
                    t_2.live()
                },
            )
        };
        // No matches, return null.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int_ptr_equal(
                &raw mut (*this).base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(num_matches),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(
                    &raw mut (*this).base.base_code_assembler,
                    0,
                )),
            )),
            out,
            GotoHint::None,
        );
        // Otherwise create the JSArray.
        TypedCodeAssemblerVariableJSArray::assign(
            var_result,
            TNodeNullJSArray::from_t_node_js_array(GrowableFixedArray::to_js_array(array, context)),
        );
        CodeAssembler::goto(&raw mut (*this).base.base_code_assembler, out);
        bind!(this, out);
        TypedCodeAssemblerVariableJSArray::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2 {
    pub array: *mut GrowableFixedArray,
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, num_matches_in_batch: TNode<IntPtrT>) {
        GrowableFixedArray::reserve(
            (*this).array,
            CodeAssembler::unchecked_cast_t_node::<IntPtrT, IntPtrT>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssembler::int_ptr_add(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    GrowableFixedArray::length((*this).array),
                    num_matches_in_batch,
                ),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpMatchGlobalClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: *mut TNode<Context>,
    pub subject: *mut TNode<String>,
    pub array: *mut GrowableFixedArray,
}

impl RegExpBuiltinsAssemblerRegExpMatchGlobalClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        match_offsets: TNode<RawPtrT>,
        match_start: TNode<Int32T>,
        match_end: TNode<Int32T>,
    ) {
        let start = CodeStubAssembler::smi_from_int32((*this).this_ as *mut CodeStubAssembler, match_start);
        let end = CodeStubAssembler::smi_from_int32((*this).this_ as *mut CodeStubAssembler, match_end);
        // TODO(jgruber): Consider inlining this or at least reducing the number
        // of redundant checks.
        let matched_string =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*(*this).this_).base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_object::<String, Smi, Smi, Object>(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    builtin::SubString,
                    TNode::<Object>::from_t_node_context(*(*this).context),
                    *(*this).subject,
                    start,
                    end,
                ),
                rt::EMPTY.as_ptr(),
            ));
        GrowableFixedArray::push((*this).array, TNode::<Object>::from_t_node_string(matched_string));
    }
}

impl builtins_array_gen::Call<TNode<IntPtrT>, ()> for RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, num_matches_in_batch: TNode<IntPtrT>) {
        RegExpBuiltinsAssemblerRegExpMatchGlobalClosure_2::call(this, num_matches_in_batch)
    }
}

impl builtins_collections_gen::Call<TNode<RawPtrT>, TNode<Int32T>, TNode<Int32T>>
    for RegExpBuiltinsAssemblerRegExpMatchGlobalClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        match_offsets: TNode<RawPtrT>,
        match_start: TNode<Int32T>,
        match_end: TNode<Int32T>,
    ) {
        RegExpBuiltinsAssemblerRegExpMatchGlobalClosure::call(this, match_offsets, match_start, match_end)
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn append_string_slice(
        this: *mut Self,
        context: TNode<Context>,
        to_string: TNode<String>,
        from_string: TNode<String>,
        slice_start: TNode<Smi>,
        slice_end: TNode<Smi>,
    ) -> TNode<String> {
        // TODO(jgruber): Consider inlining this.
        let slice =
            <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base_code_assembler,
                CodeAssembler::call_builtin_t_node_object::<String, Smi, Smi, Object>(
                    &raw mut (*this).base.base_code_assembler,
                    builtin::SubString,
                    TNode::<Object>::from_t_node_context(context),
                    from_string,
                    slice_start,
                    slice_end,
                ),
                rt::EMPTY.as_ptr(),
            ));
        <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base_code_assembler,
            CodeAssembler::call_builtin::<String, String, Object>(
                &raw mut (*this).base.base_code_assembler,
                builtin::StringAdd_NoMapCheck,
                TNode::<Object>::from_t_node_context(context),
                to_string,
                slice,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn regexp_replace_global_simple_string(
        this: *mut Self,
        mut context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        mut subject: TNode<String>,
        data: TNode<RegExpData>,
        mut replace_string: TNode<String>,
    ) -> TNode<String> {
        // The replace_string is 'simple' if it doesn't contain a '$' character.
        let mut replace_string_length =
            CodeStubAssembler::load_string_length_as_smi(this as *mut CodeStubAssembler, replace_string);
        rt::object!(
            TypedCodeAssemblerVariable<String>,
            var_result = TypedCodeAssemblerVariable::<String>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_STRING as u8 },
            >(
                TNode::<String>::from_t_node_internalized_string_read_only(CodeStubAssembler::empty_string_constant(
                    this as *mut CodeStubAssembler
                )),
                &raw mut (*this).base.base_code_assembler
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Smi>,
            var_last_match_end = TypedCodeAssemblerVariable::<Smi>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_SMI as u8 },
            >(
                CodeAssembler::smi_constant_i32(&raw mut (*this).base.base_code_assembler, 0),
                &raw mut (*this).base.base_code_assembler
            )
        );
        let merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::with_list(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin: &[var_result as *mut CodeAssemblerVariable, var_last_match_end as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size: 2,
            },
            CodeAssembler::zone(&raw const (*this).base.base_code_assembler),
        );
        {
            rt::temp!(t, function_91);
            rt::temp!(t_2, function_101);
            Self::regexp_exec_internal_batched(
                this,
                context,
                regexp,
                subject,
                data,
                &raw const merge_vars,
                {
                    function_91::construct::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2>(
                        t.p(),
                        RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2 { _empty: 0 },
                    );
                    t.live()
                },
                {
                    function_101::construct::<RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure>(
                        t_2.p(),
                        RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure {
                            this_: this,
                            var_result,
                            context: &raw mut context,
                            subject: &raw mut subject,
                            var_last_match_end,
                            replace_string_length: &raw mut replace_string_length,
                            replace_string: &raw mut replace_string,
                        },
                    );
                    t_2.live()
                },
            );
        }
        TypedCodeAssemblerVariable::<String>::assign(
            var_result,
            Self::append_string_slice(
                this,
                context,
                TypedCodeAssemblerVariable::<String>::value(var_result),
                subject,
                TypedCodeAssemblerVariable::<Smi>::value(var_last_match_end),
                CodeStubAssembler::load_string_length_as_smi(this as *mut CodeStubAssembler, subject),
            ),
        );
        TypedCodeAssemblerVariable::<String>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure {
    pub this_: *mut RegExpBuiltinsAssembler,
    /// Append the slice between this and the previous match.
    pub var_result: *mut TypedCodeAssemblerVariable<String>,
    pub context: *mut TNode<Context>,
    pub subject: *mut TNode<String>,
    pub var_last_match_end: *mut TypedCodeAssemblerVariable<Smi>,
    pub replace_string_length: *mut TNode<Smi>,
    pub replace_string: *mut TNode<String>,
}

impl RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        match_offsets: TNode<RawPtrT>,
        match_start: TNode<Int32T>,
        match_end: TNode<Int32T>,
    ) {
        let start = CodeStubAssembler::smi_from_int32((*this).this_ as *mut CodeStubAssembler, match_start);
        let end = CodeStubAssembler::smi_from_int32((*this).this_ as *mut CodeStubAssembler, match_end);
        // Append the slice between this and the previous match.
        TypedCodeAssemblerVariable::<String>::assign(
            (*this).var_result,
            RegExpBuiltinsAssembler::append_string_slice(
                (*this).this_,
                *(*this).context,
                TypedCodeAssemblerVariable::<String>::value((*this).var_result),
                *(*this).subject,
                TypedCodeAssemblerVariable::<Smi>::value((*this).var_last_match_end),
                start,
            ),
        );
        // Append the replace_string.
        {
            rt::object!(
                next = CodeAssemblerLabel::construct(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if(
                &raw mut (*(*this).this_).base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::smi_equal(
                    (*this).this_ as *mut CodeStubAssembler,
                    *(*this).replace_string_length,
                    CodeAssembler::smi_constant_i32(&raw mut (*(*this).this_).base.base_code_assembler, 0),
                )),
                next,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<String>::assign(
                (*this).var_result,
                <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*(*this).this_).base.base_code_assembler,
                    CodeAssembler::call_builtin::<String, String, Object>(
                        &raw mut (*(*this).this_).base.base_code_assembler,
                        builtin::StringAdd_NoMapCheck,
                        TNode::<Object>::from_t_node_context(*(*this).context),
                        TypedCodeAssemblerVariable::<String>::value((*this).var_result),
                        *(*this).replace_string,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*(*this).this_).base.base_code_assembler, next);
            bind_4!(this, next);
        }
        TypedCodeAssemblerVariable::<Smi>::assign((*this).var_last_match_end, end);
    }
}

impl builtins_collections_gen::Call<TNode<RawPtrT>, TNode<Int32T>, TNode<Int32T>>
    for RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        match_offsets: TNode<RawPtrT>,
        match_start: TNode<Int32T>,
        match_end: TNode<Int32T>,
    ) {
        RegExpBuiltinsAssemblerRegExpReplaceGlobalSimpleStringClosure::call(this, match_offsets, match_start, match_end)
    }
}
