// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-regexp-gen.cc, src/builtins/builtins-regexp-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_internal::{TagRange, kNullTrustedPointerHandle};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{__Cr_function_7c2b3, __Cr_function_fn_0e5cf, __Cr_function_fn_dc6de};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_TNode_RawPtrT_TNode_BoolT};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple_19fe, tuple_9a6d};
use crate::src::base::bit_field::{base_kShift_41d33, base_kShift_e82a8};
use crate::src::base::flags::Flags;
use crate::src::base::vector::base_Vector_02473;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    Builtin_RegExpConstructor_InterfaceDescriptor, Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_RegExpPrototypeCompile_InterfaceDescriptor,
    Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_05468, __Cr_source_location___impl_value_074de,
    __Cr_source_location___impl_value_0c9c5, __Cr_source_location___impl_value_1a440,
    __Cr_source_location___impl_value_1d79d, __Cr_source_location___impl_value_28fa4,
    __Cr_source_location___impl_value_2bce0, __Cr_source_location___impl_value_30af8,
    __Cr_source_location___impl_value_32580, __Cr_source_location___impl_value_37ded,
    __Cr_source_location___impl_value_41992, __Cr_source_location___impl_value_423c9,
    __Cr_source_location___impl_value_4b40a, __Cr_source_location___impl_value_507b9,
    __Cr_source_location___impl_value_5eb75, __Cr_source_location___impl_value_679f1,
    __Cr_source_location___impl_value_6b36d, __Cr_source_location___impl_value_7f54b,
    __Cr_source_location___impl_value_81656, __Cr_source_location___impl_value_882b2,
    __Cr_source_location___impl_value_956ea, __Cr_source_location___impl_value_965bd,
    __Cr_source_location___impl_value_a5119, __Cr_source_location___impl_value_adb93,
    __Cr_source_location___impl_value_afc6c, __Cr_source_location___impl_value_ceb80,
    __Cr_source_location___impl_value_d1a57, __Cr_source_location___impl_value_d28c1,
    __Cr_source_location___impl_value_d7134, __Cr_source_location___impl_value_ea17a,
    __Cr_source_location___impl_value_f475f,
};
use crate::src::builtins::copies::lib::tuple::{tie_TNode_RawPtrT_TNode_BoolT, tie_d015};
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_FixedArray, PhiMachineRepresentationOf_FixedArrayBase,
    PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_JSArray, PhiMachineRepresentationOf_JSRegExp,
    PhiMachineRepresentationOf_RegExpMatchInfo, PhiMachineRepresentationOf_Smi,
    PhiMachineRepresentationOf_Union_Null_JSArray,
};
use crate::src::builtins::growable_fixed_array_gen::GrowableFixedArray;
use crate::src::codegen::code_stub_assembler::{
    CodeStubAssembler, PrototypeCheckAssembler, PrototypeCheckAssembler_DescriptorIndexNameValue,
    ToDirectStringAssembler, code_stub_assembler_allocation_flag, code_stub_assembler_index_advance_direction,
    code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{RegExpExecAtomDescriptor, RegExpExecAtomDescriptor_ParameterIndices};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf, PhiMachineRepresentationOf_JSAny,
    PhiMachineRepresentationOf_Number, PhiMachineRepresentationOf_Object, PhiMachineRepresentationOf_RawPtrT,
    PhiMachineRepresentationOf_String_, PhiMachineRepresentationOf_UintPtrT, RawPtrT, TNode, TNode_Number,
    TNode_Union_Null_JSArray, TrustedPointerHandleT, Uint16T, Uint32T, Uint8T, UintPtrT, Word32T, WordT,
    internal_MachineRepresentationOf_01265, internal_value_39b55, internal_value_ba666,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::common::globals::{
    branch_hint, goto_hint, kBitsPerByte, kBitsPerByteLog2, kCharSize, kInt32Size, kTaggedSize, kUInt32Size, kUInt8Size,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    CodeAssembler_CheckedNode_Number_1, CodeAssembler_CheckedNode_Union_SeqOneByteString_String__1,
    ScopedExceptionHandler, TypedCodeAssemblerVariable, TypedCodeAssemblerVariable_Number,
    TypedCodeAssemblerVariable_Union_Null_JSArray, check_bounds,
};
use crate::src::copies::base::bits::CountTrailingZeros_i32_32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::Counters;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::elements_kind::{ElementsKind, PACKED_ELEMENTS, UINT16_ELEMENTS, UINT8_ELEMENTS};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_regexp::{
    AtomRegExpData, IrRegExpData, JSRegExp, JSRegExpResult, JSRegExpResultIndices, JSRegExpResultWithIndices,
    JSRegExp_Flag, RegExpData, reg_exp_data_type,
};
use crate::src::objects::js_regexp_string_iterator::JSRegExpStringIterator;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Null, Oddball, Undefined};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SeqOneByteString, String_, String__Encoding};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{
    JSAny, MaybeObject, Union_JSReceiver_Map_Tuple2_TheHole, Union_Smi_Object_aab6, internal_Union_e13b5,
};
use crate::src::regexp::regexp::{RegExp, ResultsCache};
use crate::src::roots::roots::root_index;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::code_entrypoint_tag::kRegExpEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::kCodeTrustedPointerTag;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

impl Generate {
    /// Tail calls the regular expression interpreter.
    /// static
    pub unsafe fn RegExpInterpreterTrampoline(masm: *mut MacroAssembler) {
        let interpreter_code_entry = ExternalReference::re_match_for_call_from_js();
        MacroAssembler::Jump_ExternalReference_ref(masm, &raw const interpreter_code_entry);
    }

    /// Tail calls the experimental regular expression engine.
    /// static
    pub unsafe fn RegExpExperimentalTrampoline(masm: *mut MacroAssembler) {
        let interpreter_code_entry = ExternalReference::re_experimental_match_for_call_from_js();
        MacroAssembler::Jump_ExternalReference_ref(masm, &raw const interpreter_code_entry);
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn SmiZero(this: *mut Self) -> TNode<Smi> {
        CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0)
    }

    pub unsafe fn IntPtrZero(this: *mut Self) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)
    }

    // -----------------------------------------------------------------------------
    // ES6 section 21.2 RegExp Objects

    /// Allocate either a JSRegExpResult or a JSRegExpResultWithIndices (depending
    /// on has_indices) with the given length (the number of captures, including
    /// the match itself), index (the index where the match starts), and input
    /// string.
    pub unsafe fn AllocateRegExpResult(
        this: *mut Self,
        context: TNode<Context>,
        length: TNode<Smi>,
        index: TNode<Smi>,
        input: TNode<String_>,
        regexp: TNode<JSRegExp>,
        last_index: TNode_Number,
        has_indices: TNode<BoolT>,
        elements_out: *mut TNode<FixedArray>,
    ) -> TNode<JSRegExpResult> {
        // Allocate.

        rt::local!(result_has_indices, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            result_has_indices,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _result_has_indices = rt::guard(result_has_indices);
        rt::local!(allocated, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(allocated, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _allocated = rt::guard(allocated);
        let elements_kind = PACKED_ELEMENTS;
        let no_gc_site = __Cr_optional_15d95::<TNode<AllocationSite>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        let length_intptr = CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, length);
        // Note: The returned `var_elements` may be in young large object space, but
        // `var_array` is guaranteed to be in new space so we could skip write
        // barriers below.
        rt::local!(var_array, TypedCodeAssemblerVariable<JSArray>);
        TypedCodeAssemblerVariable::<JSArray>::ctor::<{ PhiMachineRepresentationOf_JSArray }>(
            var_array,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_array = rt::guard(var_array);
        rt::local!(var_elements, TypedCodeAssemblerVariable<FixedArrayBase>);
        TypedCodeAssemblerVariable::<FixedArrayBase>::ctor::<{ PhiMachineRepresentationOf_FixedArrayBase }>(
            var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(var_elements);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(has_indices),
            result_has_indices,
            goto_hint::kFallthrough,
        );
        let map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(CodeStubAssembler::LoadNativeContext(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                Context::REGEXP_RESULT_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut t_2 = CodeStubAssembler::AllocateUninitializedJSArrayWithElements(
            this as *mut CodeStubAssembler,
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            JSRegExpResult::kSize,
        );
        tuple_9a6d::op_assign_TNode_JSArray_f0d8(&mut tie_d015(var_array, var_elements), &raw mut t_2);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, allocated);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, result_has_indices);
        let map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(CodeStubAssembler::LoadNativeContext(
                    this as *mut CodeStubAssembler,
                    context,
                )),
                Context::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mut t_4 = CodeStubAssembler::AllocateUninitializedJSArrayWithElements(
            this as *mut CodeStubAssembler,
            elements_kind,
            map,
            length,
            no_gc_site,
            length_intptr,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            JSRegExpResultWithIndices::kSize,
        );
        tuple_9a6d::op_assign_TNode_JSArray_f0d8(&mut tie_d015(var_array, var_elements), &raw mut t_4);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, allocated);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, allocated);
        // Finish result initialization.

        let result = CodeAssembler::UncheckedCast::<JSArray, JSRegExpResult>(
            &raw mut (*this).base.base_CodeAssembler,
            TypedCodeAssemblerVariable::<JSArray>::value(var_array),
        );
        // Load undefined value once here to avoid multiple LoadRoots.
        let undefined_value = CodeAssembler::UncheckedCast::<Object, Oddball>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::LoadRoot(&raw mut (*this).base.base_CodeAssembler, root_index::kUndefinedValue),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
            JSRegExpResult::kIndexOffset,
            index,
        );
        // TODO(jgruber,turbofan): Could skip barrier but the MemoryOptimizer
        // complains.
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
            JSRegExpResult::kInputOffset,
            TNode::<Object>::new_T::<String_>(input),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Oddball, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
            JSRegExpResult::kGroupsOffset,
            undefined_value,
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
            JSRegExpResult::kRegexpInputOffset,
            TNode::<Object>::new_T::<String_>(input),
        );
        // If non-smi last_index then store an SmiZero instead.
        let last_index_smi: TNode<Smi> = {
            rt::temp!(t_5, __Cr_function_7c2b3<TNode<Smi>>);
            rt::temp!(t_6, __Cr_function_7c2b3<TNode<Smi>>);
            CodeStubAssembler::Select::<Smi, { PhiMachineRepresentationOf_Smi }>(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<MaybeObject>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(last_index),
                ),
                {
                    __Cr_function_7c2b3::<TNode<Smi>>::__Cr_ctor_Lambda_void_Lambda_647_093f0(
                        t_5.p(),
                        RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122 { this_: this, last_index },
                    );
                    t_5.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<Smi>>::__Cr_ctor_Lambda_void_Lambda_647_986c0(
                        t_6.p(),
                        RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123 { this_: this },
                    );
                    t_6.live()
                },
                branch_hint::kNone,
            )
        };
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
            JSRegExpResult::kRegexpLastIndexOffset,
            last_index_smi,
        );
        rt::local!(finish_initialization, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            finish_initialization,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _finish_initialization = rt::guard(finish_initialization);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(has_indices),
            finish_initialization,
            goto_hint::kLabel,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Oddball, { internal_value_39b55 }>(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
            JSRegExpResultWithIndices::kIndicesOffset,
            undefined_value,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, finish_initialization);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, finish_initialization);
        // Finish elements initialization.

        CodeStubAssembler::FillFixedArrayWithValue_IntPtrT_TNode_FixedArrayBase(
            this as *mut CodeStubAssembler,
            elements_kind,
            TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
            Self::IntPtrZero(this),
            length_intptr,
            root_index::kUndefinedValue,
        );
        if !elements_out.is_null() {
            *elements_out =
                <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                    FixedArrayBase,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<FixedArrayBase>::value(var_elements),
                    rt::EMPTY.as_ptr(),
                ));
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub last_index: TNode_Number,
}

impl RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_122 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CodeAssembler_CheckedNode_Number_1 {
        CodeAssembler::Cast_T::<internal_Union_e13b5<Smi, HeapNumber>>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            (*this).last_index,
            rt::EMPTY.as_ptr(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123 {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssembler_AllocateRegExpResult_Lambda_123 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> { RegExpBuiltinsAssembler::SmiZero((*this).this_) }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn FastLoadLastIndexBeforeSmiCheck(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<Object> {
        // Load the in-object field.
        CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
            RegExpBuiltinsAssembler_FastLoadLastIndexBeforeSmiCheck_field_offset,
        )
    }
}

/// Load the in-object field.
pub const RegExpBuiltinsAssembler_FastLoadLastIndexBeforeSmiCheck_field_offset: i32 = JSRegExp::kLastIndexOffset;

impl RegExpBuiltinsAssembler {
    pub unsafe fn SlowLoadLastIndex(this: *mut Self, context: TNode<Context>, regexp: TNode<JSAny>) -> TNode<JSAny> {
        CodeStubAssembler::GetProperty(
            this as *mut CodeStubAssembler,
            context,
            regexp,
            Handle::<Name>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_lastIndex_string_c2485(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler))
                    as *mut FactoryBase<Factory>,
            )),
        )
    }

    /// The fast-path of StoreLastIndex when regexp is guaranteed to be an unmodified
    /// JSRegExp instance.
    pub unsafe fn FastStoreLastIndex(this: *mut Self, regexp: TNode<JSRegExp>, value: TNode<Smi>) {
        // Store the in-object field.
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
            RegExpBuiltinsAssembler_FastStoreLastIndex_field_offset,
            value,
        );
    }
}

/// Store the in-object field.
pub const RegExpBuiltinsAssembler_FastStoreLastIndex_field_offset: i32 = JSRegExp::kLastIndexOffset;

impl RegExpBuiltinsAssembler {
    pub unsafe fn SlowStoreLastIndex(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSAny>,
        value: TNode<Object>,
    ) {
        let name =
            TNode::<String_>::new_T::<InternalizedString>(CodeAssembler::HeapConstantNoHole::<InternalizedString>(
                &raw mut (*this).base.base_CodeAssembler,
                FactoryBase::<Factory>::internal_lastIndex_string_c2485(Isolate::factory(CodeAssembler::isolate(
                    &raw const (*this).base.base_CodeAssembler,
                ))
                    as *mut FactoryBase<Factory>),
            ));
        CodeStubAssembler::SetPropertyStrict(
            this as *mut CodeStubAssembler,
            context,
            regexp,
            TNode::<Object>::new_T::<String_>(name),
            value,
        );
    }

    pub unsafe fn LoadRegExpDataFromObject(
        this: *mut Self,
        object: TNode<HeapObject>,
        offset: i32,
    ) -> TNode<RegExpData> {
        CodeStubAssembler::LoadTrustedPointerFromObject_7_7(this as *mut CodeStubAssembler, object, offset)
    }

    /// On a hit, sets {var_result} to a fresh array over the cached parts and jumps
    /// to {if_found}. On a miss, falls through. Mirrors ResultsCache::Lookup.
    pub unsafe fn TryRegExpSplitCacheLookup(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        data: TNode<RegExpData>,
        mut string: TNode<String_>,
        var_result: *mut TypedCodeAssemblerVariable<JSArray>,
        if_found: *mut CodeAssemblerLabel,
    ) {
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _miss = rt::guard(miss);
        let mut cache =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::LoadRoot(&raw mut (*this).base.base_CodeAssembler, root_index::kRegExpSplitCache),
                rt::EMPTY.as_ptr(),
            ));
        // The cache is allocated on the first Enter; until then there is nothing to
        // probe.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<FixedArray>(cache),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<FixedArray>>(
                    CodeStubAssembler::EmptyFixedArrayConstant(this as *mut CodeStubAssembler),
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_37ded.p() }),
            )),
            miss,
            goto_hint::kNone,
        );
        let mut key_pattern = CodeStubAssembler::LoadObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<RegExpData>(data),
            offset_of!(RegExpData, wrapper_) as i32,
        );
        let hash = CodeAssembler::Signed(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::LoadNameHashAssumeComputed(
                    this as *mut CodeStubAssembler,
                    TNode::<Name>::new_T::<String_>(string),
                )),
            )),
        );
        let kSizeMask = ResultsCache::kRegExpSplitResultsCacheSize - 1;
        let kSlotsPerEntry = ResultsCache::kArrayEntriesPerCacheEntry;
        let first_index = CodeAssembler::WordAnd_TNode_IntPtrT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::WordAnd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                hash,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kSizeMask as isize),
            ),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base_CodeAssembler,
                !(ResultsCache::kArrayEntriesPerCacheEntry - 1) as isize,
            ),
        );
        // Read as part of the probe, so a later eviction cannot be observed.
        rt::local!(var_elements, TypedCodeAssemblerVariable<FixedArray>);
        TypedCodeAssemblerVariable::<FixedArray>::ctor::<{ PhiMachineRepresentationOf_FixedArray }>(
            var_elements,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_elements = rt::guard(var_elements);
        rt::local!(var_last_match_cache, TypedCodeAssemblerVariable<FixedArray>);
        TypedCodeAssemblerVariable::<FixedArray>::ctor::<{ PhiMachineRepresentationOf_FixedArray }>(
            var_last_match_cache,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_match_cache = rt::guard(var_last_match_cache);
        rt::local!(found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            found,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[
                    var_elements as *mut CodeAssemblerVariable,
                    var_last_match_cache as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found = rt::guard(found);
        let probe = RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda {
            this_: this,
            cache: &raw mut cache,
            string: &raw mut string,
            key_pattern: &raw mut key_pattern,
            var_elements,
            var_last_match_cache,
            found,
        };
        rt::local!(try_second, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_second,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_second = rt::guard(try_second);
        RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda::call(&raw const probe, first_index, try_second);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_second);
        RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda::call(
            &raw const probe,
            CodeAssembler::WordAnd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    first_index,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kSlotsPerEntry as isize),
                ),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kSizeMask as isize),
            ),
            miss,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, found);
        Self::ReplayLastMatchInfo(
            this,
            context,
            string,
            TypedCodeAssemblerVariable::<FixedArray>::value(var_last_match_cache),
        );
        // Enter made the elements copy-on-write, so the result can share them: a
        // write copies the backing store instead of clobbering the entry.
        let elements = TypedCodeAssemblerVariable::<FixedArray>::value(var_elements);
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
            this as *mut CodeStubAssembler,
            PACKED_ELEMENTS,
            CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context),
        );
        TypedCodeAssemblerVariable::<JSArray>::op_assign(
            var_result,
            CodeStubAssembler::AllocateJSArray_TNode_Map(
                this as *mut CodeStubAssembler,
                array_map,
                TNode::<FixedArrayBase>::new_T::<FixedArray>(elements),
                CodeStubAssembler::SmiTag(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::LoadFixedArrayBaseLength(
                        this as *mut CodeStubAssembler,
                        TNode::<FixedArrayBase>::new_T::<FixedArray>(elements),
                    ),
                ),
                __Cr_optional_15d95::<TNode<AllocationSite>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                JSArray::kHeaderSize,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_found);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, miss);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub cache: *mut TNode<FixedArray>,
    pub string: *mut TNode<String_>,
    pub key_pattern: *mut TNode<Object>,
    pub var_elements: *mut TypedCodeAssemblerVariable<FixedArray>,
    pub var_last_match_cache: *mut TypedCodeAssemblerVariable<FixedArray>,
    pub found: *mut CodeAssemblerLabel,
}

impl RegExpBuiltinsAssembler_TryRegExpSplitCacheLookup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>, if_no_match: *mut CodeAssemblerLabel) {
        let key_string = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).cache,
            index,
            ResultsCache::kStringOffset * kTaggedSize,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(key_string),
                TNode::<Union_Smi_Object_aab6>::new_T::<String_>(*(*this).string),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ea17a.p() }),
            )),
            if_no_match,
            goto_hint::kNone,
        );
        let pattern = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            *(*this).cache,
            index,
            ResultsCache::kPatternOffset * kTaggedSize,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                (*this).this_ as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(pattern),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(*(*this).key_pattern),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1a440.p() }),
            )),
            if_no_match,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<FixedArray>::op_assign(
            (*this).var_elements,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                    (*this).this_ as *mut CodeStubAssembler,
                    *(*this).cache,
                    index,
                    ResultsCache::kArrayOffset * kTaggedSize,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<FixedArray>::op_assign(
            (*this).var_last_match_cache,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                    (*this).this_ as *mut CodeStubAssembler,
                    *(*this).cache,
                    index,
                    ResultsCache::kLastMatchOffset * kTaggedSize,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, (*this).found);
    }
}

impl RegExpBuiltinsAssembler {
    /// Restores LastMatchInfo from a SnapshotLastMatchInfo result. An empty
    /// snapshot means the split loop never matched, so LastMatchInfo is left alone.
    pub unsafe fn ReplayLastMatchInfo(
        this: *mut Self,
        context: TNode<Context>,
        subject: TNode<String_>,
        last_match_cache: TNode<FixedArray>,
    ) {
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        let register_count = CodeStubAssembler::LoadFixedArrayBaseLength(
            this as *mut CodeStubAssembler,
            TNode::<FixedArrayBase>::new_T::<FixedArray>(last_match_cache),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(register_count),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            done,
            goto_hint::kNone,
        );
        let mut match_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_RegExpMatchInfo(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        match_info = Self::PrepareMatchInfo(
            this,
            context,
            match_info,
            CodeStubAssembler::SmiTag(this as *mut CodeStubAssembler, register_count),
            subject,
        );
        // Both sides hold the capture offsets as Smis.
        CodeStubAssembler::CopyRange_Smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(match_info),
            <TaggedArrayBase<RegExpMatchInfo, Smi>>::internal_OffsetOfElementAt_i32_afcaa(0),
            TNode::<HeapObject>::new_T::<FixedArray>(last_match_cache),
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(0),
            register_count,
            UPDATE_WRITE_BARRIER,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
    }

    /// Records the match LastMatchInfo currently holds, for a later hit to replay.
    /// Returns the empty array if the split loop never matched.
    pub unsafe fn SnapshotLastMatchInfo(
        this: *mut Self,
        context: TNode<Context>,
        did_match: TNode<BoolT>,
    ) -> TNode<FixedArray> {
        rt::local!(var_result, TypedCodeAssemblerVariable<FixedArray>);
        TypedCodeAssemblerVariable::<FixedArray>::ctor_T::<{ PhiMachineRepresentationOf_FixedArray }>(
            var_result,
            TNode::<FixedArray>::new_T::<ReadOnly<FixedArray>>(CodeStubAssembler::EmptyFixedArrayConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            done,
            &raw mut (*this).base.base_CodeAssembler,
            var_result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(did_match),
            done,
            goto_hint::kNone,
        );
        let match_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_RegExpMatchInfo(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let register_count = CodeStubAssembler::PositiveSmiUntag(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::LoadObjectField_Smi(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<RegExpMatchInfo>(match_info),
                offset_of!(RegExpMatchInfo, number_of_capture_registers_) as i32,
            ),
        );
        let snapshot =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::AllocateFixedArray_IntPtrT(
                    this as *mut CodeStubAssembler,
                    PACKED_ELEMENTS,
                    register_count,
                    <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                    __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Both sides hold the capture offsets as Smis.
        CodeStubAssembler::CopyRange_Smi(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<FixedArray>(snapshot),
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(0),
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(match_info),
            <TaggedArrayBase<RegExpMatchInfo, Smi>>::internal_OffsetOfElementAt_i32_afcaa(0),
            register_count,
            UPDATE_WRITE_BARRIER,
        );
        TypedCodeAssemblerVariable::<FixedArray>::op_assign(var_result, snapshot);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        TypedCodeAssemblerVariable::<FixedArray>::value(var_result)
    }

    pub unsafe fn LoadCaptureCount(this: *mut Self, data: TNode<RegExpData>) -> TNode<Smi> {
        rt::temp!(t_1, __Cr_function_7c2b3<TNode<Smi>>);
        rt::temp!(t_2, __Cr_function_7c2b3<TNode<Smi>>);
        CodeStubAssembler::Select::<Smi, { PhiMachineRepresentationOf_Smi }>(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadObjectField_Smi(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpData>(data),
                    offset_of!(RegExpData, type_tag_) as i32,
                ),
                CodeAssembler::compiler_SmiConstant_T_668_e27d9(
                    &raw mut (*this).base.base_CodeAssembler,
                    reg_exp_data_type::ATOM,
                ),
            ),
            {
                __Cr_function_7c2b3::<TNode<Smi>>::__Cr_ctor_Lambda_void_Lambda_647_5c8cc(
                    t_1.p(),
                    RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309 { this_: this },
                );
                t_1.live()
            },
            {
                __Cr_function_7c2b3::<TNode<Smi>>::__Cr_ctor_Lambda_void_Lambda_647_54ad1(
                    t_2.p(),
                    RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310 { this_: this, data },
                );
                t_2.live()
            },
            branch_hint::kNone,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309 {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_309 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, JSRegExp::kAtomCaptureCount)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub data: TNode<RegExpData>,
}

impl RegExpBuiltinsAssembler_LoadCaptureCount_Lambda_310 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeStubAssembler::LoadObjectField_Smi(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<RegExpData>((*this).data),
            offset_of!(IrRegExpData, capture_count_) as i32,
        )
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn RegistersForCaptureCount(this: *mut Self, capture_count: TNode<Smi>) -> TNode<Smi> {
        // See also: JSRegExp::RegistersForCaptureCount.
        CodeStubAssembler::SmiShl(
            this as *mut CodeStubAssembler,
            CodeStubAssembler::SmiAdd(
                this as *mut CodeStubAssembler,
                capture_count,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            ),
            1,
        )
    }

    pub unsafe fn ConstructNewResultFromMatchInfo(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        match_info: TNode<RegExpMatchInfo>,
        string: TNode<String_>,
        last_index: TNode_Number,
    ) -> TNode<JSRegExpResult> {
        rt::local!(named_captures, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            named_captures,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _named_captures = rt::guard(named_captures);
        rt::local!(maybe_build_indices, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            maybe_build_indices,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_build_indices = rt::guard(maybe_build_indices);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        let num_indices = CodeStubAssembler::PositiveSmiUntag(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpMatchInfo>(match_info),
                    offset_of!(RegExpMatchInfo, number_of_capture_registers_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let num_results = CodeStubAssembler::SmiTag(
            this as *mut CodeStubAssembler,
            CodeAssembler::WordShr_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, num_indices, 1),
        );
        let start = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
            this as *mut CodeStubAssembler,
            match_info,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            0,
        );
        let end = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
            this as *mut CodeStubAssembler,
            match_info,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            0,
        );
        // Calculate the substring of the first match before creating the result array
        // to avoid an unnecessary write barrier storing the first result.

        let first = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, Smi, Smi, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::SubString,
                TNode::<Object>::new_T::<Context>(context),
                string,
                start,
                end,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // Load flags and check if the result object needs to have indices.
        let flags = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
                offset_of!(JSRegExp, flags_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let has_indices =
            CodeStubAssembler::IsSetSmi(this as *mut CodeStubAssembler, flags, JSRegExp::kHasIndices as i32);
        let mut result_elements = TNode::<FixedArray>::new();
        let result = Self::AllocateRegExpResult(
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
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_Object(
            this as *mut CodeStubAssembler,
            result_elements,
            0,
            TNode::<Object>::new_T::<String_>(first),
            UPDATE_WRITE_BARRIER,
        );
        // If no captures exist we can skip named capture handling as well.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                num_results,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            )),
            maybe_build_indices,
            goto_hint::kNone,
        );
        // Store all remaining captures.
        let limit = num_indices;
        rt::local!(var_from_cursor, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_from_cursor,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_from_cursor = rt::guard(var_from_cursor);
        rt::local!(var_to_cursor, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_to_cursor,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_to_cursor = rt::guard(var_to_cursor);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_from_cursor as *mut CodeAssemblerVariable, var_to_cursor as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
        {
            let from_cursor = TypedCodeAssemblerVariable::<IntPtrT>::value(var_from_cursor);
            let to_cursor = TypedCodeAssemblerVariable::<IntPtrT>::value(var_to_cursor);
            let start_cursor = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
                this as *mut CodeStubAssembler,
                match_info,
                from_cursor,
                0,
            );
            rt::local!(next_iter, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next_iter,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_iter = rt::guard(next_iter);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    start_cursor,
                    CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, -1),
                )),
                next_iter,
                goto_hint::kNone,
            );
            let from_cursor_plus1 = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                from_cursor,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            );
            let end_cursor = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
                this as *mut CodeStubAssembler,
                match_info,
                from_cursor_plus1,
                0,
            );
            let capture =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, Smi, Smi, Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        builtin::SubString,
                        TNode::<Object>::new_T::<Context>(context),
                        string,
                        start_cursor,
                        end_cursor,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
                this as *mut CodeStubAssembler,
                result_elements,
                to_cursor,
                TNode::<Object>::new_T::<String_>(capture),
                UPDATE_WRITE_BARRIER,
                0,
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next_iter);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next_iter);
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_from_cursor,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    from_cursor,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_to_cursor,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    to_cursor,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_from_cursor)),
                    TNode::<WordT>::new_T::<IntPtrT>(limit),
                )),
                loop_,
                named_captures,
                branch_hint::kNone,
            );
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, named_captures);
        {
            // Preparations for named capture properties. Exit early if the result does
            // not have any named captures to minimize performance impact.

            let data = Self::LoadRegExpDataFromObject(
                this,
                TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
                offset_of!(JSRegExp, data_) as i32,
            );
            // We reach this point only if captures exist, implying that the assigned
            // regexp engine must be able to handle captures.
            CodeStubAssembler::FastCheck(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::HasInstanceType(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpData>(data),
                    instance_types::IR_REG_EXP_DATA_TYPE,
                ),
            );
            // The names fixed array associates names at even indices with a capture
            // index at odd indices.
            let maybe_names = CodeStubAssembler::LoadProtectedPointerField_Union_Smi_TrustedFixedArray(
                this as *mut CodeStubAssembler,
                TNode::<TrustedObject>::new_T::<RegExpData>(data),
                offset_of!(IrRegExpData, capture_name_map_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    this as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<internal_Union_e13b5<Smi, TrustedFixedArray>>(maybe_names),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(Self::SmiZero(this)),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_956ea.p() }),
                )),
                maybe_build_indices,
                goto_hint::kLabel,
            );
            // One or more named captures exist, add a property for each one.
            let names = CodeAssembler::TrustedCast_f9a2(
                &raw mut (*this).base.base_CodeAssembler,
                maybe_names,
                c"from RegExpData".as_ptr(),
                rt::EMPTY.as_ptr(),
            );
            let names_length =
                CodeStubAssembler::LoadWordArrayLength_TrustedFixedArray(this as *mut CodeStubAssembler, names);
            // Allocate a new object to store the named capture properties.
            // TODO(jgruber): Could be optimized by adding the object map to the heap
            // root list.

            let num_properties =
                CodeAssembler::WordSar_TNode_IntPtrT_i32(&raw mut (*this).base.base_CodeAssembler, names_length, 1);
            let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
            let map =
                CodeStubAssembler::LoadSlowObjectWithNullPrototypeMap(this as *mut CodeStubAssembler, native_context);
            let properties =
                TNode::<HeapObject>::new_T::<NameDictionary>(CodeStubAssembler::AllocateNameDictionary_TNode_IntPtrT(
                    this as *mut CodeStubAssembler,
                    num_properties,
                    <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                ));
            let group_object = CodeStubAssembler::AllocateJSObjectFromMap(
                this as *mut CodeStubAssembler,
                map,
                __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_T_389_124fd(properties),
                __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                CodeStubAssembler::kNoSlackTracking,
            );
            CodeStubAssembler::StoreObjectField_TNode_Object(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
                JSRegExpResult::kGroupsOffset,
                TNode::<Object>::new_T::<JSObject>(group_object),
            );
            rt::local!(var_i, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_i,
                Self::IntPtrZero(this),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_i = rt::guard(var_i);
            rt::local!(inner_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                inner_loop,
                &raw mut (*this).base.base_CodeAssembler,
                var_i as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _inner_loop = rt::guard(inner_loop);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, inner_loop);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, inner_loop);
            {
                let i = TypedCodeAssemblerVariable::<IntPtrT>::value(var_i);
                let i_plus_1 = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    i,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                );
                let i_plus_2 = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    i_plus_1,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                );
                let name =
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        TorqueGeneratedExportedMacrosAssembler::LoadTrustedFixedArrayObjects(
                            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                            names,
                            i,
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                let index =
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        TorqueGeneratedExportedMacrosAssembler::LoadTrustedFixedArrayObjects(
                            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                            names,
                            i_plus_1,
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                let capture = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                            this as *mut CodeStubAssembler,
                            result_elements,
                            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, index),
                            0,
                            check_bounds::kAlways,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                // TODO(v8:8213): For maintainability, we should call a CSA/Torque
                // implementation of CreateDataProperty instead.

                // At this point the spec says to call CreateDataProperty. However, we can
                // skip most of the steps and go straight to adding/updating a dictionary
                // entry because we know a bunch of useful facts:
                // - All keys are non-numeric internalized strings
                // - Receiver has no prototype
                // - Receiver isn't used as a prototype
                // - Receiver isn't any special object like a Promise intrinsic object
                // - Receiver is extensible
                // - Receiver has no interceptors
                rt::local!(add_dictionary_property_slow, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    add_dictionary_property_slow,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _add_dictionary_property_slow = rt::guard(add_dictionary_property_slow);
                rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_name_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_name_index = rt::guard(var_name_index);
                rt::local!(add_name_entry, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    add_name_entry,
                    &raw mut (*this).base.base_CodeAssembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _add_name_entry = rt::guard(add_name_entry);
                rt::local!(duplicate_name, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                    duplicate_name,
                    &raw mut (*this).base.base_CodeAssembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _duplicate_name = rt::guard(duplicate_name);
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next = rt::guard(next);
                CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                        &mut CodeAssembler::Cast_T::<HeapObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode::<Name>::new_T::<String_>(name),
                    duplicate_name,
                    var_name_index,
                    add_name_entry,
                    CodeStubAssembler::kFindExistingOrInsertionIndex,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, duplicate_name);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        this as *mut CodeStubAssembler,
                        TNode::<Object>::new_T::<HeapObject>(capture),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_965bd.p(),
                        }),
                    )),
                    next,
                    goto_hint::kNone,
                );
                CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                        &mut CodeAssembler::Cast_T::<HeapObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    TNode::<Object>::new_T::<HeapObject>(capture),
                    UPDATE_WRITE_BARRIER,
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, add_name_entry);
                CodeStubAssembler::AddToDictionary_NameDictionary(
                    this as *mut CodeStubAssembler,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                        &mut CodeAssembler::Cast_T::<HeapObject>(
                            &raw mut (*this).base.base_CodeAssembler,
                            properties,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                    TNode::<Name>::new_T::<String_>(name),
                    TNode::<Object>::new_T::<HeapObject>(capture),
                    add_dictionary_property_slow,
                    __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_i, i_plus_2);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_i)),
                        TNode::<WordT>::new_T::<IntPtrT>(names_length),
                    )),
                    maybe_build_indices,
                    inner_loop,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, add_dictionary_property_slow);
                // If the dictionary needs resizing, the above Add call will jump here
                // before making any changes. This shouldn't happen because we allocated
                // the dictionary with enough space above.
                CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            }
        }
        // Build indices if needed (i.e. if the /d flag is present) after named
        // capture groups are processed.
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, maybe_build_indices);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(has_indices),
            out,
            goto_hint::kLabel,
        );
        let indices = CodeAssembler::UncheckedCast::<Object, JSRegExpResultIndices>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<JSRegExp, RegExpMatchInfo, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                Runtime::kRegExpBuildIndices,
                TNode::<Object>::new_T::<Context>(context),
                regexp,
                match_info,
            ),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<JSRegExpResult>(result),
            JSRegExpResultWithIndices::kIndicesOffset,
            TNode::<Object>::new_T::<JSRegExpResultIndices>(indices),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        result
    }

    /// Loads {var_string_start} and {var_string_end} with the corresponding
    /// offsets into the given {string_data}.
    pub unsafe fn GetStringPointers(
        this: *mut Self,
        string_data: TNode<RawPtrT>,
        offset: TNode<IntPtrT>,
        last_index: TNode<IntPtrT>,
        string_length: TNode<IntPtrT>,
        encoding: String__Encoding,
        var_string_start: *mut TypedCodeAssemblerVariable<RawPtrT>,
        var_string_end: *mut TypedCodeAssemblerVariable<RawPtrT>,
    ) {
        let kind: ElementsKind = if encoding == String_::ONE_BYTE_ENCODING { UINT8_ELEMENTS } else { UINT16_ELEMENTS };
        let from_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, offset, last_index),
            kind,
            0,
        );
        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
            var_string_start,
            CodeAssembler::ReinterpretCast::<RawPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<RawPtrT>(string_data),
                    TNode::<WordT>::new_T::<IntPtrT>(from_offset),
                )
                .to_Node_ptr(),
            ),
        );
        let to_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(&raw mut (*this).base.base_CodeAssembler, offset, string_length),
            kind,
            0,
        );
        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
            var_string_end,
            CodeAssembler::ReinterpretCast::<RawPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<RawPtrT>(string_data),
                    TNode::<WordT>::new_T::<IntPtrT>(to_offset),
                )
                .to_Node_ptr(),
            ),
        );
    }

    /// Returns the vector and whether the returned vector was dynamically
    /// allocated. Both must be passed to FreeRegExpResultVector when done,
    /// even for exceptional control flow.
    pub unsafe fn LoadOrAllocateRegExpResultVector(
        this: *mut Self,
        register_count: TNode<Smi>,
    ) -> pair_TNode_RawPtrT_TNode_BoolT {
        rt::local!(if_dynamic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_dynamic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dynamic = rt::guard(if_dynamic);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        rt::local!(var_is_dynamic, TypedCodeAssemblerVariable<BoolT>);
        TypedCodeAssemblerVariable::<BoolT>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_is_dynamic,
            CodeAssembler::Int32FalseConstant(&raw mut (*this).base.base_CodeAssembler),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_is_dynamic = rt::guard(var_is_dynamic);
        rt::local!(var_vector, TypedCodeAssemblerVariable<RawPtrT>);
        TypedCodeAssemblerVariable::<RawPtrT>::ctor_T::<{ PhiMachineRepresentationOf_RawPtrT }>(
            var_vector,
            CodeAssembler::UncheckedCast::<IntPtrT, RawPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            ),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_vector = rt::guard(var_vector);
        // Too large?
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiAbove(
                this as *mut CodeStubAssembler,
                register_count,
                CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    Isolate::kJSRegexpStaticOffsetsVectorSize,
                ),
            )),
            if_dynamic,
            goto_hint::kFallthrough,
        );
        let address_of_regexp_static_result_offsets_vector = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::address_of_regexp_static_result_offsets_vector(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )),
        );
        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
            var_vector,
            CodeAssembler::UncheckedCast_Node_ptr::<RawPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load(
                    &raw mut (*this).base.base_CodeAssembler,
                    MachineType::Pointer(),
                    address_of_regexp_static_result_offsets_vector.to_Node_ptr(),
                ),
            ),
        );
        // Owned by someone else?
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<RawPtrT>(TypedCodeAssemblerVariable::<RawPtrT>::value(var_vector)),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            if_dynamic,
            goto_hint::kFallthrough,
        );
        // Take ownership of the static vector. See also:
        // regexp::ResultVectorScope::Initialize.
        CodeAssembler::StoreNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            address_of_regexp_static_result_offsets_vector.to_Node_ptr(),
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0).to_Node_ptr(),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_dynamic);
        TypedCodeAssemblerVariable::<BoolT>::op_assign(
            var_is_dynamic,
            CodeAssembler::Int32TrueConstant(&raw mut (*this).base.base_CodeAssembler),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        TypedCodeAssemblerVariable::<RawPtrT>::op_assign(
            var_vector,
            CodeAssembler::UncheckedCast_Node_ptr::<RawPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<ExternalReference, Int32T>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::ExternalConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        ExternalReference::allocate_regexp_result_vector(),
                    )
                    .to_Node_ptr(),
                    __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
                    __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                        MachineType::Pointer(),
                        isolate_ptr,
                    ),
                    __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Int32T>>(
                        MachineType::Uint32(),
                        CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, register_count),
                    ),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        pair_TNode_RawPtrT_TNode_BoolT::__Cr_new_T_T_155_a811d(
            TypedCodeAssemblerVariable::<RawPtrT>::value(var_vector),
            TypedCodeAssemblerVariable::<BoolT>::value(var_is_dynamic),
        )
    }

    pub unsafe fn FreeRegExpResultVector(this: *mut Self, result_vector: TNode<RawPtrT>, is_dynamic: TNode<BoolT>) {
        rt::local!(if_dynamic, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_dynamic,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dynamic = rt::guard(if_dynamic);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(is_dynamic),
            if_dynamic,
            goto_hint::kFallthrough,
        );
        // The vector must have been allocated.
        // Return ownership of the static vector.
        let address_of_regexp_static_result_offsets_vector = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::address_of_regexp_static_result_offsets_vector(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
            )),
        );
        CodeAssembler::StoreNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            address_of_regexp_static_result_offsets_vector.to_Node_ptr(),
            result_vector.to_Node_ptr(),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_dynamic);
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        // void
        CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<ExternalReference, RawPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::free_regexp_result_vector(),
            )
            .to_Node_ptr(),
            __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::Pointer()),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(MachineType::Pointer(), isolate_ptr),
            __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(MachineType::Pointer(), result_vector),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
    }
}

pub const kInt32SizeLog2: i32 = 2;

const _: () = assert!(kInt32Size == 1 << kInt32SizeLog2);

impl RegExpBuiltinsAssembler {
    /// Grows {match_info} if it cannot hold {register_count} registers and
    /// initializes its header. The caller fills in the capture offsets.
    pub unsafe fn PrepareMatchInfo(
        this: *mut Self,
        context: TNode<Context>,
        match_info: TNode<RegExpMatchInfo>,
        register_count: TNode<Smi>,
        subject: TNode<String_>,
    ) -> TNode<RegExpMatchInfo> {
        rt::local!(var_match_info, TypedCodeAssemblerVariable<RegExpMatchInfo>);
        TypedCodeAssemblerVariable::<RegExpMatchInfo>::ctor_T::<{ PhiMachineRepresentationOf_RegExpMatchInfo }>(
            var_match_info,
            match_info,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_match_info = rt::guard(var_match_info);
        // Check that the last match info has space for the capture registers.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(next);
            let available_slots = CodeStubAssembler::LoadWordArrayLength_RegExpMatchInfo(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(var_match_info),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThanOrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(
                        this as *mut CodeStubAssembler,
                        register_count,
                    )),
                    TNode::<WordT>::new_T::<IntPtrT>(available_slots),
                )),
                next,
                goto_hint::kLabel,
            );
            // Grow.
            TypedCodeAssemblerVariable::<RegExpMatchInfo>::op_assign(
                var_match_info,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_RegExpMatchInfo(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<RegExpMatchInfo, Smi, Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            Runtime::kRegExpGrowRegExpMatchInfo,
                            TNode::<Object>::new_T::<Context>(context),
                            TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(var_match_info),
                            register_count,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        CodeStubAssembler::StoreObjectField(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(
                var_match_info,
            )),
            offset_of!(RegExpMatchInfo, number_of_capture_registers_) as i32,
            register_count,
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(
                var_match_info,
            )),
            offset_of!(RegExpMatchInfo, last_subject_) as i32,
            TNode::<Object>::new_T::<String_>(subject),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            this as *mut CodeStubAssembler,
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(
                var_match_info,
            )),
            offset_of!(RegExpMatchInfo, last_input_) as i32,
            TNode::<Object>::new_T::<String_>(subject),
        );
        TypedCodeAssemblerVariable::<RegExpMatchInfo>::value(var_match_info)
    }

    pub unsafe fn InitializeMatchInfoFromRegisters(
        this: *mut Self,
        context: TNode<Context>,
        match_info: TNode<RegExpMatchInfo>,
        register_count: TNode<Smi>,
        subject: TNode<String_>,
        result_offsets_vector: TNode<RawPtrT>,
    ) -> TNode<RegExpMatchInfo> {
        let mut prepared_match_info = Self::PrepareMatchInfo(this, context, match_info, register_count, subject);
        // Fill match and capture offsets in match_info. They are located in the
        // region:
        //
        //   result_offsets_vector + 0
        //   ...
        //   result_offsets_vector + register_count * kInt32Size.
        {
            // The offset within result_offsets_vector.
            let loop_start = CodeAssembler::UncheckedCast::<RawPtrT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                result_offsets_vector,
            );
            let loop_end = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                loop_start,
                CodeStubAssembler::SmiUntag(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::SmiShl(this as *mut CodeStubAssembler, register_count, kInt32SizeLog2),
                ),
            );
            // The offset within RegExpMatchInfo.
            let to_offset = CodeStubAssembler::OffsetOfElementAt_RegExpMatchInfo_Smi(
                this as *mut CodeStubAssembler,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            );
            rt::local!(var_to_offset, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_to_offset,
                to_offset,
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_to_offset = rt::guard(var_to_offset);
            let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T(
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_to_offset as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 1,
                },
                CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
            );
            {
                rt::temp!(t_1, __Cr_function_fn_dc6de);
                __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_6c833(
                    t_1.p(),
                    RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda {
                        this_: this,
                        prepared_match_info: &raw mut prepared_match_info,
                        var_to_offset,
                    },
                );
                CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                    this as *mut CodeStubAssembler,
                    &raw const vars,
                    loop_start,
                    loop_end,
                    t_1.live(),
                    kInt32Size,
                    CodeStubAssembler::kLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
        }
        prepared_match_info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub prepared_match_info: *mut TNode<RegExpMatchInfo>,
    pub var_to_offset: *mut TypedCodeAssemblerVariable<IntPtrT>,
}

impl RegExpBuiltinsAssembler_InitializeMatchInfoFromRegisters_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, current_register_address: TNode<IntPtrT>) {
        let value = CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                MachineType::Int32(),
                current_register_address.to_Node_ptr(),
            ),
        );
        let smi_value = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, value);
        CodeAssembler::StoreNoWriteBarrier_Node_ptr(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            machine_representation::kTagged,
            (*(*this).prepared_match_info).to_Node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_to_offset).to_Node_ptr(),
            smi_value.to_Node_ptr(),
        );
        CodeStubAssembler::Increment_IntPtrT(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).var_to_offset,
            kTaggedSize,
        );
    }
}

impl RegExpBuiltinsAssembler {
    /// Low level logic around the actual call into pattern matching code.
    ///
    /// TODO(jgruber): Callers that either 1. don't need the RegExpMatchInfo, or
    /// 2. need multiple matches, should switch to the new API which passes
    /// results via an offsets vector and allows returning multiple matches per
    /// call. See RegExpExecInternal_Batched.
    pub unsafe fn RegExpExecInternal_Single(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        string: TNode<String_>,
        last_index: TNode_Number,
        if_not_matched: *mut CodeAssemblerLabel,
    ) -> TNode<RegExpMatchInfo> {
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        rt::local!(not_matched, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_matched,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_matched = rt::guard(not_matched);
        rt::local!(var_result, TypedCodeAssemblerVariable<RegExpMatchInfo>);
        TypedCodeAssemblerVariable::<RegExpMatchInfo>::ctor::<{ PhiMachineRepresentationOf_RegExpMatchInfo }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        let data = Self::LoadRegExpDataFromObject(
            this,
            TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
            offset_of!(JSRegExp, data_) as i32,
        );
        let register_count_per_match = Self::RegistersForCaptureCount(this, Self::LoadCaptureCount(this, data));
        // Allocate space for one match.
        let result_offsets_vector_length = register_count_per_match;
        let mut result_offsets_vector = TNode::<RawPtrT>::new();
        let mut result_offsets_vector_is_dynamic = TNode::<BoolT>::new();
        let mut t_2 = Self::LoadOrAllocateRegExpResultVector(this, result_offsets_vector_length);
        tuple_19fe::op_assign_TNode_RawPtrT_TNode_BoolT_0(
            &mut tie_TNode_RawPtrT_TNode_BoolT(
                &raw mut result_offsets_vector,
                &raw mut result_offsets_vector_is_dynamic,
            ),
            &raw mut t_2,
        );
        // Exception handling is necessary to free any allocated memory.
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            let num_matches = Self::RegExpExecInternal(
                this,
                context,
                regexp,
                data,
                string,
                last_index,
                result_offsets_vector,
                CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, result_offsets_vector_length),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<UintPtrT>(num_matches),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                not_matched,
                goto_hint::kNone,
            );
            let last_match_info = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_RegExpMatchInfo(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        context,
                        Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            TypedCodeAssemblerVariable::<RegExpMatchInfo>::op_assign(
                var_result,
                Self::InitializeMatchInfoFromRegisters(
                    this,
                    context,
                    last_match_info,
                    register_count_per_match,
                    string,
                    result_offsets_vector,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, not_matched);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_not_matched);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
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
    pub unsafe fn RegExpExecInternal(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        data: TNode<RegExpData>,
        string: TNode<String_>,
        last_index: TNode_Number,
        result_offsets_vector: TNode<RawPtrT>,
        result_offsets_vector_length: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        rt::local!(to_direct, ToDirectStringAssembler);
        ToDirectStringAssembler::ctor(
            to_direct,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            string,
            <Flags<u32>>::base_new_fa6b1(),
        );
        let _to_direct = rt::guard(to_direct);
        rt::local!(var_result, TypedCodeAssemblerVariable<UintPtrT>);
        TypedCodeAssemblerVariable::<UintPtrT>::ctor_T::<{ PhiMachineRepresentationOf_UintPtrT }>(
            var_result,
            CodeAssembler::UintPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        rt::local!(atom, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(atom, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _atom = rt::guard(atom);
        rt::local!(runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _runtime = rt::guard(runtime);
        rt::local!(retry_experimental, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            retry_experimental,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _retry_experimental = rt::guard(retry_experimental);
        // At this point, last_index is definitely a canonicalized non-negative
        // number, which implies that any non-Smi last_index is greater than
        // the maximal string length. If lastIndex > string.length then the matcher
        // must fail.

        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsNotSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(last_index),
            )),
            out,
            goto_hint::kFallthrough,
        );
        let int_string_length = CodeStubAssembler::LoadStringLengthAsWord(this as *mut CodeStubAssembler, string);
        let int_last_index = CodeStubAssembler::PositiveSmiUntag(
            this as *mut CodeStubAssembler,
            CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                internal_Union_e13b5<Smi, HeapNumber>,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                last_index,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(int_last_index),
                TNode::<WordT>::new_T::<IntPtrT>(int_string_length),
            )),
            out,
            goto_hint::kFallthrough,
        );
        // Unpack the string. Note that due to SlicedString unpacking (which extracts
        // the parent string and offset), it's not valid to replace `string` with the
        // result of ToDirect here. Instead, we rely on in-place flattening done by
        // String::Flatten.
        // TODO(jgruber): Consider changing ToDirectStringAssembler behavior here
        // since this aspect is surprising. The result of `ToDirect` could always
        // equal the input in length and contents. SlicedString unpacking could
        // happen in `TryToSequential`.
        ToDirectStringAssembler::ToDirect(to_direct);
        // Dispatch on the type of the RegExp.
        // Since the type tag is in trusted space, it is safe to interpret
        // RegExpData as IrRegExpData/AtomRegExpData in the respective branches
        // without checks.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(next);
            rt::local!(unreachable, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                unreachable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _unreachable = rt::guard(unreachable);
            let tag = CodeStubAssembler::SmiToInt32(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::LoadObjectField_Smi(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpData>(data),
                    offset_of!(RegExpData, type_tag_) as i32,
                ),
            );
            let mut values: [i32; 3] = [
                reg_exp_data_type::IRREGEXP as i32,
                reg_exp_data_type::ATOM as i32,
                reg_exp_data_type::EXPERIMENTAL as i32,
            ];
            let mut labels: [*mut CodeAssemblerLabel; 3] = [next, atom, next];
            CodeAssembler::Switch(
                &raw mut (*this).base.base_CodeAssembler,
                tag.to_Node_ptr(),
                unreachable,
                &raw mut values as *const i32,
                &raw mut labels as *mut *mut CodeAssemblerLabel,
                rt::len(&raw const values),
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, unreachable);
            CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        // Throw out attempts that cannot match without entering the engine, using
        // two filters built during compilation: (chars & mask) == value over the
        // next four characters, and a bitset of what a match can start with.  A
        // regexp may have either, both, or neither, and running both rejects more
        // than either does alone.  This is RegExpData::QuickCheckRejects in CSA.
        {
            rt::local!(try_bitset, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                try_bitset,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _try_bitset = rt::guard(try_bitset);
            rt::local!(proceed, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                proceed,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _proceed = rt::guard(proceed);
            // Most regexps have neither filter; see RegExpData::kHasQuickCheck.
            let internal_flags = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<RegExpData>(data),
                offset_of!(RegExpData, internal_flags_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        internal_flags,
                        CodeAssembler::Uint32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            RegExpData::kHasQuickCheck,
                        ),
                    )),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                proceed,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(ToDirectStringAssembler::IsOneByte(to_direct)),
                proceed,
                goto_hint::kNone,
            );
            let actual_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                int_last_index,
                ToDirectStringAssembler::offset(to_direct),
            );
            let remaining = CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                int_string_length,
                int_last_index,
            );
            let string_data = ToDirectStringAssembler::PointerToData(to_direct, proceed);
            // Mask first.
            let mask = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<RegExpData>(data),
                offset_of!(RegExpData, quick_check_mask_) as i32,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(mask),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                try_bitset,
                goto_hint::kNone,
            );
            // Four characters have to be left to read four.  The bitset reads only
            // one, so a shorter tail skips ahead to it rather than giving up.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(remaining),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (kUInt32Size / kCharSize) as isize,
                    )),
                )),
                try_bitset,
                goto_hint::kNone,
            );
            let expected = CodeStubAssembler::LoadObjectField_Uint32T(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<RegExpData>(data),
                offset_of!(RegExpData, quick_check_value_) as i32,
            );
            let loaded_word = CodeAssembler::Load_Uint32T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                string_data.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(actual_index),
            );
            let masked_chars = TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                &raw mut (*this).base.base_CodeAssembler,
                loaded_word,
                mask,
            ));
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    masked_chars,
                    TNode::<Word32T>::new_T::<Uint32T>(expected),
                )),
                try_bitset,
                out,
                branch_hint::kNone,
            );
            // A set bit means "no match can start with this character", so a regexp
            // without a bitset has all zeroes and falls through on its own.  Reads a
            // single character, so unlike the mask it works on a short tail too.
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, try_bitset);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(remaining),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                proceed,
                goto_hint::kNone,
            );
            let c = TNode::<Uint32T>::new_T::<Uint8T>(CodeAssembler::Load_Uint8T_TNode_WordT(
                &raw mut (*this).base.base_CodeAssembler,
                string_data.to_Node_ptr(),
                TNode::<WordT>::new_T::<IntPtrT>(actual_index),
            ));
            // RegExpData::QuickCheckBitsetBit open-coded, since CSA cannot call it:
            // 'a' (97) is word 3, bit 1, so load at byte offset 12 and test 1 << 1.
            // This offset is computed rather than constant, and |data| is a trusted
            // object, so the bitset has to cover every value the load above can
            // produce.  It does: |c| is a byte, and the bitset has a bit per byte.
            const { assert!(RegExpData::kQuickCheckBitsetChars == 1 << (kUInt8Size * kBitsPerByte)) };
            const { assert!(RegExpData::kQuickCheckBitsetBitsPerWord == kInt32Size * kBitsPerByte) };
            let kBitsPerWordLog2 = kInt32SizeLog2 + kBitsPerByteLog2;
            let word_index = CodeAssembler::Signed(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::WordShr_TNode_UintPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::ChangeUint32ToWord(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Uint32T>(c),
                    ),
                    TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kBitsPerWordLog2 as isize,
                    )),
                )),
            );
            let word_offset = CodeAssembler::WordShl_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                word_index,
                TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kInt32SizeLog2 as isize,
                )),
            );
            let word = CodeStubAssembler::LoadObjectField_Uint32T_TNode_IntPtrT(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<RegExpData>(data),
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        offset_of!(RegExpData, quick_check_reject_bitset_) as isize,
                    ),
                    word_offset,
                ),
            );
            let bit = CodeAssembler::Word32Shl_TNode_Uint32T(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                CodeAssembler::Word32And_TNode_Uint32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    c,
                    CodeAssembler::Uint32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        (RegExpData::kQuickCheckBitsetBitsPerWord - 1) as u32,
                    ),
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Word32And_TNode_Uint32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        word,
                        bit,
                    )),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                proceed,
                out,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, proceed);
        }
        // Check (number_of_captures + 1) * 2 <= offsets vector size.
        // Load the irregexp code or bytecode object and offsets into the subject
        // string. Both depend on whether the string is one- or two-byte.

        rt::local!(var_string_start, TypedCodeAssemblerVariable<RawPtrT>);
        TypedCodeAssemblerVariable::<RawPtrT>::ctor::<{ PhiMachineRepresentationOf_RawPtrT }>(
            var_string_start,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_string_start = rt::guard(var_string_start);
        rt::local!(var_string_end, TypedCodeAssemblerVariable<RawPtrT>);
        TypedCodeAssemblerVariable::<RawPtrT>::ctor::<{ PhiMachineRepresentationOf_RawPtrT }>(
            var_string_end,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_string_end = rt::guard(var_string_end);
        rt::local!(var_code, TypedCodeAssemblerVariable<TrustedPointerHandleT>);
        TypedCodeAssemblerVariable::<TrustedPointerHandleT>::ctor::<{ PhiMachineRepresentationOf }>(
            var_code,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_code = rt::guard(var_code);
        rt::local!(var_bytecode, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_bytecode,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_bytecode = rt::guard(var_bytecode);
        {
            let direct_string_data = ToDirectStringAssembler::PointerToData(to_direct, runtime);
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next_2 = rt::guard(next);
            rt::local!(if_isonebyte, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_isonebyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_isonebyte = rt::guard(if_isonebyte);
            rt::local!(if_istwobyte, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_istwobyte,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_istwobyte = rt::guard(if_istwobyte);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(ToDirectStringAssembler::IsOneByte(to_direct)),
                if_isonebyte,
                if_istwobyte,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isonebyte);
            Self::GetStringPointers(
                this,
                direct_string_data,
                ToDirectStringAssembler::offset(to_direct),
                int_last_index,
                int_string_length,
                String_::ONE_BYTE_ENCODING,
                var_string_start,
                var_string_end,
            );
            TypedCodeAssemblerVariable::<TrustedPointerHandleT>::op_assign(
                var_code,
                CodeStubAssembler::LoadObjectField_TrustedPointerHandleT(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpData>(data),
                    offset_of!(IrRegExpData, latin1_code_) as i32,
                ),
            );
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_bytecode,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpData>(data),
                    offset_of!(IrRegExpData, latin1_bytecode_) as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_istwobyte);
            Self::GetStringPointers(
                this,
                direct_string_data,
                ToDirectStringAssembler::offset(to_direct),
                int_last_index,
                int_string_length,
                String_::TWO_BYTE_ENCODING,
                var_string_start,
                var_string_end,
            );
            TypedCodeAssemblerVariable::<TrustedPointerHandleT>::op_assign(
                var_code,
                CodeStubAssembler::LoadObjectField_TrustedPointerHandleT(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpData>(data),
                    offset_of!(IrRegExpData, uc16_code_) as i32,
                ),
            );
            TypedCodeAssemblerVariable::<Object>::op_assign(
                var_bytecode,
                CodeStubAssembler::LoadObjectField(
                    this as *mut CodeStubAssembler,
                    TNode::<HeapObject>::new_T::<RegExpData>(data),
                    offset_of!(IrRegExpData, uc16_bytecode_) as i32,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        // Check that the irregexp code has been generated for the actual string
        // encoding.

        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<TrustedPointerHandleT>(
                    TypedCodeAssemblerVariable::<TrustedPointerHandleT>::value(var_code),
                ),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kNullTrustedPointerHandle as i32,
                )),
            )),
            runtime,
            goto_hint::kNone,
        );
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        CodeStubAssembler::IncrementCounter(
            this as *mut CodeStubAssembler,
            Counters::regexp_entry_native(Isolate::counters(CodeAssembler::isolate(
                &raw const (*this).base.base_CodeAssembler,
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
        let arg1 = CodeStubAssembler::TruncateIntPtrToInt32(this as *mut CodeStubAssembler, int_last_index);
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
        let arg6 = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, RegExp::kFromJs);
        // Argument 7: Pass current isolate address.
        let isolate_address = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let arg7_type = type_ptr;
        let arg7 = isolate_address;
        // Argument 8: Regular expression data object. This argument is ignored in
        // native irregexp code.
        let arg8_type = type_tagged;
        let arg8 = CodeAssembler::TrustedCast_IrRegExpData_RegExpData(
            &raw mut (*this).base.base_CodeAssembler,
            data,
            c"type checked above".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        let code = CodeAssembler::compiler_TrustedCast_T_i8_ptr_i8_ptr_600_d39c9::<TrustedObject>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::ResolveTrustedPointerHandle(
                this as *mut CodeStubAssembler,
                TypedCodeAssemblerVariable::<TrustedPointerHandleT>::value(var_code),
                TagRange::new(kCodeTrustedPointerTag),
            ),
            c"from trusted table".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        let code_entry =
            CodeStubAssembler::LoadCodeInstructionStart(this as *mut CodeStubAssembler, code, kRegExpEntrypointTag);
        // AIX uses function descriptors on CFunction calls. code_entry in this case
        // may also point to a Regex interpreter entry trampoline which does not
        // have a function descriptor. This method is ineffective on other platforms
        // and is equivalent to CallCFunction.
        let result = CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunctionWithoutFunctionDescriptor_bbd1(
                &raw mut (*this).base.base_CodeAssembler,
                code_entry.to_Node_ptr(),
                retval_type,
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<String_>>(arg0_type, arg0),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Int32T>>(arg1_type, arg1),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(arg2_type, arg2),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(arg3_type, arg3),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(arg4_type, arg4),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Int32T>>(arg5_type, arg5),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Int32T>>(arg6_type, arg6),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(arg7_type, arg7),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<IrRegExpData>>(arg8_type, arg8),
            ),
        );
        // Check the result.
        let int_result = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(result),
        );
        TypedCodeAssemblerVariable::<UintPtrT>::op_assign(
            var_result,
            CodeAssembler::UncheckedCast::<IntPtrT, UintPtrT>(&raw mut (*this).base.base_CodeAssembler, int_result),
        );
        const { assert!(RegExp::kInternalRegExpSuccess == 1) };
        const { assert!(RegExp::kInternalRegExpFailure == 0) };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(int_result),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpFailure as isize,
                )),
            )),
            out,
            goto_hint::kNone,
        );
        // GotoHint::kLabel since the other two states are 1. unlikely and 2. it's
        // okay to be a bit slower there.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(int_result),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpRetry as isize,
                )),
            )),
            runtime,
            goto_hint::kLabel,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(int_result),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpException as isize,
                )),
            )),
            if_exception,
            goto_hint::kNone,
        );
        CodeStubAssembler::FastCheck(
            this as *mut CodeStubAssembler,
            CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(int_result),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    RegExp::kInternalRegExpFallbackToExperimental as isize,
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, retry_experimental);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        CodeAssembler::CallRuntime::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kThrowStackOverflow,
            TNode::<Object>::new_T::<Context>(context),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, retry_experimental);
        // Set the implicit (untagged) arg.
        let vector_arg = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::Create_IsolateFieldId(isolate_field_id::kRegexpExecVectorArgument),
        );
        CodeAssembler::StoreNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            vector_arg.to_Node_ptr(),
            result_offsets_vector.to_Node_ptr(),
        );
        let result_as_smi =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<
                    RegExpData,
                    String_,
                    internal_Union_e13b5<Smi, HeapNumber>,
                    Smi,
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kRegExpExperimentalOneshotExec,
                    TNode::<Object>::new_T::<Context>(context),
                    data,
                    string,
                    last_index,
                    CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, result_offsets_vector_length),
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<UintPtrT>::op_assign(
            var_result,
            CodeAssembler::UncheckedCast::<IntPtrT, UintPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, result_as_smi),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, runtime);
        // Set the implicit (untagged) arg.
        let vector_arg = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::Create_IsolateFieldId(isolate_field_id::kRegexpExecVectorArgument),
        );
        CodeAssembler::StoreNoWriteBarrier(
            &raw mut (*this).base.base_CodeAssembler,
            MachineType::PointerRepresentation(),
            vector_arg.to_Node_ptr(),
            result_offsets_vector.to_Node_ptr(),
        );
        let result_as_smi =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<
                    RegExpData,
                    String_,
                    internal_Union_e13b5<Smi, HeapNumber>,
                    Smi,
                    Object,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    Runtime::kRegExpExec,
                    TNode::<Object>::new_T::<Context>(context),
                    data,
                    string,
                    last_index,
                    CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, result_offsets_vector_length),
                ),
                rt::EMPTY.as_ptr(),
            ));
        TypedCodeAssemblerVariable::<UintPtrT>::op_assign(
            var_result,
            CodeAssembler::UncheckedCast::<IntPtrT, UintPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, result_as_smi),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, atom);
        TypedCodeAssemblerVariable::<UintPtrT>::op_assign(
            var_result,
            Self::RegExpExecAtom(
                this,
                context,
                CodeAssembler::TrustedCast_AtomRegExpData_RegExpData(
                    &raw mut (*this).base.base_CodeAssembler,
                    data,
                    c"type checked above".as_ptr(),
                    rt::EMPTY.as_ptr(),
                ),
                string,
                CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                    internal_Union_e13b5<Smi, HeapNumber>,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    last_index,
                    rt::EMPTY.as_ptr(),
                )),
                result_offsets_vector,
                result_offsets_vector_length,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        TypedCodeAssemblerVariable::<UintPtrT>::value(var_result)
    }

    pub unsafe fn IsFastRegExpNoPrototype_TNode_Map(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<Object>,
        map: TNode<Map>,
    ) -> TNode<BoolT> {
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        rt::local!(var_result, TypedCodeAssemblerVariable<BoolT>);
        TypedCodeAssemblerVariable::<BoolT>::ctor::<{ PhiMachineRepresentationOf }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        TypedCodeAssemblerVariable::<BoolT>::op_assign(
            var_result,
            CodeAssembler::Int32FalseConstant(&raw mut (*this).base.base_CodeAssembler),
        );
        CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, out);
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let regexp_fun =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map = TNode::<Object>::new_T::<Union_JSReceiver_Map_Tuple2_TheHole>(
            CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(this as *mut CodeStubAssembler, regexp_fun),
        );
        let has_initialmap = CodeStubAssembler::TaggedEqual(
            this as *mut CodeStubAssembler,
            TNode::<Union_Smi_Object_aab6>::new_T::<Map>(map),
            TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_map),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28fa4.p() }),
        );
        TypedCodeAssemblerVariable::<BoolT>::op_assign(var_result, has_initialmap);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(has_initialmap),
            out,
            goto_hint::kFallthrough,
        );
        // The smi check is required to omit ToLength(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = Self::FastLoadLastIndexBeforeSmiCheck(
            this,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSRegExp(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<BoolT>::op_assign(
            var_result,
            CodeStubAssembler::TaggedIsPositiveSmi(this as *mut CodeStubAssembler, last_index),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        TypedCodeAssemblerVariable::<BoolT>::value(var_result)
    }

    /// Performs fast path checks on the given object itself, but omits prototype
    /// checks.
    pub unsafe fn IsFastRegExpNoPrototype(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<Object>,
    ) -> TNode<BoolT> {
        Self::IsFastRegExpNoPrototype_TNode_Map(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(
                this as *mut CodeStubAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    object,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        )
    }

    pub unsafe fn BranchIfFastRegExp(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        map: TNode<Map>,
        prototype_check_flags: Flags<u32>,
        mut additional_property_to_check: __Cr_optional_15d95<PrototypeCheckAssembler_DescriptorIndexNameValue>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, if_ismodified);
        // This should only be needed for String.p.(split||matchAll), but we are
        // conservative here.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsRegExpSpeciesProtectorCellInvalid(
                this as *mut CodeStubAssembler,
            )),
            if_ismodified,
            goto_hint::kFallthrough,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let regexp_fun =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let initial_map = <CodeAssembler_CheckedNode<Union_JSReceiver_Map_Tuple2_TheHole, true>>::to_TNode_Map(
            &mut CodeAssembler::Cast_T::<Union_JSReceiver_Map_Tuple2_TheHole>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(this as *mut CodeStubAssembler, regexp_fun),
                rt::EMPTY.as_ptr(),
            ),
        );
        let has_initialmap = CodeStubAssembler::TaggedEqual(
            this as *mut CodeStubAssembler,
            TNode::<Union_Smi_Object_aab6>::new_T::<Map>(map),
            TNode::<Union_Smi_Object_aab6>::new_T::<Map>(initial_map),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ceb80.p() }),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(has_initialmap),
            if_ismodified,
            goto_hint::kFallthrough,
        );
        // The smi check is required to omit ToLength(lastIndex) calls with possible
        // user-code execution on the fast path.
        let last_index = Self::FastLoadLastIndexBeforeSmiCheck(
            this,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSRegExp(&mut CodeAssembler::Cast_T::<HeapObject>(
                &raw mut (*this).base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsPositiveSmi(
                this as *mut CodeStubAssembler,
                last_index,
            )),
            if_ismodified,
            goto_hint::kFallthrough,
        );
        // Verify the prototype.

        let initial_proto_initial_map =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::REGEXP_PROTOTYPE_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let mut properties_to_check = rt::room!([PrototypeCheckAssembler_DescriptorIndexNameValue; 2]);
        let mut property_count: i32 = 0;
        *(&raw mut properties_to_check as *mut PrototypeCheckAssembler_DescriptorIndexNameValue)
            .offset(property_count as isize) = PrototypeCheckAssembler_DescriptorIndexNameValue {
            descriptor_index: JSRegExp::kExecFunctionDescriptorIndex,
            name_root_index: root_index::kexec_string,
            expected_value_context_index: Context::REGEXP_EXEC_FUNCTION_INDEX as i32,
        };
        property_count = property_count.wrapping_add(1);
        if additional_property_to_check.__Cr_to_bool_const_b2e93() {
            *(&raw mut properties_to_check as *mut PrototypeCheckAssembler_DescriptorIndexNameValue)
                .offset(property_count as isize) =
                *__Cr_optional_15d95::<PrototypeCheckAssembler_DescriptorIndexNameValue>::__Cr_op_deref_67575(
                    &raw mut additional_property_to_check,
                );
            property_count = property_count.wrapping_add(1);
        }
        rt::local!(prototype_check_assembler, PrototypeCheckAssembler);
        PrototypeCheckAssembler::ctor(
            prototype_check_assembler,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            prototype_check_flags,
            native_context,
            initial_proto_initial_map,
            base_Vector_02473::<PrototypeCheckAssembler_DescriptorIndexNameValue>::new_T_usize(
                &raw mut properties_to_check as *mut PrototypeCheckAssembler_DescriptorIndexNameValue,
                property_count as usize,
            ),
        );
        let _prototype_check_assembler = rt::guard(prototype_check_assembler);
        let prototype = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
            CodeStubAssembler::LoadMapPrototype(this as *mut CodeStubAssembler, map),
        );
        PrototypeCheckAssembler::CheckAndBranch(prototype_check_assembler, prototype, if_isunmodified, if_ismodified);
    }

    pub unsafe fn BranchIfFastRegExpForSearch(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            <Flags<u32>>::base_new_T_a7beb(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
            __Cr_optional_15d95::<PrototypeCheckAssembler_DescriptorIndexNameValue>::__Cr_new_T_389_124fd(
                PrototypeCheckAssembler_DescriptorIndexNameValue {
                    descriptor_index: JSRegExp::kSymbolSearchFunctionDescriptorIndex,
                    name_root_index: root_index::ksearch_symbol,
                    expected_value_context_index: Context::REGEXP_SEARCH_FUNCTION_INDEX as i32,
                },
            ),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn BranchIfFastRegExpForMatch(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            <Flags<u32>>::base_new_T_a7beb(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
            __Cr_optional_15d95::<PrototypeCheckAssembler_DescriptorIndexNameValue>::__Cr_new_T_389_124fd(
                PrototypeCheckAssembler_DescriptorIndexNameValue {
                    descriptor_index: JSRegExp::kSymbolMatchFunctionDescriptorIndex,
                    name_root_index: root_index::kmatch_symbol,
                    expected_value_context_index: Context::REGEXP_MATCH_FUNCTION_INDEX as i32,
                },
            ),
            if_isunmodified,
            if_ismodified,
        );
    }

    /// Strict: Does not tolerate any changes to the prototype map.
    /// Permissive: Allows changes to the prototype map except for the exec
    ///             property.
    pub unsafe fn BranchIfFastRegExp_Strict(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            <Flags<u32>>::base_new_T_a7beb(PrototypeCheckAssembler::kCheckPrototypePropertyConstness),
            __Cr_optional_15d95::<PrototypeCheckAssembler_DescriptorIndexNameValue>::__Cr_new_nullopt_t_7c9c5(nullopt),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn BranchIfFastRegExp_Permissive(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<HeapObject>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        Self::BranchIfFastRegExp(
            this,
            context,
            object,
            CodeStubAssembler::LoadMap(this as *mut CodeStubAssembler, object),
            <Flags<u32>>::base_new_T_a7beb(PrototypeCheckAssembler::kCheckFull),
            __Cr_optional_15d95::<PrototypeCheckAssembler_DescriptorIndexNameValue>::__Cr_new_nullopt_t_7c9c5(nullopt),
            if_isunmodified,
            if_ismodified,
        );
    }

    pub unsafe fn BranchIfRegExpResult(
        this: *mut Self,
        context: TNode<Context>,
        object: TNode<Object>,
        if_isunmodified: *mut CodeAssemblerLabel,
        if_ismodified: *mut CodeAssemblerLabel,
    ) {
        // Could be a Smi.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                this as *mut CodeStubAssembler,
                TNode::<MaybeObject>::new_T::<Object>(object),
            )),
            if_ismodified,
            goto_hint::kNone,
        );
        let map = CodeStubAssembler::LoadMap(
            this as *mut CodeStubAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                object,
                rt::EMPTY.as_ptr(),
            )),
        );
        let native_context = CodeStubAssembler::LoadNativeContext(this as *mut CodeStubAssembler, context);
        let initial_regexp_result_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::REGEXP_RESULT_MAP_INDEX as i32,
        );
        rt::local!(maybe_result_with_indices, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            maybe_result_with_indices,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _maybe_result_with_indices = rt::guard(maybe_result_with_indices);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_regexp_result_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7134.p() }),
            )),
            if_isunmodified,
            maybe_result_with_indices,
            branch_hint::kTrue,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, maybe_result_with_indices);
        let initial_regexp_result_with_indices_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::REGEXP_RESULT_WITH_INDICES_MAP_INDEX as i32,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                this as *mut CodeStubAssembler,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_regexp_result_with_indices_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_423c9.p() }),
            )),
            if_isunmodified,
            if_ismodified,
            branch_hint::kNone,
        );
    }

    pub unsafe fn RegExpExecAtom(
        this: *mut Self,
        context: TNode<Context>,
        data: TNode<AtomRegExpData>,
        subject_string: TNode<String_>,
        last_index: TNode<Smi>,
        result_offsets_vector: TNode<RawPtrT>,
        result_offsets_vector_length: TNode<Int32T>,
    ) -> TNode<UintPtrT> {
        let f = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::re_atom_exec_raw(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let result = CodeAssembler::UncheckedCast_Node_ptr::<IntPtrT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallCFunction_pair_MachineType_0b8e::<AtomRegExpData, String_, Int32T, RawPtrT, Int32T>(
                &raw mut (*this).base.base_CodeAssembler,
                f.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::IntPtr()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<AtomRegExpData>>(MachineType::TaggedPointer(), data),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<String_>>(
                    MachineType::TaggedPointer(),
                    subject_string,
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Int32T>>(
                    MachineType::Int32(),
                    CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, last_index),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<RawPtrT>>(
                    MachineType::Pointer(),
                    result_offsets_vector,
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Int32T>>(
                    MachineType::Int32(),
                    result_offsets_vector_length,
                ),
            ),
        );
        CodeAssembler::Unsigned(&raw mut (*this).base.base_CodeAssembler, TNode::<WordT>::new_T::<IntPtrT>(result))
    }
}

impl Generate {
    /// Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
    /// and {match_info} is updated on success.
    /// The slow path is implemented in RegExp::AtomExec.
    pub unsafe fn RegExpExecAtom(state: *mut CodeAssemblerState) {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::AtomExec.
        rt::local!(assembler, RegExpExecAtomAssembler);
        RegExpExecAtomAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RegExpExecAtom".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1340,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::RegExpExecAtom);
        RegExpExecAtomAssembler::GenerateRegExpExecAtomImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpExecAtomAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl rt::Destroy for RegExpExecAtomAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpExecAtomAssembler) { RegExpExecAtomAssembler::dtor(this) }
}

impl RegExpExecAtomAssembler {
    pub unsafe fn GenerateRegExpExecAtomImpl(this: *mut Self) {
        let regexp = Self::Parameter_JSRegExp(
            this,
            RegExpExecAtomDescriptor::kRegExp,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2bce0.p() }),
        );
        let subject_string = Self::Parameter_String_(
            this,
            RegExpExecAtomDescriptor::kString,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_afc6c.p() }),
        );
        let last_index = Self::Parameter_Smi(
            this,
            RegExpExecAtomDescriptor::kLastIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_074de.p() }),
        );
        let match_info = Self::Parameter_RegExpMatchInfo(
            this,
            RegExpExecAtomDescriptor::kMatchInfo,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_30af8.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            RegExpExecAtomDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05468.p() }),
        );
        let data = RegExpBuiltinsAssembler::LoadRegExpDataFromObject(
            this as *mut RegExpBuiltinsAssembler,
            TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
            offset_of!(JSRegExp, data_) as i32,
        );
        CodeStubAssembler::FastCheck(
            &raw mut (*this).base.base,
            CodeStubAssembler::HasInstanceType(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<RegExpData>(data),
                instance_types::ATOM_REG_EXP_DATA_TYPE,
            ),
        );
        // Callers ensure that last_index is in-bounds.
        let needle_string = CodeStubAssembler::LoadObjectField_String_(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<RegExpData>(data),
            offset_of!(AtomRegExpData, pattern_) as i32,
        );
        // ATOM patterns are guaranteed to not be the empty string (these are
        // intercepted and replaced in JSRegExp::Initialize.
        //
        // This is especially relevant for crbug.com/1075514: atom patterns are
        // non-empty and thus guaranteed not to match at the end of the string.
        let match_from = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, String_, Smi, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::StringIndexOf,
                TNode::<Object>::new_T::<Context>(context),
                subject_string,
                needle_string,
                last_index,
            ),
            rt::EMPTY.as_ptr(),
        ));
        rt::local!(if_failure, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_failure,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_failure = rt::guard(if_failure);
        rt::local!(if_success, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_success,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_success = rt::guard(if_success);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                &raw mut (*this).base.base,
                match_from,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, -1),
            )),
            if_failure,
            if_success,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_success);
        let kNumRegisters: u32 = 2;
        let match_to = CodeStubAssembler::SmiAdd(
            &raw mut (*this).base.base,
            match_from,
            CodeStubAssembler::LoadStringLengthAsSmi(&raw mut (*this).base.base, needle_string),
        );
        CodeStubAssembler::StoreObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(match_info),
            offset_of!(RegExpMatchInfo, number_of_capture_registers_) as i32,
            CodeAssembler::SmiConstant_Tagged_Smi(
                &raw mut (*this).base.base.base_CodeAssembler,
                Smi::FromUInt(kNumRegisters),
            ),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(match_info),
            offset_of!(RegExpMatchInfo, last_subject_) as i32,
            TNode::<Object>::new_T::<String_>(subject_string),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<RegExpMatchInfo>(match_info),
            offset_of!(RegExpMatchInfo, last_input_) as i32,
            TNode::<Object>::new_T::<String_>(subject_string),
        );
        CodeStubAssembler::UnsafeStoreArrayElement_RegExpMatchInfo(
            &raw mut (*this).base.base,
            match_info,
            0,
            match_from,
            SKIP_WRITE_BARRIER,
        );
        CodeStubAssembler::UnsafeStoreArrayElement_RegExpMatchInfo(
            &raw mut (*this).base.base,
            match_info,
            1,
            match_to,
            SKIP_WRITE_BARRIER,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<RegExpMatchInfo>(match_info),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_failure);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(&raw mut (*this).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::AtomExec.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSRegExp(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSRegExp> {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::AtomExec.
        CodeAssembler::Parameter_JSRegExp(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_RegExpMatchInfo(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<RegExpMatchInfo> {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::AtomExec.
        CodeAssembler::Parameter_RegExpMatchInfo(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::AtomExec.
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_String_(
        this: *mut Self,
        index: RegExpExecAtomDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<String_> {
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::AtomExec.
        CodeAssembler::Parameter_String_(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::ctor(this as *mut RegExpBuiltinsAssembler, state);
        // Fast path stub for ATOM regexps. String matching is done by StringIndexOf,
        // and {match_info} is updated on success.
        // The slow path is implemented in RegExp::AtomExec.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegExpBuiltinsAssembler::dtor(this as *mut RegExpBuiltinsAssembler); }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn FlagsGetter(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSAny>,
        is_fastpath: bool,
    ) -> TNode<String_> {
        rt::local!(result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor::<{ PhiMachineRepresentationOf_String_ }>(
            result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(runtime, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _runtime = rt::guard(runtime);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            done,
            &raw mut (*this).base.base_CodeAssembler,
            result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        if is_fastpath {
            CodeStubAssembler::GotoIfForceSlowPath(this as *mut CodeStubAssembler, runtime);
        }
        let isolate = CodeAssembler::isolate(&raw const (*this).base.base_CodeAssembler);
        let int_one = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1);
        rt::local!(var_length, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_length,
            CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_length = rt::guard(var_length);
        rt::local!(var_flags, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_flags,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_flags = rt::guard(var_flags);
        // First, count the number of characters we will need and check which flags
        // are set.

        if is_fastpath {
            // Refer to JSRegExp's flag property on the fast-path.
            let flags_smi =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeStubAssembler::LoadObjectField(
                        this as *mut CodeStubAssembler,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            JSAny,
                        >(
                            &raw mut (*this).base.base_CodeAssembler,
                            regexp,
                            rt::EMPTY.as_ptr(),
                        )),
                        offset_of!(JSRegExp, flags_) as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ));
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_flags,
                CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, flags_smi),
            );
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kHasIndices,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_2 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kGlobal,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_3 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kIgnoreCase,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_4 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kLinear,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_5 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kMultiline,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_6 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kDotAll,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_7 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kUnicode,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_8 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kUnicodeSets,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_9 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kSticky,
                    )),
                    next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
        } else {
            // Fall back to GetProperty stub on the slow-path.
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_flags, Self::IntPtrZero(this));
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_10 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"hasIndices".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kHasIndices as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_11 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"global".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_2 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kGlobal as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_12 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"ignoreCase".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_3 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kIgnoreCase as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_13 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"multiline".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_4 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kMultiline as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_14 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"dotAll".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_5 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kDotAll as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_15 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"unicode".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_6 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kUnicode as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_16 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"sticky".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_7 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kSticky as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_17 = rt::guard(next);
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"unicodeSets".as_ptr(),
                            __size_: 11,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_8 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kUnicodeSets as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_18 = rt::guard(next);
                let flag_value = CodeAssembler::UncheckedCast_Node_ptr::<Word32T>(
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssembler::Load(
                        &raw mut (*this).base.base_CodeAssembler,
                        MachineType::Uint8(),
                        CodeAssembler::ExternalConstant(
                            &raw mut (*this).base.base_CodeAssembler,
                            ExternalReference::address_of_enable_experimental_regexp_engine(),
                        )
                        .to_Node_ptr(),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::Word32And_TNode_Word32T(
                            &raw mut (*this).base.base_CodeAssembler,
                            flag_value,
                            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                                &raw mut (*this).base.base_CodeAssembler,
                                0xFF,
                            )),
                        ),
                        TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                            &raw mut (*this).base.base_CodeAssembler,
                            0,
                        )),
                    )),
                    next,
                    goto_hint::kNone,
                );
                let flag = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                    this as *mut CodeStubAssembler,
                    context,
                    regexp,
                    Handle::<Name>::new_T_172::<String_>(Factory::InternalizeUtf8String(
                        Isolate::factory(isolate),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"linear".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    )),
                ));
                rt::local!(if_isflagset, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_isflagset,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _if_isflagset_9 = rt::guard(if_isflagset);
                CodeStubAssembler::BranchIfToBooleanIsTrue(this as *mut CodeStubAssembler, flag, if_isflagset, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isflagset);
                TypedCodeAssemblerVariable::<Uint32T>::op_assign(
                    var_length,
                    CodeAssembler::Uint32Add(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                        CodeAssembler::Uint32Constant(&raw mut (*this).base.base_CodeAssembler, 1),
                    ),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_flags,
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::WordOr_TNode_IntPtrT(
                            &raw mut (*this).base.base_CodeAssembler,
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags),
                            CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                JSRegExp::kLinear as isize,
                            ),
                        )),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
        }
        // Allocate a string of the required length and fill it with the
        // corresponding char for each set flag.

        {
            let string = CodeAssembler_CheckedNode_Union_SeqOneByteString_String__1::to_TNode_SeqOneByteString(
                &mut CodeAssembler::Cast_T::<internal_Union_e13b5<SeqOneByteString, String_>>(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::AllocateSeqOneByteString(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        TypedCodeAssemblerVariable::<Uint32T>::value(var_length),
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            rt::local!(var_offset, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_offset,
                CodeAssembler::IntPtrSub_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::FieldSliceSeqOneByteStringChars(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        string,
                    )
                    .offset,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                ),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_offset = rt::guard(var_offset);
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_19 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kHasIndices,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'd' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_20 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kGlobal,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'g' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_21 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kIgnoreCase,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'i' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_22 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kLinear,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'l' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_23 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kMultiline,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'm' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_24 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kDotAll,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b's' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_25 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kUnicode,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'u' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_26 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kUnicodeSets,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'v' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_27 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord(
                        this as *mut CodeStubAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_flags)),
                        JSRegExp::kSticky,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let value = CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, b'y' as i32);
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    machine_representation::kWord8,
                    string.to_Node_ptr(),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
                    value.to_Node_ptr(),
                );
                TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                    var_offset,
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                        int_one,
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            if is_fastpath {
                TypedCodeAssemblerVariable::<String_>::op_assign(
                    result,
                    TNode::<String_>::new_T::<SeqOneByteString>(string),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, runtime);
                TypedCodeAssemblerVariable::<String_>::op_assign(
                    result,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            Runtime::kRegExpStringFromFlags,
                            TNode::<Object>::new_T::<Context>(context),
                            regexp,
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
                TypedCodeAssemblerVariable::<String_>::value(result)
            } else {
                TNode::<String_>::new_T::<SeqOneByteString>(string)
            }
        }
    }

    /// https://tc39.es/ecma262/#sec-regexpinitialize
    /// Runtime Semantics: RegExpInitialize ( obj, pattern, flags )
    pub unsafe fn RegExpInitialize(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        maybe_pattern: TNode<Object>,
        maybe_flags: TNode<Object>,
    ) -> TNode<Object> {
        // Normalize pattern.
        let pattern: TNode<Object> = {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            CodeStubAssembler::Select::<Object, { PhiMachineRepresentationOf_Object }>(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    maybe_pattern,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_adb93.p() }),
                ),
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_f2224(
                        t_1.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549 { this_: this },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_86969(
                        t_2.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550 { this_: this, context, maybe_pattern },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        };
        // Normalize flags.
        let flags: TNode<Object> = {
            rt::temp!(t_3, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_4, __Cr_function_7c2b3<TNode<Object>>);
            CodeStubAssembler::Select::<Object, { PhiMachineRepresentationOf_Object }>(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::IsUndefined(
                    this as *mut CodeStubAssembler,
                    maybe_flags,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_32580.p() }),
                ),
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_02a6a(
                        t_3.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554 { this_: this },
                    );
                    t_3.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_777e5(
                        t_4.p(),
                        RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555 { this_: this, context, maybe_flags },
                    );
                    t_4.live()
                },
                branch_hint::kNone,
            )
        };
        // Initialize.

        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob::<JSRegExp, Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kRegExpInitializeAndCompile,
            TNode::<Object>::new_T::<Context>(context),
            regexp,
            pattern,
            flags,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549 {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1549 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        CodeStubAssembler::EmptyStringConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: TNode<Context>,
    pub maybe_pattern: TNode<Object>,
}

impl RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1550 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        CodeStubAssembler::ToString_Inline(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).maybe_pattern,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554 {
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1554 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<InternalizedString>> {
        CodeStubAssembler::EmptyStringConstant((*this).this_ as *mut CodeStubAssembler)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: TNode<Context>,
    pub maybe_flags: TNode<Object>,
}

impl RegExpBuiltinsAssembler_RegExpInitialize_Lambda_1555 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<String_> {
        CodeStubAssembler::ToString_Inline(
            (*this).this_ as *mut CodeStubAssembler,
            (*this).context,
            (*this).maybe_flags,
        )
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-regexp-pattern-flags
    /// RegExp ( pattern, flags )
    pub unsafe fn RegExpConstructor(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
        rt::local!(assembler, RegExpConstructorAssembler);
        RegExpConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RegExpConstructor".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1565,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::RegExpConstructor);
        RegExpConstructorAssembler::GenerateRegExpConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpConstructorAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl rt::Destroy for RegExpConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpConstructorAssembler) { RegExpConstructorAssembler::dtor(this) }
}

impl RegExpConstructorAssembler {
    pub unsafe fn GenerateRegExpConstructorImpl(this: *mut Self) {
        let pattern = Self::Parameter_JSAny(
            this,
            Builtin_RegExpConstructor_InterfaceDescriptor::kPattern,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41992.p() }),
        );
        let flags = Self::Parameter_JSAny(
            this,
            Builtin_RegExpConstructor_InterfaceDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d28c1.p() }),
        );
        let new_target = Self::Parameter_JSAny(
            this,
            Builtin_RegExpConstructor_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6b36d.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_RegExpConstructor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_81656.p() }),
        );
        let isolate = CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler);
        rt::local!(var_flags, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            var_flags,
            flags,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_flags = rt::guard(var_flags);
        rt::local!(var_pattern, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            var_pattern,
            pattern,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_pattern = rt::guard(var_pattern);
        rt::local!(var_new_target, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            var_new_target,
            new_target,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_new_target = rt::guard(var_new_target);
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let regexp_function =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::REGEXP_FUNCTION_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let pattern_is_regexp = TorqueGeneratedExportedMacrosAssembler::IsRegExp(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            pattern,
        );
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    TNode::<Object>::new_T::<JSAny>(new_target),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f54b.p() }),
                )),
                next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                var_new_target,
                TNode::<JSAny>::new_T::<JSFunction>(regexp_function),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(pattern_is_regexp),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    TNode::<Object>::new_T::<JSAny>(flags),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d1a57.p() }),
                )),
                next,
                goto_hint::kNone,
            );
            let value = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
                &raw mut (*this).base.base,
                context,
                pattern,
                Handle::<Name>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_constructor_string_80644(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
            ));
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                    TNode::<Union_Smi_Object_aab6>::new_T::<JSFunction>(regexp_function),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_882b2.p() }),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::Return_TNode_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Object>::new_T::<JSAny>(pattern),
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_2 = rt::guard(next);
            rt::local!(if_patternisfastregexp, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_patternisfastregexp,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_patternisfastregexp = rt::guard(if_patternisfastregexp);
            rt::local!(if_patternisslowregexp, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_patternisslowregexp,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_patternisslowregexp = rt::guard(if_patternisslowregexp);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<JSAny>(pattern),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSRegExp(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        pattern,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
                if_patternisfastregexp,
                goto_hint::kNone,
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(pattern_is_regexp),
                if_patternisslowregexp,
                next,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_patternisfastregexp);
            let data = RegExpBuiltinsAssembler::LoadRegExpDataFromObject(
                this as *mut RegExpBuiltinsAssembler,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    pattern,
                    rt::EMPTY.as_ptr(),
                )),
                offset_of!(JSRegExp, data_) as i32,
            );
            let source = TNode::<JSAny>::new_T::<String_>(CodeStubAssembler::LoadObjectField_String_(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<RegExpData>(data),
                offset_of!(RegExpData, original_source_) as i32,
            ));
            TypedCodeAssemblerVariable::<JSAny>::op_assign(var_pattern, source);
            {
                rt::local!(inner_next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    inner_next,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _inner_next = rt::guard(inner_next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        &raw mut (*this).base.base,
                        TNode::<Object>::new_T::<JSAny>(flags),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_507b9.p(),
                        }),
                    )),
                    inner_next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<JSAny>::op_assign(
                    var_flags,
                    TNode::<JSAny>::new_T::<String_>(RegExpBuiltinsAssembler::FlagsGetter(
                        this as *mut RegExpBuiltinsAssembler,
                        context,
                        pattern,
                        true,
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, inner_next);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, inner_next);
            }
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_patternisslowregexp);
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                var_pattern,
                CodeStubAssembler::GetProperty(
                    &raw mut (*this).base.base,
                    context,
                    pattern,
                    Handle::<Name>::new_T_172::<InternalizedString>(
                        FactoryBase::<Factory>::internal_source_string_897fb(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                ),
            );
            {
                rt::local!(inner_next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    inner_next,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _inner_next_2 = rt::guard(inner_next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        &raw mut (*this).base.base,
                        TNode::<Object>::new_T::<JSAny>(flags),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_679f1.p(),
                        }),
                    )),
                    inner_next,
                    goto_hint::kNone,
                );
                TypedCodeAssemblerVariable::<JSAny>::op_assign(
                    var_flags,
                    CodeStubAssembler::GetProperty(
                        &raw mut (*this).base.base,
                        context,
                        pattern,
                        Handle::<Name>::new_T_172::<InternalizedString>(
                            FactoryBase::<Factory>::internal_flags_string_815e3(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                    ),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, inner_next);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, inner_next);
            }
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // Allocate.

        rt::local!(var_regexp, TypedCodeAssemblerVariable<JSRegExp>);
        TypedCodeAssemblerVariable::<JSRegExp>::ctor::<{ PhiMachineRepresentationOf_JSRegExp }>(
            var_regexp,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_regexp = rt::guard(var_regexp);
        {
            rt::local!(allocate_jsregexp, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                allocate_jsregexp,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _allocate_jsregexp = rt::guard(allocate_jsregexp);
            rt::local!(allocate_generic, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                allocate_generic,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _allocate_generic = rt::guard(allocate_generic);
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_3 = rt::guard(next);
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                    &raw mut (*this).base.base,
                    TNode::<Union_Smi_Object_aab6>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(
                        var_new_target,
                    )),
                    TNode::<Union_Smi_Object_aab6>::new_T::<JSFunction>(regexp_function),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5119.p() }),
                )),
                allocate_jsregexp,
                allocate_generic,
                branch_hint::kNone,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, allocate_jsregexp);
            let initial_map = <CodeAssembler_CheckedNode<Union_JSReceiver_Map_Tuple2_TheHole, true>>::to_TNode_Map(
                &mut CodeAssembler::Cast_T::<Union_JSReceiver_Map_Tuple2_TheHole>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base.base, regexp_function),
                    rt::EMPTY.as_ptr(),
                ),
            );
            TypedCodeAssemblerVariable::<JSRegExp>::op_assign(
                var_regexp,
                <CodeAssembler_CheckedNode<JSObject, true>>::to_TNode_JSRegExp(&mut CodeAssembler::Cast_T::<JSObject>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::AllocateJSObjectFromMap(
                        &raw mut (*this).base.base,
                        initial_map,
                        __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                        __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                        <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                        CodeStubAssembler::kNoSlackTracking,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, allocate_generic);
            {
                rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
                ConstructorBuiltinsAssembler::ctor(
                    constructor_assembler,
                    CodeAssembler::state(&raw mut (*this).base.base.base_CodeAssembler),
                );
                let _constructor_assembler = rt::guard(constructor_assembler);
                TypedCodeAssemblerVariable::<JSRegExp>::op_assign(
                    var_regexp,
                    <CodeAssembler_CheckedNode<JSObject, true>>::to_TNode_JSRegExp(&mut CodeAssembler::Cast_T::<
                        JSObject,
                    >(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        ConstructorBuiltinsAssembler::FastNewObject(
                            constructor_assembler,
                            context,
                            regexp_function,
                            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSReceiver(
                                &mut CodeAssembler::Cast_T::<JSAny>(
                                    &raw mut (*this).base.base.base_CodeAssembler,
                                    TypedCodeAssemblerVariable::<JSAny>::value(var_new_target),
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        // Clear data field, as a GC can be triggered before it is initialized with a
        // correct trusted pointer handle.
        CodeStubAssembler::ClearTrustedPointerField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSRegExp>(TypedCodeAssemblerVariable::<JSRegExp>::value(var_regexp)),
            offset_of!(JSRegExp, data_) as i32,
        );
        let result = RegExpBuiltinsAssembler::RegExpInitialize(
            this as *mut RegExpBuiltinsAssembler,
            context,
            TypedCodeAssemblerVariable::<JSRegExp>::value(var_regexp),
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(var_pattern)),
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(var_flags)),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::ctor(this as *mut RegExpBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-regexp-pattern-flags
        // RegExp ( pattern, flags )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegExpBuiltinsAssembler::dtor(this as *mut RegExpBuiltinsAssembler); }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-regexp.prototype.compile
    /// RegExp.prototype.compile ( pattern, flags )
    pub unsafe fn RegExpPrototypeCompile(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
        rt::local!(assembler, RegExpPrototypeCompileAssembler);
        RegExpPrototypeCompileAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"RegExpPrototypeCompile".as_ptr(),
            c"../../src/builtins/builtins-regexp-gen.cc".as_ptr(),
            1692,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base, builtin::RegExpPrototypeCompile);
        RegExpPrototypeCompileAssembler::GenerateRegExpPrototypeCompileImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpPrototypeCompileAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl rt::Destroy for RegExpPrototypeCompileAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpPrototypeCompileAssembler) { RegExpPrototypeCompileAssembler::dtor(this) }
}

impl RegExpPrototypeCompileAssembler {
    pub unsafe fn GenerateRegExpPrototypeCompileImpl(this: *mut Self) {
        let maybe_receiver = Self::Parameter_Object(
            this,
            Builtin_RegExpPrototypeCompile_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1d79d.p() }),
        );
        let maybe_pattern = Self::Parameter_Object(
            this,
            Builtin_RegExpPrototypeCompile_InterfaceDescriptor::kPattern,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f475f.p() }),
        );
        let maybe_flags = Self::Parameter_Object(
            this,
            Builtin_RegExpPrototypeCompile_InterfaceDescriptor::kFlags,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4b40a.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_RegExpPrototypeCompile_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5eb75.p() }),
        );
        // TODO(olivf): Since this is a legacy feature the hope is it is not heavily
        // relied upon. In case it turns out to be too performance critical we might
        // need to do something more clever here (e.g., a self-patching builtin) to
        // avoid the cost of a runtime call.
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<Smi, Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kIncrementUseCounter,
            TNode::<Object>::new_T::<Context>(context),
            CodeAssembler::compiler_SmiConstant_T_668_08d8b(
                &raw mut (*this).base.base.base_CodeAssembler,
                crate::include::v8_isolate::Isolate::kRegExpCompile,
            ),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base,
            context,
            maybe_receiver,
            instance_types::JS_REG_EXP_TYPE,
            c"RegExp.prototype.compile".as_ptr(),
        );
        let receiver =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSRegExp(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(var_flags, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_flags,
            maybe_flags,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_flags = rt::guard(var_flags);
        rt::local!(var_pattern, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_pattern,
            maybe_pattern,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_pattern = rt::guard(var_pattern);
        // Handle a JSRegExp pattern.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(next);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<Object>(maybe_pattern),
                )),
                next,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSRegExp(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            maybe_pattern,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                next,
                goto_hint::kNone,
            );
            // {maybe_flags} must be undefined in this case, otherwise throw.
            {
                rt::local!(maybe_flags_is_undefined, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    maybe_flags_is_undefined,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _maybe_flags_is_undefined = rt::guard(maybe_flags_is_undefined);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                        &raw mut (*this).base.base,
                        maybe_flags,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_0c9c5.p(),
                        }),
                    )),
                    maybe_flags_is_undefined,
                    goto_hint::kNone,
                );
                CodeStubAssembler::ThrowTypeError(
                    &raw mut (*this).base.base,
                    context,
                    message_template::kRegExpFlags,
                    std::ptr::null::<i8>(),
                    std::ptr::null::<i8>(),
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, maybe_flags_is_undefined);
            }
            let pattern =
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSRegExp(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    maybe_pattern,
                    rt::EMPTY.as_ptr(),
                ));
            let new_flags = RegExpBuiltinsAssembler::FlagsGetter(
                this as *mut RegExpBuiltinsAssembler,
                context,
                TNode::<JSAny>::new_T::<JSRegExp>(pattern),
                true,
            );
            let data = RegExpBuiltinsAssembler::LoadRegExpDataFromObject(
                this as *mut RegExpBuiltinsAssembler,
                TNode::<HeapObject>::new_T::<JSRegExp>(pattern),
                offset_of!(JSRegExp, data_) as i32,
            );
            let new_pattern = TNode::<Object>::new_T::<String_>(CodeStubAssembler::LoadObjectField_String_(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<RegExpData>(data),
                offset_of!(RegExpData, original_source_) as i32,
            ));
            TypedCodeAssemblerVariable::<Object>::op_assign(var_flags, TNode::<Object>::new_T::<String_>(new_flags));
            TypedCodeAssemblerVariable::<Object>::op_assign(var_pattern, new_pattern);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next);
        }
        let result = RegExpBuiltinsAssembler::RegExpInitialize(
            this as *mut RegExpBuiltinsAssembler,
            context,
            receiver,
            TypedCodeAssemblerVariable::<Object>::value(var_pattern),
            TypedCodeAssemblerVariable::<Object>::value(var_flags),
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, result);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::ctor(this as *mut RegExpBuiltinsAssembler, state);
        // https://tc39.es/ecma262/#sec-regexp.prototype.compile
        // RegExp.prototype.compile ( pattern, flags )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegExpBuiltinsAssembler::dtor(this as *mut RegExpBuiltinsAssembler); }
}

impl RegExpBuiltinsAssembler {
    /// Fast-path implementation for flag checks on an unmodified JSRegExp instance.
    pub unsafe fn FastFlagGetter(this: *mut Self, regexp: TNode<JSRegExp>, flag: JSRegExp_Flag) -> TNode<BoolT> {
        let flags = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
                offset_of!(JSRegExp, flags_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        let mask = CodeAssembler::compiler_SmiConstant_T_668_08d8b(&raw mut (*this).base.base_CodeAssembler, flag);
        CodeAssembler::ReinterpretCast::<BoolT>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::SmiToInt32(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::SmiShr(
                    this as *mut CodeStubAssembler,
                    CodeStubAssembler::SmiAnd(this as *mut CodeStubAssembler, flags, mask),
                    CountTrailingZeros_i32_32(flag as i32) as i32,
                ),
            )
            .to_Node_ptr(),
        )
    }

    pub unsafe fn AdvanceStringIndex(
        this: *mut Self,
        string: TNode<String_>,
        index: TNode_Number,
        is_unicode: TNode<BoolT>,
        is_fastpath: bool,
    ) -> TNode_Number {
        // Default to last_index + 1.
        // TODO(pwong): Consider using TrySmiAdd for the fast path to reduce generated
        // code.
        let index_plus_one = CodeStubAssembler::NumberInc(this as *mut CodeStubAssembler, index);
        rt::local!(var_result, TypedCodeAssemblerVariable_Number);
        TypedCodeAssemblerVariable_Number::ctor_T::<{ PhiMachineRepresentationOf_Number }>(
            var_result,
            index_plus_one,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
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
            const { assert!(String_::kMaxLength + 2 < Smi::kMaxValue as u32) };
            // CSA_CHECK kept as defense-in-depth against unexpected fast-path overflow.
            CodeStubAssembler::FastCheck(
                this as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedIsPositiveSmi(
                    this as *mut CodeStubAssembler,
                    TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(index_plus_one),
                ),
            );
        }
        rt::local!(if_isunicode, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_isunicode,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_isunicode = rt::guard(if_isunicode);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(is_unicode),
            out,
            goto_hint::kNone,
        );
        // Keep this unconditional (even on the fast path) just to be safe.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsPositiveSmi(
                this as *mut CodeStubAssembler,
                TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(index_plus_one),
            )),
            if_isunicode,
            out,
            branch_hint::kTrue,
        );
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_isunicode);
        let string_length = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::LoadStringLengthAsWord(
                this as *mut CodeStubAssembler,
                string,
            )),
        );
        let untagged_plus_one = CodeAssembler::Unsigned(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(
                this as *mut CodeStubAssembler,
                CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                    internal_Union_e13b5<Smi, HeapNumber>,
                >(
                    &raw mut (*this).base.base_CodeAssembler,
                    index_plus_one,
                    rt::EMPTY.as_ptr(),
                )),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(untagged_plus_one),
                TNode::<WordT>::new_T::<UintPtrT>(string_length),
            )),
            out,
            goto_hint::kFallthrough,
        );
        let lead = TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::StringCharCodeAt(
            this as *mut CodeStubAssembler,
            string,
            CodeAssembler::Unsigned(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(CodeStubAssembler::SmiUntag(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                        internal_Union_e13b5<Smi, HeapNumber>,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        index,
                        rt::EMPTY.as_ptr(),
                    )),
                )),
            ),
        ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    lead,
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xD800,
                )),
            )),
            out,
            goto_hint::kLabel,
        );
        let trail = TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::StringCharCodeAt(
            this as *mut CodeStubAssembler,
            string,
            untagged_plus_one,
        ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32And_TNode_Int32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    trail,
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0xFC00),
                )),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0xDC00,
                )),
            )),
            out,
            goto_hint::kNone,
        );
        // At a surrogate pair, return index + 2.
        let index_plus_two = CodeStubAssembler::NumberInc(this as *mut CodeStubAssembler, index_plus_one);
        TypedCodeAssemblerVariable_Number::op_assign(var_result, index_plus_two);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        TypedCodeAssemblerVariable_Number::value(var_result)
    }
}

impl RegExpMatchAllAssembler {
    /// https://tc39.es/ecma262/#sec-createregexpstringiterator
    /// CreateRegExpStringIterator ( R, S, global, fullUnicode )
    pub unsafe fn CreateRegExpStringIterator(
        this: *mut Self,
        native_context: TNode<NativeContext>,
        regexp: TNode<JSAny>,
        string: TNode<String_>,
        global: TNode<BoolT>,
        full_unicode: TNode<BoolT>,
    ) -> TNode<JSAny> {
        let map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::INITIAL_REGEXP_STRING_ITERATOR_PROTOTYPE_MAP_INDEX as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        // 4. Let iterator be ObjectCreate(%RegExpStringIteratorPrototype%, «
        // [[IteratingRegExp]], [[IteratedString]], [[Global]], [[Unicode]],
        // [[Done]] »).
        let iterator = CodeStubAssembler::Allocate(
            &raw mut (*this).base.base,
            size_of::<JSRegExpStringIterator>() as i32,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(&raw mut (*this).base.base, iterator, map);
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, base.base.properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, base.elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        // 5. Set iterator.[[IteratingRegExp]] to R.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<JSAny, { internal_value_ba666 }>(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, iterating_reg_exp_) as i32,
            regexp,
        );
        // 6. Set iterator.[[IteratedString]] to S.
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<String_, { internal_value_39b55 }>(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, iterated_string_) as i32,
            string,
        );
        // 7. Set iterator.[[Global]] to global.
        // 8. Set iterator.[[Unicode]] to fullUnicode.
        // 9. Set iterator.[[Done]] to false.
        let global_flag = CodeAssembler::Word32Shl_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::ReinterpretCast::<Int32T>(
                &raw mut (*this).base.base.base_CodeAssembler,
                global.to_Node_ptr(),
            ),
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, base_kShift_41d33),
        );
        let unicode_flag = CodeAssembler::Word32Shl_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::ReinterpretCast::<Int32T>(
                &raw mut (*this).base.base.base_CodeAssembler,
                full_unicode.to_Node_ptr(),
            ),
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, base_kShift_e82a8),
        );
        let iterator_flags = CodeAssembler::Word32Or_TNode_Int32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            global_flag,
            unicode_flag,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSRegExpStringIterator, flags_) as i32,
            CodeStubAssembler::SmiFromInt32(&raw mut (*this).base.base, iterator_flags),
        );
        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<HeapObject>(
            &raw mut (*this).base.base.base_CodeAssembler,
            iterator,
            rt::EMPTY.as_ptr(),
        ))
    }
}

impl RegExpBuiltinsAssembler {
    /// Generates the fast path for @@split. {regexp} is an unmodified, non-sticky
    /// JSRegExp, {string} is a String, and {limit} is a Smi.
    pub unsafe fn RegExpPrototypeSplitBody(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        string: TNode<String_>,
        limit: TNode<Smi>,
    ) -> TNode<JSArray> {
        let int_limit = CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, limit);
        let elements_kind = PACKED_ELEMENTS;
        rt::local!(var_result, TypedCodeAssemblerVariable<JSArray>);
        TypedCodeAssemblerVariable::<JSArray>::ctor::<{ PhiMachineRepresentationOf_JSArray }>(
            var_result,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(done_no_result_vector, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            done_no_result_vector,
            &raw mut (*this).base.base_CodeAssembler,
            var_result as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_no_result_vector = rt::guard(done_no_result_vector);
        rt::local!(return_empty_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_empty_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _return_empty_array = rt::guard(return_empty_array);
        // Exception handling is necessary to free any allocated memory.
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        // Allocate the results vector. Allocate space for exactly one result,
        // forcing the engine to return after each match. This is necessary due to
        // the specialized AdvanceStringIndex logic below.
        let data = Self::LoadRegExpDataFromObject(
            this,
            TNode::<HeapObject>::new_T::<JSRegExp>(regexp),
            offset_of!(JSRegExp, data_) as i32,
        );
        // Only an unlimited split is cacheable, since the cached array holds every
        // part. v8_flags.regexp_results_cache is a mksnapshot-time constant here, so
        // it is checked in ResultsCache::{Lookup,Enter} instead.
        let is_cacheable = CodeAssembler::Word32And_TNode_BoolT(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::SmiEqual(
                this as *mut CodeStubAssembler,
                limit,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, Smi::kMaxValue),
            ),
            CodeStubAssembler::IsInternalizedString(
                this as *mut CodeStubAssembler,
                TNode::<HeapObject>::new_T::<String_>(string),
            ),
        );
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _next = rt::guard(next);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_cacheable),
                next,
                goto_hint::kNone,
            );
            Self::TryRegExpSplitCacheLookup(this, context, regexp, data, string, var_result, done_no_result_vector);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
        }
        let capture_count = Self::LoadCaptureCount(this, data);
        let register_count_per_match = Self::RegistersForCaptureCount(this, capture_count);
        let mut result_offsets_vector = TNode::<RawPtrT>::new();
        let mut result_offsets_vector_is_dynamic = TNode::<BoolT>::new();
        let mut t_2 = Self::LoadOrAllocateRegExpResultVector(this, register_count_per_match);
        tuple_19fe::op_assign_TNode_RawPtrT_TNode_BoolT_0(
            &mut tie_TNode_RawPtrT_TNode_BoolT(
                &raw mut result_offsets_vector,
                &raw mut result_offsets_vector_is_dynamic,
            ),
            &raw mut t_2,
        );
        let result_offsets_vector_length =
            CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, register_count_per_match);
        {
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            // If the limit is zero, return an empty array.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    limit,
                    Self::SmiZero(this),
                )),
                return_empty_array,
                goto_hint::kNone,
            );
            let string_length = CodeStubAssembler::LoadStringLengthAsSmi(this as *mut CodeStubAssembler, string);
            // If passed the empty {string}, return either an empty array or a singleton
            // array depending on whether the {regexp} matches.
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_2 = rt::guard(next);
                rt::local!(if_stringisempty, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    if_stringisempty,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kDeferred,
                );
                let _if_stringisempty = rt::guard(if_stringisempty);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                        this as *mut CodeStubAssembler,
                        string_length,
                        Self::SmiZero(this),
                    )),
                    if_stringisempty,
                    next,
                    branch_hint::kFalse,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_stringisempty);
                {
                    let num_matches = CodeAssembler::UncheckedCast::<UintPtrT, IntPtrT>(
                        &raw mut (*this).base.base_CodeAssembler,
                        Self::RegExpExecInternal(
                            this,
                            context,
                            regexp,
                            data,
                            string,
                            TNode_Number::new_T::<Smi>(Self::SmiZero(this)),
                            result_offsets_vector,
                            result_offsets_vector_length,
                        ),
                    );
                    rt::local!(if_matched, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_matched,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_matched = rt::guard(if_matched);
                    rt::local!(if_not_matched, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        if_not_matched,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _if_not_matched = rt::guard(if_not_matched);
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(num_matches),
                            TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                                &raw mut (*this).base.base_CodeAssembler,
                                0,
                            )),
                        )),
                        if_not_matched,
                        if_matched,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_matched);
                    let last_match_info = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_RegExpMatchInfo(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                                context,
                                Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    Self::InitializeMatchInfoFromRegisters(
                        this,
                        context,
                        last_match_info,
                        register_count_per_match,
                        string,
                        result_offsets_vector,
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, return_empty_array);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_not_matched);
                    let length = CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 1);
                    let capacity = CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1);
                    let allocation_site =
                        __Cr_optional_15d95::<TNode<AllocationSite>>::__Cr_new_nullopt_t_7c9c5(nullopt);
                    let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
                        this as *mut CodeStubAssembler,
                        elements_kind,
                        <CodeAssembler_CheckedNode<Context, true>>::to_TNode_NativeContext(
                            &mut CodeAssembler::Cast_T::<Context>(
                                &raw mut (*this).base.base_CodeAssembler,
                                context,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    );
                    TypedCodeAssemblerVariable::<JSArray>::op_assign(var_result, CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__909cd(this as *mut CodeStubAssembler, elements_kind, array_map, capacity, length, allocation_site, <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone)));
                    let fixed_array = <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(
                        &mut CodeAssembler::Cast_T::<FixedArrayBase>(
                            &raw mut (*this).base.base_CodeAssembler,
                            CodeStubAssembler::LoadElements(
                                this as *mut CodeStubAssembler,
                                TNode::<JSObject>::new_T::<JSArray>(TypedCodeAssemblerVariable::<JSArray>::value(
                                    var_result,
                                )),
                            ),
                            rt::EMPTY.as_ptr(),
                        ),
                    );
                    CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_Object(
                        this as *mut CodeStubAssembler,
                        fixed_array,
                        0,
                        TNode::<Object>::new_T::<String_>(string),
                        UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            // Loop preparations.

            rt::local!(array, GrowableFixedArray);
            GrowableFixedArray::ctor(array, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
            let _array = rt::guard(array);
            rt::local!(var_last_matched_until, TypedCodeAssemblerVariable<Smi>);
            TypedCodeAssemblerVariable::<Smi>::ctor_T::<{ PhiMachineRepresentationOf_Smi }>(
                var_last_matched_until,
                Self::SmiZero(this),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_last_matched_until = rt::guard(var_last_matched_until);
            rt::local!(var_next_search_from, TypedCodeAssemblerVariable<Smi>);
            TypedCodeAssemblerVariable::<Smi>::ctor_T::<{ PhiMachineRepresentationOf_Smi }>(
                var_next_search_from,
                Self::SmiZero(this),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_next_search_from = rt::guard(var_next_search_from);
            // Whether the loop wrote LastMatchInfo. Only then may a hit replay it.
            rt::local!(var_did_match, TypedCodeAssemblerVariable<BoolT>);
            TypedCodeAssemblerVariable::<BoolT>::ctor_T::<{ PhiMachineRepresentationOf }>(
                var_did_match,
                CodeAssembler::Int32FalseConstant(&raw mut (*this).base.base_CodeAssembler),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_did_match = rt::guard(var_did_match);
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                loop_,
                &raw mut (*this).base.base_CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[
                        GrowableFixedArray::var_array(array) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_length(array) as *mut CodeAssemblerVariable,
                        GrowableFixedArray::var_capacity(array) as *mut CodeAssemblerVariable,
                        var_last_matched_until as *mut CodeAssemblerVariable,
                        var_next_search_from as *mut CodeAssemblerVariable,
                        var_did_match as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 6]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 6,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(loop_);
            rt::local!(push_suffix_and_out, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                push_suffix_and_out,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _push_suffix_and_out = rt::guard(push_suffix_and_out);
            rt::local!(out, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
            let _out = rt::guard(out);
            rt::local!(out_cacheable, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                out_cacheable,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _out_cacheable = rt::guard(out_cacheable);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, loop_);
            let next_search_from = TypedCodeAssemblerVariable::<Smi>::value(var_next_search_from);
            let last_matched_until = TypedCodeAssemblerVariable::<Smi>::value(var_last_matched_until);
            // We're done if we've reached the end of the string.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    next_search_from,
                    string_length,
                )),
                push_suffix_and_out,
                goto_hint::kNone,
            );
            // Search for the given {regexp}.

            let num_matches = CodeAssembler::UncheckedCast::<UintPtrT, IntPtrT>(
                &raw mut (*this).base.base_CodeAssembler,
                Self::RegExpExecInternal(
                    this,
                    context,
                    regexp,
                    data,
                    string,
                    TNode_Number::new_T::<Smi>(next_search_from),
                    result_offsets_vector,
                    result_offsets_vector_length,
                ),
            );
            // We're done if no match was found.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(num_matches),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                push_suffix_and_out,
                goto_hint::kNone,
            );
            let match_from_int32 = CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                    &raw mut (*this).base.base_CodeAssembler,
                    MachineType::Int32(),
                    result_offsets_vector.to_Node_ptr(),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0).to_Node_ptr(),
                ),
            );
            let match_from = CodeStubAssembler::SmiFromInt32(this as *mut CodeStubAssembler, match_from_int32);
            // We're also done if the match is at the end of the string.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    this as *mut CodeStubAssembler,
                    match_from,
                    string_length,
                )),
                push_suffix_and_out,
                goto_hint::kNone,
            );
            // Set the LastMatchInfo.
            // TODO(jgruber): We could elide all but the last of these. BUT this is
            // tricky due to how we omit any match at the end of the string, which
            // makes it hard to tell if we're at the 'last match except for
            // empty-match-at-end-of-string'.
            let mut match_info = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_RegExpMatchInfo(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        context,
                        Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                    ),
                    rt::EMPTY.as_ptr(),
                ),
            );
            match_info = Self::InitializeMatchInfoFromRegisters(
                this,
                context,
                match_info,
                register_count_per_match,
                string,
                result_offsets_vector,
            );
            TypedCodeAssemblerVariable::<BoolT>::op_assign(
                var_did_match,
                CodeAssembler::Int32TrueConstant(&raw mut (*this).base.base_CodeAssembler),
            );
            let match_to = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
                this as *mut CodeStubAssembler,
                match_info,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
                0,
            );
            // Advance index and continue if the match is empty.
            {
                rt::local!(next, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    next,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _next_3 = rt::guard(next);
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                        this as *mut CodeStubAssembler,
                        match_to,
                        next_search_from,
                    )),
                    next,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                        this as *mut CodeStubAssembler,
                        match_to,
                        last_matched_until,
                    )),
                    next,
                    goto_hint::kNone,
                );
                let is_unicode = CodeAssembler::Word32Or(
                    &raw mut (*this).base.base_CodeAssembler,
                    Self::FastFlagGetter(this, regexp, JSRegExp::kUnicode),
                    Self::FastFlagGetter(this, regexp, JSRegExp::kUnicodeSets),
                );
                let new_next_search_from = Self::AdvanceStringIndex(
                    this,
                    string,
                    TNode_Number::new_T::<Smi>(next_search_from),
                    is_unicode,
                    true,
                );
                TypedCodeAssemblerVariable::<Smi>::op_assign(
                    var_next_search_from,
                    CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                        internal_Union_e13b5<Smi, HeapNumber>,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        new_next_search_from,
                        rt::EMPTY.as_ptr(),
                    )),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, next);
            }
            // A valid match was found, add the new substring to the array.
            let from = last_matched_until;
            let to = match_from;
            GrowableFixedArray::Push(
                array,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, Smi, Smi, Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::SubString,
                    TNode::<Object>::new_T::<Context>(context),
                    string,
                    from,
                    to,
                ),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(GrowableFixedArray::length(array)),
                    TNode::<WordT>::new_T::<IntPtrT>(int_limit),
                )),
                out,
                goto_hint::kNone,
            );
            // Add all captures to the array.
            {
                let int_num_registers =
                    CodeStubAssembler::PositiveSmiUntag(this as *mut CodeStubAssembler, register_count_per_match);
                rt::local!(var_reg, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_reg,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_reg = rt::guard(var_reg);
                rt::local!(nested_loop, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                    nested_loop,
                    &raw mut (*this).base.base_CodeAssembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin_: &[
                            GrowableFixedArray::var_array(array) as *mut CodeAssemblerVariable,
                            GrowableFixedArray::var_length(array) as *mut CodeAssemblerVariable,
                            GrowableFixedArray::var_capacity(array) as *mut CodeAssemblerVariable,
                            var_reg as *mut CodeAssemblerVariable,
                        ] as *const [*mut CodeAssemblerVariable; 4]
                            as *const *mut CodeAssemblerVariable,
                        __size_: 4,
                    },
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _nested_loop = rt::guard(nested_loop);
                rt::local!(nested_loop_out, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    nested_loop_out,
                    &raw mut (*this).base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _nested_loop_out = rt::guard(nested_loop_out);
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_reg)),
                        TNode::<WordT>::new_T::<IntPtrT>(int_num_registers),
                    )),
                    nested_loop,
                    nested_loop_out,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, nested_loop);
                {
                    let reg = TypedCodeAssemblerVariable::<IntPtrT>::value(var_reg);
                    let from = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
                        this as *mut CodeStubAssembler,
                        match_info,
                        reg,
                        0,
                    );
                    let to = CodeStubAssembler::LoadArrayElement_RegExpMatchInfo_IntPtrT(
                        this as *mut CodeStubAssembler,
                        match_info,
                        reg,
                        1 * kTaggedSize,
                    );
                    rt::local!(select_capture, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        select_capture,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _select_capture = rt::guard(select_capture);
                    rt::local!(select_undefined, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        select_undefined,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _select_undefined = rt::guard(select_undefined);
                    rt::local!(store_value, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        store_value,
                        &raw mut (*this).base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _store_value = rt::guard(store_value);
                    rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
                    TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
                        var_value,
                        &raw mut (*this).base.base_CodeAssembler,
                    );
                    let _var_value = rt::guard(var_value);
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                            this as *mut CodeStubAssembler,
                            to,
                            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, -1),
                        )),
                        select_undefined,
                        select_capture,
                        branch_hint::kNone,
                    );
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, select_capture);
                    TypedCodeAssemblerVariable::<Object>::op_assign(
                        var_value,
                        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, Smi, Smi, Object>(
                            &raw mut (*this).base.base_CodeAssembler,
                            builtin::SubString,
                            TNode::<Object>::new_T::<Context>(context),
                            string,
                            from,
                            to,
                        ),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, store_value);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, select_undefined);
                    TypedCodeAssemblerVariable::<Object>::op_assign(
                        var_value,
                        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                            this as *mut CodeStubAssembler,
                        )),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, store_value);
                    CodeStubAssembler::Bind(this as *mut CodeStubAssembler, store_value);
                    GrowableFixedArray::Push(array, TypedCodeAssemblerVariable::<Object>::value(var_value));
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(GrowableFixedArray::length(array)),
                            TNode::<WordT>::new_T::<IntPtrT>(int_limit),
                        )),
                        out,
                        goto_hint::kNone,
                    );
                    let new_reg = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        reg,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 2),
                    );
                    TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_reg, new_reg);
                    CodeAssembler::Branch_TNode_IntegralT(
                        &raw mut (*this).base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                            &raw mut (*this).base.base_CodeAssembler,
                            TNode::<WordT>::new_T::<IntPtrT>(new_reg),
                            TNode::<WordT>::new_T::<IntPtrT>(int_num_registers),
                        )),
                        nested_loop,
                        nested_loop_out,
                        branch_hint::kNone,
                    );
                }
                CodeStubAssembler::Bind(this as *mut CodeStubAssembler, nested_loop_out);
            }
            TypedCodeAssemblerVariable::<Smi>::op_assign(var_last_matched_until, match_to);
            TypedCodeAssemblerVariable::<Smi>::op_assign(var_next_search_from, match_to);
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, push_suffix_and_out);
            let from = TypedCodeAssemblerVariable::<Smi>::value(var_last_matched_until);
            let to = string_length;
            GrowableFixedArray::Push(
                array,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, Smi, Smi, Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    builtin::SubString,
                    TNode::<Object>::new_T::<Context>(context),
                    string,
                    from,
                    to,
                ),
            );
            CodeAssembler::Branch_TNode_IntegralT(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(is_cacheable),
                out_cacheable,
                out,
                branch_hint::kNone,
            );
            // Only reached when the split ran to the end of the subject. A split cut
            // short by {limit} exits through {out} and must not be cached.
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out_cacheable);
            TypedCodeAssemblerVariable::<JSArray>::op_assign(var_result, GrowableFixedArray::ToJSArray(array, context));
            // Snapshot rather than reconstruct which match was the last one: the
            // final match may contribute no element, e.g. one at the end of the
            // subject.
            let last_match_cache =
                Self::SnapshotLastMatchInfo(this, context, TypedCodeAssemblerVariable::<BoolT>::value(var_did_match));
            let function = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::re_split_cache_enter(),
            );
            let isolate_ptr = CodeAssembler::ExternalConstant(
                &raw mut (*this).base.base_CodeAssembler,
                ExternalReference::isolate_address(),
            );
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_T_T_T_1647::<
                ExternalReference,
                String_,
                JSRegExp,
                JSArray,
                FixedArray,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                function.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(MachineType::AnyTagged()),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(
                    MachineType::Pointer(),
                    isolate_ptr,
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<String_>>(MachineType::AnyTagged(), string),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSRegExp>>(MachineType::AnyTagged(), regexp),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<JSArray>>(
                    MachineType::AnyTagged(),
                    TypedCodeAssemblerVariable::<JSArray>::value(var_result),
                ),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<FixedArray>>(
                    MachineType::AnyTagged(),
                    last_match_cache,
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
            TypedCodeAssemblerVariable::<JSArray>::op_assign(var_result, GrowableFixedArray::ToJSArray(array, context));
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
            CodeStubAssembler::Bind(this as *mut CodeStubAssembler, return_empty_array);
            let length = Self::SmiZero(this);
            let capacity = Self::IntPtrZero(this);
            let allocation_site = __Cr_optional_15d95::<TNode<AllocationSite>>::__Cr_new_nullopt_t_7c9c5(nullopt);
            let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
                this as *mut CodeStubAssembler,
                elements_kind,
                <CodeAssembler_CheckedNode<Context, true>>::to_TNode_NativeContext(
                    &mut CodeAssembler::Cast_T::<Context>(
                        &raw mut (*this).base.base_CodeAssembler,
                        context,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            TypedCodeAssemblerVariable::<JSArray>::op_assign(
                var_result,
                CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__909cd(
                    this as *mut CodeStubAssembler,
                    elements_kind,
                    array_map,
                    capacity,
                    length,
                    allocation_site,
                    <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, done_no_result_vector);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, done_no_result_vector);
        TypedCodeAssemblerVariable::<JSArray>::value(var_result)
    }

    pub unsafe fn RegExpExecInternal_Batched(
        this: *mut Self,
        context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        subject: TNode<String_>,
        data: TNode<RegExpData>,
        merge_vars: *const ZoneVector<*mut CodeAssemblerVariable>,
        once_per_batch: *mut __Cr_function_fn_dc6de,
        once_per_match: *mut __Cr_function_fn_0e5cf,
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

        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        // Exception handling is necessary to free any allocated memory.
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        // Determine the number of result slots we want and allocate them.
        let register_count_per_match = Self::RegistersForCaptureCount(this, Self::LoadCaptureCount(this, data));
        // TODO(jgruber): Consider a different length selection that considers the
        // register count per match and can go higher than the current static offsets
        // size. Could be helpful for patterns that 1. have many captures and 2.
        // match many times in the given string.
        let result_offsets_vector_length = CodeStubAssembler::SmiMax(
            this as *mut CodeStubAssembler,
            register_count_per_match,
            CodeAssembler::SmiConstant(
                &raw mut (*this).base.base_CodeAssembler,
                Isolate::kJSRegexpStaticOffsetsVectorSize,
            ),
        );
        let mut result_offsets_vector = TNode::<RawPtrT>::new();
        let mut result_offsets_vector_is_dynamic = TNode::<BoolT>::new();
        let mut t_2 = Self::LoadOrAllocateRegExpResultVector(this, result_offsets_vector_length);
        tuple_19fe::op_assign_TNode_RawPtrT_TNode_BoolT_0(
            &mut tie_TNode_RawPtrT_TNode_BoolT(
                &raw mut result_offsets_vector,
                &raw mut result_offsets_vector_is_dynamic,
            ),
            &raw mut t_2,
        );
        let is_unicode = CodeAssembler::Word32Or(
            &raw mut (*this).base.base_CodeAssembler,
            Self::FastFlagGetter(this, regexp, JSRegExp::kUnicode),
            Self::FastFlagGetter(this, regexp, JSRegExp::kUnicodeSets),
        );
        rt::local!(var_last_match_offsets_vector, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_last_match_offsets_vector,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_match_offsets_vector = rt::guard(var_last_match_offsets_vector);
        rt::local!(var_start_of_last_match, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_start_of_last_match,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_start_of_last_match = rt::guard(var_start_of_last_match);
        rt::local!(var_last_index, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_last_index,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_index = rt::guard(var_last_index);
        Self::FastStoreLastIndex(this, regexp, CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0));
        let max_matches_in_batch = CodeAssembler::IntPtrDiv(
            &raw mut (*this).base.base_CodeAssembler,
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, result_offsets_vector_length),
            CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, register_count_per_match),
        );
        // Initialize such that we always enter the loop initially:
        rt::local!(var_num_matches_in_batch, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_num_matches_in_batch,
            max_matches_in_batch,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_num_matches_in_batch = rt::guard(var_num_matches_in_batch);
        rt::local!(var_num_matches, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_num_matches,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_num_matches = rt::guard(var_num_matches);
        // Loop over multiple batch executions:
        let mut outer_loop_merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[
                    var_num_matches_in_batch as *mut CodeAssemblerVariable,
                    var_num_matches as *mut CodeAssemblerVariable,
                    var_last_index as *mut CodeAssemblerVariable,
                    var_start_of_last_match as *mut CodeAssemblerVariable,
                    var_last_match_offsets_vector as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 5]
                    as *const *mut CodeAssemblerVariable,
                __size_: 5,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        ZoneVector::<*mut CodeAssemblerVariable>::internal_insert_T_T_T_332_303ed(
            &raw mut outer_loop_merge_vars,
            ZoneVector::<*mut CodeAssemblerVariable>::end(&raw mut outer_loop_merge_vars),
            ZoneVector::<*mut CodeAssemblerVariable>::begin_const(merge_vars),
            ZoneVector::<*mut CodeAssemblerVariable>::end_const(merge_vars),
        );
        rt::local!(outer_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_ZoneVector_CodeAssemblerVariable_ptr_ref(
            outer_loop,
            &raw mut (*this).base.base_CodeAssembler,
            &raw const outer_loop_merge_vars,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _outer_loop = rt::guard(outer_loop);
        rt::local!(outer_loop_exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            outer_loop_exit,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _outer_loop_exit = rt::guard(outer_loop_exit);
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, outer_loop);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, outer_loop);
        {
            // Loop condition:
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                        var_num_matches_in_batch,
                    )),
                    TNode::<WordT>::new_T::<IntPtrT>(max_matches_in_batch),
                )),
                outer_loop_exit,
                goto_hint::kNone,
            );
            rt::local!(handler, ScopedExceptionHandler);
            ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                handler,
                &raw mut (*this).base.base_CodeAssembler,
                if_exception,
                var_exception,
            );
            let _handler = rt::guard(handler);
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_num_matches_in_batch,
                CodeAssembler::UncheckedCast::<UintPtrT, IntPtrT>(
                    &raw mut (*this).base.base_CodeAssembler,
                    Self::RegExpExecInternal(
                        this,
                        context,
                        regexp,
                        data,
                        subject,
                        TNode_Number::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                            this as *mut CodeStubAssembler,
                            TypedCodeAssemblerVariable::<Int32T>::value(var_last_index),
                        )),
                        result_offsets_vector,
                        CodeStubAssembler::SmiToInt32(this as *mut CodeStubAssembler, result_offsets_vector_length),
                    ),
                ),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                        var_num_matches_in_batch,
                    )),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        0,
                    )),
                )),
                outer_loop_exit,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_num_matches,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches_in_batch),
                ),
            );
            // At least one match was found. Construct the result array.
            //
            // Loop over the current batch of results:
            {
                __Cr_function_fn_dc6de::__Cr_call_T_const_031c3(
                    once_per_batch,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches_in_batch),
                );
                let register_count_per_match_intptr =
                    CodeStubAssembler::SmiUntag(this as *mut CodeStubAssembler, register_count_per_match);
                let mut inner_loop_merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T(
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin_: &[
                            var_last_index as *mut CodeAssemblerVariable,
                            var_start_of_last_match as *mut CodeAssemblerVariable,
                            var_last_match_offsets_vector as *mut CodeAssemblerVariable,
                        ] as *const [*mut CodeAssemblerVariable; 3]
                            as *const *mut CodeAssemblerVariable,
                        __size_: 3,
                    },
                    CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
                );
                ZoneVector::<*mut CodeAssemblerVariable>::internal_insert_T_T_T_332_303ed(
                    &raw mut inner_loop_merge_vars,
                    ZoneVector::<*mut CodeAssemblerVariable>::end(&raw mut inner_loop_merge_vars),
                    ZoneVector::<*mut CodeAssemblerVariable>::begin_const(merge_vars),
                    ZoneVector::<*mut CodeAssemblerVariable>::end_const(merge_vars),
                );
                // Has to be IntPtrT for BuildFastLoop.
                let inner_loop_start = CodeAssembler::UncheckedCast::<RawPtrT, IntPtrT>(
                    &raw mut (*this).base.base_CodeAssembler,
                    result_offsets_vector,
                );
                let inner_loop_increment = CodeAssembler::WordShl_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    register_count_per_match_intptr,
                    TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kInt32SizeLog2 as isize,
                    )),
                );
                let inner_loop_end = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base_CodeAssembler,
                    inner_loop_start,
                    CodeAssembler::IntPtrMul_TNode_IntPtrT(
                        &raw mut (*this).base.base_CodeAssembler,
                        inner_loop_increment,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches_in_batch),
                    ),
                );
                rt::local!(var_inner_loop_index, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_inner_loop_index,
                    &raw mut (*this).base.base_CodeAssembler,
                );
                let _var_inner_loop_index = rt::guard(var_inner_loop_index);
                {
                    rt::temp!(t_3, __Cr_function_fn_dc6de);
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_8f9a0(
                        t_3.p(),
                        RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda {
                            this_: this,
                            once_per_match,
                            var_last_match_offsets_vector,
                            var_start_of_last_match,
                            var_last_index,
                        },
                    );
                    CodeStubAssembler::internal_BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TypedC_77ce4(this as *mut CodeStubAssembler, &raw const inner_loop_merge_vars, var_inner_loop_index, inner_loop_start, inner_loop_end, t_3.live(), inner_loop_increment, CodeStubAssembler::kLoopUnrolling, code_stub_assembler_index_advance_mode::kPost, code_stub_assembler_index_advance_direction::kUp);
                }
            }
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32NotEqual(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(
                        var_start_of_last_match,
                    )),
                    TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var_last_index)),
                )),
                outer_loop,
                goto_hint::kLabel,
            );
            // For zero-length matches we need to run AdvanceStringIndex.
            TypedCodeAssemblerVariable::<Int32T>::op_assign(
                var_last_index,
                CodeStubAssembler::SmiToInt32(
                    this as *mut CodeStubAssembler,
                    CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
                        internal_Union_e13b5<Smi, HeapNumber>,
                    >(
                        &raw mut (*this).base.base_CodeAssembler,
                        Self::AdvanceStringIndex(
                            this,
                            subject,
                            TNode_Number::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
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
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, outer_loop);
        }
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, outer_loop_exit);
        // If there were no matches, just return.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches)),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            out,
            goto_hint::kNone,
        );
        // Otherwise initialize the last match info and the result JSArray.
        let last_match_info =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_RegExpMatchInfo(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    Context::REGEXP_LAST_MATCH_INFO_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        Self::InitializeMatchInfoFromRegisters(
            this,
            context,
            last_match_info,
            register_count_per_match,
            subject,
            TNode::<RawPtrT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                var_last_match_offsets_vector,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, if_exception);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrow,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        Self::FreeRegExpResultVector(this, result_offsets_vector, result_offsets_vector_is_dynamic);
        TypedCodeAssemblerVariable::<IntPtrT>::value(var_num_matches)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub once_per_match: *mut __Cr_function_fn_0e5cf,
    pub var_last_match_offsets_vector: *mut TypedCodeAssemblerVariable<IntPtrT>,
    pub var_start_of_last_match: *mut TypedCodeAssemblerVariable<Int32T>,
    pub var_last_index: *mut TypedCodeAssemblerVariable<Int32T>,
}

impl RegExpBuiltinsAssembler_RegExpExecInternal_Batched_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, current_match_offsets_vector: TNode<IntPtrT>) {
        let start = CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                MachineType::Int32(),
                current_match_offsets_vector.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, 0).to_Node_ptr(),
            ),
        );
        let end = CodeAssembler::UncheckedCast_Node_ptr::<Int32T>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                MachineType::Int32(),
                current_match_offsets_vector.to_Node_ptr(),
                CodeAssembler::IntPtrConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, kInt32Size as isize)
                    .to_Node_ptr(),
            ),
        );
        __Cr_function_fn_0e5cf::__Cr_call_T_T_T_const_7be6d(
            (*this).once_per_match,
            CodeAssembler::UncheckedCast::<IntPtrT, RawPtrT>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                current_match_offsets_vector,
            ),
            start,
            end,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            (*this).var_last_match_offsets_vector,
            current_match_offsets_vector,
        );
        TypedCodeAssemblerVariable::<Int32T>::op_assign((*this).var_start_of_last_match, start);
        TypedCodeAssemblerVariable::<Int32T>::op_assign((*this).var_last_index, end);
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn RegExpMatchGlobal(
        this: *mut Self,
        mut context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        mut subject: TNode<String_>,
        data: TNode<RegExpData>,
    ) -> TNode_Union_Null_JSArray {
        rt::local!(var_result, TypedCodeAssemblerVariable_Union_Null_JSArray);
        TypedCodeAssemblerVariable_Union_Null_JSArray::ctor_T::<{ PhiMachineRepresentationOf_Union_Null_JSArray }>(
            var_result,
            TNode_Union_Null_JSArray::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(out, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(out, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _out = rt::guard(out);
        rt::local!(array, GrowableFixedArray);
        GrowableFixedArray::ctor(array, CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler));
        let _array = rt::guard(array);
        let merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[
                    GrowableFixedArray::var_array(array) as *mut CodeAssemblerVariable,
                    GrowableFixedArray::var_length(array) as *mut CodeAssemblerVariable,
                    GrowableFixedArray::var_capacity(array) as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 3]
                    as *const *mut CodeAssemblerVariable,
                __size_: 3,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        let num_matches: TNode<IntPtrT> = {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            rt::temp!(t_2, __Cr_function_fn_0e5cf);
            Self::RegExpExecInternal_Batched(
                this,
                context,
                regexp,
                subject,
                data,
                &raw const merge_vars,
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_99999(
                        t_1.p(),
                        RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378 { array, this_: this },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_0e5cf::__Cr_ctor_Lambda_void_Lambda_647_41b28(
                        t_2.p(),
                        RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382 {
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
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(num_matches),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            out,
            goto_hint::kNone,
        );
        // Otherwise create the JSArray.
        TypedCodeAssemblerVariable_Union_Null_JSArray::op_assign(
            var_result,
            TNode_Union_Null_JSArray::new_T::<JSArray>(GrowableFixedArray::ToJSArray(array, context)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, out);
        CodeStubAssembler::Bind(this as *mut CodeStubAssembler, out);
        TypedCodeAssemblerVariable_Union_Null_JSArray::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378 {
    pub array: *mut GrowableFixedArray,
    pub this_: *mut RegExpBuiltinsAssembler,
}

impl RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2378 {
    #[inline]
    pub unsafe fn call(this: *const Self, num_matches_in_batch: TNode<IntPtrT>) {
        GrowableFixedArray::Reserve(
            (*this).array,
            CodeAssembler::UncheckedCast::<IntPtrT, IntPtrT>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    GrowableFixedArray::length((*this).array),
                    num_matches_in_batch,
                ),
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382 {
    pub this_: *mut RegExpBuiltinsAssembler,
    pub context: *mut TNode<Context>,
    pub subject: *mut TNode<String_>,
    pub array: *mut GrowableFixedArray,
}

impl RegExpBuiltinsAssembler_RegExpMatchGlobal_Lambda_2382 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        match_offsets: TNode<RawPtrT>,
        match_start: TNode<Int32T>,
        match_end: TNode<Int32T>,
    ) {
        let start = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_start);
        let end = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_end);
        // TODO(jgruber): Consider inlining this or at least reducing the number
        // of redundant checks.
        let matched_string =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, Smi, Smi, Object>(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    builtin::SubString,
                    TNode::<Object>::new_T::<Context>(*(*this).context),
                    *(*this).subject,
                    start,
                    end,
                ),
                rt::EMPTY.as_ptr(),
            ));
        GrowableFixedArray::Push((*this).array, TNode::<Object>::new_T::<String_>(matched_string));
    }
}

impl RegExpBuiltinsAssembler {
    pub unsafe fn AppendStringSlice(
        this: *mut Self,
        context: TNode<Context>,
        to_string: TNode<String_>,
        from_string: TNode<String_>,
        slice_start: TNode<Smi>,
        slice_end: TNode<Smi>,
    ) -> TNode<String_> {
        // TODO(jgruber): Consider inlining this.
        let slice = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<String_, Smi, Smi, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::SubString,
                TNode::<Object>::new_T::<Context>(context),
                from_string,
                slice_start,
                slice_end,
            ),
            rt::EMPTY.as_ptr(),
        ));
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<String_, String_, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::StringAdd_NoMapCheck,
                TNode::<Object>::new_T::<Context>(context),
                to_string,
                slice,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn RegExpReplaceGlobalSimpleString(
        this: *mut Self,
        mut context: TNode<Context>,
        regexp: TNode<JSRegExp>,
        mut subject: TNode<String_>,
        data: TNode<RegExpData>,
        mut replace_string: TNode<String_>,
    ) -> TNode<String_> {
        // The replace_string is 'simple' if it doesn't contain a '$' character.
        let mut replace_string_length =
            CodeStubAssembler::LoadStringLengthAsSmi(this as *mut CodeStubAssembler, replace_string);
        rt::local!(var_result, TypedCodeAssemblerVariable<String_>);
        TypedCodeAssemblerVariable::<String_>::ctor_T::<{ PhiMachineRepresentationOf_String_ }>(
            var_result,
            TNode::<String_>::new_T::<ReadOnly<InternalizedString>>(CodeStubAssembler::EmptyStringConstant(
                this as *mut CodeStubAssembler,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        rt::local!(var_last_match_end, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor_T::<{ PhiMachineRepresentationOf_Smi }>(
            var_last_match_end,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_last_match_end = rt::guard(var_last_match_end);
        let merge_vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_result as *mut CodeAssemblerVariable, var_last_match_end as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssembler::zone(&raw const (*this).base.base_CodeAssembler),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            rt::temp!(t_2, __Cr_function_fn_0e5cf);
            Self::RegExpExecInternal_Batched(
                this,
                context,
                regexp,
                subject,
                data,
                &raw const merge_vars,
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_4d67e(
                        t_1.p(),
                        RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2438 { _empty: 0 },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_0e5cf::__Cr_ctor_Lambda_void_Lambda_647_260a2(
                        t_2.p(),
                        RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439 {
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
        TypedCodeAssemblerVariable::<String_>::op_assign(
            var_result,
            Self::AppendStringSlice(
                this,
                context,
                TypedCodeAssemblerVariable::<String_>::value(var_result),
                subject,
                TypedCodeAssemblerVariable::<Smi>::value(var_last_match_end),
                CodeStubAssembler::LoadStringLengthAsSmi(this as *mut CodeStubAssembler, subject),
            ),
        );
        TypedCodeAssemblerVariable::<String_>::value(var_result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2438 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439 {
    pub this_: *mut RegExpBuiltinsAssembler,
    /// Append the slice between this and the previous match.
    pub var_result: *mut TypedCodeAssemblerVariable<String_>,
    pub context: *mut TNode<Context>,
    pub subject: *mut TNode<String_>,
    pub var_last_match_end: *mut TypedCodeAssemblerVariable<Smi>,
    pub replace_string_length: *mut TNode<Smi>,
    pub replace_string: *mut TNode<String_>,
}

impl RegExpBuiltinsAssembler_RegExpReplaceGlobalSimpleString_Lambda_2439 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        match_offsets: TNode<RawPtrT>,
        match_start: TNode<Int32T>,
        match_end: TNode<Int32T>,
    ) {
        let start = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_start);
        let end = CodeStubAssembler::SmiFromInt32((*this).this_ as *mut CodeStubAssembler, match_end);
        // Append the slice between this and the previous match.
        TypedCodeAssemblerVariable::<String_>::op_assign(
            (*this).var_result,
            RegExpBuiltinsAssembler::AppendStringSlice(
                (*this).this_,
                *(*this).context,
                TypedCodeAssemblerVariable::<String_>::value((*this).var_result),
                *(*this).subject,
                TypedCodeAssemblerVariable::<Smi>::value((*this).var_last_match_end),
                start,
            ),
        );
        // Append the replace_string.
        {
            rt::local!(next, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next,
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next = rt::guard(next);
            CodeAssembler::GotoIf(
                &raw mut (*(*this).this_).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiEqual(
                    (*this).this_ as *mut CodeStubAssembler,
                    *(*this).replace_string_length,
                    CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base_CodeAssembler, 0),
                )),
                next,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<String_>::op_assign(
                (*this).var_result,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<String_, String_, Object>(
                        &raw mut (*(*this).this_).base.base_CodeAssembler,
                        builtin::StringAdd_NoMapCheck,
                        TNode::<Object>::new_T::<Context>(*(*this).context),
                        TypedCodeAssemblerVariable::<String_>::value((*this).var_result),
                        *(*this).replace_string,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*(*this).this_).base.base_CodeAssembler, next);
            CodeStubAssembler::Bind((*this).this_ as *mut CodeStubAssembler, next);
        }
        TypedCodeAssemblerVariable::<Smi>::op_assign((*this).var_last_match_end, end);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpBuiltinsAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for RegExpBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpBuiltinsAssembler) { RegExpBuiltinsAssembler::dtor(this) }
}

impl RegExpBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn FastLoadLastIndex(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<Smi> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            Self::FastLoadLastIndexBeforeSmiCheck(this, regexp),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn FastFlagGetterGlobal(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<BoolT> {
        Self::FastFlagGetter(this, regexp, JSRegExp::kGlobal)
    }

    #[inline]
    pub unsafe fn FastFlagGetterUnicode(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<BoolT> {
        Self::FastFlagGetter(this, regexp, JSRegExp::kUnicode)
    }

    #[inline]
    pub unsafe fn FastFlagGetterUnicodeSets(this: *mut Self, regexp: TNode<JSRegExp>) -> TNode<BoolT> {
        Self::FastFlagGetter(this, regexp, JSRegExp::kUnicodeSets)
    }

    #[inline]
    pub unsafe fn AdvanceStringIndexFast(
        this: *mut Self,
        string: TNode<String_>,
        index: TNode<Smi>,
        is_unicode: TNode<BoolT>,
    ) -> TNode<Smi> {
        CodeAssembler_CheckedNode_Number_1::to_TNode_Smi(&mut CodeAssembler::Cast_T::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            &raw mut (*this).base.base_CodeAssembler,
            Self::AdvanceStringIndex(this, string, TNode_Number::new_T::<Smi>(index), is_unicode, true),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn AdvanceStringIndexSlow(
        this: *mut Self,
        string: TNode<String_>,
        index: TNode_Number,
        is_unicode: TNode<BoolT>,
    ) -> TNode_Number {
        Self::AdvanceStringIndex(this, string, index, is_unicode, false)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchAllAssembler {
    pub base: RegExpBuiltinsAssembler,
}

impl rt::Destroy for RegExpMatchAllAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegExpMatchAllAssembler) { RegExpMatchAllAssembler::dtor(this) }
}

impl RegExpMatchAllAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegExpBuiltinsAssembler::dtor(this as *mut RegExpBuiltinsAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        RegExpBuiltinsAssembler::ctor(this as *mut RegExpBuiltinsAssembler, state);
    }
}
